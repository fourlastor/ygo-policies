//! Undergrowth: Plants whose small ones pay for the great ones.
//!
//! Every price is paid with what is worth least on the field or worth more in the Graveyard: Tokens, Dandylion, Dark Verger.
//! Lonefire Blossom fetches Tytannial where the Deck has her, or the body that completes a Synchro Monster; Super Solar Nutrient
//! turns a Token into Lonefire. The Synchro Monster of the turn is counted before the Normal Summon: a Plant Tuner with the
//! Vergers she calls from the Graveyard, Twilight Rose Knight with the Plant he brings from the hand, Glow-Up Bulb and Spore from
//! the Graveyard, Lonefire's fetch. The archer shoots Spells and Traps with spent Plants. Rose Tentacles comes on the turn
//! Bamboo Scrap gives them the Plants she attacks through with Thorn of Malice: that is most of a duel's Life Points.
use std::cell::Cell;

use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Position};
use ygo_policies::staples;
use crate::common::battle::before_battle;
use crate::common::cards::{ARMORY_ARM, NATURIA_BEAST};
use crate::common::draft::Draft;
use crate::common::field::aimed;
use crate::common::tuning::{asks, attack_first, bodies, tuned, Body, Tuned};
use crate::common::worth::{boss, spent, stands};

const ARCANE_ARCHER: u32 = 55001420;
const BOTANICAL_LION: u32 = 20546916;
const CHERRY_INMATO: u32 = 525110;
const DANDYLION: u32 = 15341821;
const DARK_VERGER: u32 = 50164989;
const DES_DENDLE: u32 = 12965761;
const EVIL_THORN: u32 = 85431040;
const GLOW_UP_BULB: u32 = 67441435;
const HORSEYTAIL: u32 = 82994509;
const INMATO: u32 = 39703254;
const GRAVIROSE: u32 = 41201555;
const LONEFIRE: u32 = 48686504;
const LORD_POISON: u32 = 40320754;
const ROSEWHIP: u32 = 61049315;
const NETTLES: u32 = 19505896;
const QUEEN_ANGEL: u32 = 96470883;
const REGENERATING_ROSE: u32 = 31986288;
const ROSE_TENTACLES: u32 = 41160533;
const SPORE: u32 = 11747708;
const ROSE_KNIGHT: u32 = 2986553;
const TYTANNIAL: u32 = 11819616;
const VAMPIRIC_ORCHIS: u32 = 46571052;
const VIOLET_WITCH: u32 = 62379337;
const WALL_OF_IVY: u32 = 30069398;
const QUEEN_OF_THORNS: u32 = 45500495;
const SPLENDID_ROSE: u32 = 4290468;

const DOMINO_EFFECT: u32 = 32663969;
const FERTILIZER: u32 = 44887817;
const FOOLISH_BURIAL: u32 = 81439173;
const ONE_FOR_ONE: u32 = 2295440;
const SOLAR_NUTRIENT: u32 = 28529976;
const THORN_OF_MALICE: u32 = 65079854;
const FALLEN_ANGEL: u32 = 49674183;
const ROSE_FAIRY: u32 = 44125452;
const SAMSARA_LOTUS: u32 = 5592689;
const WOODLAND_SPRITE: u32 = 6979239;
const REVIVAL_ROSE: u32 = 12469386;
const SEED_OF_FLAME: u32 = 38041940;
const FOREST: u32 = 87430998;
const WONDER_CLOVER: u32 = 38568567;
const BAMBOO_SCRAP: u32 = 28062325;
const IVY_SHACKLES: u32 = 14730606;
const FOOD_CHAIN: u32 = 54451023;
const SCRUBBED_RAID: u32 = 79205581;
const SINISTER_SEEDS: u32 = 60406591;

#[derive(Clone, Default)]
pub struct Pilot {
    /// What the next fetch from the Deck brings, when a plan has said so.
    wanted: Cell<Option<u32>>,
    grave: Draft,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn plant(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).race & races::PLANT != 0
}

fn held(ctx: &Ctx, code: u32) -> usize {
    ctx.count_in(ctx.me, Location::Hand, code)
}

fn lies(ctx: &Ctx, code: u32) -> usize {
    ctx.count_in(ctx.me, Location::Graveyard, code)
}

fn up<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, code))
}

/// Our face-up Plants.
fn plants<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).race & races::PLANT != 0).collect()
}

/// The deck of the Vergers, which has no Tytannial.
fn earthen(ctx: &Ctx) -> bool {
    ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, NATURIA_BEAST))
        || ctx.monsters(ctx.me).iter().chain(ctx.graveyard(ctx.me).iter()).any(|c| ctx.is(c, NATURIA_BEAST) || ctx.is(c, GRAVIROSE) || ctx.is(c, ROSEWHIP))
}

/// Copies we have seen, wherever they are but in the Deck.
fn seen(ctx: &Ctx, code: u32) -> usize {
    let places = [Location::Hand, Location::Graveyard, Location::Banished, Location::MonsterZone];
    places.iter().map(|l| ctx.count_in(ctx.me, *l, code)).sum()
}

/// What losing a monster of ours costs, with what its fall brings.
fn price(ctx: &Ctx, card: &CardView) -> f64 {
    let code = ctx.canonical(card.code.unwrap_or(0));
    if !card.position.face_up {
        return match code {
            DANDYLION => if ctx.free_monster_zones(ctx.me) > 0 { -600.0 } else { -200.0 },
            HORSEYTAIL | WALL_OF_IVY | DARK_VERGER | EVIL_THORN => 200.0,
            VIOLET_WITCH | CHERRY_INMATO => 550.0,
            _ => 300.0 + ctx.data(code).attack.max(ctx.data(code).defense) as f64 * 0.3,
        };
    }
    match code {
        DANDYLION => if ctx.free_monster_zones(ctx.me) > 0 { -600.0 } else { -200.0 },
        DARK_VERGER => 100.0,
        EVIL_THORN | HORSEYTAIL | WALL_OF_IVY => 150.0,
        LONEFIRE => 350.0,
        TYTANNIAL | ROSE_TENTACLES | QUEEN_ANGEL => 3000.0,
        _ if ctx.data(code).level == 1 => 60.0 + card.attack as f64 * 0.2,
        _ => spent(ctx, card) + 200.0,
    }
}

/// Our Plant that costs least.
fn cheapest<'a>(ctx: &Ctx<'a>, but: Option<CardRef>) -> Option<(&'a CardView, f64)> {
    plants(ctx).into_iter().filter(|c| Some(c.at) != but).map(|c| (c, price(ctx, c))).min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Their strongest face-up monster no attacker of ours takes.
fn unbeaten<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    let best = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).max().unwrap_or(0);
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.battle_stat(c) >= best).max_by_key(|c| ctx.threat(c))
}

fn best_raised<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.graveyard(ctx.me).into_iter().filter(|c| c.code.is_some_and(|k| plant(ctx, k) && ctx.data(k).is_monster()) && !ctx.is(c, ROSE_TENTACLES)).max_by_key(|c| ctx.view_data(c).attack)
}

impl Pilot {
    fn worth(&self, ctx: &Ctx, code: u32) -> f64 {
        boss(ctx, code)
            + match code {
                QUEEN_OF_THORNS => 500.0,
                SPLENDID_ROSE => 400.0,
                ARMORY_ARM => -900.0,
                _ => 0.0,
            }
    }

    fn count(&self, ctx: &Ctx, bodies: &[Body]) -> Option<Tuned> {
        let fits = |code: u32, tuner: u32, others: &[u32]| asks(ctx, code, tuner, others) && (code != QUEEN_OF_THORNS || others.iter().all(|c| plant(ctx, *c)));
        tuned(ctx, bodies, &|code| self.worth(ctx, code), &fits).filter(|found| {
            let plays: Vec<usize> = found.of.iter().filter_map(|b| b.by.map(|b| b.0)).collect();
            plays.iter().enumerate().all(|(i, p)| !plays[..i].contains(p))
        })
    }

    /// The Synchro Monster of this turn, over everything that can still come.
    fn plan(&self, t: &Turn) -> Option<Tuned> {
        let ctx = t.ctx;
        let zones = ctx.free_monster_zones(ctx.me);
        let mut free: Vec<Body> = bodies(t);
        for body in &mut free {
            if let Some(card) = ctx.monsters(ctx.me).into_iter().find(|c| c.code.map(|k| ctx.canonical(k)) == Some(body.code)) {
                body.price = price(&ctx, card);
            }
        }
        if zones > 0 && !ctx.valley() {
            if let Some(i) = t.activate_from(GLOW_UP_BULB, Location::Graveyard) {
                free.push(Body { code: GLOW_UP_BULB, level: 1, price: 150.0, by: Some((i, None)) });
            }
            if let Some(i) = t.activate_from(SPORE, Location::Graveyard) {
                for card in ctx.graveyard(ctx.me).into_iter().filter(|c| c.code.is_some_and(|k| plant(&ctx, k)) && !ctx.is(c, SPORE)) {
                    let kept = if ctx.is(card, DARK_VERGER) || ctx.is(card, TYTANNIAL) { 400.0 } else { 150.0 };
                    free.push(Body { code: SPORE, level: 1 + ctx.view_data(card).level, price: kept, by: Some((i, Some(card.at))) });
                }
            }
            if let Some(i) = t.activate(staples::MONSTER_REBORN) {
                for card in ctx.graveyard(ctx.me).into_iter().filter(|c| c.code.is_some_and(|k| ctx.data(k).is_monster() && ctx.data(k).level <= 4)) {
                    let code = ctx.canonical(card.code.unwrap_or(0));
                    free.push(Body { code, level: ctx.data(code).level, price: 1000.0, by: Some((i, Some(card.at))) });
                }
            }
            if let Some(i) = t.activate(ONE_FOR_ONE).filter(|_| earthen(&ctx) && seen(&ctx, GLOW_UP_BULB) == 0) {
                free.push(Body { code: GLOW_UP_BULB, level: 1, price: if held(&ctx, DANDYLION) > 0 { 300.0 } else { 900.0 }, by: Some((i, None)) });
            }
        }
        let mut best = self.count(&ctx, &free);
        let mut take = |found: Option<Tuned>, play: Option<usize>| {
            if let Some(found) = found.filter(|f| play.is_none() || f.of.iter().any(|b| b.by.map(|b| b.0) == play)) {
                if best.as_ref().is_none_or(|b| found.gain > b.gain) {
                    best = Some(found);
                }
            }
        };
        // Lonefire on the field: the cheapest Plant for the one that completes it.
        if let Some(i) = t.activate_from(LONEFIRE, Location::MonsterZone) {
            if let Some((paid, cost)) = cheapest(&ctx, None) {
                let paid = ctx.canonical(paid.code.unwrap_or(0));
                let there: &[u32] = if earthen(&ctx) { &[ROSEWHIP, NETTLES, CHERRY_INMATO, DARK_VERGER, BOTANICAL_LION, GRAVIROSE] } else { &[CHERRY_INMATO, DARK_VERGER, INMATO, BOTANICAL_LION] };
                for code in there.iter().filter(|c| seen(&ctx, **c) < 2) {
                    let mut with = free.clone();
                    if let Some(at) = with.iter().position(|b| b.code == paid && b.by.is_none()) {
                        with.remove(at);
                    }
                    with.push(Body { code: *code, level: ctx.data(*code).level, price: cost + 250.0, by: Some((i, None)) });
                    take(self.count(&ctx, &with), Some(i));
                }
            }
        }
        for (i, choice) in t.choices().filter(|(i, c)| zones > 0 && c.kind == ChoiceKind::NormalSummon && t.fresh(*i)) {
            let Some(code) = choice.code().map(|c| ctx.canonical(c)).filter(|c| ctx.data(*c).tributes() == 0) else { continue };
            let data = ctx.data(code);
            let mut with = free.clone();
            with.push(Body { code, level: data.level, price: data.attack as f64 * 0.4 + 150.0, by: Some((i, None)) });
            if data.is_tuner() && plant(&ctx, code) {
                for _ in 0..lies(&ctx, DARK_VERGER).min(zones - 1) {
                    with.push(Body { code: DARK_VERGER, level: 2, price: 100.0, by: None });
                }
            }
            if code == ROSE_KNIGHT && zones > 1 {
                for card in ctx.hand().into_iter().filter(|c| c.code.is_some_and(|k| plant(&ctx, k) && ctx.data(k).level <= 4)) {
                    let mut also = with.clone();
                    let k = ctx.canonical(card.code.unwrap_or(0));
                    also.push(Body { code: k, level: ctx.data(k).level, price: if k == DANDYLION { -400.0 } else { ctx.data(k).attack as f64 * 0.3 + 150.0 }, by: None });
                    take(self.count(&ctx, &also), Some(i));
                }
            }
            take(self.count(&ctx, &with), Some(i));
        }
        best.filter(|b| b.gain >= 700.0)
    }

    /// What a Plant that Lonefire or the Nutrient fetches is worth, its battle and what it completes counted.
    fn fetch(&self, t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        if self.wanted.get() == Some(code) {
            return 9000.0;
        }
        let grown = if code == BOTANICAL_LION { 300 * (plants(&ctx).len() as i32 + 1) } else { 0 };
        let ready = ctx.free_monster_zones(ctx.me) > 0;
        match code {
            TYTANNIAL => 4200.0,
            LONEFIRE if ready => 3000.0,
            DANDYLION => 900.0,
            _ => (ctx.data(code).attack + grown) as f64 + if ctx.data(code).attack + grown > ctx.opp_best_attack() { 500.0 } else { 0.0 },
        }
    }

    /// How gladly a card of the hand is thrown away.
    fn throwaway(&self, ctx: &Ctx, code: u32) -> f64 {
        -(value(self, ctx, Some(code), None) as f64)
            + match code {
                DANDYLION => 4500.0,
                DARK_VERGER => 2600.0,
                GLOW_UP_BULB | SPORE => 2800.0,
                REGENERATING_ROSE => 1500.0,
                TYTANNIAL => 1200.0,
                _ if ctx.data(code).is_monster() && held(ctx, code) > 1 => 500.0,
                _ => 0.0,
            }
    }

    /// Scrap gives them two Plants and Rose Tentacles attacks through them.
    fn scrap(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        if !before_battle(t) || ctx.free_monster_zones(ctx.opp) < 2 || !ctx.attack_locks().is_empty() {
            return None;
        }
        let there = up(&ctx, ROSE_TENTACLES).filter(|c| ctx.can_attack(c));
        let pierces = ctx.in_hand(THORN_OF_MALICE) || ctx.spell_traps(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, THORN_OF_MALICE));
        let ours: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.is(c, ROSE_TENTACLES)).collect();
        let mut paid: Vec<(&CardView, f64)> = ours.iter().filter(|c| ctx.view_data(c).race & races::PLANT != 0).map(|c| (*c, price(&ctx, c))).collect();
        paid.sort_by(|a, b| a.1.total_cmp(&b.1));
        let comes = ctx.in_hand(ROSE_TENTACLES) && t.find(ChoiceKind::NormalSummon, Some(ROSE_TENTACLES), None).is_some() && ours.len() >= 2;
        (pierces && (there.is_some() || comes)).then(|| paid.first().map(|c| c.0.at))?
    }

    /// The wearer of Thorn of Malice. Whoever battles her wearer stays, 600 weaker: she is for a monster nobody beats, for Rose
    /// Tentacles' many attacks and for the last blow, one at a time.
    fn thorn(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        if !before_battle(t) || !ctx.attack_locks().is_empty() {
            return None;
        }
        let theirs = ctx.monsters(ctx.opp);
        let ours: Vec<&CardView> = plants(&ctx).into_iter().filter(|c| ctx.can_attack(c)).collect();
        let weakest = theirs.iter().filter(|c| c.position.face_up).map(|c| ctx.battle_stat(c)).min();
        if let (Some(rose), Some(stat)) = (ours.iter().find(|c| ctx.is(c, ROSE_TENTACLES)), weakest) {
            let shackled = laid(&ctx, IVY_SHACKLES);
            let more = theirs.iter().filter(|c| c.position.face_up && (shackled || ctx.view_data(c).race & races::PLANT != 0)).count() as i32;
            let harm: i32 = (0..=more).map(|k| (rose.attack + 600 - (stat - 600 * k).max(0)).max(0)).sum();
            if harm >= 2500 || harm >= ctx.opp_lp() {
                return Some(rose.at);
            }
        }
        let all: i32 = ours.iter().map(|c| c.attack).sum();
        if theirs.is_empty() {
            let last = all < ctx.opp_lp() && all + 600 >= ctx.opp_lp();
            return ours.first().filter(|_| last).map(|c| c.at);
        }
        if laid(&ctx, THORN_OF_MALICE) {
            return None;
        }
        let strongest = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).max()?;
        if theirs.iter().any(|c| c.position.face_up && ctx.battle_stat(c) < strongest && ctx.threat(c) >= 1500) {
            return None;
        }
        let wearer = ours.into_iter().filter(|c| c.attack >= 1500 && !ctx.is(c, TYTANNIAL)).max_by_key(|c| c.attack)?;
        theirs.iter().any(|c| c.position.face_up && (wearer.attack..wearer.attack + 600).contains(&ctx.battle_stat(c))).then_some(wearer.at)
    }

    /// The Plant that goes back to the hand for Fallen Angel of Roses.
    fn back(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        let again = t.has(ChoiceKind::NormalSummon) || t.has(ChoiceKind::SetMonster);
        let low = |c: &CardView| ctx.data(ctx.canonical(c.code.unwrap_or(0))).tributes() == 0;
        let loss = |c: &CardView| c.attack - if again && low(c) { 1500 } else { 0 };
        plants(&ctx).into_iter().filter(|c| !matches!(ctx.canonical(c.code.unwrap_or(0)), FALLEN_ANGEL | TYTANNIAL | QUEEN_ANGEL) && !ctx.view_data(c).is(types::TOKEN)).min_by_key(|c| loss(c)).filter(|c| loss(c) <= 1900).map(|c| c.at)
    }

    /// The one Wonder Clover sends twice, when that beats an attack of everyone.
    fn clover(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        if !before_battle(t) || !ctx.attack_locks().is_empty() {
            return None;
        }
        let ours: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).collect();
        let best = ours.iter().max_by_key(|c| c.attack)?;
        let others: i32 = ours.iter().map(|c| c.attack).sum::<i32>() - best.attack;
        let theirs = ctx.monsters(ctx.opp);
        let beaten = theirs.iter().filter(|c| ctx.battle_stat(c) < best.attack).count();
        let gain = match theirs.len() {
            0 => best.attack - others,
            1 if beaten == 1 => best.attack - if others > 0 { others.min(best.attack) } else { 0 },
            _ if beaten >= 2 && beaten == theirs.len() => 1500 - others / 2,
            _ => 0,
        };
        let wins = theirs.is_empty() && best.attack * 2 >= ctx.opp_lp() && best.attack + others < ctx.opp_lp();
        (gain >= 1700 || wins).then_some(best.at)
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
        let hidden = t.view(choice).is_some_and(|c| !c.position.face_up) || at.location == Location::Hand;
        match code {
            // Neither does anything alone.
            GLOW_UP_BULB | SPORE => !ctx.my_turn(),
            FERTILIZER => best_raised(&ctx).is_none_or(|c| ctx.view_data(c).attack < 1800) || ctx.free_monster_zones(ctx.me) == 0 || hidden && laid(&ctx, FERTILIZER),
            DOMINO_EFFECT if hidden => laid(&ctx, DOMINO_EFFECT),
            WONDER_CLOVER => self.clover(t).is_none(),
            BAMBOO_SCRAP => self.scrap(t).is_none(),
            THORN_OF_MALICE => self.thorn(t).is_none(),
            WOODLAND_SPRITE => ctx.opp_lp() > 1000,
            FOREST => laid(&ctx, FOREST),
            ONE_FOR_ONE => {
                let body = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && !ctx.view_data(c).is_tuner() && c.level >= 3);
                !body
            }
            SOLAR_NUTRIENT if hidden => {
                let paid = plants(&ctx).into_iter().filter(|c| c.level <= 2).map(|c| price(&ctx, c)).min_by(f64::total_cmp);
                paid.is_none_or(|p| p > 300.0)
            }
            EVIL_THORN => {
                let uses = up(&ctx, ARCANE_ARCHER).is_some() && !ctx.spell_traps(ctx.opp).is_empty() || up(&ctx, ROSE_KNIGHT).is_some() || up(&ctx, LONEFIRE).is_some() || ctx.in_hand(SOLAR_NUTRIENT);
                !(uses || ctx.opp_lp() <= 300) || seen(&ctx, EVIL_THORN) >= 3
            }
            ARCANE_ARCHER => {
                let least = cheapest(&ctx, None).map_or(9000.0, |c| c.1);
                let most = ctx.spell_traps(ctx.opp).into_iter().filter(|c| ctx.reaches(c, ARCANE_ARCHER, true, true)).map(|c| ctx.threat(c)).max().unwrap_or(0) as f64;
                most < least + 300.0
            }
            LONEFIRE => {
                let least = cheapest(&ctx, None).map_or(9000.0, |c| c.1);
                let best = if earthen(&ctx) { 1900.0 } else if seen(&ctx, TYTANNIAL) == 0 { 4200.0 } else { 2200.0 };
                best - least < 900.0
            }
            IVY_SHACKLES if hidden => !(ctx.my_turn() && before_battle(t) && up(&ctx, ROSE_TENTACLES).is_some_and(|c| ctx.can_attack(c)) && !ctx.monsters(ctx.opp).is_empty()),
            DES_DENDLE => {
                let host = up(&ctx, VAMPIRIC_ORCHIS).filter(|c| ctx.can_attack(c) && before_battle(t));
                at.location != Location::MonsterZone || host.is_none_or(|h| !ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) < h.attack))
            }
            SPLENDID_ROSE if ctx.my_turn() && ctx.main1() => {
                let best = ctx.my_best_attack();
                !before_battle(t) || unbeaten(&ctx).is_none_or(|c| !c.position.attack || c.attack / 2 >= best)
            }
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            TYTANNIAL => if up(ctx, TYTANNIAL).is_some() { 4300 } else { 1500 },
            LONEFIRE => 2400,
            DANDYLION => 1500,
            DARK_VERGER => 900,
            ROSEWHIP => 1800,
            GLOW_UP_BULB | SPORE => 1200,
            GRAVIROSE => 2100,
            VAMPIRIC_ORCHIS => 2000,
            DES_DENDLE => 1500,
            ROSE_TENTACLES => 2500,
            VIOLET_WITCH => 1400,
            ROSE_KNIGHT => 1800,
            ARCANE_ARCHER => 1700,
            THORN_OF_MALICE => if ctx.in_hand(ROSE_TENTACLES) { 2300 } else { 1500 },
            BAMBOO_SCRAP => if ctx.in_hand(ROSE_TENTACLES) { 2000 } else { 1100 },
            SOLAR_NUTRIENT => 1900,
            FERTILIZER => 1500,
            WONDER_CLOVER => 1200,
            DOMINO_EFFECT => if laid(ctx, DOMINO_EFFECT) { 500 } else { 1300 },
            IVY_SHACKLES | SCRUBBED_RAID => 1000,
            FOOD_CHAIN | SINISTER_SEEDS => 900,
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        // Never for a Plant that does more where it is.
        (t.ctx.canonical(choice.code()?) == FALLEN_ANGEL && !t.ctx.effects_drained()).then_some(false)
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        self.wanted.set(None);
        if ctx.effects_drained() {
            return None;
        }
        if let Some(i) = t.activate_from(DOMINO_EFFECT, Location::Hand) {
            return t.pick(i);
        }
        // Early, so that what lies there can be used.
        if let Some(i) = t.activate(FOOLISH_BURIAL) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(SPLENDID_ROSE, Location::MonsterZone) {
            if let Some(target) = unbeaten(&ctx).filter(|_| before_battle(t)) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        if let Some(i) = t.activate_from(ARCANE_ARCHER, Location::MonsterZone) {
            let target = ctx.spell_traps(ctx.opp).into_iter().filter(|c| ctx.reaches(c, ARCANE_ARCHER, true, true)).max_by_key(|c| ctx.threat(c));
            if let (Some(target), Some((paid, _))) = (target, cheapest(&ctx, None)) {
                return t.pick_targeting(i, vec![paid.at, target.at]);
            }
        }
        if let Some(i) = t.activate_from(EVIL_THORN, Location::MonsterZone) {
            return t.pick(i);
        }
        // The great turn: Plants for them, Rose Tentacles for us.
        if let (Some(i), Some(paid)) = (t.activate(BAMBOO_SCRAP), self.scrap(t)) {
            return t.pick_targeting(i, vec![paid]);
        }
        if let Some(i) = t.activate_from(IVY_SHACKLES, Location::SpellTrapZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(FOREST, Location::Hand) {
            return t.pick(i);
        }
        if let (Some(i), Some(wearer)) = (t.activate(THORN_OF_MALICE), self.thorn(t)) {
            return t.pick_targeting(i, vec![wearer]);
        }
        if let Some(plan) = self.plan(t) {
            if let Some(i) = staples::clear_backrow(self, t) {
                return Some(i);
            }
            match plan.next() {
                Some((i, target)) => {
                    if t.choice(i).code().map(|c| ctx.canonical(c)) == Some(LONEFIRE) && t.choice(i).kind == ChoiceKind::Activate {
                        self.wanted.set(plan.of.iter().find(|b| b.by.map(|b| b.0) == Some(i)).map(|b| b.code));
                        let paid = cheapest(&ctx, None).map(|c| c.0.at);
                        return t.pick_targeting(i, paid.into_iter().collect());
                    }
                    return t.pick_targeting(i, target.into_iter().collect());
                }
                None if attack_first(t, plan.code, &plan.of) => {}
                None => {
                    if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(plan.code), Some(Location::Extra)) {
                        return t.pick(i);
                    }
                }
            }
        }
        if let Some(i) = t.activate_from(LONEFIRE, Location::MonsterZone) {
            let paid = cheapest(&ctx, None).map(|c| c.0.at);
            return t.pick_targeting(i, paid.into_iter().collect());
        }
        // The Plant of the hand comes down again, or waits there for the next turn.
        if let (Some(i), Some(back)) = (t.find(ChoiceKind::SpecialSummon, Some(FALLEN_ANGEL), Some(Location::Hand)), self.back(t)) {
            return t.pick_targeting(i, vec![back]);
        }
        // A Token becomes Lonefire, Lonefire becomes Tytannial.
        if let Some(i) = t.activate(SOLAR_NUTRIENT) {
            let paid = plants(&ctx).into_iter().filter(|c| c.level <= 2).min_by(|a, b| price(&ctx, a).total_cmp(&price(&ctx, b)));
            if let Some(paid) = paid {
                return t.pick_targeting(i, vec![paid.at]);
            }
        }
        if let (Some(i), Some(best)) = (t.activate(FERTILIZER), best_raised(&ctx)) {
            let on_field = t.choice(i).at().is_some_and(|a| a.location == Location::SpellTrapZone);
            let big = ctx.view_data(best).attack >= 2200;
            if big || !t.has(ChoiceKind::NormalSummon) || !on_field && ctx.hand().iter().all(|c| !ctx.view_data(c).is_monster()) {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        if let Some(i) = t.activate_from(DES_DENDLE, Location::MonsterZone) {
            return t.pick(i);
        }
        if let (Some(i), Some(best)) = (t.activate(WONDER_CLOVER), self.clover(t)) {
            return t.pick_targeting(i, vec![best]);
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let face_up = choice.kind == ChoiceKind::NormalSummon;
        if !plant(&ctx, code) && !matches!(code, ARCANE_ARCHER | ROSE_KNIGHT | VIOLET_WITCH) {
            return None;
        }
        let company = plants(&ctx).len();
        let body = |more: i32, falls: f64| stands(t, code, face_up, more, falls);
        let tribute = |count: usize| {
            let mut prices: Vec<f64> = ctx.monsters(ctx.me).into_iter().map(|c| price(&ctx, c)).collect();
            prices.sort_by(f64::total_cmp);
            (prices.len() >= count).then(|| prices.iter().take(count).sum::<f64>())
        };
        let earthen = earthen(&ctx);
        // The plan summons a Tuner when it pays; else the general rule knows best.
        if matches!(code, ROSEWHIP | NETTLES | GLOW_UP_BULB | SPORE) {
            return None;
        }
        Some(match code {
            LONEFIRE if face_up => {
                if ctx.effects_drained() || ctx.wasted(LONEFIRE) {
                    Some(body(0, 0.0))
                } else if !earthen && seen(&ctx, TYTANNIAL) == 0 {
                    Some(4000.0)
                } else {
                    Some(1700.0 + if cheapest(&ctx, None).is_some_and(|c| c.1 < 200.0) { 1200.0 } else { 0.0 })
                }
            }
            LONEFIRE => Some(300.0),
            DANDYLION => if face_up { Some(200.0) } else { Some(body(0, 1100.0)) },
            DARK_VERGER => if face_up { None } else { Some(body(0, if earthen { 700.0 } else { 300.0 })) },
            CHERRY_INMATO => if face_up { None } else { Some(body(0, if seen(&ctx, INMATO) < 2 { 1300.0 } else { 0.0 })) },
            ROSE_KNIGHT => {
                let partner = ctx.hand().into_iter().filter(|c| c.code.is_some_and(|k| plant(&ctx, k) && ctx.data(k).level <= 4)).map(|c| match ctx.canonical(c.code.unwrap_or(0)) {
                    EVIL_THORN => 1500.0,
                    LONEFIRE => 3200.0,
                    DANDYLION => 600.0,
                    k => ctx.view_data(c).attack as f64 + if k == BOTANICAL_LION { 300.0 } else { 0.0 },
                });
                let best = partner.max_by(f64::total_cmp);
                if face_up { best.map(|b| 1100.0 + b) } else { Some(300.0) }
            }
            ARCANE_ARCHER => {
                let arrows = plants(&ctx).into_iter().filter(|c| price(&ctx, c) < 500.0).count().min(ctx.spell_traps(ctx.opp).len()) as f64;
                if face_up { (company > 0).then_some(1500.0 + 700.0 * arrows) } else { Some(body(0, 0.0)) }
            }
            EVIL_THORN => if face_up { (up(&ctx, ROSE_KNIGHT).is_some() || up(&ctx, ARCANE_ARCHER).is_some()).then_some(1400.0) } else { Some(150.0) },
            VAMPIRIC_ORCHIS if face_up => Some(body(0, 0.0) + if ctx.in_hand(DES_DENDLE) && ctx.free_monster_zones(ctx.me) > 1 { 1600.0 } else { 0.0 }),
            DES_DENDLE => if face_up { None } else { Some(body(0, 0.0) - if ctx.in_hand(VAMPIRIC_ORCHIS) { 900.0 } else { 0.0 }) },
            GRAVIROSE => {
                let shows = ctx.hand().iter().filter(|c| c.code.is_some_and(|k| plant(&ctx, k))).count() >= 2;
                if face_up { Some(body(0, 0.0) + if shows { 700.0 } else { -900.0 }) } else { Some(500.0) }
            }
            BOTANICAL_LION => Some(body(if face_up { 300 * (company as i32 + 1) } else { 0 }, 0.0)),
            VIOLET_WITCH => Some(if face_up { body(0, 900.0) - 200.0 } else { body(0, 1300.0) }),
            LORD_POISON => {
                let back = ctx.graveyard(ctx.me).into_iter().filter(|c| c.code.is_some_and(|k| plant(&ctx, k)) && !ctx.is(c, LORD_POISON)).map(|c| ctx.view_data(c).attack).max().unwrap_or(0);
                Some(body(0, back as f64 * 0.6))
            }
            HORSEYTAIL | WALL_OF_IVY => if face_up { None } else { Some(body(0, 300.0) + if ctx.in_hand(ROSE_TENTACLES) { 300.0 } else { 0.0 }) },
            FALLEN_ANGEL => tribute(2).filter(|cost| face_up && *cost < 700.0).map(|_| 1600.0),
            QUEEN_ANGEL => tribute(1).filter(|_| face_up && !plants(&ctx).is_empty()).map(|cost| body(0, 0.0) + 900.0 - cost).filter(|w| *w >= 1600.0),
            ROSE_TENTACLES => {
                let theirs = ctx.monsters(ctx.opp);
                let shackled = laid(&ctx, IVY_SHACKLES);
                let more = theirs.iter().filter(|c| c.position.face_up && (shackled || ctx.view_data(c).race & races::PLANT != 0)).count() as f64;
                tribute(1).filter(|_| face_up).map(|cost| body(if ctx.in_hand(THORN_OF_MALICE) { 600 } else { 0 }, 0.0) + 900.0 * more + 300.0 - cost).filter(|w| *w >= 1300.0)
            }
            TYTANNIAL => tribute(2).filter(|_| face_up).map(|cost| body(0, 0.0) + 900.0 - cost).filter(|w| *w >= 2000.0),
            REGENERATING_ROSE => tribute(2).filter(|cost| !face_up && *cost < 200.0).map(|_| 900.0),
            _ => Some(body(0, 0.0)),
        })
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let here: Vec<Body> = bodies(t).into_iter().filter(|b| b.by.is_none()).collect();
        let fits = |c: u32, tuner: u32, others: &[u32]| asks(&ctx, c, tuner, others) && (c != QUEEN_OF_THORNS || others.iter().all(|k| plant(&ctx, *k)));
        let found = tuned(&ctx, &here, &|c| if c == code { self.worth(&ctx, c) } else { -90_000.0 }, &fits)?;
        Some((found.gain >= 700.0 && !attack_first(t, code, &found.of)).then_some(found.gain + 3000.0))
    }

    fn brings(&self, _: &Ctx, code: u32) -> bool {
        matches!(code, LONEFIRE | ROSE_KNIGHT)
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // With Thorn of Malice a wall is as good as a direct attack.
        let armed = ctx.is(attacker, ROSE_TENTACLES) && ctx.spell_traps(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, THORN_OF_MALICE));
        (armed && attacker.attack >= ctx.battle_stat(target) + 1000).then_some(Outcome::Win { trick: false })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let shown = t.view(choice).is_some_and(|c| c.position.face_up);
        let attack = ctx.incoming_attack();
        let hurts = attack.is_some_and(|(a, target)| ctx.attack_hurts(a, target));
        Some(match code {
            DARK_VERGER | DANDYLION | VAMPIRIC_ORCHIS | ROSE_KNIGHT | CHERRY_INMATO | LORD_POISON | VIOLET_WITCH | REGENERATING_ROSE | GRAVIROSE | HORSEYTAIL | QUEEN_ANGEL => Response::new(122.0),
            SINISTER_SEEDS => Response::new(72.0),
            INMATO => Response::new(84.0),
            GLOW_UP_BULB | SPORE | LONEFIRE | ARCANE_ARCHER | EVIL_THORN | DES_DENDLE | FERTILIZER | BAMBOO_SCRAP => Response::no(),
            // A Tribute each turn for 1000 Life Points.
            SAMSARA_LOTUS => {
                let wanted = [FALLEN_ANGEL, QUEEN_ANGEL].iter().any(|k| ctx.in_hand(*k)) && ctx.my_lp() >= 3000;
                if wanted { Response::new(60.0) } else { Response::no() }
            }
            REVIVAL_ROSE | SEED_OF_FLAME | ROSE_FAIRY => Response::new(110.0),
            // Another Plant for whatever is aimed at the field.
            TYTANNIAL => {
                let link = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp)?;
                let ours = link.targets.iter().filter(|a| a.controller == ctx.me).filter_map(|a| ctx.card(*a)).map(|c| if c.position.face_up && c.at.location == Location::MonsterZone { price(&ctx, c).max(600.0) } else { 700.0 }).fold(0.0, f64::max);
                let paid = cheapest(&ctx, Some(at)).filter(|c| c.1 < ours);
                match paid {
                    Some((paid, _)) => Response::targeting(97.0, vec![paid.at]),
                    None => Response::no(),
                }
            }
            DOMINO_EFFECT => {
                let target = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, DOMINO_EFFECT, true, true)).max_by_key(|c| ctx.threat(c));
                let paid = ctx.monsters(ctx.me).into_iter().min_by(|a, b| price(&ctx, a).total_cmp(&price(&ctx, b)));
                match (target, paid) {
                    (Some(target), Some(paid)) if ctx.threat(target) as f64 > price(&ctx, paid) + 500.0 => Response::targeting(80.0, vec![paid.at, target.at]),
                    _ => Response::no(),
                }
            }
            SPLENDID_ROSE => {
                // Once more at half her ATK, where nothing beats that.
                let attack = up(&ctx, SPLENDID_ROSE).map_or(0, |c| c.attack);
                let theirs = ctx.monsters(ctx.opp);
                if theirs.is_empty() || theirs.iter().any(|c| ctx.battle_stat(c) < attack / 2) && ctx.opp_best_attack() < attack { Response::new(60.0) } else { Response::no() }
            }
            SCRUBBED_RAID => {
                let paid = ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me)).filter(|c| c.at != at && Some(c.at) != attack.and_then(|a| a.1).map(|c| c.at)).map(|c| self.scrapped(&ctx, c)).min_by(f64::total_cmp);
                if hurts && paid.is_some_and(|p| p < 500.0) { Response::new(if shown { 70.0 } else { 66.0 }) } else { Response::no() }
            }
            FOOD_CHAIN => {
                let (Some(a), Some(b)) = (ctx.battle_attacker(), ctx.battle_target()) else { return Some(Response::no()) };
                let (ours, other) = if a.at.controller == ctx.me { (a, b) } else { (b, a) };
                let turns = ours.position.face_up && ours.position.attack && ctx.view_data(ours).race & races::PLANT != 0 && (ctx.battle_stat(other) - 500..=ctx.battle_stat(other)).contains(&ours.attack) && other.position.face_up;
                if turns { Response::targeting(74.0, vec![ours.at]) } else { Response::no() }
            }
            NETTLES => match aimed(&ctx) {
                _ if cheapest(&ctx, Some(at)).is_some_and(|c| c.1 < 300.0) => Response::new(80.0),
                _ => Response::no(),
            },
            WONDER_CLOVER | IVY_SHACKLES => Response::no(),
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
        Some(match t.decision.hint {
            Hint::SpecialSummon if place == Location::Deck && source == Some(CHERRY_INMATO) => 1000.0,
            Hint::SpecialSummon if place == Location::Hand && source == Some(ROSE_KNIGHT) => match code {
                _ if self.plan(t).is_some_and(|p| p.of.iter().any(|b| b.code == code)) => 6000.0,
                LONEFIRE => 4000.0,
                BOTANICAL_LION => 2200.0,
                EVIL_THORN => 1500.0,
                _ => ctx.data(code).attack as f64,
            },
            Hint::SpecialSummon if place == Location::Deck || place == Location::Hand => self.fetch(t, code),
            Hint::SpecialSummon if place == Location::Graveyard => ctx.data(code).attack as f64 + if code == DANDYLION { 200.0 } else { 0.0 },
            Hint::AddToHand => match code {
                LONEFIRE if !ctx.in_hand(LONEFIRE) => if seen(&ctx, TYTANNIAL) == 0 { 6000.0 } else { 3500.0 },
                // A Tribute first.
                ROSE_TENTACLES | QUEEN_ANGEL if !ctx.in_hand(ROSE_TENTACLES) && !ctx.in_hand(QUEEN_ANGEL) => if ctx.monsters(ctx.me).is_empty() { 1200.0 } else { 4500.0 },
                ROSE_FAIRY => 3000.0,
                DANDYLION => 1650.0,
                BOTANICAL_LION => 2500.0,
                _ => ctx.data(code).attack as f64,
            },
            Hint::ToGraveyard if place == Location::Deck => self.grave.score(t, member, &|code, copies| match code {
                DARK_VERGER if lies(&ctx, DARK_VERGER) + copies < 2 => 5000.0,
                DANDYLION => 4500.0,
                DARK_VERGER => 4200.0,
                GLOW_UP_BULB => 4000.0,
                SPORE => 3000.0,
                TYTANNIAL if ctx.in_hand(staples::MONSTER_REBORN) || ctx.in_hand(FERTILIZER) => 5500.0,
                _ => 500.0 - ctx.data(code).attack as f64 * 0.1,
            }),
            Hint::Discard | Hint::ToGraveyard if place == Location::Hand => self.throwaway(&ctx, code),
            Hint::ReturnToHand if place == Location::MonsterZone => 3000.0 - price(&ctx, view?),
            Hint::Tribute | Hint::Release => 2000.0 - price(&ctx, view?),
            Hint::ToGraveyard => 2000.0 - self.scrapped(&ctx, view?),
            Hint::SynchroMaterial => 3000.0 - price(&ctx, view?),
            Hint::Banish if place == Location::Graveyard => match code {
                DARK_VERGER | TYTANNIAL | GLOW_UP_BULB => 0.0,
                _ => 1000.0,
            },
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let subject = t.decision.subject.map(|c| t.ctx.canonical(c))?;
        matches!(subject, REVIVAL_ROSE | SEED_OF_FLAME | ROSE_FAIRY | DARK_VERGER | VAMPIRIC_ORCHIS | ROSE_KNIGHT | CHERRY_INMATO | LORD_POISON | VIOLET_WITCH | REGENERATING_ROSE | GRAVIROSE | EVIL_THORN | INMATO).then_some(true)
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        t.memory.last_activated.map(|c| t.ctx.canonical(c)).is_some_and(|c| matches!(c, CHERRY_INMATO | EVIL_THORN))
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let prey = |attack: i32| before_battle(t) && (ctx.monsters(ctx.opp).is_empty() || ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) < attack));
        Some(match ctx.canonical(code) {
            DES_DENDLE | DARK_VERGER | DANDYLION | GLOW_UP_BULB | SPORE | EVIL_THORN | LONEFIRE => Position::FACE_UP_DEFENSE,
            BOTANICAL_LION if !prey(1600 + 300 * (plants(&ctx).len() as i32 + 1)) => Position::FACE_UP_DEFENSE,
            _ => return None,
        })
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        match t.ctx.canonical(code) {
            BAMBOO_SCRAP | IVY_SHACKLES | SCRUBBED_RAID | SINISTER_SEEDS | FOOD_CHAIN => Some(true),
            FERTILIZER | SOLAR_NUTRIENT | WONDER_CLOVER | DOMINO_EFFECT | THORN_OF_MALICE => Some(false),
            _ => None,
        }
    }
}

impl Pilot {
    /// What it costs to send this card of our field to the Graveyard.
    fn scrapped(&self, ctx: &Ctx, card: &CardView) -> f64 {
        if card.at.location == Location::MonsterZone {
            return price(ctx, card);
        }
        let code = ctx.canonical(card.code.unwrap_or(0));
        let done = card.position.face_up && matches!(code, FERTILIZER | DOMINO_EFFECT | IVY_SHACKLES);
        if done { 250.0 } else { value(self, ctx, Some(code), None) as f64 * 0.6 }
    }
}

fn laid(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}
