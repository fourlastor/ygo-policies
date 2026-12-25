//! LV Warriors, Spellcasters and Insects: five lines around the monsters
//! that shed one form for the next.
//!
//! What the pilot does for each line:
//! - Silent Swordsman comes down with somebody in front of him (Marauding
//!   Captain, Trident Warrior) or with Level Up! behind him, and Royal
//!   Decree is flipped once LV5 stands, or at their first Trap.
//! - Silent Magician comes down for Level Up!, or behind Magician's
//!   Valkyria; Summoner Monk, Shining Angel and Magician's Circle fetch her
//!   when Level Up! waits, a Valkyria otherwise.
//! - Allure Queen comes down when there is a monster she can take: Stygian
//!   Dirge and Ojama Trio are flipped for that, and Level Up!, which leaves
//!   her without an effect, is never spent on her.
//! - Mystic Swordsman attacks what is face-down before anybody else does,
//!   and Swords of Concealing Light puts big monsters there.
//! - Ultimate Insect is fetched while their attacks end, sheds at the
//!   Standby Phase, and Insect Imitation makes the bigger Insect of any
//!   small one; the Graveyard pays for Doom Dozer first.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples::doomed;
use ygo_policies::tactics::default_outcome;
use crate::common::battle::wall;

const LEVEL_UP: u32 = 25290459;
const LEVEL_MODULATION: u32 = 61850482;
const ROYAL_DECREE: u32 = 51452091;
// Silent Swordsman
const SWORDSMAN_LV3: u32 = 1995985;
const SWORDSMAN_LV5: u32 = 74388798;
const SWORDSMAN_LV7: u32 = 37267041;
const CAPTAIN: u32 = 2460565;
const TRIDENT: u32 = 20474741;
const COMMAND_KNIGHT: u32 = 10375182;
const SHINING_ANGEL: u32 = 95956346;
const FREED: u32 = 49681811;
const REINFORCEMENT: u32 = 32807846;
const REVEALING_LIGHT: u32 = 72302403;
// Silent Magician
const MAGICIAN_LV4: u32 = 73665146;
const MAGICIAN_LV8: u32 = 72443568;
const VALKYRIA: u32 = 80304126;
const MONK: u32 = 423585;
const SANGAN: u32 = 26202165;
const HONEST: u32 = 37742478;
const PRINCESS: u32 = 28348537;
const CIRCLE: u32 = 50755;
const VILLAGE: u32 = 68462976;
const TERRAFORMING: u32 = 73628505;
// Allure Queen
const QUEEN_LV3: u32 = 87257460;
const QUEEN_LV5: u32 = 23756165;
const QUEEN_LV7: u32 = 50140163;
const BODYGUARD: u32 = 71411377;
const DIRGE: u32 = 81489939;
const OJAMA_TRIO: u32 = 29843091;
const TOMATO: u32 = 83011277;
// Mystic Swordsman
const MYSTIC_LV2: u32 = 47507260;
const MYSTIC_LV4: u32 = 74591968;
const MYSTIC_LV6: u32 = 60482781;
const TUNE_WARRIOR: u32 = 74093656;
const GIANT_RAT: u32 = 97017120;
const CONCEALING_LIGHT: u32 = 12923641;
const GAIA_POWER: u32 = 56594520;
// Ultimate Insect
const INSECT_LV3: u32 = 34088136;
const INSECT_LV5: u32 = 34830502;
const INSECT_LV7: u32 = 19877898;
const KAMAKIRI: u32 = 84834865;
const HOWLING: u32 = 93107608;
const DANIPON: u32 = 48588176;
const CHAINSAW: u32 = 77252217;
const AZTEKIPEDE: u32 = 75081613;
const DOZER: u32 = 76039636;
const IMITATION: u32 = 96965364;
const MIYABI: u32 = 79333300;

fn mystic(code: u32) -> bool {
    matches!(code, MYSTIC_LV2 | MYSTIC_LV4 | MYSTIC_LV6)
}

/// What Level Up! makes of a monster of ours that is worth a card; of the
/// Queens it makes one without an effect.
fn next(code: u32) -> Option<u32> {
    Some(match code {
        SWORDSMAN_LV3 => SWORDSMAN_LV5,
        SWORDSMAN_LV5 => SWORDSMAN_LV7,
        MAGICIAN_LV4 => MAGICIAN_LV8,
        MYSTIC_LV2 => MYSTIC_LV4,
        MYSTIC_LV4 => MYSTIC_LV6,
        INSECT_LV3 => INSECT_LV5,
        INSECT_LV5 => INSECT_LV7,
        _ => return None,
    })
}

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

fn set_monster(ctx: &Ctx) -> bool {
    ctx.monsters(ctx.opp).iter().any(|c| !c.position.face_up)
}

fn spellcaster(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).race & races::SPELLCASTER != 0
}

/// Do we have a Spellcaster on the field, without whom Secret Village stops
/// our own Spells?
fn has_caster(ctx: &Ctx) -> bool {
    ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && spellcaster(ctx, c))
}

fn insects_buried(ctx: &Ctx) -> usize {
    ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).race & races::INSECT != 0).count()
}

/// Does this monster of ours win a battle now?
fn wins_a_battle(ctx: &Ctx, attacker: &CardView) -> bool {
    let sword = attacker.code.map_or(false, |c| mystic(ctx.canonical(c)));
    ctx.can_attack(attacker) && ctx.monsters(ctx.opp).iter().any(|c| (sword && !c.position.face_up) || matches!(default_outcome(ctx, attacker, c, 0), Outcome::Win { .. }))
}

/// Will more attacks of theirs follow the one that is being fought?
fn more_attacks(ctx: &Ctx) -> bool {
    !ctx.my_turn() && ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.position.attack && c.battles == 0 && Some(c.at) != ctx.obs.battle_attacker)
}

/// The monster a Queen would take, with the Dirge that lies Set counted in.
fn food<'a>(ctx: &Ctx<'a>, limit: i32) -> Option<&'a CardView> {
    let dirge = !up(ctx, DIRGE) && ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, DIRGE));
    let limit = limit + if dirge { 1 } else { 0 };
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.level > 0 && c.level as i32 <= limit).max_by_key(|c| ctx.threat(c))
}

/// A monster of ours that is about to be lost, to the attack or to the chain.
pub fn lost<'a>(ctx: &Ctx<'a>, which: impl Fn(&CardView) -> bool) -> Option<&'a CardView> {
    let attacked = ctx.incoming_attack().and_then(|(attacker, target)| target.filter(|c| !matches!(default_outcome(ctx, attacker, c, 0), Outcome::Lose | Outcome::Bounce)));
    attacked
        .into_iter()
        .chain(ctx.monsters(ctx.me).into_iter().filter(|c| ctx.obs.chain.iter().any(|link| link.controller == ctx.opp && doomed(ctx, link, c.at))))
        .find(|c| which(c))
}

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

impl Pilot {
    /// What a card of the hand is worth keeping, against paying with it.
    fn kept(ctx: &Ctx, code: u32) -> f64 {
        let held = ctx.count_in(ctx.me, Location::Hand, code) as f64;
        let base = match code {
            // They come out of the Deck as well.
            MAGICIAN_LV8 | SWORDSMAN_LV7 | MYSTIC_LV6 | INSECT_LV7 => 350.0,
            QUEEN_LV5 | QUEEN_LV7 => 200.0,
            SWORDSMAN_LV5 | INSECT_LV5 => 900.0,
            MYSTIC_LV4 => if ctx.in_hand(CAPTAIN) { 1500.0 } else { 700.0 },
            MAGICIAN_LV4 => 2200.0,
            SWORDSMAN_LV3 => 1900.0,
            QUEEN_LV3 => 1800.0,
            LEVEL_UP => 2000.0,
            LEVEL_MODULATION => 500.0,
            VILLAGE => if up(ctx, VILLAGE) { 50.0 } else { 900.0 },
            GAIA_POWER => if up(ctx, GAIA_POWER) { 50.0 } else { 900.0 },
            HONEST => 1800.0,
            DOZER => 1700.0,
            _ => ctx.data(code).attack.max(1000) as f64,
        };
        base - 300.0 * (held - 1.0)
    }

    /// On whom Level Up! should be played now, if on anyone.
    fn level_up<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
        let wall = wall(ctx);
        let after = !ctx.main1();
        let open = ctx.monsters(ctx.opp).is_empty();
        ctx.monsters(ctx.me)
            .into_iter()
            .filter(|c| c.position.face_up)
            .filter_map(|c| {
                let code = ctx.canonical(c.code?);
                let grown = ctx.data(next(code)?).attack;
                let threatened = ctx.opp_best_attack() >= c.attack.max(c.defense);
                let wanted = match code {
                    MAGICIAN_LV4 | SWORDSMAN_LV3 => true,
                    // LV7 stops our own Spells too: they are played first.
                    SWORDSMAN_LV5 => {
                        let spells = ctx.hand().iter().filter(|h| ctx.view_data(h).is(types::SPELL) && !ctx.is(h, LEVEL_UP) && !ctx.is(h, LEVEL_MODULATION)).count();
                        !(open && ctx.can_attack(c) && !after) && (wall >= c.attack || spells <= 1)
                    }
                    MYSTIC_LV2 | MYSTIC_LV4 => !wins_a_battle(ctx, c) && c.battles == 0 && (open || grown > wall || (after && threatened)),
                    // They shed by themselves, and are better for it.
                    INSECT_LV3 | INSECT_LV5 => (threatened && grown >= ctx.opp_best_attack()) || (!after && c.attack <= wall && grown > wall),
                    _ => false,
                };
                wanted.then_some((grown - c.attack, c))
            })
            .max_by_key(|(gain, _)| *gain)
            .map(|(_, c)| c)
    }

    /// The small Insect that Insect Imitation should turn into a bigger one.
    fn imitation<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
        ctx.monsters(ctx.me)
            .into_iter()
            .filter(|c| ctx.view_data(c).race & races::INSECT != 0 && (c.battles == 0 || !ctx.main1()))
            .filter_map(|c| {
                let grown = match ctx.view_data(c).level {
                    3 => 2400,
                    4 => 2300,
                    _ => return None,
                };
                (grown - c.attack >= 700).then_some((grown - c.attack, c))
            })
            .max_by_key(|(gain, _)| *gain)
            .map(|(_, c)| c)
    }

    /// What a monster that Marauding Captain or Trident Warrior brings is worth.
    fn follower(ctx: &Ctx, code: u32) -> f64 {
        match code {
            // A Synchro Monster with the Captain himself.
            TUNE_WARRIOR => 3000.0,
            SWORDSMAN_LV3 => if ctx.in_hand(LEVEL_UP) { 3400.0 } else { 2500.0 },
            MYSTIC_LV4 => 2300.0,
            MYSTIC_LV2 => if set_monster(ctx) { 2400.0 } else { 600.0 },
            HONEST => 0.0,
            _ => ctx.data(code).attack as f64,
        }
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if choice.kind == ChoiceKind::SpecialSummon {
            // One Insect of the Graveyard is half a Doom Dozer.
            return code == AZTEKIPEDE && ctx.in_hand(DOZER) && insects_buried(ctx) < 3;
        }
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        // Silent Swordsman LV7 stops every Spell on the field.
        if ctx.data(code).is(types::SPELL) && (up(ctx, SWORDSMAN_LV7) || ctx.face_up_on_field(ctx.opp, SWORDSMAN_LV7)) {
            return true;
        }
        match code {
            LEVEL_UP => Self::level_up(ctx).is_none(),
            LEVEL_MODULATION => {
                let grown = |k: u32| matches!(ctx.canonical(k), MAGICIAN_LV8 | SWORDSMAN_LV5 | SWORDSMAN_LV7 | INSECT_LV5 | INSECT_LV7 | MYSTIC_LV6);
                let best = ctx.graveyard(ctx.me).iter().filter(|c| c.code.map_or(false, grown)).map(|c| ctx.view_data(c).attack).max().unwrap_or(0);
                !(best >= 2300 && ctx.my_best_attack() < wall(ctx).max(1500))
            }
            VILLAGE => up(ctx, VILLAGE) || !has_caster(ctx),
            TERRAFORMING => up(ctx, VILLAGE) || ctx.in_hand(VILLAGE),
            GAIA_POWER => up(ctx, GAIA_POWER) || !ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).attribute & attributes::EARTH != 0),
            IMITATION => match Self::imitation(ctx) {
                None => true,
                // A body that stands well needs no better one.
                Some(c) => !(ctx.monsters(ctx.opp).is_empty() || c.attack <= wall(ctx) || ctx.opp_best_attack() >= c.attack),
            },
            // Face-down they neither attack nor stand up to a Mystic Swordsman.
            CONCEALING_LIGHT => {
                let faces = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).count();
                let swords = ctx.monsters(ctx.me).iter().any(|c| c.code.map_or(false, |k| mystic(ctx.canonical(k))));
                faces == 0 || (ctx.my_best_attack() > ctx.opp_best_attack() && !swords)
            }
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            LEVEL_UP => 2000,
            MAGICIAN_LV4 | QUEEN_LV3 | SWORDSMAN_LV3 | INSECT_LV3 => 1700,
            QUEEN_LV5 => if up(ctx, QUEEN_LV5) { 2400 } else { 400 },
            QUEEN_LV7 => if up(ctx, QUEEN_LV7) { 3000 } else { 300 },
            SWORDSMAN_LV5 | INSECT_LV5 => 2500,
            SWORDSMAN_LV7 | INSECT_LV7 => 3300,
            MAGICIAN_LV8 => 3600,
            VALKYRIA => 1800,
            _ => return None,
        })
    }

    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        let small = |most: i32, least: i32| ctx.hand().iter().any(|c| !ctx.is(c, code) && ctx.view_data(c).is_monster() && (least..=most).contains(&(ctx.view_data(c).level as i32)));
        match code {
            CAPTAIN => small(4, 1),
            TRIDENT => small(3, 3),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate_from(REINFORCEMENT, Location::Hand) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(LEVEL_UP) {
            if let Some(c) = Self::level_up(&ctx) {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        // The Queens: what lowers the Levels first, then who takes.
        let hungry = up(&ctx, QUEEN_LV3) || (ctx.in_hand(QUEEN_LV3) && !ctx.obs.summon_used);
        if hungry || up(&ctx, QUEEN_LV5) {
            if let Some(i) = t.activate_from(DIRGE, Location::SpellTrapZone) {
                return t.pick(i);
            }
            if food(&ctx, 3).is_none() {
                if let Some(i) = t.activate_from(OJAMA_TRIO, Location::SpellTrapZone) {
                    return t.pick(i);
                }
            }
        }
        for code in [QUEEN_LV7, QUEEN_LV5, QUEEN_LV3] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(IMITATION, Location::Hand) {
            if let Some(c) = Self::imitation(&ctx) {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        for code in [GAIA_POWER, CONCEALING_LIGHT] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(DOZER), Some(Location::Hand)) {
            return t.pick(i);
        }
        // Before we attack into Set cards no Trap may answer.
        if !ctx.set_backrow(ctx.opp).is_empty() && ctx.monsters(ctx.me).iter().any(|c| ctx.can_attack(c)) {
            if let Some(i) = t.activate_from(ROYAL_DECREE, Location::SpellTrapZone) {
                return t.pick(i);
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let i = t.activate_from(VILLAGE, Location::Hand)?;
        t.pick(i)
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let normal = choice.kind == ChoiceKind::NormalSummon;
        let wall = wall(&ctx);
        let open = ctx.monsters(ctx.opp).is_empty();
        let alone = ctx.monsters(ctx.me).is_empty();
        let level_up = ctx.in_hand(LEVEL_UP);
        let safe = up(&ctx, REVEALING_LIGHT) || up(&ctx, CONCEALING_LIGHT);
        let later = ctx.obs.turn > 1;
        Some(match code {
            CAPTAIN if normal => {
                let best = ctx.hand().iter().filter_map(|c| c.code.map(|k| ctx.canonical(k))).filter(|k| *k != code && ctx.data(*k).is_monster() && ctx.data(*k).level <= 4).map(|k| Self::follower(&ctx, k)).fold(0.0, f64::max);
                if best < 500.0 {
                    return None;
                }
                Some(1100.0 + 0.7 * best)
            }
            TRIDENT if normal && ctx.in_hand(SWORDSMAN_LV3) => Some(if level_up { 3300.0 } else { 2400.0 }),
            SWORDSMAN_LV3 if normal => {
                if level_up {
                    Some(2700.0)
                } else if up(&ctx, CAPTAIN) || safe {
                    Some(2100.0)
                } else {
                    (open && later).then_some(1300.0)
                }
            }
            MAGICIAN_LV4 if normal => {
                if level_up {
                    Some(4200.0)
                } else if up(&ctx, VALKYRIA) || safe {
                    Some(2100.0)
                } else {
                    (open && later).then_some(900.0)
                }
            }
            SWORDSMAN_LV3 | MAGICIAN_LV4 => (alone && ctx.my_lp() <= 3000).then_some(300.0),
            VALKYRIA if normal && (up(&ctx, VALKYRIA) || up(&ctx, MAGICIAN_LV4)) => Some(2300.0),
            VALKYRIA if normal && ctx.in_hand(MAGICIAN_LV4) && wall < 1800 => Some(2000.0),
            MONK if normal => {
                let spare = ctx.hand().iter().filter(|c| ctx.view_data(c).is(types::SPELL)).filter_map(|c| c.code).map(|c| Self::kept(&ctx, ctx.canonical(c))).fold(f64::MAX, f64::min);
                if spare > 1800.0 {
                    return None;
                }
                Some(2500.0)
            }
            PRINCESS if normal => {
                let cost = ctx.monsters(ctx.me).iter().filter(|c| spellcaster(&ctx, c)).map(|c| c.attack).min()?;
                (cost <= 2000).then_some(3300.0 - 0.6 * cost as f64)
            }
            COMMAND_KNIGHT if normal && up(&ctx, COMMAND_KNIGHT) => Some(2300.0),
            QUEEN_LV3 if normal => match food(&ctx, 3) {
                Some(c) => Some(2100.0 + 0.4 * ctx.threat(c) as f64),
                None => (up(&ctx, VALKYRIA) || up(&ctx, BODYGUARD) || safe).then_some(1500.0),
            },
            QUEEN_LV3 => (alone && ctx.my_lp() <= 3000).then_some(200.0),
            QUEEN_LV5 | QUEEN_LV7 => None,
            BODYGUARD if normal && (up(&ctx, QUEEN_LV3) || ctx.in_hand(QUEEN_LV3)) => Some(2000.0),
            MYSTIC_LV2 if normal => {
                if set_monster(&ctx) {
                    Some(2300.0)
                } else if level_up && (open || wall < 1900) {
                    Some(1900.0)
                } else {
                    (open && later).then_some(900.0)
                }
            }
            MYSTIC_LV2 | MYSTIC_LV6 => None,
            MYSTIC_LV4 => alone.then_some(1200.0),
            INSECT_LV3 if normal => {
                if ctx.in_hand(IMITATION) || (level_up && ctx.opp_best_attack() < 2300) {
                    Some(2200.0)
                } else {
                    (open || wall < 1400 || safe).then_some(1700.0)
                }
            }
            KAMAKIRI | HOWLING if normal && ctx.in_hand(IMITATION) => Some(2250.0),
            KAMAKIRI | HOWLING | SHINING_ANGEL | TOMATO | GIANT_RAT if !normal => (!open || !later).then_some(1750.0),
            DANIPON => (!normal).then_some(1000.0),
            _ => return None,
        })
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Mystic Swordsman first: whatever lies there face-down is destroyed.
        let sword = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c) && c.code.map_or(false, |k| mystic(ctx.canonical(k)))).min_by_key(|c| c.attack)?;
        let prey = ctx.monsters(ctx.opp).into_iter().find(|c| !c.position.face_up)?;
        let i = t.find_where(|c| c.kind == ChoiceKind::Attack && c.at() == Some(sword.at))?;
        t.pick_targeting(i, vec![prey.at])
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let sword = attacker.at.controller == ctx.me && attacker.code.map_or(false, |k| mystic(ctx.canonical(k)));
        (sword && !target.position.face_up).then_some(Outcome::Win { trick: false })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let their_end = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
        Some(match code {
            CAPTAIN | TRIDENT => Response::new(120.0),
            SWORDSMAN_LV3 | SWORDSMAN_LV5 | MAGICIAN_LV4 | INSECT_LV3 | INSECT_LV5 | MYSTIC_LV2 | MYSTIC_LV4 | FREED | KAMAKIRI | HOWLING | TOMATO | GIANT_RAT | SHINING_ANGEL | DANIPON => Response::new(120.0),
            QUEEN_LV3 | QUEEN_LV5 if ctx.phase() == Some(Phase::Standby) => Response::new(120.0),
            ROYAL_DECREE => {
                let trap = t.hostile_top().matches(|link| ctx.data(link.code).is_trap());
                let armed = up(&ctx, SWORDSMAN_LV5) || up(&ctx, SWORDSMAN_LV7);
                if trap || (armed && !ctx.my_turn() && ctx.obs.chain.is_empty()) { Response::new(115.0) } else { Response::no() }
            }
            // On their End Phase, so that the Queen of our next turn eats.
            DIRGE => {
                let wanted = ctx.in_hand(QUEEN_LV3) || up(&ctx, QUEEN_LV3) || up(&ctx, QUEEN_LV5);
                if wanted && their_end { Response::new(60.0) } else { Response::no() }
            }
            OJAMA_TRIO if (ctx.in_hand(QUEEN_LV3) || up(&ctx, QUEEN_LV3)) && food(&ctx, 3).is_none() && their_end => Response::new(60.0),
            // A doomed Insect takes the best card of theirs with it.
            MIYABI => {
                let wind = |c: &CardView| ctx.view_data(c).attribute & attributes::WIND != 0;
                let theirs = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).max_by_key(|c| ctx.threat(c));
                match (lost(&ctx, wind), theirs) {
                    (Some(ours), Some(hit)) => Response::targeting(130.0, vec![hit.at, ours.at]),
                    (None, Some(hit)) if hit.at.location == Location::MonsterZone && ctx.threat(hit) >= 2400 => {
                        let cheap = ctx.monsters(ctx.me).into_iter().filter(|c| wind(c) && c.attack <= 1800).min_by_key(|c| c.attack);
                        cheap.map_or(Response::no(), |c| Response::targeting(60.0, vec![hit.at, c.at]))
                    }
                    _ => Response::no(),
                }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let hint = t.decision.hint;
        if member.at.controller != ctx.me {
            return (hint == Hint::Equip).then(|| ctx.card(member.at).map_or(0.0, |c| ctx.threat(c) as f64));
        }
        let code = ctx.canonical(member.code?);
        let attack = ctx.data(code).attack as f64;
        let level_up = ctx.in_hand(LEVEL_UP);
        let more = more_attacks(&ctx);
        match hint {
            Hint::SpecialSummon => Some(match (source, code) {
                (Some(CAPTAIN | TRIDENT), _) if member.at.location == Location::Hand => Self::follower(&ctx, code),
                (Some(MONK | CIRCLE), MAGICIAN_LV4) => if level_up { 6000.0 } else if up(&ctx, VALKYRIA) { 5500.0 } else { 1000.0 },
                (Some(MONK | CIRCLE), VALKYRIA) => 5000.0,
                (Some(SHINING_ANGEL), SHINING_ANGEL) if more => 6000.0,
                (Some(SHINING_ANGEL), MAGICIAN_LV4) => if level_up { 5500.0 } else { 3000.0 },
                (Some(SHINING_ANGEL), SWORDSMAN_LV3) => if ctx.my_turn() && !level_up { 2000.0 } else { 5000.0 },
                (Some(TOMATO), TOMATO) if more => 6000.0,
                (Some(TOMATO), QUEEN_LV3) => if ctx.my_turn() || food(&ctx, 3).is_some() { 5000.0 } else { 1500.0 },
                (Some(TOMATO), SANGAN) => 3000.0,
                (Some(GIANT_RAT), GIANT_RAT) if more => 6000.0,
                (Some(GIANT_RAT), MYSTIC_LV2) => if set_monster(&ctx) { 5000.0 } else { 900.0 },
                (Some(KAMAKIRI | HOWLING), KAMAKIRI | HOWLING) if more => 6000.0,
                (Some(KAMAKIRI | HOWLING), INSECT_LV3) => if ctx.my_turn() { 1500.0 } else { 5000.0 },
                // Dead in the hand, they come from there.
                (_, MAGICIAN_LV8 | SWORDSMAN_LV7 | SWORDSMAN_LV5 | MYSTIC_LV4 | MYSTIC_LV6 | INSECT_LV5 | INSECT_LV7 | QUEEN_LV5 | QUEEN_LV7) => attack + 2000.0 + if member.at.location == Location::Hand { 300.0 } else { 0.0 },
                _ => return None,
            }),
            Hint::AddToHand => {
                let held = ctx.count_in(ctx.me, Location::Hand, code) as f64;
                Some(match code {
                    MAGICIAN_LV4 | QUEEN_LV3 => 3000.0,
                    SWORDSMAN_LV3 => 2900.0,
                    CAPTAIN if ctx.in_hand(SWORDSMAN_LV3) || ctx.in_hand(TUNE_WARRIOR) || ctx.in_hand(MYSTIC_LV4) => 3100.0,
                    CAPTAIN => 2300.0,
                    TUNE_WARRIOR => if ctx.monsters(ctx.me).iter().any(|c| matches!(c.level, 3 | 4)) || ctx.in_hand(CAPTAIN) { 3000.0 } else { 1500.0 },
                    MYSTIC_LV2 => if set_monster(&ctx) { 2600.0 } else { 800.0 },
                    HONEST => 2500.0,
                    _ => return None,
                } - 1500.0 * held)
            }
            Hint::ToGraveyard | Hint::Discard if member.at.location == Location::Hand => Some(-Self::kept(&ctx, code)),
            // The Graveyard pays with whom nothing else needs.
            Hint::Banish if member.at.location == Location::Graveyard => Some(-attack),
            Hint::Tribute | Hint::Release if member.at.location == Location::MonsterZone => {
                let card = ctx.card(member.at)?;
                Some(match code {
                    MONK | SANGAN | DANIPON | KAMAKIRI | HOWLING => -500.0,
                    MAGICIAN_LV8 | QUEEN_LV5 | QUEEN_LV7 => -5000.0,
                    _ => -(card.attack.max(card.defense) as f64),
                })
            }
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        match code {
            MAGICIAN_LV4 | QUEEN_LV3 | INSECT_LV3 | KAMAKIRI | HOWLING | TOMATO | GIANT_RAT | SHINING_ANGEL if !ctx.my_turn() => Some(Position::FACE_UP_DEFENSE),
            SWORDSMAN_LV3 => Some(Position::FACE_UP_DEFENSE),
            SWORDSMAN_LV5 | SWORDSMAN_LV7 | MAGICIAN_LV8 | MYSTIC_LV4 | MYSTIC_LV6 | INSECT_LV5 | INSECT_LV7 | CHAINSAW | DOZER => {
                let attack = ctx.data(code).attack;
                let strikes = ctx.my_turn() && !matches!(ctx.phase(), Some(Phase::Main2 | Phase::End)) && ctx.obs.turn > 1;
                let beats = ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) < attack);
                (attack >= ctx.opp_best_attack() || (strikes && beats)).then_some(Position::FACE_UP_ATTACK)
            }
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        match t.decision.subject.map(|c| t.ctx.canonical(c)) {
            Some(CAPTAIN | TRIDENT | SWORDSMAN_LV3 | SWORDSMAN_LV5 | INSECT_LV3 | INSECT_LV5 | FREED) => Some(true),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            code @ (ROYAL_DECREE | DIRGE) => Some(!ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, code))),
            _ => None,
        }
    }
}
