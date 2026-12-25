//! Crocodiles and cobras: five decks of Reptiles, one player.
//!
//! What fills the Graveyard is played first, since everything else counts it: Solidarity, Snake Rain, then Viper's Rebirth on
//! the biggest, before the battle and only when it wins something there. The king of the snakes goes the same way, with Rise of
//! the Snake Deity lying ready: falling in the End Phase, or as the price of Offering, he comes back as the deity. Whatever dies
//! with the turn pays for Offering. Evil Dragon Ananta comes last, when what he takes with him is less than he is.
//! By the water: Ancient Rules before the field, whose Levels would bar it, then every Level 5 without a Tribute. In the swamp:
//! the field, then counters where they kill or open a battle, Venom Burn from three up. With the Dinosaurs: a used Reptile for
//! Ultra Evolution Pill, Trade-In for the second Dinosaur. Oshaleon stands in Attack Position: he takes the blow for the others
//! and fetches, or lets Damage = Reptile fetch.
use ygo_policies::agent::{value, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;
use crate::common::battle::before_battle;
use crate::common::draft::Draft;
use crate::common::field::aimed;
use crate::common::offering::offering;
use crate::common::tuning::{asks, attack_first, bodies, tuned, Body, Tuned};
use crate::common::worth::{boss, spent, stands};

const BITELON: u32 = 44702857;
const COBRA_JAR: u32 = 86801871;
const ANANTA: u32 = 8400623;
const GIGA_GAGAGIGO: u32 = 43793530;
const GOGIGA_GAGAGIGO: u32 = 39674352;
const MAJIOSHALEON: u32 = 67211766;
const GIANT_RAT: u32 = 97017120;
const OSHALEON: u32 = 71519605;
const RAGING_ERIA: u32 = 56524813;
const VIPER: u32 = 42303365;
const SKREECH: u32 = 27655513;
const SPAWN_ALLIGATOR: u32 = 39984786;
const SUPER_CONDUCTOR: u32 = 85520851;
const ULTIMATE_TYRANNO: u32 = 15894048;
const VENNOMINAGA: u32 = 8062132;
const VENNOMINON: u32 = 72677437;
const VENOM_BOA: u32 = 9284723;
const VENOM_COBRA: u32 = 22499463;
const VENOM_SERPENT: u32 = 36278828;
const VENOM_SNAKE: u32 = 73899015;
const WARRIOR_OF_ATLANTIS: u32 = 43797906;

const OCEAN: u32 = 295517;
const ANCIENT_RULES: u32 = 10667321;
const PHEROMONES: u32 = 68786330;
const LEVEL_LIMIT: u32 = 3136426;
const MESSENGER: u32 = 44656491;
const SNAKE_RAIN: u32 = 17189677;
const SOLIDARITY: u32 = 86780027;
const TERRAFORMING: u32 = 73628505;
const TRADE_IN: u32 = 38120068;
const EVOLUTION_PILL: u32 = 22431243;
const VENOM_SHOT: u32 = 60728397;
const VENOM_SWAMP: u32 = 54306223;
const REBIRTH: u32 = 64973456;
const FOOLISH_BURIAL: u32 = 81439173;
const DAMAGE_REPTILE: u32 = 44584775;
const APOPHIS: u32 = 28649820;
const GRAVITY_BIND: u32 = 85742772;
const OFFERING: u32 = 93217231;
const RISE: u32 = 16067089;
const SNAKE_WHISTLE: u32 = 81791932;
const TORNADO_WALL: u32 = 18605135;
const VENOM_BURN: u32 = 4466015;

#[derive(Clone, Default)]
pub struct Pilot {
    /// The turn and the monster Viper's Rebirth raised: it falls in that turn's End Phase.
    brief: Option<(u32, u32)>,
    /// What Snake Rain sends to the Graveyard.
    rain: Draft,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn reptile(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).race & races::REPTILE != 0
}

fn held(ctx: &Ctx, code: u32) -> usize {
    ctx.count_in(ctx.me, Location::Hand, code)
}

fn laid(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

fn waits(ctx: &Ctx, code: u32) -> bool {
    ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up && ctx.is(c, code))
}

/// The Reptiles of our Graveyard.
fn fallen(ctx: &Ctx) -> usize {
    ctx.graveyard(ctx.me).iter().filter(|c| c.code.is_some_and(|k| reptile(ctx, k))).count()
}

fn lies(ctx: &Ctx, code: u32) -> bool {
    ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, code))
}

fn theirs<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).collect()
}

fn umi(ctx: &Ctx) -> bool {
    laid(ctx, OCEAN) || ctx.face_up_on_field(ctx.opp, OCEAN)
}

fn swamp(ctx: &Ctx) -> bool {
    laid(ctx, VENOM_SWAMP) || ctx.face_up_on_field(ctx.opp, VENOM_SWAMP)
}

/// Tributes its Normal Summon asks for, the Ocean counted.
fn tributes(ctx: &Ctx, code: u32) -> usize {
    let data = ctx.data(code);
    match data.level.saturating_sub((umi(ctx) && data.attribute & attributes::WATER != 0) as u32) {
        0..=4 => 0,
        5 | 6 => 1,
        _ => 2,
    }
}

/// ATK a monster of ours gets from what lies there.
fn lift(ctx: &Ctx, code: u32) -> i32 {
    let one_type = ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).is_monster()).all(|c| ctx.view_data(c).race & races::REPTILE != 0);
    let solid = ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, SOLIDARITY)).count() as i32;
    let sea = umi(ctx) && ctx.data(code).attribute & attributes::WATER != 0;
    let united = if solid > 0 && one_type && fallen(ctx) > 0 && reptile(ctx, code) { 800 * solid } else { 0 };
    united + if sea { 200 } else { 0 }
}

/// Rise of the Snake Deity lies ready, and the deity is still there to come.
fn rise_ready(ctx: &Ctx) -> bool {
    waits(ctx, RISE) && !lies(ctx, VENNOMINAGA) && !laid(ctx, VENNOMINAGA)
}

/// What keeps their monsters from ours.
fn stalled(ctx: &Ctx) -> bool {
    [MESSENGER, GRAVITY_BIND, LEVEL_LIMIT, staples::SWORDS_OF_REVEALING_LIGHT].iter().any(|k| laid(ctx, *k))
}

/// The monster of theirs most worth so many Venom Counters: one they kill, one we then beat, the biggest.
fn bitten<'a>(ctx: &Ctx<'a>, by: u32, count: i32) -> Option<(&'a CardView, f64)> {
    let best = ctx.my_best_attack();
    let deep = swamp(ctx);
    theirs(ctx)
        .into_iter()
        .filter(|c| ctx.reaches(c, by, true, false))
        .map(|c| {
            let after = c.attack - 500 * count;
            let threat = ctx.threat(c) as f64;
            let worth = if deep && c.attack > 0 && after <= 0 {
                3000.0 + threat
            } else if deep && c.attack >= best && after < best {
                1500.0 + threat
            } else {
                threat * 0.5 + 200.0 * c.counters as f64
            };
            (c, worth)
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

impl Pilot {
    /// Our monster that dies with this turn.
    fn dying<'a>(&self, ctx: &Ctx<'a>) -> Option<&'a CardView> {
        let (turn, code) = self.brief?;
        (turn == ctx.obs.turn && ctx.my_turn()).then(|| ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, code)))?
    }

    /// The monster of our Graveyard most worth raising, and its ATK on the field.
    fn raised<'a>(&self, ctx: &Ctx<'a>) -> Option<(&'a CardView, i32)> {
        let king = 500 * (fallen(ctx) as i32 - 1);
        ctx.graveyard(ctx.me)
            .into_iter()
            .filter(|c| ctx.view_data(c).is_monster() && !ctx.is(c, ANANTA) && !ctx.is(c, VENNOMINAGA) && !ctx.view_data(c).is_tuner())
            .map(|c| {
                let code = c.code.unwrap_or(0);
                (c, if ctx.is(c, VENNOMINON) { king } else { ctx.data(code).attack } + lift(ctx, code))
            })
            .max_by_key(|(c, attack)| attack + if ctx.is(c, VENNOMINON) && rise_ready(ctx) { 2500 } else { 0 })
    }

    /// What Viper's Rebirth raises now, if the battle or the deity is worth it.
    fn rises(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let Some((card, attack)) = self.raised(&ctx) else { return false };
        let open = ctx.monsters(ctx.opp).is_empty();
        let ours = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).max().unwrap_or(0);
        let beats = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.battle_stat(c) < attack && ctx.battle_stat(c) >= ours && ctx.battle_stat(c) >= 1500);
        let risen = ctx.is(card, VENNOMINON) && rise_ready(&ctx);
        before_battle(t) && ctx.attack_locks().is_empty() && ctx.free_monster_zones(ctx.me) > 0 && (risen || open && attack >= 2400 || beats)
    }

    /// How gladly a card is thrown away.
    fn throwaway(&self, ctx: &Ctx, code: u32) -> f64 {
        let spare = |k: u32| held(ctx, k) > 1 || laid(ctx, k);
        -(value(self, ctx, Some(code), None) as f64)
            + match code {
                VENNOMINON => 3500.0,
                // Rise brings her from the hand or the Deck, never from the Graveyard.
                VENNOMINAGA => -2500.0,
                GOGIGA_GAGAGIGO if held(ctx, ANCIENT_RULES) == 0 => 3400.0,
                OCEAN | VENOM_SWAMP if spare(code) => 1500.0,
                TERRAFORMING if [OCEAN, VENOM_SWAMP].iter().any(|k| held(ctx, *k) > 0 || laid(ctx, *k)) => 1500.0,
                _ => 0.0,
            }
    }

    /// What it costs to Tribute this one of ours for that one.
    fn price(&self, ctx: &Ctx, card: &CardView, for_whom: u32) -> f64 {
        let is_reptile = ctx.view_data(card).race & races::REPTILE != 0;
        let returns = for_whom == SPAWN_ALLIGATOR && is_reptile && card.code.is_some_and(|c| ctx.data(c).is_monster());
        if ctx.is(card, VENNOMINAGA) || ctx.is(card, ANANTA) {
            return 9000.0;
        }
        if returns { 100.0 } else { spent(ctx, card) * 1.5 }
    }

    fn tribute(&self, ctx: &Ctx, code: u32, count: usize) -> Option<f64> {
        let mut prices: Vec<f64> = ctx.monsters(ctx.me).into_iter().map(|c| self.price(ctx, c, code)).collect();
        prices.sort_by(f64::total_cmp);
        (prices.len() >= count).then(|| prices.iter().take(count).sum())
    }

    /// The Reptilianne Viper with what stands there.
    fn plan(&self, t: &Turn) -> Option<Tuned> {
        let ctx = t.ctx;
        let mut free = bodies(t);
        if let Some(i) = t.find(ChoiceKind::NormalSummon, Some(VIPER), Some(Location::Hand)) {
            free.push(Body { code: VIPER, level: 2, price: 200.0, by: Some((i, None)) });
        }
        if let Some(i) = t.activate(APOPHIS).filter(|_| ctx.free_monster_zones(ctx.me) > 1) {
            free.push(Body { code: APOPHIS, level: 4, price: 700.0, by: Some((i, None)) });
        }
        let fits = |code: u32, tuner: u32, others: &[u32]| asks(&ctx, code, tuner, others);
        tuned(&ctx, &free, &|code| boss(&ctx, code), &fits).filter(|b| b.gain >= 700.0)
    }

    /// Offering now: with what dies anyway, with the king whose fall brings the deity, or for two cards worth it.
    fn offered(&self, ctx: &Ctx, lost: Option<CardRef>) -> Option<(i32, Vec<CardRef>)> {
        let king = ctx.monsters(ctx.me).into_iter().find(|c| ctx.is(c, VENNOMINON) && c.position.face_up).filter(|_| rise_ready(ctx));
        if let Some(king) = king {
            return offering(ctx, Some(king.at)).map(|(gain, targets)| (gain + 2500, targets));
        }
        lost.or(self.dying(ctx).map(|c| c.at)).and_then(|at| offering(ctx, Some(at)))
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let (Some(code), Some(at)) = (choice.code(), choice.at()) else { return false };
        let code = ctx.canonical(code);
        if choice.kind != ChoiceKind::Activate || at.controller != ctx.me {
            return false;
        }
        let in_hand = at.location == Location::Hand;
        let mine = ctx.my_turn() && ctx.obs.chain.is_empty();
        let field = [OCEAN, VENOM_SWAMP].iter().any(|k| ctx.in_hand(*k) || laid(&ctx, *k));
        match code {
            OCEAN | VENOM_SWAMP | PHEROMONES if in_hand => laid(&ctx, code),
            TERRAFORMING => field,
            WARRIOR_OF_ATLANTIS if in_hand => {
                let big = ctx.hand().iter().any(|c| ctx.view_data(c).level == 5 && ctx.view_data(c).attribute & attributes::WATER != 0);
                field || ctx.in_hand(TERRAFORMING) || !(big && t.has(ChoiceKind::NormalSummon) || waits(&ctx, TORNADO_WALL))
            }
            RAGING_ERIA => {
                let big = ctx.in_hand(GOGIGA_GAGAGIGO) || ctx.in_hand(GIGA_GAGAGIGO) && tributes(&ctx, GIGA_GAGAGIGO) > 0;
                let cheap = ctx.monsters(ctx.me).iter().any(|c| !ctx.is(c, RAGING_ERIA) && c.attack < 1900);
                !(big && cheap)
            }
            SNAKE_RAIN => {
                let fodder = ctx.hand().into_iter().filter(|c| !ctx.is(c, SNAKE_RAIN)).filter_map(|c| c.code).map(|c| self.throwaway(&ctx, ctx.canonical(c))).fold(f64::MIN, f64::max);
                let wants = [REBIRTH, staples::MONSTER_REBORN, ANANTA].iter().any(|k| ctx.in_hand(*k))
                    || waits(&ctx, staples::CALL_OF_THE_HAUNTED)
                    || waits(&ctx, DAMAGE_REPTILE)
                    || (laid(&ctx, SOLIDARITY) || ctx.in_hand(SOLIDARITY)) && fallen(&ctx) == 0
                    || ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, VENNOMINON) || ctx.is(c, VENNOMINAGA));
                !(wants && fodder > -2300.0 || fodder > if fallen(&ctx) < 5 { -1750.0 } else { -1300.0 } && fallen(&ctx) < 9)
            }
            REBIRTH => !self.rises(t),
            FOOLISH_BURIAL => {
                let raises = [REBIRTH, staples::MONSTER_REBORN].iter().any(|k| ctx.in_hand(*k)) || waits(&ctx, staples::CALL_OF_THE_HAUNTED);
                !(raises || laid(&ctx, SOLIDARITY) && fallen(&ctx) == 0) || lies(&ctx, GOGIGA_GAGAGIGO) || lies(&ctx, VENNOMINON)
            }
            SUPER_CONDUCTOR => ctx.opp_lp() > 1000,
            TRADE_IN => {
                let big = held(&ctx, SUPER_CONDUCTOR) + held(&ctx, ULTIMATE_TYRANNO);
                big < 2 && ctx.in_hand(EVOLUTION_PILL)
            }
            APOPHIS if mine && !t.view(choice).is_some_and(|c| c.position.face_up) => {
                let feeds = ctx.in_hand(EVOLUTION_PILL) && (ctx.in_hand(SUPER_CONDUCTOR) || ctx.in_hand(ULTIMATE_TYRANNO)) && !ctx.monsters(ctx.me).iter().any(|c| ctx.view_data(c).race & races::REPTILE != 0);
                let hits = before_battle(t) && ctx.attack_locks().is_empty() && (ctx.monsters(ctx.opp).is_empty() || ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) < 1600));
                !feeds && !hits && !ctx.in_hand(VIPER)
            }
            VENOM_SHOT if ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, VENNOMINON) || ctx.is(c, VENNOMINAGA)) => false,
            VENOM_SHOT => bitten(&ctx, VENOM_SHOT, 2).is_none_or(|(_, worth)| worth < 1500.0 && !waits(&ctx, VENOM_BURN)),
            VENOM_BURN if mine => !theirs(&ctx).iter().any(|c| c.counters >= 3 || c.counters as i32 * 700 >= ctx.opp_lp()),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            VENNOMINAGA => if laid(ctx, VENNOMINAGA) { 6000 } else { 900 },
            VENNOMINON => if laid(ctx, VENNOMINON) { 500 * fallen(ctx) as i32 + 600 } else { 700 },
            ANANTA => if laid(ctx, ANANTA) { 4500 } else { 1900 },
            GOGIGA_GAGAGIGO if !laid(ctx, GOGIGA_GAGAGIGO) => if ctx.in_hand(ANCIENT_RULES) { 2600 } else { 900 },
            RISE => 1800,
            SNAKE_RAIN => if held(ctx, SNAKE_RAIN) > 1 { 1000 } else { 1700 },
            REBIRTH => 1500,
            SOLIDARITY => 2200,
            OCEAN | VENOM_SWAMP => if laid(ctx, code) { 900 } else { 2300 },
            TERRAFORMING => 1700,
            ANCIENT_RULES => if ctx.in_hand(GIGA_GAGAGIGO) || ctx.in_hand(GOGIGA_GAGAGIGO) { 2200 } else { 800 },
            EVOLUTION_PILL => 2100,
            SUPER_CONDUCTOR | ULTIMATE_TYRANNO if !laid(ctx, code) => 1800,
            TRADE_IN => 1300,
            DAMAGE_REPTILE => 1500,
            APOPHIS => 1400,
            OFFERING => 1700,
            VENOM_BURN => 1500,
            VENOM_SHOT => if swamp(ctx) || ctx.in_hand(VENOM_SWAMP) { 1300 } else { 600 },
            TORNADO_WALL => 1000,
            PHEROMONES => 600,
            OSHALEON => 1400,
            VENOM_SERPENT | VENOM_SNAKE => 1500,
            VENOM_BOA => 1700,
            VENOM_COBRA => 1300,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate(ANCIENT_RULES) {
            return t.pick(i);
        }
        for code in [SOLIDARITY, OCEAN, VENOM_SWAMP] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        for code in [TERRAFORMING, WARRIOR_OF_ATLANTIS, TRADE_IN, FOOLISH_BURIAL, SNAKE_RAIN] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        if ctx.effects_drained() {
            return None;
        }
        if let (Some(i), Some((card, _))) = (t.activate(REBIRTH), self.raised(&ctx)) {
            self.brief = Some((ctx.obs.turn, ctx.canonical(card.code.unwrap_or(0))));
            return t.pick_targeting(i, vec![card.at]);
        }
        for code in [staples::MONSTER_REBORN, staples::CALL_OF_THE_HAUNTED] {
            if let (Some(i), Some((card, attack))) = (t.activate(code), self.raised(&ctx)) {
                let risen = ctx.is(card, VENNOMINON) && rise_ready(&ctx) && (waits(&ctx, OFFERING) || attack >= 2000);
                if (risen || attack >= 2400) && ctx.free_monster_zones(ctx.me) > 0 && reptile(&ctx, card.code.unwrap_or(0)) {
                    return t.pick_targeting(i, vec![card.at]);
                }
            }
        }
        // A Reptile that has done its work for a Dinosaur.
        if let Some(i) = t.activate(EVOLUTION_PILL) {
            let least = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.view_data(c).race & races::REPTILE != 0 || ctx.is(c, APOPHIS)).min_by(|a, b| spent(&ctx, a).total_cmp(&spent(&ctx, b)));
            if let Some(least) = least {
                return t.pick_targeting(i, vec![least.at]);
            }
        }
        if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && t.view(c).is_some_and(|v| !v.position.face_up && ctx.is(v, COBRA_JAR))) {
            return t.pick(i);
        }
        // Counters: the Serpent goes on to attack, the others stay at home that turn.
        for (code, count) in [(VENOM_SERPENT, 1), (VENOM_BOA, 2), (VENOM_SNAKE, 1)] {
            let Some(i) = t.activate_from(code, Location::MonsterZone) else { continue };
            if let Some((target, worth)) = bitten(&ctx, code, count) {
                let fights = code != VENOM_SERPENT
                    && before_battle(t)
                    && worth < 1500.0
                    && t.view(t.choice(i)).is_some_and(|c| ctx.can_attack(c) && ctx.monsters(ctx.opp).iter().any(|x| ctx.battle_stat(x) < c.attack && x.position.face_up && ctx.battle_stat(x) >= 1000));
                if !fights {
                    return t.pick_targeting(i, vec![target.at]);
                }
            }
        }
        if let (Some(i), Some((target, _))) = (t.activate(VENOM_SHOT), bitten(&ctx, VENOM_SHOT, 2)) {
            return t.pick_targeting(i, vec![target.at]);
        }
        if let (Some(i), Some(most)) = (t.activate(VENOM_BURN), theirs(&ctx).into_iter().filter(|c| ctx.targetable(c, true)).max_by_key(|c| c.counters)) {
            return t.pick_targeting(i, vec![most.at]);
        }
        if let Some(plan) = self.plan(t) {
            match plan.next() {
                Some((i, target)) => return t.pick_targeting(i, target.into_iter().collect()),
                None if attack_first(t, plan.code, &plan.of) => {}
                None => {
                    if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(plan.code), Some(Location::Extra)) {
                        return t.pick(i);
                    }
                }
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(ANANTA), Some(Location::Hand)) {
            let ours: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.view_data(c).race & races::REPTILE != 0).collect();
            let attack = 600 * (ours.len() + fallen(&ctx)) as i32;
            let cost: f64 = ours.iter().map(|c| spent(&ctx, c) * 1.5).sum::<f64>() + if ours.iter().any(|c| ctx.is(c, VENNOMINAGA)) { 9000.0 } else { 0.0 };
            let needed = ctx.monsters(ctx.me).len() - ours.len() + ours.len() / 2;
            if attack >= 3000 && attack > ctx.opp_best_attack() && attack as f64 - cost >= 1500.0 + 300.0 * needed as f64 {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(APOPHIS) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(OFFERING).filter(|_| !before_battle(t)) {
            if let Some((gain, targets)) = self.offered(&ctx, None) {
                if gain >= 1500 {
                    return t.pick_targeting(i, targets);
                }
            }
        }
        if let Some(i) = t.activate(OFFERING) {
            let wall = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.battle_stat(c) >= ctx.my_best_attack()).max_by_key(|c| ctx.threat(c));
            if let Some((gain, targets)) = offering(&ctx, None) {
                if gain >= if wall.is_some_and(|c| targets.contains(&c.at)) { 2200 } else { 3200 } {
                    return t.pick_targeting(i, targets);
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let dinosaur = matches!(code, SUPER_CONDUCTOR | ULTIMATE_TYRANNO);
        if !reptile(&ctx, code) && !dinosaur && !matches!(code, WARRIOR_OF_ATLANTIS | RAGING_ERIA) {
            return None;
        }
        let body = |falls: f64| stands(t, code, up, lift(&ctx, code), falls);
        // The Pill waits for a Reptile.
        let feeds = ctx.in_hand(EVOLUTION_PILL)
            && (ctx.in_hand(SUPER_CONDUCTOR) || ctx.in_hand(ULTIMATE_TYRANNO))
            && reptile(&ctx, code)
            && !ctx.monsters(ctx.me).iter().any(|c| ctx.view_data(c).race & races::REPTILE != 0);
        let fed = if feeds { if up { 1500.0 } else { 900.0 } } else { 0.0 };
        let need = tributes(&ctx, code);
        if matches!(code, ANANTA | VENNOMINAGA) {
            return Some(None);
        }
        if code == VENNOMINON {
            let attack = 500 * (fallen(&ctx) + 2) as i32;
            return Some(self.tribute(&ctx, code, need).filter(|_| up && attack >= 3000 && attack > ctx.opp_best_attack()).map(|cost| attack as f64 - cost).filter(|w| *w >= 1700.0));
        }
        if need > 0 {
            let best = self.tribute(&ctx, code, need).filter(|_| up).map(|cost| body(0.0) + 400.0 - cost);
            return Some(best.filter(|w| *w >= if dinosaur { 1900.0 } else { 1500.0 }));
        }
        let fetches = waits(&ctx, DAMAGE_REPTILE) || laid(&ctx, DAMAGE_REPTILE);
        let bite = |count: i32| bitten(&ctx, code, count).map_or(0.0, |(_, worth)| worth.min(4000.0) * 0.4) + if stalled(&ctx) { 500.0 } else { 0.0 };
        Some(match code {
            OSHALEON => {
                // By the water he has nobody to fetch.
                let falls = if umi(&ctx) || ctx.in_hand(OCEAN) { 100.0 } else { 700.0 } + if fetches { 700.0 } else { 0.0 };
                if up { Some(body(falls) + 200.0 + fed) } else { Some(body(0.0) - 500.0 + fed) }
            }
            SKREECH => Some(if up { body(700.0) } else { body(600.0) } + fed),
            COBRA_JAR => if up { feeds.then_some(500.0) } else { Some(body(900.0) + fed) },
            VENOM_COBRA => if up { None } else { Some(body(0.0) + fed) },
            VIPER => {
                let taken = theirs(&ctx).iter().any(|c| c.attack == 0 && ctx.targetable(c, true));
                if up { taken.then_some(2600.0) } else { Some(100.0 + fed) }
            }
            VENOM_SNAKE | VENOM_SERPENT => Some(if up { body(0.0) + bite(1) } else { body(0.0) } + fed),
            RAGING_ERIA => if up { None } else { Some(body(0.0)) },
            _ => {
                let grown = if up && matches!(code, GIGA_GAGAGIGO | SPAWN_ALLIGATOR | MAJIOSHALEON | BITELON) { 300.0 } else { 0.0 };
                Some(body(if fetches { 300.0 } else { 0.0 }) + grown + fed)
            }
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        // The main plan decides on him.
        (t.ctx.canonical(choice.code()?) == ANANTA).then_some(false)
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let here: Vec<Body> = bodies(t).into_iter().filter(|b| b.by.is_none()).collect();
        let worth = |c: u32| if c == code { boss(&ctx, c) } else { -90_000.0 };
        let fits = |code: u32, tuner: u32, others: &[u32]| asks(&ctx, code, tuner, others);
        let found = tuned(&ctx, &here, &worth, &fits)?;
        Some((found.gain >= 700.0 && !attack_first(t, code, &found.of)).then_some(found.gain + 3000.0))
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = t.ctx;
        !(ctx.is(card, OSHALEON) && card.position.face_up && card.position.attack && ctx.my_lp() > 2500 && !umi(&ctx) || ctx.is(card, VENOM_COBRA))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let up = t.view(choice).is_some_and(|c| c.position.face_up);
        let attack = ctx.incoming_attack();
        let hurts = attack.is_some_and(|(a, target)| ctx.attack_hurts(a, target));
        let lost = attack.and_then(|(a, target)| target.filter(|x| ctx.attack_hurts(a, Some(x)))).map(|c| c.at).or_else(|| aimed(&ctx));
        Some(match code {
            RISE | VENNOMINON | VENNOMINAGA | OSHALEON | SKREECH | SPAWN_ALLIGATOR | COBRA_JAR | ANANTA | VIPER => Response::new(125.0),
            SNAKE_WHISTLE => Response::new(74.0),
            DAMAGE_REPTILE if up => Response::new(125.0),
            // Up before the damage is counted.
            DAMAGE_REPTILE => {
                let pays = |a: &CardView, x: &CardView| x.position.attack && a.attack > x.attack && (ctx.view_data(a).race | ctx.view_data(x).race) & races::REPTILE != 0;
                match attack {
                    Some((a, Some(x))) if pays(a, x) && ctx.my_lp() > a.attack - x.attack => Response::new(76.0),
                    _ => Response::no(),
                }
            }
            APOPHIS if up => Response::no(),
            APOPHIS if !ctx.my_turn() && ctx.obs.chain.is_empty() => {
                let wants = ctx.monsters(ctx.me).is_empty() || ctx.in_hand(EVOLUTION_PILL) && (ctx.in_hand(SUPER_CONDUCTOR) || ctx.in_hand(ULTIMATE_TYRANNO));
                if wants && ctx.free_monster_zones(ctx.me) > 0 { Response::new(48.0) } else { Response::no() }
            }
            APOPHIS => Response::no(),
            TORNADO_WALL if hurts => Response::new(80.0),
            TORNADO_WALL => Response::no(),
            OFFERING => {
                let gain = self.offered(&ctx, lost).filter(|(gain, _)| *gain >= 1500).or_else(|| offering(&ctx, None).filter(|(gain, _)| *gain >= 3000));
                match gain {
                    // What dies in the End Phase hits first.
                    Some((_, targets)) if !ctx.my_turn() || ctx.phase() == Some(Phase::End) || ctx.phase() == Some(Phase::Main2) || lost.is_some() => Response::targeting(75.0, targets),
                    _ => Response::no(),
                }
            }
            VENOM_BURN => {
                let going = |c: &&CardView| ctx.obs.chain.last().is_some_and(|l| l.targets.contains(&c.at));
                let best = theirs(&ctx).into_iter().filter(|c| ctx.targetable(c, true) && c.counters > 0).max_by_key(|c| c.counters + if going(c) { 2 } else { 0 });
                match best {
                    Some(c) if c.counters >= 3 || c.counters as i32 * 700 >= ctx.opp_lp() || c.counters >= 2 && going(&c) => Response::targeting(60.0, vec![c.at]),
                    _ => Response::no(),
                }
            }
            staples::CALL_OF_THE_HAUNTED if !ctx.my_turn() => return None,
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let place = member.at.location;
        let view = ctx.card(member.at);
        let king = 500 * fallen(&ctx) as i32;
        Some(match t.decision.hint {
            Hint::AddToHand if source == Some(OSHALEON) || place == Location::Deck && reptile(&ctx, code) => match code {
                ANANTA => if held(&ctx, ANANTA) == 0 { 5000.0 } else { 500.0 },
                VENNOMINON => if ctx.in_hand(SNAKE_RAIN) && !lies(&ctx, VENNOMINON) { 4000.0 } else { 1000.0 },
                VENNOMINAGA => -500.0,
                VIPER => if ctx.monsters(ctx.me).is_empty() { 1500.0 } else { 3500.0 },
                VENOM_COBRA => 3000.0,
                _ => ctx.data(code).attack as f64,
            },
            // One of each great body, then what we hope least to draw; the deity stays in the Deck.
            Hint::ToGraveyard if place == Location::Deck => self.rain.score(t, member, &|code, copies| {
                let there = lies(&ctx, code) || copies > 0;
                match code {
                    VENNOMINAGA => -5000.0,
                    VENNOMINON => if there { 300.0 } else { 6000.0 },
                    GOGIGA_GAGAGIGO => if there { 2500.0 } else { 5000.0 },
                    ANANTA => -3000.0,
                    OSHALEON => 500.0,
                    VENOM_COBRA => 1800.0,
                    SPAWN_ALLIGATOR | BITELON => 1700.0,
                    SKREECH => 1500.0,
                    _ => 1400.0 - ctx.data(code).attack as f64 * 0.2,
                }
            }),
            Hint::Discard | Hint::ToGraveyard if place == Location::Hand => self.throwaway(&ctx, code),
            Hint::SpecialSummon if place == Location::Hand => {
                let many = ctx.monsters(ctx.opp).len() >= 2;
                ctx.data(code).attack as f64 + if code == ULTIMATE_TYRANNO && many { 900.0 } else { 0.0 }
            }
            Hint::SpecialSummon if place == Location::Deck => match code {
                VENNOMINON => if rise_ready(&ctx) { 9000.0 } else { king as f64 + 300.0 },
                COBRA_JAR | VENOM_COBRA if source == Some(GIANT_RAT) => 300.0,
                OSHALEON => 1900.0,
                _ => ctx.data(code).attack as f64,
            },
            Hint::SpecialSummon if place == Location::Graveyard => match code {
                VENNOMINON => (king - 500) as f64 + if rise_ready(&ctx) { 2500.0 } else { 0.0 },
                _ => ctx.data(code).attack as f64,
            },
            Hint::Banish if place == Location::Graveyard => match code {
                VENNOMINON | GOGIGA_GAGAGIGO => -2000.0,
                _ => 1000.0 - ctx.data(code).attack as f64 * 0.1,
            },
            Hint::Tribute | Hint::Release => 1000.0 - self.price(&ctx, view?, source.unwrap_or(0)),
            Hint::SynchroMaterial => 3000.0 - spent(&ctx, view?),
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let subject = t.decision.subject.map(|c| t.ctx.canonical(c))?;
        matches!(subject, OSHALEON | SKREECH | VENNOMINON | VENNOMINAGA | SPAWN_ALLIGATOR | DAMAGE_REPTILE | RISE | SNAKE_WHISTLE | VIPER).then_some(true)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let prey = |attack: i32| before_battle(t) && (ctx.monsters(ctx.opp).is_empty() || ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) < attack));
        Some(match ctx.canonical(code) {
            VENNOMINAGA | ANANTA | OSHALEON | VENNOMINON => Position::FACE_UP_ATTACK,
            VENOM_COBRA => Position::FACE_UP_DEFENSE,
            APOPHIS => if prey(1600) { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE },
            _ => return None,
        })
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            RISE | DAMAGE_REPTILE | APOPHIS | SNAKE_WHISTLE | OFFERING | VENOM_BURN => Some(true),
            TORNADO_WALL => Some(umi(&ctx)),
            SNAKE_RAIN | REBIRTH | EVOLUTION_PILL | ANCIENT_RULES | TRADE_IN | TERRAFORMING | OCEAN | VENOM_SWAMP | SOLIDARITY | VENOM_SHOT => Some(false),
            _ => None,
        }
    }
}
