//! The `junk-and-speed` theme: small Warriors and named Tuners into Synchro
//! Warriors, and a Graveyard that gives the bodies back.
//!
//! No single card of the theme does much: what counts is the line. The pilot
//! therefore looks ahead through its own turn. From the hand, the field and
//! the Graveyard it tries the Normal Summon with its partner (Junk Synchron,
//! Marauding Captain, Trident Warrior), Quickdraw Synchron and what he costs,
//! Quillbolt Hedgehog, Level Eater, Doppelwarrior, One for One, Foolish
//! Burial, Monster Reborn and every Synchro Summon the sums allow, weighs
//! where each line ends (what stands, what is kept, what theirs lose, whether
//! the attack wins) and plays the first step of the best one; after every
//! step it looks again. Searches fetch the card with which the best line
//! goes furthest. Black Rose Dragon and Miracle Synchro Fusion are steps like
//! the others: the wiped field, then Dragon Knight Draco-Equiste.
//!
//! The lines of a turn are the shared planner's ([`planner`]); the rules here
//! are for the turns without one.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Position};

use crate::shared::planner::{self, distinct, Body, By, Deck, Planner, State, Step, World, FOUND};
use crate::common::choices::{asker, card_of};

const ASSAILANT: u32 = 70074904;
const ATTACK_GAINER: u32 = 31175914;
const BLACK_ROSE: u32 = 73580471;
const BRI: u32 = 52840598;
const CAPTAIN: u32 = 2460565;
const COLOSSAL: u32 = 23693634;
const DANDYLION: u32 = 15341821;
const DAREDEVIL: u32 = 93353691;
const DASH: u32 = 34257001;
const DEFENDER: u32 = 68120130;
const DOPPEL: u32 = 53855409;
const DOPPEL_TOKEN: u32 = 53855410;
const DRACO: u32 = 14017402;
const DRAKE: u32 = 58601383;
const DRILL: u32 = 56286179;
const DRILL_WARRIOR: u32 = 3429238;
const EATER: u32 = 57421866;
const EXILED_FORCE: u32 = 74131780;
const FLEUR: u32 = 19642774;
const FLUFF: u32 = 15341822;
const FOOLISH: u32 = 81439173;
const GAIA: u32 = 97204936;
const JUNK: u32 = 63977008;
const JUNK_ARCHER: u32 = 42810973;
const JUNK_BLADER: u32 = 51855378;
const JUNK_DESTROYER: u32 = 74860293;
const JUNK_GARDNA: u32 = 37993923;
const LIMITER: u32 = 92450185;
const MIRACLE: u32 = 36484016;
const NITRO: u32 = 96182448;
const NITRO_WARRIOR: u32 = 18013090;
const ONE_FOR_ONE: u32 = 2295440;
const PHOENIX_BLAST: u32 = 63356631;
const QUICKDRAW: u32 = 20932152;
const QUILLBOLT: u32 = 23571046;
const RAIGEKI_BREAK: u32 = 4178474;
const REBORN: u32 = 83764718;
const REINFORCEMENT: u32 = 32807846;
const RETURNING: u32 = 95281259;
const ROCKET: u32 = 30860696;
const RYKO: u32 = 21502796;
const SANGAN: u32 = 26202165;
const SCRAP_DRAGON: u32 = 76774528;
const SPEED: u32 = 9365703;
const SPIRIT_FORCE: u32 = 16674846;
const STARDUST: u32 = 44508094;
const SWORD_MASTER: u32 = 81336148;
const TORAPART: u32 = 83370323;
const TRIDENT: u32 = 20474741;
const TROOPER: u32 = 85087012;
const TUNING: u32 = 96363153;
const URGENT_TUNING: u32 = 94634433;
const VORTEX: u32 = 69162969;
const WARRIOR_LADY: u32 = 7572887;
/// What a card is worth to us while it stays in the hand.
fn held(code: u32) -> f64 {
    match code {
        REBORN => 1100.0,
        JUNK => 900.0,
        CAPTAIN => 850.0,
        FOUND => 800.0,
        TRIDENT => 750.0,
        QUICKDRAW | TROOPER => 700.0,
        SANGAN => 650.0,
        NITRO | DRILL | BRI | EXILED_FORCE | JUNK_BLADER => 600.0,
        RYKO | DEFENDER | SWORD_MASTER | FOOLISH => 500.0,
        FLEUR | DOPPEL | DASH => 450.0,
        ONE_FOR_ONE | DANDYLION | TORAPART => 400.0,
        SPEED => 300.0,
        QUILLBOLT => 250.0,
        EATER => 200.0,
        _ => 550.0,
    }
}

/// What it is worth in the Graveyard.
fn buried(code: u32) -> f64 {
    match code {
        QUILLBOLT | EATER => 350.0,
        BLACK_ROSE => 200.0,
        GAIA => 150.0,
        DOPPEL | SPEED => 100.0,
        _ => 50.0,
    }
}

/// What the planner does not know of these cards.
#[derive(Clone, Default)]
pub struct Junk;

impl Deck for Junk {
    fn first(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let back = ctx.graveyard(ctx.me).iter().any(|c| [JUNK, CAPTAIN, TRIDENT, ROCKET, ASSAILANT, WARRIOR_LADY].iter().any(|k| ctx.is(c, *k)));
        for code in [TUNING, REINFORCEMENT, RETURNING] {
            if let Some(i) = t.activate(code).filter(|_| code != RETURNING || back) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(TROOPER, Location::MonsterZone) {
            return t.pick(i);
        }
        if before_battle(t) && !ctx.monsters(ctx.opp).is_empty() {
            if let Some(i) = t.activate(JUNK_ARCHER) {
                return t.pick(i);
            }
        }
        None
    }

    fn held(&self, _: &World, _: &State, code: u32) -> Option<f64> {
        Some(held(code))
    }

    fn buried(&self, _: &World, _: &State, code: u32) -> Option<f64> {
        Some(buried(code))
    }

    fn stands(&self, w: &World, _: &State, b: &Body) -> Option<f64> {
        let more = match b.code {
            DRAKE => 700.0,
            DRACO => 500.0,
            _ => return None,
        };
        Some(900.0 + 0.5 * w.ctx.data(b.code).attack as f64 + more)
    }

    fn steps(&self, w: &World, s: &State, out: &mut Vec<(Step, State)>) {
        planner::level_eater(w, s, out);
        if s.zones == 0 || !s.hand.contains(&MIRACLE) && !s.spells.contains(&MIRACLE) {
            return;
        }
        let ctx = w.ctx;
        let warrior = |c: u32| ctx.data(c).race & races::WARRIOR != 0;
        let dragon = |c: u32| ctx.data(c).race & races::DRAGON != 0 && ctx.data(c).is(types::SYNCHRO);
        let first = distinct(&s.grave).into_iter().filter(|c| dragon(*c)).min_by_key(|c| ctx.data(*c).attack);
        let second = distinct(&s.grave).into_iter().filter(|c| warrior(*c)).min_by_key(|c| (buried(*c) as i32, ctx.data(*c).attack));
        let mut fuse = |made: u32, a: u32, b: u32| {
            let mut next = s.clone();
            if !next.take_hand(MIRACLE) {
                next.spells.retain(|c| *c != MIRACLE);
            }
            next.take_grave(a);
            next.take_grave(b);
            next.extra.retain(|c| *c != made);
            next.made.push(made);
            w.enter(&mut next, made, true);
            let lie = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.is(c, a)).take(1 + (a == b) as usize).map(|c| c.at).chain(w.lies(b).filter(|_| a != b));
            out.push((Step::new(MIRACLE, By::Spell).takes(made).with(lie), next));
        };
        if s.extra.contains(&DRAKE) && s.grave.iter().filter(|c| **c == GAIA).count() >= 2 {
            fuse(DRAKE, GAIA, GAIA);
        } else if let (true, Some(a), Some(b)) = (s.extra.contains(&DRACO), first, second) {
            fuse(DRACO, a, b);
        }
    }
}

/// The turns without a line.
#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    planner::planned(Junk, Pilot)
}

/// We can still attack this turn.
fn before_battle(t: &Turn) -> bool {
    t.ctx.my_turn() && t.ctx.main1() && t.has(ChoiceKind::EnterBattle) && t.ctx.attack_locks().is_empty()
}

/// Our attacks are done with, or there are none this turn.
fn after_battle(t: &Turn) -> bool {
    t.decision.kind == DecisionKind::Idle && !t.has(ChoiceKind::EnterBattle)
}

/// What the hand gives up first: what works from the Graveyard.
fn thrown(ctx: &Ctx, code: u32) -> f64 {
    match code {
        LIMITER => 3000.0,
        DANDYLION => 2000.0,
        QUILLBOLT | EATER => 1900.0,
        _ if ctx.data(code).is_monster() => 900.0 - held(code) + if ctx.count_in(ctx.me, Location::Hand, code) >= 2 { 200.0 } else { 0.0 },
        _ => 300.0,
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            DRAKE => 3600,
            DRACO => 3300,
            SCRAP_DRAGON | STARDUST | NITRO_WARRIOR | COLOSSAL => 2800,
            JUNK_DESTROYER | GAIA => 2600,
            DRILL_WARRIOR | JUNK_ARCHER | DAREDEVIL => 2500,
            BLACK_ROSE => 2200,
            QUILLBOLT | EATER => 400,
            LIMITER => 300,
            FLUFF | DOPPEL_TOKEN => 200,
            DANDYLION | SPEED | DOPPEL => 800,
            _ if ctx.data(code).is_monster() && !ctx.data(code).is_extra() && held(code) != 550.0 => 700 + held(code) as i32,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = card_of(t, c) else { return false };
        match (c.kind, code) {
            // Only Scrap Dragon's effect is worth a Dragon of the Graveyard.
            (ChoiceKind::Activate, DRACO) => !ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, SCRAP_DRAGON)),
            (ChoiceKind::Activate, DRILL_WARRIOR) if c.description == (DRILL_WARRIOR as u64) << 20 | 1 => {
                // He stays while nothing of theirs is a match for him.
                let cheap = ctx.hand().iter().any(|c| c.code.map_or(false, |k| thrown(&ctx, ctx.canonical(k)) >= 250.0));
                !after_battle(t) || !cheap || (ctx.opp_best_attack() < 2400 && ctx.monsters(ctx.me).len() < 3)
            }
            // Half his ATK is for a turn he can only win past them.
            (ChoiceKind::Activate, DRILL_WARRIOR) => {
                let strong = ctx.monsters(ctx.opp).iter().filter(|c| c.known()).map(|c| ctx.battle_stat(c)).max().unwrap_or(0);
                !before_battle(t) || ctx.monsters(ctx.opp).is_empty() || (strong < 2400 && ctx.opp_lp() > 1200)
            }
            (ChoiceKind::Activate, TROOPER) => ctx.deck_size(ctx.me) <= 8 || !t.has(ChoiceKind::EnterBattle),
            (ChoiceKind::Activate, JUNK_BLADER) => !before_battle(t),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        if t.decision.kind != DecisionKind::Idle {
            return None;
        }
        let ctx = t.ctx;
        let best = ctx.my_best_attack();
        let strong = ctx.monsters(ctx.opp).iter().filter(|c| c.known()).map(|c| ctx.battle_stat(c)).max().unwrap_or(0);
        if strong >= best && strong >= 1500 {
            if let Some(i) = t.activate_from(EXILED_FORCE, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        // Drill Warrior goes past what he cannot beat, and out of the way afterwards.
        if let Some(i) = t.activate_from(DRILL_WARRIOR, Location::MonsterZone) {
            return t.pick(i);
        }
        if (1800..2200).contains(&strong) {
            if let Some(i) = t.activate_from(JUNK_BLADER, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        // A wall for nothing, turn after turn.
        if after_battle(t) && ctx.monsters(ctx.me).len() <= 2 {
            if let Some(i) = t.activate_from(EATER, Location::Graveyard) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let normal = c.kind == ChoiceKind::NormalSummon;
        let foes = ctx.monsters(ctx.opp);
        let fights = before_battle(t);
        let hits = |attack: i32| fights && (foes.is_empty() || foes.iter().any(|c| c.known() && ctx.battle_stat(c) < attack));
        let strong = ctx.opp_best_attack();
        Some(match (normal, code) {
            (true, TROOPER) => hits(1900).then_some(2100.0),
            (false, TROOPER) => (!hits(1900)).then_some(1500.0),
            (false, RYKO) => Some(1950.0),
            (false, SANGAN) => Some(1700.0),
            (false, DANDYLION) => Some(1600.0),
            (true, EXILED_FORCE) => (strong >= 1700).then_some(2000.0),
            (true, DASH) => hits(1800).then_some(1750.0),
            (true, SPEED) => hits(1800).then_some(1500.0),
            (true, ROCKET) => fights.then_some(1900.0),
            (true, CAPTAIN) => {
                let mates = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).attack >= 1500 && ctx.view_data(c).level <= 4).count();
                (mates > 0).then_some(1900.0)
            }
            // An empty field is worse than a small body on it.
            (true, JUNK | BRI) if hits(ctx.data(code).attack) && ctx.monsters(ctx.me).is_empty() => Some(1200.0),
            (false, JUNK | CAPTAIN | SPEED | DASH | TORAPART | ATTACK_GAINER | QUILLBOLT | DOPPEL | NITRO | DRILL | BRI | FLEUR) => {
                (ctx.monsters(ctx.me).is_empty() && !foes.is_empty()).then(|| 1100.0 + ctx.data(code).defense as f64 / 10.0 - held(code) / 2.0)
            }
            // They wait for the turn they make something.
            (true, JUNK | NITRO | DRILL | BRI | FLEUR | TORAPART | DOPPEL | QUILLBOLT | EATER | DANDYLION | SANGAN | RYKO | DEFENDER | SWORD_MASTER) => None,
            (false, QUICKDRAW | EATER | EXILED_FORCE | ROCKET) => None,
            _ => return None,
        })
    }

    fn attack_outcome(&self, ctx: &Ctx, a: &CardView, b: &CardView) -> Option<Outcome> {
        // He loses nothing by any battle of our own turn, and it loses 500.
        (ctx.is(a, ROCKET) && b.position.face_up && !ctx.effects_drained()).then_some(Outcome::Win { trick: false })
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let rocket = t.choices().find(|(i, c)| c.kind == ChoiceKind::Attack && card_of(t, c) == Some(ROCKET) && t.fresh(*i)).map(|(i, _)| i)?;
        let next = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c) && !ctx.is(c, ROCKET)).map(|c| c.attack).max().unwrap_or(0);
        // First the one that another of ours beats after it, else the biggest.
        let foe = ctx
            .monsters(ctx.opp)
            .into_iter()
            .filter(|c| c.known() && c.position.face_up)
            .max_by_key(|c| (c.position.attack && c.attack >= next && c.attack - 500 < next, ctx.battle_stat(c)))?;
        t.pick_targeting(rocket, vec![foe.at])
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        let from = c.at().map(|a| a.location);
        let attack = ctx.incoming_attack();
        Some(match card_of(t, c)? {
            JUNK if from == Some(Location::MonsterZone) => Response::new(120.0),
            CAPTAIN | TRIDENT | FLEUR | SWORD_MASTER | NITRO_WARRIOR | COLOSSAL | SANGAN | DANDYLION | LIMITER => Response::new(120.0),
            DOPPEL => Response::new(125.0),
            // Only cards of theirs are worth breaking.
            JUNK_DESTROYER => Response::new(if ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len() > 0 { 120.0 } else { 0.0 }),
            SPEED => Response::new(if ctx.my_turn() { 95.0 } else { 0.0 }),
            DEFENDER => Response::new(if from == Some(Location::Hand) { 88.0 } else { 0.0 }),
            JUNK_GARDNA => match attack {
                Some((a, _)) if a.at.controller == ctx.opp => Response::targeting(82.0, vec![a.at]),
                _ if from == Some(Location::Graveyard) => return None,
                _ => Response::no(),
            },
            SPIRIT_FORCE => {
                let back = ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, JUNK));
                Response::new(if back || attack.map_or(false, |(a, b)| b.map_or(a.attack, |b| a.attack - b.attack) >= 1200) { 82.0 } else { 0.0 })
            }
            URGENT_TUNING => {
                // Two small ones under attack are one big one.
                let best = Planner::new(Junk).tunes(t).into_iter().find(|l| l.end.field.iter().any(|b| b.attack >= 2200)).map_or(0.0, |l| l.gain);
                // In our own Battle Phase those who have attacked make one who has not.
                let spent = ctx.my_turn() && attack.is_none() && !ctx.monsters(ctx.me).iter().any(|c| c.level <= 4 && ctx.can_attack(c));
                Response::new(if (spent || !ctx.my_turn() && attack.is_some()) && best > 200.0 { 84.0 } else { 0.0 })
            }
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        (code == JUNK_GARDNA).then_some(Position::FACE_UP_DEFENSE)
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let by = asker(t);
        match t.decision.hint {
            Hint::Destroy | Hint::Target if by == Some(JUNK_DESTROYER) => Some(-1000.0),
            Hint::FusionMaterial | Hint::Banish if by == Some(MIRACLE) => {
                let spare = if m.at.location == Location::Graveyard { 5000.0 } else { 0.0 };
                Some(spare - ctx.data(code).attack as f64 / 10.0)
            }
            Hint::SpecialSummon if m.at.location == Location::Extra => Some(match code {
                DRAKE => 9000.0,
                DRACO => 8000.0,
                _ => ctx.data(code).attack as f64,
            }),
            Hint::Discard => Some(thrown(&ctx, code)),
            Hint::ToGraveyard if m.at.location == Location::Hand => Some(thrown(&ctx, code)),
            Hint::ToGraveyard if m.at.location == Location::Deck => Some(buried(code)),
            _ => None,
        }
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        // Card Trooper sends all he may: no other card of the theme asks for a number.
        let most = t.decision.choices.iter().enumerate().filter(|(_, c)| c.kind == ChoiceKind::Announce).max_by_key(|(_, c)| c.description)?;
        Some(most.0)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        let outlet = [VORTEX, RAIGEKI_BREAK, PHOENIX_BLAST].iter().any(|k| ctx.in_hand(*k) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, *k)));
        match ctx.canonical(code) {
            LIMITER => Some(!outlet),
            MIRACLE | ONE_FOR_ONE | FOOLISH => Some(false),
            _ => None,
        }
    }
}
