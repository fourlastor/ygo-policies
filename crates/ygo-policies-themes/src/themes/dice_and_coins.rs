//! Dice and coins: monsters and cards that destroy on a throw.
//!
//! A gamble is taken when what it may win is worth more than what it may lose, at the odds as they stand: Second Coin Toss
//! comes down first, is used on failures only, and turns a half into three quarters. The shots come before the Summon and
//! the attack, the free ones (Blowback Dragon, Zorc, Roulette Barrel) before those that cost a card (Snipe Hunter, who is
//! paid with the cards that want to be thrown away). On top of that each list has its own way to win: Zorc by the shortest
//! Ritual the hand allows, The World kept fed with Level Eaters so that their turns are skipped, Gatling Dragon by any of
//! his three Fusions, and Sasuke Samurai #4, who battles whatever is biggest.
use std::cell::Cell;

use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Coin, Hint, Location, Member, Phase, Position};
use crate::common::battle::before_battle;

const ARCANA_FORCE_XIV_TEMPERANCE: u32 = 60953118;
const ARCANA_FORCE_XVIII_THE_MOON: u32 = 97452817;
const ARCANA_FORCE_XXI_THE_WORLD: u32 = 23846921;
const BARREL_DRAGON: u32 = 81480460;
const BLACK_SALVO: u32 = 88671720;
const BLOWBACK_DRAGON: u32 = 25551951;
const CONTRACT_WITH_THE_DARK_MASTER: u32 = 96420087;
const DARK_MASTER_ZORC: u32 = 97642679;
const DICE_JAR: u32 = 3549275;
const DICE_RE_ROLL: u32 = 83241722;
const DJINN_PRESIDER_OF_RITUALS: u32 = 34358408;
const FAIRY_BOX: u32 = 21598948;
const FUTURE_FUSION: u32 = 77565204;
const GATLING_DRAGON: u32 = 87751584;
const GELLENDUO: u32 = 11662742;
const GODDESS_OF_WHIM: u32 = 67959180;
const HECATRICE: u32 = 74968065;
const JIRAI_GUMO: u32 = 94773007;
const KAISER_SEA_HORSE: u32 = 17444133;
const LEVEL_EATER: u32 = 57421866;
const LIGHT_BARRIER: u32 = 73206827;
const LUCKY_CHANCE: u32 = 96012004;
const MANJU_OF_THE_TEN_THOUSAND_HANDS: u32 = 95492061;
const MECHANICALCHASER: u32 = 7359741;
const NEEDLE_WALL: u32 = 38299233;
const NIGHT_ASSAILANT: u32 = 16226786;
const OVERLOAD_FUSION: u32 = 3659803;
const RITUAL_RAVEN: u32 = 34334692;
const ROULETTE_BARREL: u32 = 46303688;
const SASUKE_SAMURAI_4: u32 = 64538655;
const SECOND_COIN_TOSS: u32 = 36562627;
const SENJU_OF_THE_THOUSAND_HANDS: u32 = 23401839;
const SKILL_SUCCESSOR: u32 = 73729209;
const SKULL_DICE: u32 = 126218;
const SNIPE_HUNTER: u32 = 84290642;
const SONIC_BIRD: u32 = 57617178;
const THE_DARK_HEX_SEALED_FUSION: u32 = 52101615;
const THE_FABLED_CATSITH: u32 = 56399890;
const THE_FABLED_GANASHIA: u32 = 18282103;
const TIME_WIZARD: u32 = 71625222;
const TOUR_OF_DOOM: u32 = 62784717;
const TWIN_BARREL_DRAGON: u32 = 70050374;
const VALHALLA_HALL_OF_THE_FALLEN: u32 = 1353770;

#[derive(Clone, Default)]
pub struct Pilot {
    /// The turn in which our Second Coin Toss was last used.
    tossed: Cell<u32>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

const PATIENT: bool = true;
const SAVES_REBORN: bool = true;

fn face_up<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, code))
}

/// Their card a shot of this monster of ours should go for: before an attack that would reach them a Set card may be in
/// the way, else the strongest monster.
fn prey<'a>(ctx: &Ctx<'a>, by: u32, any_card: bool) -> Option<&'a CardView> {
    let best = ctx.my_best_attack();
    let monsters = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, by, true, true)).map(|c| {
        let beaten = c.position.face_up && ctx.battle_stat(c) < best && !ctx.battle_proof(c);
        (ctx.threat(c) - if beaten { 900 } else { 0 }, c)
    });
    let others = ctx.spell_traps(ctx.opp).into_iter().filter(|c| any_card && ctx.reaches(c, by, true, true)).map(|c| (ctx.threat(c), c));
    monsters.chain(others).max_by_key(|(worth, _)| *worth).map(|(_, c)| c)
}

impl Pilot {
    /// Our Second Coin Toss lies face-up and has not been used this turn.
    fn second_toss(&self, ctx: &Ctx) -> bool {
        ctx.face_up_on_field(ctx.me, SECOND_COIN_TOSS) && self.tossed.get() != ctx.obs.turn
    }

    /// One right call takes all their monsters, a wrong one all of ours and half their ATK of our Life Points.
    fn time_wizard(&self, ctx: &Ctx) -> bool {
        let right = if self.second_toss(ctx) { 0.75 } else { 0.5 };
        let theirs: f64 = ctx.monsters(ctx.opp).into_iter().map(|c| ctx.sweep_worth(c) as f64).sum();
        let ours: f64 = ctx.monsters(ctx.me).into_iter().map(|c| if ctx.is(c, TIME_WIZARD) { 300.0 } else { value(self, ctx, None, Some(c)) as f64 }).sum();
        let hurt: i32 = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).map(|c| c.attack.max(0)).sum::<i32>() / 2;
        if ctx.monsters(ctx.opp).is_empty() || hurt >= ctx.my_lp() || ctx.effects_drained() {
            return false;
        }
        // Behind, a throw for the whole field is the way back.
        let behind = ctx.opp_best_attack() > ctx.my_best_attack() && theirs >= 1500.0;
        right * theirs - (1.0 - right) * (ours + hurt as f64) >= if behind { 0.0 } else { 700.0 }
    }

    /// The shots that cost nothing but the throw.
    fn shoot(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for (code, any) in [(BLOWBACK_DRAGON, true), (BARREL_DRAGON, false)] {
            if let (Some(i), Some(target)) = (t.activate_from(code, Location::MonsterZone), prey(&ctx, code, any)) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        let theirs = ctx.monsters(ctx.opp);
        let ours = ctx.monsters(ctx.me);
        if let Some(i) = t.activate_from(GATLING_DRAGON, Location::MonsterZone) {
            // As many monsters as heads, ours too.
            let unbeaten = theirs.iter().any(|c| c.position.face_up && ctx.battle_stat(c) >= 2600);
            if theirs.len() >= 3 || theirs.len() >= 2 && ours.len() >= 1 && !(before_battle(t) && theirs.len() == 2 && !unbeaten && self.second_toss(&ctx)) || unbeaten {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(ROULETTE_BARREL, Location::MonsterZone) {
            if theirs.iter().any(|c| c.position.face_up && (1..=6).contains(&c.level)) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(DARK_MASTER_ZORC, Location::MonsterZone) {
            let unbeaten = theirs.iter().any(|c| ctx.battle_stat(c) >= 2700 || ctx.battle_proof(c));
            if theirs.len() >= 2 || unbeaten || theirs.len() == 1 && (ctx.opp_lp() <= 2700 || !before_battle(t)) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(TIME_WIZARD, Location::MonsterZone) {
            if self.time_wizard(&ctx) {
                return t.pick(i);
            }
        }
        None
    }

    /// The World comes out of the hand through Valhalla while our field is empty.
    fn world(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let big = ctx.hand().iter().any(|c| c.code.is_some_and(|k| matches!(ctx.canonical(k), ARCANA_FORCE_XXI_THE_WORLD | ARCANA_FORCE_XVIII_THE_MOON | ARCANA_FORCE_XIV_TEMPERANCE)));
        if !ctx.face_up_on_field(ctx.me, LIGHT_BARRIER) {
            if let Some(i) = t.activate_from(LIGHT_BARRIER, Location::Hand) {
                return t.pick(i);
            }
        }
        if big && ctx.monsters(ctx.me).is_empty() {
            if ctx.face_up_on_field(ctx.me, VALHALLA_HALL_OF_THE_FALLEN) {
                if let Some(i) = t.activate_from(VALHALLA_HALL_OF_THE_FALLEN, Location::SpellTrapZone) {
                    return t.pick(i);
                }
            } else if ctx.in_hand(VALHALLA_HALL_OF_THE_FALLEN) {
                if let Some(i) = t.activate_from(VALHALLA_HALL_OF_THE_FALLEN, Location::Hand) {
                    return t.pick(i);
                }
            } else if let Some(i) = t.activate_from(HECATRICE, Location::Hand) {
                return t.pick(i);
            }
        }
        // Two Level Eaters are what The World sends away at the End Phase.
        if let Some(world) = face_up(&ctx, ARCANA_FORCE_XXI_THE_WORLD) {
            let others = ctx.monsters(ctx.me).len() - 1;
            if others < 2 && (!before_battle(t) || ctx.monsters(ctx.opp).is_empty()) {
                if let Some(i) = t.activate_from(LEVEL_EATER, Location::Graveyard) {
                    return t.pick_targeting(i, vec![world.at]);
                }
            }
        }
        None
    }

    /// Gatling Dragon by what lies there.
    fn gatling(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, GATLING_DRAGON)) {
            return None;
        }
        for code in [OVERLOAD_FUSION, THE_DARK_HEX_SEALED_FUSION, FUTURE_FUSION] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        None
    }

    /// How gladly a card of the hand is thrown away.
    fn throwaway(&self, t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        let copies = ctx.hand().iter().filter(|c| ctx.is(c, code)).count();
        let flip = ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).is(types::FLIP) && !ctx.is(c, NIGHT_ASSAILANT));
        let open = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).any(|c| c.position.face_up);
        match code {
            THE_FABLED_GANASHIA if ctx.free_monster_zones(ctx.me) > 0 => 9000.0,
            LEVEL_EATER => 8800.0,
            THE_FABLED_CATSITH if open => 8500.0,
            THE_FABLED_CATSITH => -4000.0,
            NIGHT_ASSAILANT if flip => 8000.0,
            DJINN_PRESIDER_OF_RITUALS => 7000.0,
            SKILL_SUCCESSOR => 6500.0,
            SECOND_COIN_TOSS | LIGHT_BARRIER | VALHALLA_HALL_OF_THE_FALLEN if ctx.face_up_on_field(ctx.me, code) || copies > 1 => 6000.0,
            CONTRACT_WITH_THE_DARK_MASTER | DARK_MASTER_ZORC if copies > 1 || face_up(&ctx, DARK_MASTER_ZORC).is_some() => 5500.0,
            HECATRICE if ctx.face_up_on_field(ctx.me, VALHALLA_HALL_OF_THE_FALLEN) => 1000.0,
            DICE_JAR | SKULL_DICE => -600.0,
            _ => -(value(self, &ctx, Some(code), None) as f64),
        }
    }

    /// Which card a search should bring, `None`: any rule may say.
    fn need(&self, t: &Turn, code: u32) -> Option<f64> {
        let ctx = t.ctx;
        let ritual = matches!(code, DARK_MASTER_ZORC | CONTRACT_WITH_THE_DARK_MASTER);
        if ritual {
            // The half that is missing.
            return Some(if ctx.in_hand(code) { 500.0 } else if code == DARK_MASTER_ZORC { 5000.0 } else { 5200.0 });
        }
        let held = ctx.hand().iter().filter(|c| ctx.is(c, code)).count() as f64;
        let theirs = ctx.monsters(ctx.opp).len();
        Some(match code {
            TIME_WIZARD if self.time_wizard(&ctx) || theirs >= 2 => 4500.0,
            SASUKE_SAMURAI_4 if theirs > 0 => 3500.0,
            SASUKE_SAMURAI_4 => 2300.0,
            SNIPE_HUNTER if theirs > 0 => 3600.0,
            SNIPE_HUNTER => 2600.0,
            THE_DARK_HEX_SEALED_FUSION if face_up(&ctx, BLOWBACK_DRAGON).is_some() || face_up(&ctx, BARREL_DRAGON).is_some() => 5000.0,
            _ => return None,
        } - 1500.0 * held)
    }
}

/// Our battle, and by how much our monster falls short of winning it.
fn shortfall(ctx: &Ctx) -> Option<i32> {
    let (attacker, target) = (ctx.battle_attacker()?, ctx.battle_target()?);
    let (ours, theirs) = if attacker.at.controller == ctx.me { (attacker, target) } else { (target, attacker) };
    let our_stat = if ours.position.attack { ours.attack } else { ours.defense };
    (ours.at.controller == ctx.me && theirs.position.face_up).then(|| ctx.battle_stat(theirs) - our_stat)
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let (Some(code), Some(at)) = (choice.code(), choice.at()) else { return false };
        let code = ctx.canonical(code);
        if choice.kind == ChoiceKind::Attack {
            // A wrong call takes half our Life Points: for a card, for the end of the duel, or when there is a second toss.
            return code == JIRAI_GUMO && ctx.my_lp() > 2500 && !self.second_toss(&ctx) && ctx.opp_lp() > 2200
                && !ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) < 2200 && ctx.threat(c) >= 1400);
        }
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        match code {
            // It works once a turn however many lie there.
            SECOND_COIN_TOSS | LIGHT_BARRIER => at.location == Location::Hand && ctx.face_up_on_field(ctx.me, code),
            TIME_WIZARD => !self.time_wizard(&ctx),
            LEVEL_EATER => face_up(&ctx, ARCANA_FORCE_XXI_THE_WORLD).is_none_or(|_| ctx.monsters(ctx.me).len() >= 3 || before_battle(t) && !ctx.monsters(ctx.opp).is_empty()),
            HECATRICE => ctx.in_hand(VALHALLA_HALL_OF_THE_FALLEN) || ctx.face_up_on_field(ctx.me, VALHALLA_HALL_OF_THE_FALLEN) || !ctx.monsters(ctx.me).is_empty(),
            ROULETTE_BARREL => !ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && (1..=6).contains(&c.level)),
            DARK_MASTER_ZORC | GATLING_DRAGON => ctx.monsters(ctx.opp).is_empty(),
            FAIRY_BOX => ctx.face_up_on_field(ctx.me, FAIRY_BOX) || ctx.my_lp() <= 1500,
            // Their half of the coin costs us our Summons.
            TOUR_OF_DOOM => !ctx.face_up_on_field(ctx.me, SECOND_COIN_TOSS) || ctx.face_up_on_field(ctx.me, TOUR_OF_DOOM),
            // A second roll is asked for unseen: it changes nothing.
            DICE_RE_ROLL => true,
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            ARCANA_FORCE_XXI_THE_WORLD => 3600,
            DARK_MASTER_ZORC => if ctx.in_hand(CONTRACT_WITH_THE_DARK_MASTER) { 3400 } else { 2700 },
            CONTRACT_WITH_THE_DARK_MASTER => 2000,
            GATLING_DRAGON => 3200,
            SECOND_COIN_TOSS => if ctx.face_up_on_field(ctx.me, SECOND_COIN_TOSS) { 300 } else { 1300 },
            DICE_RE_ROLL => 100,
            LEVEL_EATER => 200,
            FUTURE_FUSION | OVERLOAD_FUSION => 2200,
            LIGHT_BARRIER => if ctx.face_up_on_field(ctx.me, LIGHT_BARRIER) { 300 } else { 1600 },
            VALHALLA_HALL_OF_THE_FALLEN => 1700,
            GELLENDUO => 1900,
            SNIPE_HUNTER => 2100,
            TIME_WIZARD => 1700,
            SASUKE_SAMURAI_4 => 1800,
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
        if !ctx.face_up_on_field(ctx.me, SECOND_COIN_TOSS) {
            if let Some(i) = t.activate_from(SECOND_COIN_TOSS, Location::Hand) {
                return t.pick(i);
            }
        }
        if let Some(i) = self.world(t) {
            return Some(i);
        }
        for code in [LUCKY_CHANCE, TOUR_OF_DOOM] {
            if ctx.face_up_on_field(ctx.me, SECOND_COIN_TOSS) || code == LUCKY_CHANCE {
                if let Some(i) = t.activate_from(code, Location::SpellTrapZone) {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = self.shoot(t) {
            return Some(i);
        }
        if let Some(i) = self.gatling(t) {
            return Some(i);
        }
        if let Some(i) = t.activate(CONTRACT_WITH_THE_DARK_MASTER) {
            return t.pick(i);
        }
        // Her ATK doubles or halves: before she attacks.
        if before_battle(t) {
            if let Some(i) = t.activate_from(GODDESS_OF_WHIM, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let theirs = ctx.monsters(ctx.opp);
        let threat = ctx.opp_best_attack();
        let world = ctx.in_hand(ARCANA_FORCE_XXI_THE_WORLD);
        let ours = ctx.monsters(ctx.me);
        let hand = |code: u32| ctx.in_hand(code);
        match code {
            ARCANA_FORCE_XXI_THE_WORLD | ARCANA_FORCE_XVIII_THE_MOON | ARCANA_FORCE_XIV_TEMPERANCE => {
                let double = ours.iter().any(|c| ctx.is(c, GELLENDUO) || ctx.is(c, KAISER_SEA_HORSE));
                (double || ours.len() >= 2 && code == ARCANA_FORCE_XXI_THE_WORLD).then_some(up.then_some(if code == ARCANA_FORCE_XXI_THE_WORLD { 9000.0 } else { 6000.0 }))
            }
            // Face-down no battle takes him, and next turn he is both Tributes.
            GELLENDUO if world || threat >= 1700 => Some((!up).then_some(3400.0)),
            KAISER_SEA_HORSE if world => Some(if threat >= 1700 { (!up).then_some(3000.0) } else { up.then_some(3000.0) }),
            // Beside The World any body is one to send away.
            LEVEL_EATER => Some((!up && face_up(&ctx, ARCANA_FORCE_XXI_THE_WORLD).is_some()).then_some(1500.0)),
            HECATRICE if world && ours.is_empty() && !ctx.in_hand(VALHALLA_HALL_OF_THE_FALLEN) && !ctx.face_up_on_field(ctx.me, VALHALLA_HALL_OF_THE_FALLEN) => Some(None),
            TIME_WIZARD => Some(if up { (self.time_wizard(&ctx) && !ctx.effects_drained()).then_some(5000.0) } else { None }),
            TWIN_BARREL_DRAGON if up => {
                let shot = if theirs.is_empty() && ctx.spell_traps(ctx.opp).is_empty() { 0.0 } else if self.second_toss(&ctx) { 900.0 } else { 500.0 };
                Some(Some(1750.0 + shot))
            }
            BLOWBACK_DRAGON | BARREL_DRAGON if up => {
                // Tokens first; else a body that has less than half of his.
                let need = ctx.data(code).tributes() as usize;
                let mut worth: Vec<i32> = ours.iter().map(|c| value(self, &ctx, None, Some(c)).min(if c.attack == 0 { 100 } else { 5000 })).collect();
                worth.sort_unstable();
                let cost: i32 = worth.iter().take(need).sum();
                (ours.len() >= need).then_some((cost < 2100).then_some(5200.0 - cost as f64))
            }
            THE_DARK_HEX_SEALED_FUSION if up && (face_up(&ctx, BLOWBACK_DRAGON).is_some() || face_up(&ctx, BARREL_DRAGON).is_some()) => Some(Some(6500.0)),
            BLACK_SALVO => {
                let revives = ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, MECHANICALCHASER) || ctx.is(c, TWIN_BARREL_DRAGON));
                Some(if up { revives.then_some(4800.0) } else { Some(400.0) })
            }
            MANJU_OF_THE_TEN_THOUSAND_HANDS if up => Some(Some(if hand(DARK_MASTER_ZORC) && hand(CONTRACT_WITH_THE_DARK_MASTER) { 2500.0 } else { 6000.0 })),
            SENJU_OF_THE_THOUSAND_HANDS if up => Some(Some(if hand(DARK_MASTER_ZORC) { 2000.0 } else { 5800.0 })),
            SONIC_BIRD if up => Some(Some(if hand(CONTRACT_WITH_THE_DARK_MASTER) { 2000.0 } else { 5700.0 })),
            RITUAL_RAVEN | THE_FABLED_CATSITH => Some(None),
            DICE_JAR => Some((!up).then_some(if ctx.my_lp() <= ctx.opp_lp() { 1900.0 } else { 900.0 })),
            SASUKE_SAMURAI_4 if up && !theirs.is_empty() => Some(Some(if self.second_toss(&ctx) { 3600.0 } else { 2300.0 } + threat.min(3000) as f64 / 10.0)),
            JIRAI_GUMO if up => Some((threat < 2200 || theirs.is_empty()).then_some(2250.0)),
            ROULETTE_BARREL => {
                let hits = theirs.iter().any(|c| c.position.face_up && (1..=6).contains(&c.level));
                Some(if up { hits.then_some(2300.0) } else { (!hits).then_some(1500.0) })
            }
            _ => None,
        }
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // The call comes before the damage.
        if !ctx.is(attacker, SASUKE_SAMURAI_4) || ctx.effects_drained() || !target.position.face_up {
            return None;
        }
        let beats = attacker.attack > ctx.battle_stat(target);
        Some(if beats || self.second_toss(ctx) { Outcome::Win { trick: false } } else if ctx.threat(target) >= 1700 { Outcome::Trade } else { return None })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let quiet = !ctx.my_turn() && ctx.obs.chain.is_empty();
        Some(match code {
            // Two monsters away, and their whole turn with them.
            ARCANA_FORCE_XXI_THE_WORLD if at.location == Location::MonsterZone => {
                let others = ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.is(c, ARCANA_FORCE_XXI_THE_WORLD)).count();
                // The coin of his Summon is not a choice; what is, is the End Phase.
                if ctx.phase() == Some(Phase::End) && others < 2 { Response::no() } else { Response::new(120.0) }
            }
            TWIN_BARREL_DRAGON => Response::targeting(120.0, prey(&ctx, code, true).map(|c| c.at).into_iter().collect()),
            MANJU_OF_THE_TEN_THOUSAND_HANDS | SENJU_OF_THE_THOUSAND_HANDS | SONIC_BIRD | BLACK_SALVO | THE_FABLED_GANASHIA => Response::new(120.0),
            NEEDLE_WALL if quiet && !ctx.face_up_on_field(ctx.me, NEEDLE_WALL) && ctx.phase() == Some(Phase::End) => Response::new(60.0),
            NEEDLE_WALL if at.location == Location::SpellTrapZone && t.view(choice).is_some_and(|c| !c.position.face_up) => Response::no(),
            FAIRY_BOX if t.view(choice).is_some_and(|c| !c.position.face_up) => {
                let attackers = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.attack >= 1000);
                let before = matches!(ctx.phase(), Some(Phase::Main1 | Phase::BattleStart | Phase::Draw | Phase::Standby));
                if quiet && before && attackers && !ctx.face_up_on_field(ctx.me, FAIRY_BOX) && ctx.my_lp() > 1500 { Response::new(60.0) } else { Response::no() }
            }
            LUCKY_CHANCE | TOUR_OF_DOOM if t.view(choice).is_some_and(|c| !c.position.face_up) => Response::no(),
            SKULL_DICE => match shortfall(&ctx) {
                Some(gap) if (0..400).contains(&gap) => Response::new(60.0),
                _ => Response::no(),
            },
            LEVEL_EATER => Response::no(),
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        let subject = t.decision.subject.map(|c| ctx.canonical(c))?;
        match subject {
            SECOND_COIN_TOSS => {
                // Only a failure is tossed again: we always call heads.
                let toss = ctx.obs.coin_toss.as_ref();
                let heads = toss.map_or(0, |c| c.results.iter().filter(|r| **r == Coin::Heads).count());
                let count = toss.map_or(1, |c| c.results.len());
                let source = toss.and_then(|c| c.source.as_ref()).map(|l| ctx.canonical(l.code));
                let theirs = ctx.monsters(ctx.opp).len();
                let failed = match source {
                    Some(GATLING_DRAGON) => heads == 0 || heads > theirs || heads == 1 && theirs >= 2,
                    Some(_) | None => match count {
                        1 => heads == 0,
                        2 => heads < 2,
                        _ => heads < 2,
                    },
                };
                if failed {
                    self.tossed.set(ctx.obs.turn);
                }
                Some(failed)
            }
            ARCANA_FORCE_XXI_THE_WORLD => Some(ctx.monsters(ctx.me).len() >= 3),
            FAIRY_BOX => Some(ctx.my_lp() > 2000 && !ctx.monsters(ctx.opp).is_empty() || ctx.my_lp() > 5000),
            _ => None,
        }
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        // Roulette Barrel: the Level of a monster of theirs, never one that only ours has.
        if t.memory.last_activated.map(|c| t.ctx.canonical(c)) != Some(ROULETTE_BARREL) {
            return None;
        }
        let ctx = t.ctx;
        t.choices()
            .map(|(i, c)| {
                let level = c.description as u32;
                let best = |player: u8| ctx.monsters(player).iter().filter(|m| m.position.face_up && m.level == level).map(|m| m.attack.max(m.defense).max(1)).max().unwrap_or(0);
                let (theirs, ours) = (best(ctx.opp), best(ctx.me));
                (if theirs > 0 { theirs } else { -ours }, i)
            })
            .max_by_key(|(worth, _)| *worth)
            .map(|(_, i)| i)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(member.code?);
        if member.at.controller != ctx.me {
            return None;
        }
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let view = ctx.card(member.at);
        match t.decision.hint {
            Hint::Discard => Some(self.throwaway(t, code)),
            Hint::ToGraveyard if member.at.location == Location::Hand => Some(self.throwaway(t, code)),
            Hint::ToGraveyard if source == Some(ARCANA_FORCE_XXI_THE_WORLD) => Some(match code {
                LEVEL_EATER => 9000.0,
                ARCANA_FORCE_XXI_THE_WORLD => -90_000.0,
                _ => -(view.map_or(1000, |v| v.attack) as f64),
            }),
            // Buried it works.
            Hint::ToGraveyard if member.at.location == Location::Deck => match code {
                LEVEL_EATER => Some(9000.0),
                _ => None,
            },
            Hint::Release | Hint::Tribute if matches!(source, Some(CONTRACT_WITH_THE_DARK_MASTER)) => Some(match code {
                RITUAL_RAVEN => 9000.0,
                DJINN_PRESIDER_OF_RITUALS if member.at.location == Location::Graveyard => 8000.0,
                DARK_MASTER_ZORC => 6000.0,
                SNIPE_HUNTER => -2500.0,
                _ if member.at.location == Location::MonsterZone => -(view.map_or(1000, |v| v.attack) as f64) / 2.0,
                _ => -(value(self, &ctx, Some(code), None) as f64),
            }),
            Hint::Tribute | Hint::Release => Some(match code {
                GELLENDUO | KAISER_SEA_HORSE => 5000.0,
                _ if view.is_some_and(|v| v.attack == 0) => 3000.0,
                _ => -(value(self, &ctx, Some(code), view) as f64),
            }),
            Hint::AddToHand => self.need(t, code),
            Hint::SpecialSummon => match code {
                ARCANA_FORCE_XXI_THE_WORLD => Some(9000.0),
                ARCANA_FORCE_XVIII_THE_MOON if ctx.face_up_on_field(ctx.me, LIGHT_BARRIER) || self.second_toss(&ctx) => Some(4000.0),
                ARCANA_FORCE_XVIII_THE_MOON => Some(-500.0),
                MECHANICALCHASER => Some(2500.0),
                _ if ctx.my_turn() => None,
                SNIPE_HUNTER | TIME_WIZARD => self.need(t, code),
                _ => None,
            },
            // Set or spent, the one that lies there twice.
            Hint::Destroy | Hint::Target => match code {
                DICE_RE_ROLL => Some(-50.0),
                _ => None,
            },
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        (code == LEVEL_EATER && !before_battle(t)).then_some(Position::FACE_UP_DEFENSE)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        Some(match ctx.canonical(code) {
            DICE_RE_ROLL => false,
            FAIRY_BOX | LUCKY_CHANCE | TOUR_OF_DOOM | NEEDLE_WALL => !ctx.face_up_on_field(ctx.me, code),
            _ => return None,
        })
    }
}
