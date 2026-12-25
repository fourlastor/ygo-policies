//! The Synchro Monster within reach this turn, out of bodies that stand there
//! or that a play still brings: each has its price, and the first play on the
//! way is known.
use ygo_policies::agent::Turn;
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::model::{CardRef, ChoiceKind, Location};
use super::battle::before_battle;
use super::cards::{GOYO_GUARDIAN, LIGHTNING_TRICORN, NATURIA_BARKION, NATURIA_BEAST, NATURIA_LANDOISE, NATURIA_LEODRAKE, VOLTIC_BICORN};
use super::worth::spent;

const THUNDER_UNICORN: u32 = 77506119;

/// A monster for a Synchro Summon: on our field, or one that can still be there this turn.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub code: u32,
    pub level: u32,
    /// What we lose when it is used up, its coming included.
    pub price: f64,
    /// The play that brings it, and that play's target; `None`: it stands there face-up.
    pub by: Option<(usize, Option<CardRef>)>,
}

/// A Synchro Monster within reach.
#[derive(Clone, Debug)]
pub struct Tuned {
    pub code: u32,
    pub gain: f64,
    pub of: Vec<Body>,
}

impl Tuned {
    /// The next play on the way: what brings a body that is not there yet, in the order the bodies were counted.
    pub fn next(&self) -> Option<(usize, Option<CardRef>)> {
        self.of.iter().find_map(|body| body.by)
    }
}

/// The Synchro Monster of the Extra Deck worth most over the bodies it takes. `worth`: what it is worth now; `fits`: whether it
/// takes this Tuner and these others.
pub fn tuned(ctx: &Ctx, bodies: &[Body], worth: &dyn Fn(u32) -> f64, fits: &dyn Fn(u32, u32, &[u32]) -> bool) -> Option<Tuned> {
    let mut extra: Vec<(u32, u32, f64)> = ctx
        .pile(ctx.me, Location::Extra)
        .into_iter()
        .filter_map(|c| c.code)
        .filter(|code| ctx.data(*code).is(types::SYNCHRO))
        .map(|code| (code, ctx.data(code).level, worth(code)))
        .collect();
    extra.sort_by(|a, b| a.0.cmp(&b.0));
    extra.dedup_by_key(|e| e.0);
    let others: Vec<&Body> = bodies.iter().filter(|b| !ctx.data(b.code).is_tuner() && b.level > 0).take(9).collect();
    let mut best: Option<Tuned> = None;
    for tuner in bodies.iter().filter(|b| ctx.data(b.code).is_tuner() && b.level > 0) {
        for set in 1u32..1 << others.len() {
            if set.count_ones() > 4 {
                continue;
            }
            let taken: Vec<&Body> = others.iter().enumerate().filter(|(i, _)| set >> i & 1 == 1).map(|(_, b)| *b).collect();
            let level = tuner.level + taken.iter().map(|b| b.level).sum::<u32>();
            let price = tuner.price + taken.iter().map(|b| b.price).sum::<f64>();
            for (code, at, worth) in &extra {
                if *at != level || best.as_ref().is_some_and(|b| b.gain >= worth - price) {
                    continue;
                }
                let codes: Vec<u32> = taken.iter().map(|b| b.code).collect();
                if fits(*code, tuner.code, &codes) {
                    let of = bodies.iter().filter(|b| std::ptr::eq(*b, tuner) || taken.iter().any(|x| std::ptr::eq(*x, *b))).copied().collect();
                    best = Some(Tuned { code: *code, gain: worth - price, of });
                }
            }
        }
    }
    best
}

/// What the Synchro Monsters many Extra Decks hold ask of their materials.
pub fn asks(ctx: &Ctx, code: u32, tuner: u32, others: &[u32]) -> bool {
    let earth = |c: u32| ctx.data(c).attribute & attributes::EARTH != 0;
    let beast = |c: u32| ctx.data(c).race & races::BEAST != 0;
    match ctx.canonical(code) {
        NATURIA_BEAST | NATURIA_BARKION | NATURIA_LANDOISE | NATURIA_LEODRAKE => earth(tuner) && others.iter().all(|c| earth(*c)),
        GOYO_GUARDIAN => earth(tuner),
        THUNDER_UNICORN | VOLTIC_BICORN => beast(tuner),
        LIGHTNING_TRICORN => others.iter().all(|c| beast(*c)),
        52687916 | 27315304 => others.len() >= 2, // Trishula, Mist Wurm
        _ => true,
    }
}

/// The monsters on our field: those face-up, and those that can be turned up now.
pub fn bodies(t: &Turn) -> Vec<Body> {
    let ctx = t.ctx;
    ctx.monsters(ctx.me)
        .into_iter()
        .filter_map(|card| {
            let code = ctx.canonical(card.code?);
            let by = if card.position.face_up {
                None
            } else {
                Some((t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at() == Some(card.at))?, None))
            };
            let level = if card.level > 0 { card.level } else { ctx.data(code).level };
            Some(Body { code, level, price: spent(&ctx, card), by })
        })
        .collect()
}

/// On an open field what stands there hits harder than the Synchro Monster made of it: attack, then tune in Main Phase 2.
pub fn attack_first(t: &Turn, code: u32, of: &[Body]) -> bool {
    let ctx = t.ctx;
    if !before_battle(t) || !ctx.monsters(ctx.opp).is_empty() || !ctx.attack_locks().is_empty() {
        return false;
    }
    let mut attackers: Vec<(u32, i32)> = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).filter_map(|c| Some((ctx.canonical(c.code?), c.attack))).collect();
    let mut attack = 0;
    for body in of {
        if let Some(i) = attackers.iter().position(|(c, _)| *c == body.code) {
            attack += attackers.remove(i).1;
        }
    }
    attack >= ctx.data(code).attack
}
