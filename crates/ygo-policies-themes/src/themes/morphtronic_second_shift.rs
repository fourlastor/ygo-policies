//! The `morphtronic-second-shift` theme: Morphtronic Celfon and what he rolls.
//!
//! Celfon comes first, Machine Duplication on him before anything has raised
//! his ATK, and each roll takes what the field lacks ([`rolled`]): Vacuumen in
//! Defense for the monster that stands in the way, Slingen who destroys a card
//! for the Celfon that has rolled, Boarden when the direct attacks win, Radion
//! and Boomboxen for damage. Videon wears the Equip Cards. Morphtronic
//! Accelerator returns the cards that do nothing in the hand, Vacuumen first,
//! who belongs in the Deck. The rest is the hand-made pilot of the kind.
//!
//! Over both stands the shared planner ([`Shift`]): it makes Power Tool Dragon
//! while three Equip Spells are left in the Deck for him to show, after
//! everybody has turned to Attack Position and Celfon has rolled. No other
//! Synchro Monster is worth two Morphtronics who work each turn.
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::morphtronic::Morphtronic;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Position};

use crate::shared::planner::{self, Body, By, Card, Deck, Gain, State, World};
use crate::common::battle::{after_battle, before_battle};
use crate::common::choices::{asker, card_of};
use crate::common::copies::seen;
use crate::common::field::faces;

// CODES
const BREAK_DRAW: u32 = 63851864;
const DOUBLE_TOOL_C_D: u32 = 63730624;
const GADGET_DRIVER: u32 = 54497620;
const JUNK_BOX: u32 = 37745919;
const MACHINE_DUPLICATION: u32 = 63995093;
const MORPHTRONIC_ACCELERATOR: u32 = 44424095;
const MORPHTRONIC_BOARDEN: u32 = 48381268;
const MORPHTRONIC_BOOMBOXEN: u32 = 92720564;
const MORPHTRONIC_CAMERAN: u32 = 28124263;
const MORPHTRONIC_CELFON: u32 = 93542102;
const MORPHTRONIC_CLOCKEN: u32 = 91607976;
const MORPHTRONIC_FORCEFIELD: u32 = 77229910;
const MORPHTRONIC_MAGNEN_BAR: u32 = 45593005;
const MORPHTRONIC_MAP: u32 = 56074358;
const MORPHTRONIC_MIX_UP: u32 = 14613029;
const MORPHTRONIC_RADION: u32 = 55119278;
const MORPHTRONIC_REMOTEN: u32 = 57108202;
const MORPHTRONIC_SCOPEN: u32 = 10591919;
const MORPHTRONIC_SLINGEN: u32 = 75775867;
const MORPHTRONIC_VACUUMEN: u32 = 48868994;
const MORPHTRONIC_VIDEON: u32 = 84592800;
const ONE_FOR_ONE: u32 = 2295440;
const POWER_BREAK: u32 = 86821010;
const POWER_PICKAXE: u32 = 90246973;
const STIM_PACK: u32 = 83225447;
const UNITED_WE_STAND: u32 = 56747793;

const MORPHTRONIC: u16 = 0x26;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    planner::planned(Shift, Layers(vec![Box::<Pilot>::default(), Box::<Morphtronic>::default()]))
}

const POWER_TOOL_DRAGON: u32 = 2403771;
const RUSTY_ENGINE: u32 = 20686759;
const ENGINE: u32 = 7817703;
const CORD: u32 = 70423794;

/// The deck as the planner of the turn knows it.
#[derive(Clone)]
struct Shift;

const CARDS: &[Card] = &[
    Card::new(MORPHTRONIC_SCOPEN, By::Field).gives(Gain::Calls(Location::Hand, |d| d.in_set(MORPHTRONIC) && d.level == 4)).till_evening(),
];

impl Deck for Shift {
    fn cards(&self) -> &'static [Card] {
        CARDS
    }

    /// Before a line all of them stand as they work: Celfon rolls, and what he
    /// finds is a part of it.
    fn first(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate(MACHINE_DUPLICATION) {
            if let Some(celfon) = morphs(&ctx).into_iter().find(|c| ctx.is(c, MORPHTRONIC_CELFON) && c.attack <= 500) {
                return t.pick_targeting(i, vec![celfon.at]);
            }
        }
        let turned = t.choices().find(|(_, c)| {
            c.kind == ChoiceKind::ChangePosition && t.view(c).map_or(false, |v| {
                v.position.face_up && !v.position.attack && ctx.view_data(v).in_set(MORPHTRONIC) && Morphtronic.position(t, code_of(&ctx, v)).map_or(false, |p| p.attack)
            })
        });
        if let Some((i, _)) = turned {
            return t.pick(i);
        }
        if ctx.free_monster_zones(ctx.me) > 0 {
            if let Some(i) = t.activate_from(MORPHTRONIC_CELFON, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        None
    }

    /// The Morphtronics work each turn where they stand: no body of 2400 is
    /// worth two of them. Power Tool Dragon finds an Equip Spell a turn.
    fn stands(&self, w: &World, s: &State, b: &Body) -> Option<f64> {
        if b.evening {
            return Some(0.0);
        }
        let others = s.field.iter().filter(|o| w.ctx.data(o.code).in_set(MORPHTRONIC)).count().saturating_sub(1);
        Some(match b.code {
            // He must show three of them; without them he is a plain body, as
            // the others are, and no plain body is worth two workers.
            POWER_TOOL_DRAGON if equips_left(&w.ctx) >= 3 => 3300.0,
            code if w.ctx.data(code).is(types::SYNCHRO) => 1300.0,
            // 800 ATK for each of them.
            MORPHTRONIC_RADION => 900.0 + 300.0 * others as f64,
            MORPHTRONIC_CELFON => 1100.0,
            MORPHTRONIC_BOOMBOXEN | MORPHTRONIC_BOARDEN => 1000.0,
            MORPHTRONIC_SLINGEN | MORPHTRONIC_REMOTEN => 800.0,
            MORPHTRONIC_SCOPEN | MORPHTRONIC_VIDEON => 600.0,
            _ => return None,
        })
    }

    fn searches(&self) -> bool {
        false
    }
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    ctx.canonical(card.code.unwrap_or(0))
}

/// Our face-up Morphtronic monsters.
fn morphs<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    faces(ctx, ctx.me).into_iter().filter(|c| ctx.view_data(c).in_set(MORPHTRONIC)).collect()
}

/// A card of ours as the payment of Morphtronic Slingen.
fn price(ctx: &Ctx, card: &CardView) -> i32 {
    match code_of(ctx, card) {
        MORPHTRONIC_CELFON | MORPHTRONIC_MAGNEN_BAR => 300,
        MORPHTRONIC_CAMERAN => 400,
        // One that holds a monster of theirs stays.
        MORPHTRONIC_VACUUMEN => if ctx.spell_traps(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).is_monster()) { 2500 } else { 300 },
        MORPHTRONIC_CLOCKEN => 600,
        MORPHTRONIC_REMOTEN | MORPHTRONIC_SCOPEN => 700,
        MORPHTRONIC_BOARDEN => 900,
        _ => card.attack.max(1300),
    }
}

/// Morphtronic Slingen's shot: the cheapest of ours for the best of theirs.
fn shot<'a>(ctx: &Ctx<'a>) -> Option<(&'a CardView, &'a CardView)> {
    let paid = morphs(ctx).into_iter().filter(|c| !ctx.is(c, MORPHTRONIC_SLINGEN)).min_by_key(|c| price(ctx, c))?;
    let target = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, MORPHTRONIC_SLINGEN, true, true)).max_by_key(|c| ctx.threat(c))?;
    (ctx.threat(target) > price(ctx, paid) + 300).then_some((paid, target))
}

/// The monster Morphtronic Vacuumen takes.
fn taken<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    faces(ctx, ctx.opp).into_iter().filter(|c| c.position.attack && ctx.reaches(c, MORPHTRONIC_VACUUMEN, true, false)).max_by_key(|c| ctx.threat(c))
}

/// Equip Cards of the hand for Morphtronic Videon.
fn equips(ctx: &Ctx) -> i32 {
    ctx.hand().iter().filter(|c| ctx.view_data(c).is(types::EQUIP)).count() as i32
}

/// Equip Spells still in the Deck, for Power Tool Dragon.
fn equips_left(ctx: &Ctx) -> usize {
    const EQUIPS: [u32; 8] = [DOUBLE_TOOL_C_D, UNITED_WE_STAND, STIM_PACK, BREAK_DRAW, POWER_PICKAXE, CORD, ENGINE, RUSTY_ENGINE];
    EQUIPS.iter().map(|code| ctx.left(*code) as usize).sum()
}

/// The damage of our Morphtronics if all of them attack directly.
fn direct(ctx: &Ctx, more: i32) -> i32 {
    morphs(ctx).iter().filter(|c| ctx.can_attack(c)).map(|c| (c.attack + more) * if ctx.is(c, MORPHTRONIC_BOOMBOXEN) { 2 } else { 1 }).sum()
}

/// What Morphtronic Celfon takes of the cards he rolled.
fn rolled(t: &Turn, code: u32) -> f64 {
    let ctx = t.ctx;
    let attacks = before_battle(t);
    let up = |code: u32| ctx.face_up_on_field(ctx.me, code);
    let (theirs, ours) = (ctx.opp_best_attack(), ctx.my_best_attack());
    let open = ctx.monsters(ctx.opp).is_empty();
    let boost = if up(MORPHTRONIC_RADION) { 800 } else { 0 };
    match code {
        // The win first: all attack over their monsters, or harder.
        MORPHTRONIC_BOARDEN if attacks && !open && !up(code) && direct(&ctx, 0) + 500 + boost >= ctx.opp_lp() => 9000.0,
        MORPHTRONIC_RADION if attacks && (open || up(MORPHTRONIC_BOARDEN)) && direct(&ctx, 800) + 1800 >= ctx.opp_lp() => 8900.0,
        MORPHTRONIC_BOOMBOXEN if attacks && (open || up(MORPHTRONIC_BOARDEN)) && direct(&ctx, 0) + 2 * (1200 + boost) >= ctx.opp_lp() => 8800.0,
        // Another roll, as long as there is room for what he finds.
        MORPHTRONIC_CELFON if ctx.free_monster_zones(ctx.me) >= 2 => 5300.0,
        MORPHTRONIC_VACUUMEN => if taken(&ctx).map_or(false, |c| c.attack >= 1500.max(ours)) { 5200.0 } else { 300.0 },
        MORPHTRONIC_SLINGEN => {
            let best = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).map(|c| ctx.threat(c)).max().unwrap_or(0);
            if best >= 1500 { 5000.0 } else { 3300.0 }
        }
        MORPHTRONIC_VIDEON => if equips(&ctx) > 0 { 4700.0 } else { 1800.0 },
        MORPHTRONIC_SCOPEN if ctx.hand().iter().any(|c| ctx.view_data(c).in_set(MORPHTRONIC) && ctx.view_data(c).level == 4) => 4600.0,
        // Seven Levels are Power Tool Dragon.
        MORPHTRONIC_SCOPEN | MORPHTRONIC_REMOTEN => if morphs(&ctx).iter().any(|c| c.level == 4) { 4300.0 } else { 2400.0 },
        MORPHTRONIC_BOOMBOXEN => if attacks { 4200.0 } else { 3000.0 },
        MORPHTRONIC_RADION => if up(code) { 2600.0 } else if attacks { 4100.0 } else { 3100.0 },
        // Nothing of ours attacks: then nothing of ours falls.
        MORPHTRONIC_BOARDEN => if up(code) { 1500.0 } else if !attacks || theirs > ours { 4000.0 } else { 3200.0 },
        MORPHTRONIC_CLOCKEN => if up(MORPHTRONIC_MAP) { 3000.0 } else { 1200.0 },
        MORPHTRONIC_CAMERAN => 1600.0,
        _ => 800.0,
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        if c.kind != ChoiceKind::Activate {
            return false;
        }
        match card_of(t, c) {
            // Two more Celfons, or nobody.
            Some(MACHINE_DUPLICATION) => !morphs(&ctx).iter().any(|c| ctx.is(c, MORPHTRONIC_CELFON) && c.attack <= 500) || seen(&ctx, MORPHTRONIC_CELFON) > 2,
            Some(MORPHTRONIC_ACCELERATOR) => ctx.monsters(ctx.opp).is_empty() && ctx.spell_traps(ctx.opp).is_empty(),
            Some(MORPHTRONIC_SLINGEN) => shot(&ctx).is_none(),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate(MACHINE_DUPLICATION) {
            if let Some(celfon) = morphs(&ctx).into_iter().find(|c| ctx.is(c, MORPHTRONIC_CELFON) && c.attack <= 500) {
                return t.pick_targeting(i, vec![celfon.at]);
            }
        }
        if let (Some(i), Some(target)) = (t.activate_from(MORPHTRONIC_VACUUMEN, Location::MonsterZone), taken(&ctx)) {
            return t.pick_targeting(i, vec![target.at]);
        }
        // Celfon rolls before he pays for a shot.
        let to_roll = t.activate_from(MORPHTRONIC_CELFON, Location::MonsterZone).is_some() && ctx.free_monster_zones(ctx.me) > 0;
        if !to_roll {
            if let (Some(i), Some((paid, target))) = (t.activate_from(MORPHTRONIC_SLINGEN, Location::MonsterZone), shot(&ctx)) {
                return t.pick_targeting(i, vec![paid.at, target.at]);
            }
        }
        // Turned to Defense he takes a monster at once.
        if let Some(i) = t.activate_from(GADGET_DRIVER, Location::Hand) {
            let turned = morphs(&ctx).into_iter().find(|c| ctx.is(c, MORPHTRONIC_VACUUMEN) && c.position.attack);
            if let (Some(vacuumen), Some(target)) = (turned, taken(&ctx)) {
                if ctx.threat(target) >= 1700 {
                    return t.pick_targeting(i, vec![vacuumen.at]);
                }
            }
        }
        // 800 ATK for each beside what it gives.
        if let Some(videon) = faces(&ctx, ctx.me).into_iter().filter(|c| ctx.is(c, MORPHTRONIC_VIDEON) && c.position.attack).max_by_key(|c| c.attack) {
            for equip in [DOUBLE_TOOL_C_D, UNITED_WE_STAND, STIM_PACK, BREAK_DRAW, POWER_PICKAXE] {
                if let Some(i) = t.activate_from(equip, Location::Hand).filter(|_| before_battle(t)) {
                    return t.pick_targeting(i, vec![videon.at]);
                }
            }
        }
        if ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).is(types::EQUIP)).count() >= 3 || ctx.opp_lp() <= 1500 {
            if let Some(i) = t.activate(POWER_BREAK) {
                return t.pick(i);
            }
        }
        // They choose between the two best.
        if let Some(i) = t.activate(MORPHTRONIC_MIX_UP) {
            let mut theirs: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).collect();
            theirs.sort_by_key(|c| -ctx.threat(c));
            if theirs.len() >= 2 {
                return t.pick_targeting(i, theirs.iter().take(2).map(|c| c.at).collect::<Vec<CardRef>>());
            }
        }
        // His counters burn when they win, or when he has nothing left to wait for.
        if let Some(i) = t.activate_from(MORPHTRONIC_CLOCKEN, Location::MonsterZone) {
            let counters = t.view(t.choice(i)).map_or(0, |v| v.counters as i32);
            if after_battle(t) && (counters == 0 || counters * 1000 >= ctx.opp_lp()) {
                return t.pick(i);
            }
        }
        // Who has done his work and beats nobody does not wait in Attack.
        if after_battle(t) {
            let small = t.choices().find(|(i, c)| {
                c.kind == ChoiceKind::ChangePosition && t.fresh(*i) && t.view(c).map_or(false, |v| {
                    v.position.face_up && v.position.attack && v.attack < ctx.opp_best_attack().max(1000) && ctx.view_data(v).in_set(MORPHTRONIC)
                        && t.activate_from(code_of(&ctx, v), Location::MonsterZone).is_none()
                })
            });
            if let Some((i, _)) = small {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let summon = c.kind == ChoiceKind::NormalSummon;
        Some(match card_of(t, c)? {
            MORPHTRONIC_CELFON if summon && ctx.in_hand(MACHINE_DUPLICATION) => Some(3200.0),
            MORPHTRONIC_VIDEON if summon && equips(&ctx) > 0 => Some(1900.0 + 400.0 * equips(&ctx) as f64),
            MORPHTRONIC_SLINGEN if summon && shot(&ctx).is_some() => Some(2600.0),
            MORPHTRONIC_VACUUMEN if summon && ctx.in_hand(GADGET_DRIVER) && taken(&ctx).map_or(false, |c| ctx.threat(c) >= 1700) => Some(2700.0),
            // From the hand he comes in Attack and does nothing.
            MORPHTRONIC_VACUUMEN if summon => None,
            _ => return None,
        })
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        Some(match card_of(t, t.choice(i))? {
            // Offered only for what would destroy one of ours.
            MORPHTRONIC_FORCEFIELD => Response::new(96.0),
            MORPHTRONIC_CAMERAN => Response::new(90.0),
            GADGET_DRIVER => {
                let small: Vec<CardRef> = morphs(&ctx).iter().filter(|c| c.position.attack && c.attack < ctx.opp_best_attack()).map(|c| c.at).collect();
                let hit = ctx.incoming_attack().and_then(|(attacker, target)| target.map(|own| own.position.attack && attacker.attack >= own.attack + 700)).unwrap_or(false);
                Response::targeting(if hit { 85.0 } else { 0.0 }, small)
            }
            MORPHTRONIC_SLINGEN | MACHINE_DUPLICATION => Response::no(),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let by = asker(t);
        match (t.decision.hint, m.at.location) {
            (Hint::SpecialSummon, Location::Deck) if by == Some(MORPHTRONIC_CELFON) => Some(rolled(t, code)),
            (Hint::SpecialSummon, Location::Deck | Location::Hand) if by == Some(ONE_FOR_ONE) => Some(if code == MORPHTRONIC_CELFON { 5000.0 } else { 500.0 }),
            // It lasts this turn: Celfon rolls, Slingen shoots.
            (Hint::SpecialSummon, Location::Graveyard) if by == Some(JUNK_BOX) => Some(match code {
                MORPHTRONIC_SLINGEN if shot(&ctx).is_some() => 5200.0,
                MORPHTRONIC_CELFON if ctx.free_monster_zones(ctx.me) >= 2 => 5000.0,
                _ => rolled(t, code).min(4500.0),
            }),
            (Hint::Release | Hint::Tribute, Location::MonsterZone) => ctx.card(m.at).map(|card| -(price(&ctx, card) as f64)),
            (Hint::ToDeck | Hint::Discard | Hint::ToGraveyard, Location::Hand) => {
                let copies = ctx.count_in(ctx.me, Location::Hand, code);
                Some(match code {
                    MORPHTRONIC_VACUUMEN => -50.0,
                    MORPHTRONIC_MAGNEN_BAR => -100.0,
                    MORPHTRONIC_CLOCKEN => -200.0,
                    MORPHTRONIC_CAMERAN => -300.0,
                    MORPHTRONIC_VIDEON if equips(&ctx) == 0 => -350.0,
                    _ if copies >= 2 && ctx.data(code).in_set(MORPHTRONIC) && ctx.data(code).is_monster() => -400.0,
                    MORPHTRONIC_BOARDEN => -600.0,
                    MORPHTRONIC_SLINGEN => -900.0,
                    _ => return None,
                })
            }
            (Hint::AddToHand, Location::Deck) if by == Some(MORPHTRONIC_FORCEFIELD) => Some(match code {
                MORPHTRONIC_CELFON => 5000.0,
                MORPHTRONIC_ACCELERATOR => 4000.0,
                _ => 1000.0,
            }),
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            MORPHTRONIC_VACUUMEN | MORPHTRONIC_CLOCKEN => Some(Position::FACE_UP_DEFENSE),
            MORPHTRONIC_SLINGEN => Some(if shot(&ctx).is_some() || before_battle(t) { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE }),
            MORPHTRONIC_VIDEON if equips(&ctx) > 0 && before_battle(t) => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        // Celfon has rolled before he is a material.
        let to_roll = t.activate_from(MORPHTRONIC_CELFON, Location::MonsterZone).is_some() && t.ctx.free_monster_zones(t.ctx.me) > 0;
        (c.at().map(|at| at.location) == Some(Location::Extra) && to_roll).then_some(false)
    }
}
