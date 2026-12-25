//! Direct attackers: a race past their monsters.
//!
//! Small monsters that attack Life Points whatever stands before them come down the turn they attack, sooner where a lock
//! or two Marauding Captains keep them alive, and Robbin' Goblin lies face-up before the first hit. Each list has its own
//! way to make the hits count: the King of the Skull Servants grown in the Graveyard under Opti-Camouflage Armor, Machines
//! doubled by Machine Duplication before Solidarity raises them, one Warrior a turn past the field, and Wave-Motion Cannon
//! behind Gravity Bind, fired when it ends the duel or when the lock is gone.
use std::cell::RefCell;

use ygo_policies::agent::{value, Response, Strategy, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use crate::common::battle::before_battle;

const ARMAGEDDON_KNIGHT: u32 = 28985331;
const CARD_TROOPER: u32 = 85087012;
const COMMAND_KNIGHT: u32 = 10375182;
const COPYCAT: u32 = 26376390;
const ELEMENTAL_HERO_ICE_EDGE: u32 = 41077745;
const FOOLISH_BURIAL: u32 = 81439173;
const GOBLIN_BLACK_OPS: u32 = 66707058;
const GRACEFUL_REVIVAL: u32 = 98273947;
const GRAVITY_BIND: u32 = 85742772;
const HEAVY_MECH_SUPPORT_PLATFORM: u32 = 23265594;
const HIDDEN_ARMORY: u32 = 52105192;
const IMPERIAL_CUSTOM: u32 = 9995766;
const JINZO_7: u32 = 32809211;
const KING_OF_THE_SKULL_SERVANTS: u32 = 36021814;
const LEVEL_LIMIT_AREA_B: u32 = 3136426;
const MACHINE_DUPLICATION: u32 = 63995093;
const MAGIC_PLANTER: u32 = 1073952;
const MARAUDING_CAPTAIN: u32 = 2460565;
const MASKED_SORCERER: u32 = 10189126;
const MYSTIC_PLASMA_ZONE: u32 = 18161786;
const NEEDLEBUG_NEST: u32 = 84968490;
const NIGHTMARE_HORSE: u32 = 59290628;
const ONE_FOR_ONE: u32 = 2295440;
const OPTI_CAMOUFLAGE_ARMOR: u32 = 44762290;
const PYRAMID_TURTLE: u32 = 77044671;
const RAGING_FLAME_SPRITE: u32 = 90810762;
const RAPID_WARRIOR: u32 = 255998;
const ROBBIN_GOBLIN: u32 = 88279736;
const SERVANT_OF_CATABOLISM: u32 = 2792265;
const SKILL_SUCCESSOR: u32 = 73729209;
const SKULL_SERVANT: u32 = 32274490;
const SOLIDARITY: u32 = 86780027;
const SPELL_STRIKER: u32 = 93187568;
const SUBMARINEROID: u32 = 99861526;
const SWORDS_OF_REVEALING_LIGHT: u32 = 72302403;
const THE_A_FORCES: u32 = 403847;
const WAVE_MOTION_CANNON: u32 = 38992735;
const WIGHTMARE: u32 = 22339232;
const ZOMBIE_MASTER: u32 = 17259470;

#[derive(Clone, Default)]
pub struct Pilot {
    /// Where each Wave-Motion Cannon of ours lies, and the turn it was first seen there.
    cannons: RefCell<Vec<(u8, u32)>>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

const PATIENT: bool = false;
const SAVES_REBORN: bool = true;

/// Monsters that attack directly by themselves.
fn passes(code: u32) -> bool {
    matches!(code, JINZO_7 | NIGHTMARE_HORSE | SUBMARINEROID | RAGING_FLAME_SPRITE | SERVANT_OF_CATABOLISM | GOBLIN_BLACK_OPS | SPELL_STRIKER)
}

fn locked(ctx: &Ctx) -> bool {
    [GRAVITY_BIND, LEVEL_LIMIT_AREA_B, SWORDS_OF_REVEALING_LIGHT].iter().any(|c| ctx.face_up_on_field(ctx.me, *c))
}

/// Skull Servants of the Graveyard, 1000 ATK of the King each.
fn skulls(ctx: &Ctx) -> i32 {
    ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.is(c, SKULL_SERVANT) || ctx.is(c, WIGHTMARE) || ctx.is(c, KING_OF_THE_SKULL_SERVANTS)).count() as i32
}

/// The Level 1 monster Opti-Camouflage Armor makes the most of.
fn wearer<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.level == 1 && c.attack >= 1000).max_by_key(|c| c.attack)
}

fn on_field(ctx: &Ctx, code: u32) -> usize {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, code)).count()
}

/// Copies of it that may still come out of the Deck.
fn left(ctx: &Ctx, code: u32, played: usize) -> usize {
    let seen = ctx.hand().into_iter().chain(ctx.graveyard(ctx.me)).chain(ctx.monsters(ctx.me)).chain(ctx.banished(ctx.me)).filter(|c| ctx.is(c, code)).count();
    played.saturating_sub(seen)
}

impl Pilot {
    /// What our Wave-Motion Cannons would deal together.
    fn cannon(&self, ctx: &Ctx) -> i32 {
        let there: Vec<u8> = ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, WAVE_MOTION_CANNON)).map(|c| c.at.sequence as u8).collect();
        let mut known = self.cannons.borrow_mut();
        known.retain(|(at, _)| there.contains(at));
        for at in there {
            if !known.iter().any(|(k, _)| *k == at) {
                known.push((at, ctx.obs.turn));
            }
        }
        known.iter().map(|(_, turn)| (ctx.obs.turn.saturating_sub(*turn) / 2) as i32 * 1000).sum()
    }

    /// The other attackers would do less this turn than Rapid Warrior alone, past everything.
    fn alone(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let Some(rapid) = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, RAPID_WARRIOR)).max_by_key(|c| c.attack) else { return false };
        let theirs = ctx.monsters(ctx.opp);
        if !before_battle(t) || theirs.is_empty() {
            return false;
        }
        if rapid.attack >= ctx.opp_lp() {
            return true;
        }
        let least = theirs.iter().map(|c| ctx.battle_stat(c)).min().unwrap_or(0);
        let fights: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.position.attack && c.attack > least).map(|c| if passes(c.code.map_or(0, |k| ctx.canonical(k))) { c.attack } else { 1300 }).sum();
        rapid.attack > fights
    }

    /// Zombie Master has something to throw away and someone to bring back.
    fn rises(&self, ctx: &Ctx) -> bool {
        let throw = ctx.hand().into_iter().filter_map(|c| c.code).any(|k| self.buried(ctx, ctx.canonical(k)).is_some());
        let any = ctx.hand().into_iter().any(|c| ctx.view_data(c).is_monster());
        let king = ctx.graveyard(ctx.me).into_iter().any(|c| ctx.is(c, KING_OF_THE_SKULL_SERVANTS)) && skulls(ctx) >= if throw { 2 } else { 3 };
        let body = ctx.graveyard(ctx.me).into_iter().any(|c| ctx.is(c, PYRAMID_TURTLE) || ctx.is(c, ZOMBIE_MASTER));
        ctx.free_monster_zones(ctx.me) > 0 && (king && any || body && throw)
    }

    /// How gladly a card is thrown away or buried.
    fn buried(&self, ctx: &Ctx, code: u32) -> Option<f64> {
        let kings = ctx.in_hand(KING_OF_THE_SKULL_SERVANTS) || on_field(ctx, KING_OF_THE_SKULL_SERVANTS) > 0;
        Some(match code {
            SKULL_SERVANT => 6000.0,
            WIGHTMARE => 5800.0,
            KING_OF_THE_SKULL_SERVANTS if kings => 3500.0,
            SKILL_SUCCESSOR => 5000.0,
            _ => return None,
        })
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let (Some(code), Some(at)) = (choice.code(), choice.at()) else { return false };
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        match ctx.canonical(code) {
            OPTI_CAMOUFLAGE_ARMOR => wearer(&ctx).is_none() || !before_battle(t),
            // A Skull Servant into the Graveyard, and a King out of it.
            ZOMBIE_MASTER => at.location == Location::MonsterZone && !self.rises(&ctx),
            // It costs the Normal Summon.
            HIDDEN_ARMORY => {
                let summons = ctx.hand().into_iter().any(|c| ctx.is(c, KING_OF_THE_SKULL_SERVANTS) && skulls(&ctx) > 0 || ctx.is(c, PYRAMID_TURTLE) || ctx.is(c, ARMAGEDDON_KNIGHT) || ctx.is(c, CARD_TROOPER));
                ctx.in_hand(OPTI_CAMOUFLAGE_ARMOR) || summons && !ctx.obs.summon_used && wearer(&ctx).is_none()
            }
            RAPID_WARRIOR => at.location == Location::MonsterZone && !self.alone(t),
            ELEMENTAL_HERO_ICE_EDGE => at.location == Location::MonsterZone && {
                let edge = ctx.card(at).map_or(0, |c| c.attack);
                let sets = !ctx.set_backrow(ctx.opp).is_empty();
                !before_battle(t) || ctx.monsters(ctx.opp).is_empty() || !(sets || edge >= ctx.opp_lp())
            },
            WAVE_MOTION_CANNON => at.location == Location::SpellTrapZone && {
                let burn = self.cannon(&ctx);
                let danger = !locked(&ctx) && ctx.opp_best_attack() > ctx.my_best_attack() && ctx.my_lp() <= 4000;
                burn < ctx.opp_lp() && !(burn >= 3000 && danger)
            },
            // A Trap that lies there twice, or one that no longer does anything.
            MAGIC_PLANTER => {
                let up: Vec<u32> = ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up).filter_map(|c| c.code).map(|k| ctx.canonical(k)).collect();
                let twice = |code: u32| up.iter().filter(|k| **k == code).count() >= 2;
                !(twice(GRAVITY_BIND) || twice(ROBBIN_GOBLIN) || twice(IMPERIAL_CUSTOM) || up.contains(&IMPERIAL_CUSTOM) && !up.contains(&GRAVITY_BIND)
                    || up.contains(&GRAVITY_BIND) && up.contains(&LEVEL_LIMIT_AREA_B) || up.contains(&ROBBIN_GOBLIN) && ctx.hand_size(ctx.opp) == 0)
            }
            SOLIDARITY => {
                let races: Vec<u32> = ctx.graveyard(ctx.me).into_iter().map(|c| ctx.view_data(c)).filter(|d| d.is_monster()).map(|d| d.race).collect();
                let doubles = ctx.in_hand(MACHINE_DUPLICATION) && (on_field(&ctx, JINZO_7) + on_field(&ctx, HEAVY_MECH_SUPPORT_PLATFORM) > 0 || !ctx.obs.summon_used && (ctx.in_hand(JINZO_7) || ctx.in_hand(HEAVY_MECH_SUPPORT_PLATFORM)));
                races.is_empty() || races.iter().any(|r| *r != races[0]) || doubles
            }
            MACHINE_DUPLICATION => !(on_field(&ctx, JINZO_7) > 0 && left(&ctx, JINZO_7, 3) > 0 || on_field(&ctx, HEAVY_MECH_SUPPORT_PLATFORM) > 0 && left(&ctx, HEAVY_MECH_SUPPORT_PLATFORM, 3) > 0),
            MYSTIC_PLASMA_ZONE | THE_A_FORCES => at.location == Location::Hand && ctx.canonical(code) == MYSTIC_PLASMA_ZONE && ctx.face_up_on_field(ctx.me, MYSTIC_PLASMA_ZONE),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            KING_OF_THE_SKULL_SERVANTS => 1500 + 500 * skulls(ctx),
            SKULL_SERVANT | WIGHTMARE => 300,
            OPTI_CAMOUFLAGE_ARMOR => 1900,
            RAGING_FLAME_SPRITE => 2000,
            WAVE_MOTION_CANNON => 2200,
            RAPID_WARRIOR => 1700,
            _ => return None,
        })
    }

    fn patient(&self) -> bool {
        PATIENT
    }
    fn saves_reborn(&self) -> bool {
        SAVES_REBORN
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let burn = self.cannon(&ctx);
        if burn > 0 {
            if let Some(i) = t.activate_from(WAVE_MOTION_CANNON, Location::SpellTrapZone) {
                return t.pick(i);
            }
        }
        for code in [WAVE_MOTION_CANNON, MYSTIC_PLASMA_ZONE, THE_A_FORCES, SOLIDARITY] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        for code in [JINZO_7, HEAVY_MECH_SUPPORT_PLATFORM] {
            if on_field(&ctx, code) > 0 && left(&ctx, code, 3) > 0 {
                let target = ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, code)).map(|c| c.at);
                if let (Some(i), Some(at)) = (t.activate(MACHINE_DUPLICATION), target) {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        for code in [FOOLISH_BURIAL, ZOMBIE_MASTER, ONE_FOR_ONE, CARD_TROOPER, MAGIC_PLANTER, HIDDEN_ARMORY] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        if let (Some(i), Some(king)) = (t.activate(OPTI_CAMOUFLAGE_ARMOR), wearer(&ctx)) {
            return t.pick_targeting(i, vec![king.at]);
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        // After the Summon, for it may bring the one who goes alone.
        for code in [RAPID_WARRIOR, ELEMENTAL_HERO_ICE_EDGE] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let threat = ctx.opp_best_attack();
        let open = ctx.monsters(ctx.opp).is_empty();
        let skulls = skulls(&ctx);
        let safe = locked(&ctx) || on_field(&ctx, MARAUDING_CAPTAIN) >= 2 || threat == 0;
        match code {
            KING_OF_THE_SKULL_SERVANTS => {
                let armor = ctx.in_hand(OPTI_CAMOUFLAGE_ARMOR) && before_battle(t);
                let stands = skulls * 1000 > threat;
                Some(if up { (skulls >= 1 && (stands || armor || open)).then_some(2000.0 + 700.0 * skulls as f64 + if armor { 800.0 } else { 0.0 }) } else { None })
            }
            SKULL_SERVANT | WIGHTMARE => Some((!up).then_some(150.0)),
            COPYCAT => {
                let armor = ctx.in_hand(OPTI_CAMOUFLAGE_ARMOR) && before_battle(t);
                Some(if up { (threat >= 1400).then_some(threat as f64 + if armor { 1800.0 } else { 0.0 }) } else { None })
            }
            // He dies as soon as he is attacked, and that is what he is for.
            PYRAMID_TURTLE => Some(Some(if up == (threat == 0 || threat <= 1200) { 2400.0 } else { 2200.0 })),
            ARMAGEDDON_KNIGHT if up => Some(Some(2500.0)),
            ZOMBIE_MASTER if up => Some(Some(if self.rises(&ctx) { 4000.0 } else { 2300.0 })),
            MARAUDING_CAPTAIN if up => {
                let band = ctx.hand().into_iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4 && !ctx.is(c, SPELL_STRIKER)).count();
                let second = ctx.hand().iter().filter(|c| ctx.is(c, MARAUDING_CAPTAIN)).count() >= 2 || on_field(&ctx, MARAUDING_CAPTAIN) > 0;
                Some(Some(if second { 4200.0 } else if band >= 2 { 3400.0 } else { 1500.0 }))
            }
            COMMAND_KNIGHT if up => Some(Some(1700.0 + if on_field(&ctx, COMMAND_KNIGHT) > 0 { 900.0 } else { 0.0 } + 200.0 * ctx.monsters(ctx.me).len() as f64)),
            RAPID_WARRIOR if up => Some(Some(1500.0 + if open { 200.0 } else if before_battle(t) { 700.0 } else { 0.0 })),
            RAGING_FLAME_SPRITE if up => Some(Some(if safe { 3600.0 } else { 2000.0 })),
            _ if passes(code) && up => {
                let data = ctx.data(code);
                let goblin = ctx.face_up_on_field(ctx.me, ROBBIN_GOBLIN) && ctx.hand_size(ctx.opp) > 0;
                let doubled = matches!(code, JINZO_7) && ctx.in_hand(MACHINE_DUPLICATION) && left(&ctx, JINZO_7, 3) > 0;
                Some((before_battle(t) || safe).then_some(1000.0 + data.attack as f64 * 0.8 + if goblin { 700.0 } else { 0.0 } + if safe { 700.0 } else { 0.0 } + if doubled { 1500.0 } else { 0.0 }))
            }
            HEAVY_MECH_SUPPORT_PLATFORM if up && ctx.in_hand(MACHINE_DUPLICATION) && left(&ctx, code, 3) > 0 => Some(Some(2100.0)),
            _ => None,
        }
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        (t.ctx.canonical(choice.code()?) == SPELL_STRIKER).then_some(before_battle(t) || locked(&t.ctx))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let down = t.view(choice).is_some_and(|c| !c.position.face_up);
        let end = !ctx.my_turn() && ctx.phase() == Some(Phase::End) && ctx.obs.chain.is_empty();
        Some(match code {
            // Face-up before the first hit: at the end of their turn, or as our attack goes out.
            ROBBIN_GOBLIN if down => {
                let once = !ctx.face_up_on_field(ctx.me, ROBBIN_GOBLIN);
                let hits = ctx.my_turn() && ctx.battle_attacker().is_some_and(|a| a.at.controller == ctx.me) && ctx.battle_target().is_none();
                if once && (end || hits) { Response::new(70.0) } else { Response::no() }
            }
            IMPERIAL_CUSTOM if down => if end && !ctx.face_up_on_field(ctx.me, IMPERIAL_CUSTOM) { Response::new(55.0) } else { Response::no() },
            // Cards of the Graveyard are the King's ATK.
            NEEDLEBUG_NEST if down => if (end || ctx.my_turn()) && ctx.deck_size(ctx.me) > 12 { Response::new(60.0) } else { Response::no() },
            GRACEFUL_REVIVAL if down => {
                let king = ctx.graveyard(ctx.me).into_iter().any(|c| ctx.is(c, KING_OF_THE_SKULL_SERVANTS));
                let grown = skulls(&ctx) - 1;
                if king && grown >= 2 && (end || ctx.my_turn() && ctx.main1()) && on_field(&ctx, KING_OF_THE_SKULL_SERVANTS) == 0 { Response::new(75.0) } else { Response::no() }
            }
            SUBMARINEROID | MARAUDING_CAPTAIN | ARMAGEDDON_KNIGHT | PYRAMID_TURTLE | KING_OF_THE_SKULL_SERVANTS | COPYCAT | MASKED_SORCERER | GOBLIN_BLACK_OPS => Response::new(120.0),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(member.code?);
        if member.at.controller != ctx.me {
            return None;
        }
        let from = member.at.location;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        match t.decision.hint {
            Hint::ToGraveyard if from == Location::Deck => self.buried(&ctx, code),
            Hint::ToGraveyard if from == Location::SpellTrapZone => Some(match code {
                IMPERIAL_CUSTOM => 3000.0,
                ROBBIN_GOBLIN => 2000.0,
                _ => 1000.0,
            }),
            Hint::Discard | Hint::ToGraveyard => self.buried(&ctx, code).or_else(|| Some(-(value(self, &ctx, Some(code), None) as f64))),
            Hint::AddToHand => (code == OPTI_CAMOUFLAGE_ARMOR).then_some(6000.0),
            Hint::SpecialSummon => match code {
                KING_OF_THE_SKULL_SERVANTS => Some(if skulls(&ctx) >= 1 + (from == Location::Graveyard) as i32 { 6000.0 } else { 900.0 }),
                ZOMBIE_MASTER => Some(if self.rises(&ctx) { 3000.0 } else { 1800.0 }),
                PYRAMID_TURTLE if source == Some(PYRAMID_TURTLE) => Some(1500.0),
                // The second Captain closes the field to their attacks.
                MARAUDING_CAPTAIN if source == Some(MARAUDING_CAPTAIN) => Some(5000.0),
                COMMAND_KNIGHT => Some(2600.0),
                _ => None,
            },
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        matches!(t.decision.subject.map(|c| t.ctx.canonical(c))?, SUBMARINEROID | MARAUDING_CAPTAIN | ROBBIN_GOBLIN).then_some(true)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        (code == KING_OF_THE_SKULL_SERVANTS).then_some(if skulls(&ctx) * 1000 >= ctx.opp_best_attack().max(1000) || ctx.my_turn() { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE })
    }
}
