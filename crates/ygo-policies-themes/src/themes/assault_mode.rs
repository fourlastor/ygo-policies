//! Assault Mode: a Synchro Monster, then the bigger form that Assault Mode
//! Activate brings out of the Deck in its place.
//!
//! What the pilot does for it: every Normal Summon is weighed by the
//! Synchro Monster it makes with what is on the field or comes for free
//! (Cyber Dragon, Oracle of the Sun, Junk Forward, the Fusion Monster of
//! Instant Fusion, which is not played without its partner), and a Synchro
//! Monster whose form is still to come counts for more while the Trap is
//! held. Assault Beast is discarded for the Trap only when such a Synchro
//! Monster stands or can be made, else he fights. The Trap is chained to
//! what would take the Synchro Monster away, used in our Battle Phase once
//! it has attacked, so that the form attacks too, and otherwise in their
//! turn before the attacks. Arcanite Magician spends his counters first;
//! his form then clears their field. A form in the hand is dead: it pays
//! every cost, and Plaguespreader Zombie puts it back on the Deck.
//!
//! The lines of a turn are the shared planner's ([`planner`]); the rules here
//! are for the turns without one.
use crate::shared::planner::{self, alone, Body, By, Card, Cost, Deck, Gain, Planner, State, Step, World};
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::races;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples::doomed;
use ygo_policies::tactics::default_outcome;

const ACTIVATE: u32 = 80280737;
const BEAST: u32 = 3431737;
const APPRENTICE: u32 = 40048324;
const STARDUST: u32 = 44508094;
const STARDUST_FORM: u32 = 61257789;
const COLOSSAL: u32 = 23693634;
const COLOSSAL_FORM: u32 = 38898779;
const ARCANITE: u32 = 31924889;
const ARCANITE_FORM: u32 = 14553285;
const BLASTER: u32 = 95526884;
const BLASTER_FORM: u32 = 37169670;
const DOOMKAISER: u32 = 6021033;
const DOOMKAISER_FORM: u32 = 1764972;
const INSTANT_FUSION: u32 = 1845204;
const CYBER_DRAGON: u32 = 70095154;
const ORACLE: u32 = 42280216;
const JUNK_FORWARD: u32 = 56410040;
const TRICKY: u32 = 14778250;
const CHAOS_END_MASTER: u32 = 46609443;
const FREQUENCY_MAGICIAN: u32 = 62154416;
const CAPTAIN: u32 = 2460565;
const REINFORCEMENT: u32 = 32807846;
const AXON_KICKER: u32 = 62742651;
const LAB: u32 = 85668449;
const PLAGUESPREADER: u32 = 33420078;
const GOBLIN_ZOMBIE: u32 = 63665875;
const FOOLISH_BURIAL: u32 = 81439173;
const MEZUKI: u32 = 92826944;
const ZOMBIE_WORLD: u32 = 4064256;
const VILLAGE: u32 = 68462976;
const TELEPORT: u32 = 6795211;
const OVERDRIVE: u32 = 1834753;
const ZOMBIE_MASTER: u32 = 17259470;

/// The Assault Mode of a Synchro Monster.
fn form(code: u32) -> Option<u32> {
    Some(match code {
        STARDUST => STARDUST_FORM,
        COLOSSAL => COLOSSAL_FORM,
        ARCANITE => ARCANITE_FORM,
        BLASTER => BLASTER_FORM,
        DOOMKAISER => DOOMKAISER_FORM,
        _ => return None,
    })
}

fn is_form(code: u32) -> bool {
    matches!(code, STARDUST_FORM | COLOSSAL_FORM | ARCANITE_FORM | BLASTER_FORM | DOOMKAISER_FORM)
}

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

/// A monster of ours that is about to be lost, to the attack or to the chain.
fn lost<'a>(ctx: &Ctx<'a>, which: impl Fn(&CardView) -> bool) -> Option<&'a CardView> {
    let attacked = ctx.incoming_attack().and_then(|(attacker, target)| target.filter(|c| !matches!(default_outcome(ctx, attacker, c, 0), Outcome::Lose | Outcome::Bounce)));
    attacked
        .into_iter()
        .chain(ctx.monsters(ctx.me).into_iter().filter(|c| ctx.obs.chain.iter().any(|link| link.controller == ctx.opp && doomed(ctx, link, c.at))))
        .find(|c| which(c))
}

/// Assault Mode Activate lies on our field, or can be Set.
fn trap_held(ctx: &Ctx) -> bool {
    ctx.in_hand(ACTIVATE) || trap_set(ctx)
}

fn trap_set(ctx: &Ctx) -> bool {
    ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, ACTIVATE))
}

/// What a Synchro Monster is worth to this deck, in ATK.
fn worth(ctx: &Ctx, synchro: u32) -> i32 {
    let own = if synchro == ARCANITE { 3000 } else { ctx.data(synchro).attack };
    own + match form(synchro) {
        Some(_) if trap_held(ctx) => 1000,
        Some(_) => 300,
        None => 0,
    }
}

const CARDS: &[Card] = &[
    // Whom else it is worth nothing: it only fetches the Trap.
    Card::new(APPRENTICE, By::Material).when(|w, _| !trap_held(&w.ctx)).gives(Gain::Worth(900)),
    Card::new(APPRENTICE, By::Material).when(|w, _| trap_held(&w.ctx)).gives(Gain::Worth(250)),
    Card::new(ZOMBIE_MASTER, By::Field).costs(Cost::Discard(|d| d.is_monster())).gives(Gain::Calls(Location::Graveyard, |d| d.level <= 4 && d.race & races::ZOMBIE != 0)),
    Card::new(GOBLIN_ZOMBIE, By::Lost).gives(Gain::Fetches(|d| d.is_monster())),
    Card::new(TELEPORT, By::Spell).when(alone).costs(Cost::Life(800)).gives(Gain::Calls(Location::Hand, |d| d.race & races::PSYCHIC != 0)),
];

fn psychic(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).race & races::PSYCHIC != 0
}

/// What the lines of a turn are made of here, besides the cards that the
/// planner knows (the free bodies, Instant Fusion, Marauding Captain, Turret
/// Warrior, Plaguespreader Zombie, Mezuki).
#[derive(Clone, Default)]
pub struct Assault;

impl Deck for Assault {
    fn cards(&self) -> &'static [Card] {
        CARDS
    }

    fn begins(&self, t: &Turn, w: &World, s: &mut State) {
        // The Lab's second Normal Summon is spent when none is offered.
        let offered = t.choices().any(|(_, c)| c.kind == ChoiceKind::NormalSummon);
        if w.ctx.obs.summon_used && !offered {
            s.used.push(LAB);
        }
        if !t.activate_from(OVERDRIVE, Location::MonsterZone).is_some() {
            s.used.push(OVERDRIVE);
        }
    }

    fn steps(&self, w: &World, s: &State, out: &mut Vec<(Step, State)>) {
        let ctx = &w.ctx;
        let beside = s.field.iter().any(|b| psychic(ctx, b.code));
        let lab = up(ctx, LAB) && !s.used.contains(&LAB);
        if s.zones > 0 && (s.summon || lab) {
            for code in planner::distinct(&s.hand).into_iter().filter(|c| psychic(ctx, *c)) {
                // Beside a Psychic the Kicker needs no Tribute; at the Lab any
                // Psychic comes over and above the Normal Summon.
                let kicks = code == AXON_KICKER && beside;
                if !(kicks || lab && ctx.data(code).level <= 4) {
                    continue;
                }
                let mut next = s.clone();
                next.take_hand(code);
                if lab { next.used.push(LAB) } else { next.summon = false }
                w.enter(&mut next, code, true);
                out.push((Step::new(code, By::Summon), next));
            }
        }
        // Two of Level 3 out of the Deck.
        if s.stands(OVERDRIVE) && !s.used.contains(&OVERDRIVE) && s.zones >= 2 && (ctx.my_lp() - s.life > 2000 || up(ctx, LAB)) {
            let threes: Vec<u32> = planner::distinct(ctx.list).into_iter().filter(|c| psychic(ctx, *c) && ctx.data(*c).level == 3 && w.left(s, *c)).collect();
            let tuner = threes.iter().copied().find(|c| ctx.data(*c).is_tuner());
            let other = threes.iter().copied().find(|c| !ctx.data(*c).is_tuner()).or(tuner);
            if let (Some(a), Some(b)) = (tuner, other) {
                let mut next = s.clone();
                next.used.push(OVERDRIVE);
                next.life += if up(ctx, LAB) { 0 } else { 2000 };
                for code in [a, b] {
                    next.drawn.push(code);
                    w.enter(&mut next, code, true);
                }
                out.push((Step::new(OVERDRIVE, By::Field).takes(a).takes(b), next));
            }
        }
    }

    fn held(&self, w: &World, s: &State, code: u32) -> Option<f64> {
        Some(match code {
            _ if is_form(code) => 40.0,
            ACTIVATE if !trap_set(&w.ctx) && s.hand.iter().filter(|c| **c == ACTIVATE).count() == 1 => 850.0,
            BEAST if trap_held(&w.ctx) => 450.0,
            PLAGUESPREADER | MEZUKI => 250.0,
            _ => return None,
        })
    }

    fn stands(&self, w: &World, _: &State, b: &Body) -> Option<f64> {
        if is_form(b.code) {
            return Some(3400.0);
        }
        form(b.code)?;
        let bonus = if trap_held(&w.ctx) { 900.0 } else { 250.0 };
        // Each counter of Arcanite Magician is a card of theirs.
        let attack = if b.code == ARCANITE { 3000 } else { w.ctx.data(b.code).attack };
        Some(if b.evening { 40.0 } else { 1000.0 + 0.5 * attack as f64 } + bonus)
    }

    fn made(&self, w: &World, s: &mut State, code: u32, _: &[Body]) {
        // It attacks, and its form attacks again.
        if form(code).is_some() && trap_set(&w.ctx) {
            if let Some(b) = s.field.last_mut() {
                b.strikes = 2;
            }
        }
    }

    fn first(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate_from(ARCANITE_FORM, Location::MonsterZone) {
            return t.pick(i);
        }
        // Each counter is a card of theirs, and with the Trap down the next
        // two are on their way.
        if let Some(i) = t.activate_from(ARCANITE, Location::MonsterZone) {
            let counters = t.view(t.choice(i)).map_or(0, |c| c.counters);
            let theirs = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp));
            if let Some(hit) = theirs.filter(|c| ctx.reaches(c, ARCANITE, true, true)).max_by_key(|c| ctx.threat(c)) {
                if counters >= 2 || trap_set(&ctx) || ctx.threat(hit) >= 1800 {
                    return t.pick_targeting(i, vec![hit.at]);
                }
            }
        }
        if let Some(i) = t.activate_from(ACTIVATE, Location::SpellTrapZone) {
            if let Some(c) = assault(&ctx) {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        for code in [LAB, ZOMBIE_WORLD, REINFORCEMENT, BEAST] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        None
    }
}

/// The Synchro Monster of ours that should change into its form now, if any.
fn assault<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    let code = |c: &CardView| c.code.map_or(0, |k| ctx.canonical(k));
    let ready = |c: &CardView| c.position.face_up && form(code(c)).is_some();
    if let Some(c) = lost(ctx, |c| ready(c)) {
        return Some(c);
    }
    let best = |which: &dyn Fn(&CardView) -> bool| ctx.monsters(ctx.me).into_iter().filter(|c| ready(c) && which(c)).max_by_key(|c| ctx.data(form(code(c)).unwrap_or(0)).attack);
    // The Trap itself is about to go.
    let trap = |at| ctx.obs.chain.iter().any(|link| link.controller == ctx.opp && doomed(ctx, link, at));
    if ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, ACTIVATE) && trap(c.at)) {
        return best(&|_| true);
    }
    let theirs = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
    if ctx.my_turn() {
        return match ctx.phase() {
            Some(phase) if phase.is_battle() => best(&|c| c.battles > 0),
            // Arcanite Magician without counters: his form brings two more.
            Some(Phase::Main1 | Phase::Main2) if theirs > 0 => best(&|c| code(c) == ARCANITE && c.counters == 0),
            _ => None,
        };
    }
    match ctx.phase() {
        Some(phase) if phase.is_battle() => best(&|c| code(c) != DOOMKAISER),
        Some(Phase::End) => best(&|c| code(c) != DOOMKAISER),
        // The negation should be there before they begin.
        _ => best(&|c| code(c) == STARDUST),
    }
}

/// The turns without a line.
#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    planner::planned(Assault, Pilot)
}

impl Pilot {
    /// What a card of the hand is worth keeping, against paying with it.
    fn kept(ctx: &Ctx, code: u32) -> f64 {
        if is_form(code) {
            return -2000.0;
        }
        let held = ctx.count_in(ctx.me, Location::Hand, code) as f64;
        let base = match code {
            ACTIVATE => if trap_set(ctx) { 500.0 } else { 2300.0 },
            BEAST => if trap_held(ctx) { 1000.0 } else { 2100.0 },
            PLAGUESPREADER | MEZUKI => -500.0,
            VILLAGE | LAB | ZOMBIE_WORLD => if up(ctx, code) { 0.0 } else { 1500.0 },
            INSTANT_FUSION => 1700.0,
            _ if ctx.data(code).is_tuner() => 1900.0,
            _ => ctx.data(code).attack.max(1000) as f64,
        };
        base - 300.0 * (held - 1.0)
    }

    /// Is a Synchro Monster with a form on our field, or about to be?
    fn assault_near(t: &Turn) -> bool {
        let ctx = &t.ctx;
        ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.code.map_or(false, |k| form(ctx.canonical(k)).is_some()))
            || Planner::new(Assault).line(t).map_or(false, |l| l.end.made.iter().any(|k| form(*k).is_some()))
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        let hand = choice.at().map_or(false, |at| at.location == Location::Hand);
        match choice.kind {
            ChoiceKind::Activate => match code {
                ACTIVATE => assault(ctx).is_none(),
                BEAST if hand => trap_held(ctx) || !Self::assault_near(t),
                LAB | ZOMBIE_WORLD if hand => up(ctx, code),
                VILLAGE => up(ctx, VILLAGE) || !ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).race & races::SPELLCASTER != 0),
                _ => false,
            },
            // The Tricky costs a card: for a Synchro Monster, or for a dead one.
            ChoiceKind::SpecialSummon if code == TRICKY && hand => {
                let tuner = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner()) || (!ctx.obs.summon_used && ctx.hand().iter().any(|c| ctx.view_data(c).is_tuner()));
                let dead = ctx.hand().iter().any(|c| c.code.map_or(false, |k| is_form(ctx.canonical(k))));
                !(tuner || dead)
            }
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        if is_form(code) {
            return Some(if up(ctx, code) { ctx.data(code).attack.max(2900) + 600 } else { 50 });
        }
        if form(code).is_some() {
            return Some(worth(ctx, code));
        }
        match code {
            ACTIVATE => Some(1900),
            _ => None,
        }
    }

    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        code == CAPTAIN && ctx.hand().iter().any(|c| !ctx.is(c, CAPTAIN) && ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4)
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        // They come only to an empty field of ours, so they come first.
        for code in [CYBER_DRAGON, ORACLE, JUNK_FORWARD] {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(code), Some(Location::Hand)) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        if choice.kind != ChoiceKind::NormalSummon {
            // A Tuner under a Set card is a Synchro Monster less.
            return matches!(code, APPRENTICE | FREQUENCY_MAGICIAN | CHAOS_END_MASTER).then_some(None);
        }
        match code {
            // The small Tuners wait for a partner.
            APPRENTICE | FREQUENCY_MAGICIAN if !ctx.monsters(ctx.me).is_empty() || ctx.my_lp() > 4000 => Some(None),
            CAPTAIN => {
                let body = ctx.hand().iter().filter(|c| !ctx.is(c, CAPTAIN) && ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4).map(|c| ctx.view_data(c).attack).max();
                body.map(|attack| Some(1200.0 + 0.6 * attack as f64))
            }
            // He fights for the Level 5 monster of the Deck.
            CHAOS_END_MASTER => {
                let prey = ctx.obs.turn > 1 && ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.battle_stat(c) < 1500);
                prey.then_some(Some(2700.0))
            }
            AXON_KICKER if ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).race & races::PSYCHIC != 0) => Some(Some(2400.0)),
            _ => None,
        }
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Whoever wins a battle for a card of the Deck fights first.
        if let Some(hunter) = ctx.monsters(ctx.me).into_iter().find(|c| ctx.can_attack(c) && ctx.is(c, CHAOS_END_MASTER)) {
            let prey = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && matches!(default_outcome(&ctx, hunter, c, 0), Outcome::Win { trick: false })).max_by_key(|c| ctx.threat(c));
            if let Some(prey) = prey {
                if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::Attack && c.at() == Some(hunter.at)) {
                    return t.pick_targeting(i, vec![prey.at]);
                }
            }
        }
        let i = t.activate_from(ACTIVATE, Location::SpellTrapZone)?;
        let synchro = assault(&ctx)?;
        t.pick_targeting(i, vec![synchro.at])
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        Some(match code {
            ACTIVATE => match assault(&ctx) {
                Some(c) if !t.own_top() => Response::targeting(135.0, vec![c.at]),
                _ => Response::no(),
            },
            // It comes back in the End Phase, but the field stands without
            // it until then: only for what would cost us a card.
            STARDUST_FORM if choice.at().map_or(false, |at| at.location == Location::MonsterZone) => {
                let costs = t.hostile_top().matches(|link| ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me)).any(|c| doomed(&ctx, link, c.at)));
                if costs { Response::new(125.0) } else { Response::no() }
            }
            STARDUST_FORM | COLOSSAL_FORM | ARCANITE_FORM | BLASTER_FORM | DOOMKAISER_FORM | APPRENTICE | CHAOS_END_MASTER | CAPTAIN => Response::new(120.0),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let code = ctx.canonical(member.code?);
        let attack = ctx.data(code).attack as f64;
        match t.decision.hint {
            Hint::SpecialSummon if source == Some(CAPTAIN) && member.at.location == Location::Hand => Some(attack),
            Hint::AddToHand if source == Some(GOBLIN_ZOMBIE) => Some(if code == PLAGUESPREADER { 5000.0 } else { attack }),
            Hint::ToGraveyard if source == Some(FOOLISH_BURIAL) && member.at.location == Location::Deck => Some(match code {
                PLAGUESPREADER => 5000.0,
                MEZUKI => 4000.0,
                _ if is_form(code) => -9000.0,
                _ => return None,
            }),
            Hint::ToGraveyard | Hint::Discard | Hint::ToDeck if member.at.location == Location::Hand => Some(-Self::kept(&ctx, code)),
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        // Beside a Psychic he needs no Tribute: his own way to be Summoned.
        t.choices().find(|(_, c)| c.description >> 20 == AXON_KICKER as u64).map(|(i, _)| i)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        if is_form(code) || form(code).is_some() {
            let attack = ctx.data(code).attack.max(2400);
            let strikes = ctx.my_turn() && !matches!(ctx.phase(), Some(Phase::Main2 | Phase::End)) && ctx.obs.turn > 1;
            return (strikes || attack >= ctx.opp_best_attack()).then_some(Position::FACE_UP_ATTACK);
        }
        None
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        (t.ctx.canonical(code) == ACTIVATE).then(|| !trap_set(&t.ctx))
    }
}
