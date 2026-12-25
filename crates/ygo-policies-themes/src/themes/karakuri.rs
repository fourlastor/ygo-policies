//! The `karakuri` theme: a small machine, a Tuner and one Synchro Monster
//! that brings the half of the next.
//!
//! The hand-made pilot of the archetype lies below. The lines of a turn are
//! the shared planner's, told what the machines bring: Merchant fetches, Burei
//! and Bureido call a Karakuri out of the Deck, the one that makes the next
//! Synchro Monster with who still stands ([`called`]), Machine Duplication two
//! more of a small one. Golden Gearbox and Gold Dust are played in the battle
//! they turn; the recruiter and Sazank wait face-down for an attack.
use crate::shared::planner::{self, Body, By, Card, Deck, Gain, State, Step, World};
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::{races, CardData};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::karakuri::Karakuri;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member};

const MERCHANT: u32 = 30230789;
const SOLDIER: u32 = 3846170;
const KUICK: u32 = 6276588;
const SAZANK: u32 = 93724592;
const BUSHI: u32 = 39118197;
const NISHIPACHI: u32 = 66625883;
const SAIZAN: u32 = 70271583;
const MAGNET: u32 = 50702124;
const BUREI: u32 = 23874409;
const BUREIDO: u32 = 66976526;
const CACHE: u32 = 80204957;
const DUPLICATION: u32 = 63995093;
const GEARBOX: u32 = 59156966;
const GOLD_DUST: u32 = 16708652;

const SET_KARAKURI: u16 = 0x11;

fn karakuri(d: &CardData) -> bool {
    d.in_set(SET_KARAKURI)
}

/// Whom Burei or Bureido call out of the Deck: the half that is missing for the
/// next Synchro Monster beside these (Tuner or not, Level), or an attacker.
fn called(bodies: &[(bool, u32)], hits: bool, left: impl Fn(u32) -> bool) -> Option<u32> {
    let has = |tuner: bool, level: u32| bodies.contains(&(tuner, level));
    let mut wanted = Vec::new();
    if has(false, 4) || has(false, 3) {
        wanted.push(SAIZAN);
    }
    if has(true, 4) || has(true, 3) {
        wanted.extend([KUICK, BUSHI]);
    }
    if has(false, 4) {
        wanted.push(NISHIPACHI);
    }
    wanted.extend(if hits { [BUSHI, KUICK, SAIZAN, SOLDIER] } else { [KUICK, SAIZAN, SOLDIER, BUSHI] });
    wanted.into_iter().find(|c| left(*c))
}

const CARDS: &[Card] = &[
    Card::new(MERCHANT, By::Summon).gives(Gain::Fetches(karakuri)),
    Card::new(CACHE, By::Spell).when(|w, s| s.field.iter().any(|b| karakuri(w.ctx.data(b.code)))).gives(Gain::Fetches(|d| karakuri(d) && d.is_monster() && d.level <= 4)),
];

/// What the planner cannot know of this deck.
#[derive(Clone)]
struct Mine;

impl Deck for Mine {
    fn cards(&self) -> &'static [Card] {
        CARDS
    }

    /// Machine Duplication: two more of one with 500 ATK.
    fn steps(&self, w: &World, s: &State, out: &mut Vec<(Step, State)>) {
        if !s.hand.contains(&DUPLICATION) || s.zones == 0 {
            return;
        }
        for code in [MERCHANT, NISHIPACHI] {
            let Some(body) = s.field.iter().find(|b| b.code == code) else { continue };
            let mut next = s.clone();
            next.take_hand(DUPLICATION);
            for _ in 0..2 {
                if w.left(&next, code) && next.zones > 0 {
                    next.drawn.push(code);
                    w.enter(&mut next, code, true);
                }
            }
            if next.field.len() > s.field.len() {
                out.push((Step::new(DUPLICATION, By::Spell).takes(code).with(body.at), next));
            }
        }
    }

    fn stands(&self, w: &World, _: &State, b: &Body) -> Option<f64> {
        match b.code {
            // A card for each turn of the clockwork.
            BUREIDO => Some(2850.0),
            BUREI => Some(2650.0 + if w.foes.is_empty() { 0.0 } else { 100.0 }),
            _ => None,
        }
    }

    fn held(&self, _: &World, _: &State, code: u32) -> Option<f64> {
        (code == MAGNET).then_some(250.0)
    }

    fn made(&self, w: &World, s: &mut State, code: u32, _: &[Body]) {
        if matches!(code, BUREI | BUREIDO) && s.zones > 0 {
            let bodies: Vec<(bool, u32)> = s.field.iter().filter(|b| !w.ctx.data(b.code).is_extra()).map(|b| (b.tuner, b.level)).collect();
            if let Some(one) = called(&bodies, w.fights, |c| w.left(s, c)) {
                s.drawn.push(one);
                w.enter(s, one, true);
            }
        }
        // It comes out of the hand behind any of them.
        if s.zones > 0 && s.take_hand(MAGNET) {
            w.enter(s, MAGNET, true);
        }
    }
}

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    planner::planned(Mine, Layers(vec![Box::<Pilot>::default(), Box::<Karakuri>::default()]))
}

fn machine(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).race & races::MACHINE != 0
}

fn ours<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && machine(ctx, c) && karakuri(ctx.view_data(c))).collect()
}

impl Pilot {
    /// The battle between ours and theirs.
    fn battle<'a>(ctx: &Ctx<'a>) -> Option<(&'a CardView, &'a CardView)> {
        let (a, b) = (ctx.battle_attacker()?, ctx.battle_target()?);
        Some(if a.at.controller == ctx.me { (a, b) } else { (b, a) })
    }

    /// Everything of theirs beats this Karakuri, who must attack.
    fn forced(ctx: &Ctx, code: u32) -> bool {
        let theirs = ctx.monsters(ctx.opp);
        !theirs.is_empty() && theirs.iter().all(|c| c.position.face_up && ctx.battle_stat(c) > ctx.data(code).attack)
    }

    /// Who lies down for the attacker, and gives it his ATK.
    fn partner<'a>(ctx: &Ctx<'a>, attacker: &CardView) -> Option<&'a CardView> {
        ours(ctx).into_iter().filter(|c| c.at != attacker.at && c.position.attack && c.attack > 0).max_by_key(|c| (!ctx.can_attack(c), c.attack))
    }

    fn ready(ctx: &Ctx, code: u32) -> bool {
        !ctx.wasted(code) && (ctx.in_hand(code) && ctx.my_turn() || ctx.set_backrow(ctx.me).iter().any(|c| ctx.is(c, code)))
    }
}

impl Strategy for Pilot {
    /// Who comes now would have to attack, and fall: the Battle Phase first,
    /// the Summon in Main Phase 2.
    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !ctx.main1() || ctx.obs.summon_used || !Self::forced(&ctx, MERCHANT) || !t.choices().any(|(_, c)| c.kind == ChoiceKind::NormalSummon && c.code().map_or(false, |k| ctx.canonical(k) == MERCHANT)) {
            return None;
        }
        // Not where another would have to fight for it.
        let falls = ctx.monsters(ctx.me).iter().any(|c| ctx.can_attack(c) && ctx.monsters(ctx.opp).iter().all(|v| c.attack <= ctx.battle_stat(v)));
        let i = t.find(ChoiceKind::EnterBattle, None, None).filter(|_| !falls)?;
        t.pick(i)
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let threat = ctx.opp_best_attack();
        let alone = ctx.monsters(ctx.me).is_empty();
        if choice.kind == ChoiceKind::NormalSummon && karakuri(ctx.data(code)) && ctx.main1() && t.has(ChoiceKind::EnterBattle) && Self::forced(&ctx, code) {
            return Some(None);
        }
        Some(match (choice.kind, code) {
            // Only a line of the planner Summons them.
            (ChoiceKind::NormalSummon, NISHIPACHI | SAIZAN) => None,
            // Beaten, he brings the next.
            (ChoiceKind::SetMonster, SOLDIER) if alone && !ctx.monsters_banished() && (ctx.obs.turn == 1 || threat >= 1800) => Some(1950.0),
            (ChoiceKind::SetMonster, NISHIPACHI) if alone => Some(1300.0),
            _ => return None,
        })
    }

    fn attack_trick(&self, ctx: &Ctx, attacker: &CardView) -> i32 {
        if !karakuri(ctx.view_data(attacker)) || !ctx.my_turn() {
            return 0;
        }
        let gear = if Self::ready(ctx, GEARBOX) { 500 } else { 0 };
        let dust = if Self::ready(ctx, GOLD_DUST) { Self::partner(ctx, attacker).map_or(0, |c| c.attack) } else { 0 };
        gear.max(dust)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        Some(match ctx.canonical(choice.code()?) {
            GEARBOX => {
                let Some((mine, his)) = Self::battle(&ctx) else { return Some(Response::no()) };
                if !mine.position.face_up || !karakuri(ctx.view_data(mine)) {
                    return Some(Response::no());
                }
                let stat = if his.at.controller == ctx.opp && ctx.my_turn() { ctx.battle_stat(his) } else { his.attack };
                let turned = if mine.position.attack { mine.attack <= stat && mine.attack + 500 > stat } else { mine.defense < his.attack && mine.defense + 1500 >= his.attack };
                if turned { Response::targeting(85.0, vec![mine.at]) } else { Response::no() }
            }
            GOLD_DUST => {
                let Some(mine) = ctx.battle_attacker().filter(|c| c.at.controller == ctx.me && karakuri(ctx.view_data(c))) else { return Some(Response::no()) };
                let Some(other) = Self::partner(&ctx, mine) else { return Some(Response::no()) };
                let good = match ctx.battle_target() {
                    Some(his) => mine.attack <= ctx.battle_stat(his) && mine.attack + other.attack > ctx.battle_stat(his),
                    None => mine.attack < ctx.opp_lp() && mine.attack + other.attack >= ctx.opp_lp(),
                };
                if good { Response::targeting(80.0, vec![other.at, mine.at]) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let by = t.memory.last_activated.map_or(0, |c| ctx.canonical(c));
        // Gold Dust asks who lies down, then who fights.
        if by == GOLD_DUST && m.at.location == Location::MonsterZone {
            let fights = ctx.battle_attacker().is_some_and(|c| c.at == m.at);
            return Some(if fights == t.decision.selected.is_empty() { 0.0 } else { 5000.0 });
        }
        if m.at.location == Location::Deck && t.decision.hint == Hint::SpecialSummon && matches!(by, BUREI | BUREIDO) {
            let bodies: Vec<(bool, u32)> = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && !ctx.view_data(c).is_extra()).map(|c| (ctx.view_data(c).is_tuner(), c.level)).collect();
            let hits = ctx.main1() && t.ctx.obs.turn > 1;
            if called(&bodies, hits, |c| ctx.left(c) > 0) == Some(code) {
                return Some(9000.0);
            }
        }
        // What a turn lacks: the Tuner, or a body for it.
        if m.at.location == Location::Deck && t.decision.hint == Hint::AddToHand {
            let near: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().chain(ctx.hand()).collect();
            let tuner = near.iter().any(|c| ctx.view_data(c).is_tuner() && !ctx.is(c, MAGNET));
            let body = near.iter().any(|c| ctx.view_data(c).level == 4 && !ctx.view_data(c).is_tuner());
            let again = if ctx.in_hand(code) { 900.0 } else { 0.0 };
            let bonus = match code {
                NISHIPACHI | SAIZAN if !tuner => 1500.0,
                KUICK | BUSHI if !body => 1200.0,
                SAZANK => -300.0,
                _ => 0.0,
            };
            return Some(ygo_policies::agent::value(&Karakuri, &ctx, Some(code), None) as f64 + bonus - again);
        }
        None
    }
}
