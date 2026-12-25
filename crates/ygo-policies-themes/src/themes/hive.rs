//! Hive: Insects, whose fall is worth a card each.
//!
//! Verdant Sanctuary lies before anything falls; Howling Insect, Gokipon and Danipon fall for the next. Two Insects in the
//! Graveyard are Doom Dozer, one is Aztekipede or Lair Wire: they come as soon as they can. Pinch Hopper waits for a battle he
//! loses, with something big in the hand; Insect Imitation makes a used Level 3 a Chainsaw Insect and a used Level 4 a
//! Grasschopper. Worm Tokens are Tributes, and with Bee List Soldier two cards. The deck eaters stay at home: Paralyzing Chain
//! first, the flips again and again, a swarm of Scarabs that destroys a monster each turn and hides. The spiders tune a DARK
//! Tuner with a Level 4 Insect for Underground Arachnid, who takes a monster each turn.
use ygo_policies::agent::{value, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use crate::common::battle::before_battle;
use crate::common::cards::ARMORY_ARM;
use crate::common::field::aimed;
use crate::common::tuning::{asks, attack_first, bodies, tuned, Body, Tuned};
use crate::common::worth::{boss, spent, stands};

const ANTEATER: u32 = 13250922;
const AZTEKIPEDE: u32 = 75081613;
const BEE: u32 = 1474910;
const BOMBARDMENT_BEETLE: u32 = 57409948;
const BRAIN_CRUSHER: u32 = 81919143;
const CHAINSAW: u32 = 77252217;
const COCKROACH_KNIGHT: u32 = 33413638;
const CROSS_SWORD: u32 = 74976215;
const DANIPON: u32 = 48588176;
const DARK_RESONATOR: u32 = 97021916;
const DARK_SPIDER: u32 = 81759748;
const DESERT_PROTECTOR: u32 = 38981606;
const DOOM_DOZER: u32 = 76039636;
const GOKIPON: u32 = 14472500;
const GRASSCHOPPER: u32 = 95166228;
const POSEIDON_BEETLE: u32 = 75292259;
const GROUND_SPIDER: u32 = 17243896;
const HOWLING: u32 = 93107608;
const INFERNITY_BEETLE: u32 = 49080532;
const INFORMER: u32 = 4941482;
const INSECT_KNIGHT: u32 = 35052053;
const INSECT_QUEEN: u32 = 91512835;
const MORPHING_JAR: u32 = 33508719;
const MOTHER_SPIDER: u32 = 17021204;
const NEEDLE_WORM: u32 = 81843628;
const PINCH_HOPPER: u32 = 26185991;
const RELINQUISHED: u32 = 54248491;
const SHIELD_WORM: u32 = 15939448;
const SCARABS: u32 = 15383415;
const WARM_WORM: u32 = 16751086;
const DARK_DIVINER: u32 = 31919988;
const ARACHNID: u32 = 63465535;

const ECLIPSE: u32 = 35480699;
const TAIYOU: u32 = 38699854;
const CREATURE_SWAP: u32 = 31036355;
const FOOLISH_BURIAL: u32 = 81439173;
const SERVANT: u32 = 16762927;
const IMITATION: u32 = 96965364;
const ONE_FOR_ONE: u32 = 2295440;
const PARALYZING_CHAIN: u32 = 79707116;
const SPIDERS_LAIR: u32 = 26640671;
const SANCTUARY: u32 = 80402389;
const WORM_BAIT: u32 = 43140791;
const ASSAULT_ON_GHQ: u32 = 62633180;
const LAIR_WIRE: u32 = 81128478;
const SPIDER_EGG: u32 = 56051648;
const TRAGEDY: u32 = 35686187;
const ETAQUA: u32 = 59744639;
const RAIGEKI_BREAK: u32 = 4178474;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn insect(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).race & races::INSECT != 0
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

fn up<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, code))
}

/// Insects of our Graveyard.
fn fallen(ctx: &Ctx) -> usize {
    ctx.graveyard(ctx.me).iter().filter(|c| c.code.is_some_and(|k| insect(ctx, k))).count()
}

fn insects(ctx: &Ctx) -> usize {
    ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && ctx.view_data(c).race & races::INSECT != 0).count()
}

/// What our monster costs when it is used up.
fn price(ctx: &Ctx, card: &CardView) -> f64 {
    let code = ctx.canonical(card.code.unwrap_or(0));
    match code {
        DOOM_DOZER | ARACHNID | BRAIN_CRUSHER | GRASSCHOPPER | POSEIDON_BEETLE => 3000.0,
        // They do more where they are, or by another way out.
        SCARABS | NEEDLE_WORM | MORPHING_JAR if !card.position.face_up => 1500.0,
        SCARABS | GROUND_SPIDER => 1300.0,
        PINCH_HOPPER if big(ctx).is_some() => 1200.0,
        BEE | NEEDLE_WORM | DARK_SPIDER => 200.0,
        _ if ctx.data(code).level == 1 => 60.0,
        _ if !card.position.face_up => 700.0,
        _ => spent(ctx, card) + 150.0,
    }
}

/// The biggest Insect of the hand Pinch Hopper can bring.
fn big(ctx: &Ctx) -> Option<i32> {
    ctx.hand().into_iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).filter(|c| insect(ctx, *c) && !matches!(*c, DOOM_DOZER | AZTEKIPEDE | ANTEATER | INSECT_QUEEN)).map(|c| ctx.data(c).attack).max().filter(|a| *a >= 1800)
}

/// Something for two Tributes, or a use for a body of nothing.
fn wants_bodies(ctx: &Ctx, summon: bool) -> bool {
    let great = [BRAIN_CRUSHER, POSEIDON_BEETLE].iter().any(|k| ctx.in_hand(*k)) && summon;
    let bee = ctx.in_hand(BEE) && summon || up(ctx, BEE).is_some();
    great || bee || ctx.in_hand(CREATURE_SWAP) && ctx.monsters(ctx.opp).iter().any(|c| c.attack >= 1700)
}

impl Pilot {
    fn worth(&self, ctx: &Ctx, code: u32) -> f64 {
        let prey = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, ARACHNID, true, false)).map(|c| ctx.threat(c)).max().unwrap_or(0) as f64;
        boss(ctx, code)
            + match code {
                ARACHNID => 700.0 + prey * 0.6,
                DARK_DIVINER => 900.0,
                ARMORY_ARM => -900.0,
                _ => 0.0,
            }
    }

    fn fits(&self, ctx: &Ctx, code: u32, tuner: u32, others: &[u32]) -> bool {
        match code {
            ARACHNID | DARK_DIVINER => ctx.data(tuner).attribute & attributes::DARK != 0 && others.len() == 1 && insect(ctx, others[0]),
            _ => asks(ctx, code, tuner, others),
        }
    }

    /// The Synchro Monster of this turn, the Normal Summon counted.
    fn plan(&self, t: &Turn) -> Option<Tuned> {
        let ctx = t.ctx;
        let mut free = bodies(t);
        for body in &mut free {
            if let Some(card) = ctx.monsters(ctx.me).into_iter().find(|c| c.code.map(|k| ctx.canonical(k)) == Some(body.code)) {
                body.price = price(&ctx, card).min(1200.0);
            }
        }
        let worth = |code: u32| self.worth(&ctx, code);
        let fits = |code: u32, tuner: u32, others: &[u32]| self.fits(&ctx, code, tuner, others);
        let mut best = tuned(&ctx, &free, &worth, &fits);
        for (i, choice) in t.choices().filter(|(i, c)| c.kind == ChoiceKind::NormalSummon && t.fresh(*i)) {
            let Some(code) = choice.code().map(|c| ctx.canonical(c)).filter(|c| ctx.data(*c).tributes() == 0) else { continue };
            let mut with = free.clone();
            with.push(Body { code, level: ctx.data(code).level, price: ctx.data(code).attack as f64 * 0.4 + 200.0, by: Some((i, None)) });
            let found = tuned(&ctx, &with, &worth, &fits).filter(|f| f.of.iter().any(|b| b.by.map(|b| b.0) == Some(i)));
            if let Some(found) = found {
                if best.as_ref().is_none_or(|b| found.gain > b.gain) {
                    best = Some(found);
                }
            }
        }
        best.filter(|b| b.gain >= 700.0)
    }

    /// What a search or a revival should bring.
    fn need(&self, t: &Turn, code: u32, to_field: bool) -> f64 {
        let ctx = t.ctx;
        let threat = ctx.opp_best_attack();
        let data = ctx.data(code);
        let tuner = [INFERNITY_BEETLE, DARK_RESONATOR].iter().any(|k| ctx.in_hand(*k) || up(&ctx, *k).is_some());
        if to_field {
            // A body that comes in their Battle Phase or ours.
            let mine = ctx.my_turn();
            return match code {
                SHIELD_WORM => if data.defense >= threat { 3200.0 } else { 2300.0 },
                WARM_WORM => 2500.0,
                GROUND_SPIDER => 2900.0,
                INFORMER => if threat <= 1800 { 2800.0 } else { 1500.0 },
                INFERNITY_BEETLE => if ctx.monsters(ctx.me).iter().any(|c| ctx.view_data(c).level == 4 && ctx.view_data(c).race & races::INSECT != 0) { 3300.0 } else { 1900.0 },
                PINCH_HOPPER => if big(&ctx).is_some() { 3500.0 } else { 1000.0 },
                // Another fall, another Insect for the Graveyard.
                HOWLING => if mine { 2000.0 } else { 2600.0 },
                GOKIPON => if threat > 0 { 2400.0 } else { 1200.0 },
                DANIPON => if threat > 0 { 2700.0 } else { 1200.0 },
                NEEDLE_WORM | MORPHING_JAR | BEE => 500.0,
                _ => data.attack as f64,
            };
        }
        let base = match code {
            DOOM_DOZER => if fallen(&ctx) >= 1 { 5200.0 } else { 3000.0 },
            AZTEKIPEDE => if fallen(&ctx) >= 1 { 3900.0 } else { 2800.0 },
            CHAINSAW => 4400.0,
            GRASSCHOPPER | BRAIN_CRUSHER => if ctx.in_hand(PINCH_HOPPER) || up(&ctx, PINCH_HOPPER).is_some() { 4500.0 } else { 1500.0 },
            PINCH_HOPPER => if big(&ctx).is_some() { 4300.0 } else { 2000.0 },
            SCARABS => 4200.0,
            NEEDLE_WORM => 4000.0,
            SHIELD_WORM => 3400.0,
            WARM_WORM => 3000.0,
            MOTHER_SPIDER => 3000.0,
            INFERNITY_BEETLE => if ctx.monsters(ctx.me).iter().any(|c| ctx.view_data(c).level == 4) { 4600.0 } else { 3000.0 },
            GROUND_SPIDER | INFORMER => if tuner { 4000.0 } else { 3100.0 },
            HOWLING => 2900.0,
            BEE => if insects(&ctx) > 0 { 2700.0 } else { 1000.0 },
            _ => data.attack as f64 + 1000.0,
        };
        base - 900.0 * held(&ctx, code) as f64
    }

    /// How gladly a card of the hand is thrown away.
    fn throwaway(&self, ctx: &Ctx, code: u32) -> f64 {
        let feeds = insect(ctx, code) && fallen(ctx) < 3 && (ctx.in_hand(DOOM_DOZER) || ctx.in_hand(AZTEKIPEDE) || waits(ctx, LAIR_WIRE));
        -(value(self, ctx, Some(code), None) as f64)
            + if feeds { 700.0 } else { 0.0 }
            + match code {
                COCKROACH_KNIGHT => 1500.0,
                INSECT_QUEEN | ANTEATER => 1200.0,
                SANCTUARY | SPIDERS_LAIR if laid(ctx, code) => 900.0,
                _ if ctx.data(code).tributes() == 2 && !ctx.in_hand(PINCH_HOPPER) && !ctx.in_hand(WORM_BAIT) => 900.0,
                _ => 0.0,
            }
    }

    /// What Insect Imitation makes of what stands there: the Tribute and the gain.
    fn imitation<'a>(&self, ctx: &Ctx<'a>) -> Option<(&'a CardView, f64)> {
        let made = |level: u32| match level {
            2 => 1200.0,
            3 => 2600.0,
            4 => 2650.0,
            6 => 2700.0,
            _ => 0.0,
        };
        ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).map(|c| (c, made(c.level) - price(ctx, c))).max_by(|a, b| a.1.total_cmp(&b.1))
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
        let summon = t.has(ChoiceKind::NormalSummon) || t.has(ChoiceKind::SetMonster);
        match code {
            SPIDERS_LAIR if in_hand => laid(&ctx, code),
            SPIDERS_LAIR => insects(&ctx) == 0,
            WORM_BAIT => !wants_bodies(&ctx, summon) || ctx.free_monster_zones(ctx.me) < 2,
            IMITATION => self.imitation(&ctx).is_none_or(|(_, gain)| gain < 1000.0),
            BEE => {
                let other = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && !ctx.is(c, BEE) && ctx.view_data(c).race & races::INSECT != 0).map(|c| price(&ctx, c)).min_by(f64::total_cmp);
                other.is_none_or(|p| p > 900.0 || before_battle(t) && p > 200.0)
            }
            TAIYOU => {
                let hidden = |k: u32| ctx.monsters(ctx.me).into_iter().any(|c| !c.position.face_up && ctx.is(c, k) && t.find_where(|x| x.kind == ChoiceKind::ChangePosition && x.at() == Some(c.at)).is_none());
                !(hidden(NEEDLE_WORM) || hidden(MORPHING_JAR) && ctx.hand().len() <= 3)
            }
            ECLIPSE => ctx.my_turn(),
            SCARABS => false,
            FOOLISH_BURIAL => !(ctx.in_hand(DOOM_DOZER) && fallen(&ctx) < 2 || ctx.in_hand(AZTEKIPEDE) && fallen(&ctx) == 0 || waits(&ctx, LAIR_WIRE) && fallen(&ctx) == 0),
            ONE_FOR_ONE => !ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).race & races::INSECT != 0 && price(&ctx, c) < 900.0),
            ASSAULT_ON_GHQ if ctx.my_turn() && ctx.obs.chain.is_empty() => {
                let taken = up(&ctx, INFORMER).is_some() && ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && !c.position.attack && ctx.threat(c) >= 1500);
                !(taken || up(&ctx, WARM_WORM).is_some())
            }
            RELINQUISHED => ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && !c.position.attack).map(|c| ctx.sweep_worth(c)).sum::<i32>() < 1500,
            DARK_SPIDER | INFERNITY_BEETLE if code == DARK_SPIDER => true,
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            DOOM_DOZER => if up(ctx, DOOM_DOZER).is_some() { 3400 } else { 2400 },
            AZTEKIPEDE => 1900,
            CHAINSAW => 2300,
            GRASSCHOPPER | BRAIN_CRUSHER | POSEIDON_BEETLE if up(ctx, code).is_none() => 1500,
            INSECT_QUEEN if up(ctx, code).is_none() => 700,
            PINCH_HOPPER => 1700,
            HOWLING => 1500,
            GOKIPON | DANIPON => 1300,
            SCARABS => 2100,
            NEEDLE_WORM => 1900,
            SHIELD_WORM | WARM_WORM => 1500,
            MORPHING_JAR => 1500,
            GROUND_SPIDER | INFORMER => 1500,
            INFERNITY_BEETLE => 1800,
            MOTHER_SPIDER => if up(ctx, MOTHER_SPIDER).is_some() { 2300 } else { 1600 },
            ARACHNID => 3500,
            SANCTUARY => if laid(ctx, SANCTUARY) { 900 } else { 1700 },
            PARALYZING_CHAIN => 1900,
            SERVANT => 1100,
            SPIDERS_LAIR => 700,
            IMITATION => 1600,
            WORM_BAIT => 1200,
            LAIR_WIRE => 1700,
            TRAGEDY => 1700,
            ASSAULT_ON_GHQ => 1100,
            ECLIPSE => 1500,
            TAIYOU => 700,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [SANCTUARY, PARALYZING_CHAIN, SERVANT, SPIDERS_LAIR] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        if ctx.effects_drained() {
            return t.find(ChoiceKind::SpecialSummon, Some(DOOM_DOZER), Some(Location::Hand)).or_else(|| t.find(ChoiceKind::SpecialSummon, Some(AZTEKIPEDE), Some(Location::Hand))).and_then(|i| t.pick(i));
        }
        // The flips: Scarabs for a monster, the worms for their Deck.
        let hostile = ctx.monsters(ctx.opp);
        let flips = |code: u32| t.find_where(|c| c.kind == ChoiceKind::ChangePosition && t.view(c).is_some_and(|v| !v.position.face_up && ctx.is(v, code)));
        if let Some(i) = flips(SCARABS).filter(|_| hostile.iter().any(|c| ctx.targetable(c, true))) {
            return t.pick(i);
        }
        if let Some(i) = flips(NEEDLE_WORM) {
            return t.pick(i);
        }
        if let Some(i) = flips(MORPHING_JAR).filter(|_| ctx.hand().len() <= 2) {
            return t.pick(i);
        }
        if let Some(i) = flips(BOMBARDMENT_BEETLE).filter(|_| hostile.iter().any(|c| !c.position.face_up)) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(TAIYOU) {
            let worm = ctx.monsters(ctx.me).into_iter().find(|c| !c.position.face_up && (ctx.is(c, NEEDLE_WORM) || ctx.is(c, MORPHING_JAR)));
            if let Some(worm) = worm {
                return t.pick_targeting(i, vec![worm.at]);
            }
        }
        if let Some(i) = t.activate_from(ARACHNID, Location::MonsterZone) {
            let target = hostile.iter().filter(|c| c.position.face_up && ctx.reaches(c, ARACHNID, true, false)).max_by_key(|c| ctx.threat(c));
            if let Some(target) = target {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(MOTHER_SPIDER), Some(Location::Hand)) {
            return t.pick(i);
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(DOOM_DOZER), Some(Location::Hand)) {
            return t.pick(i);
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(AZTEKIPEDE), Some(Location::Hand)) {
            // Doom Dozer first, if one more fall is all he lacks.
            if !(ctx.in_hand(DOOM_DOZER) && fallen(&ctx) == 1 && !ctx.monsters(ctx.me).is_empty()) {
                return t.pick(i);
            }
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
        if let (Some(i), Some((paid, _))) = (t.activate(IMITATION), self.imitation(&ctx)) {
            return t.pick_targeting(i, vec![paid.at]);
        }
        for code in [WORM_BAIT, FOOLISH_BURIAL, ONE_FOR_ONE] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(INFERNITY_BEETLE, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(BEE, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(RELINQUISHED, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(SPIDERS_LAIR, Location::SpellTrapZone) {
            let host = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).race & races::INSECT != 0).max_by_key(|c| c.attack.max(c.defense));
            if let Some(host) = host {
                return t.pick_targeting(i, vec![host.at]);
            }
        }
        if let Some(i) = t.activate_from(ANTEATER, Location::MonsterZone) {
            let target = ctx.spell_traps(ctx.opp).into_iter().filter(|c| ctx.reaches(c, ANTEATER, true, true)).max_by_key(|c| ctx.threat(c));
            if let Some(target) = target.filter(|_| !before_battle(t) || !hostile.is_empty() && hostile.iter().all(|c| ctx.battle_stat(c) >= 2000)) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        if let Some(i) = t.activate(ASSAULT_ON_GHQ) {
            if let Some(paid) = up(&ctx, INFORMER).filter(|_| hostile.iter().any(|c| c.position.face_up && !c.position.attack)).or(up(&ctx, WARM_WORM)) {
                return t.pick_targeting(i, vec![paid.at]);
            }
        }
        // She has done her work this turn: under the ground again.
        if let Some(i) = t.activate_from(SCARABS, Location::MonsterZone) {
            return t.pick(i);
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let face_up = choice.kind == ChoiceKind::NormalSummon;
        if !insect(&ctx, code) && !matches!(code, MORPHING_JAR | DARK_RESONATOR) {
            return None;
        }
        if matches!(code, DOOM_DOZER | AZTEKIPEDE | ANTEATER) {
            return Some(None);
        }
        let body = |falls: f64| stands(t, code, face_up, 0, falls);
        // Once more from the field: the Gemini's second Summon.
        if choice.at().is_some_and(|a| a.location == Location::MonsterZone) {
            return Some((ctx.monsters(ctx.opp).len() >= 2).then_some(1500.0));
        }
        let tributes = ctx.data(code).tributes() as usize;
        if tributes > 0 {
            // The others come down as the general rule has them.
            if !matches!(code, BRAIN_CRUSHER | INSECT_QUEEN | POSEIDON_BEETLE) {
                return None;
            }
            let mut prices: Vec<f64> = ctx.monsters(ctx.me).into_iter().map(|c| price(&ctx, c)).collect();
            prices.sort_by(f64::total_cmp);
            let cost = (prices.len() >= tributes).then(|| prices.iter().take(tributes).sum::<f64>());
            let idle = if code == INSECT_QUEEN { -1500.0 } else { 0.0 };
            return Some(cost.filter(|_| face_up).map(|cost| body(0.0) + 500.0 + idle - cost).filter(|w| *w >= 1500.0));
        }
        // Nothing but walls, and Tuners the plan waits for.
        if face_up && matches!(code, GROUND_SPIDER | INFORMER) {
            return Some(None);
        }
        if matches!(code, INFERNITY_BEETLE | DARK_RESONATOR) {
            let last = ctx.hand().len() <= 1 && ctx.monsters(ctx.opp).is_empty();
            return if face_up && last { None } else { Some((!face_up && ctx.monsters(ctx.me).is_empty()).then_some(150.0)) };
        }
        // Set to be destroyed they give too much time away: the general rule has them attack where they can.
        if matches!(code, HOWLING | GOKIPON | DANIPON | COCKROACH_KNIGHT | PINCH_HOPPER | CHAINSAW | CROSS_SWORD | INSECT_KNIGHT | GROUND_SPIDER | INFORMER | INFERNITY_BEETLE | DARK_RESONATOR | DARK_SPIDER | RELINQUISHED) {
            return None;
        }
        Some(match code {
            // The deck eaters.
            SCARABS => if face_up { None } else { Some(2300.0) },
            NEEDLE_WORM => if face_up { None } else { Some(2400.0) },
            SHIELD_WORM => if face_up { Some(1500.0 + 300.0 * insects(&ctx) as f64 + if ctx.opp_best_attack() <= 2000 { 500.0 } else { 0.0 }) } else { None },
            WARM_WORM => if face_up { None } else { Some(body(900.0)) },
            MORPHING_JAR => if face_up { None } else { Some(if ctx.hand().len() <= 3 { 2000.0 } else { 700.0 }) },
            BOMBARDMENT_BEETLE => if face_up { None } else { Some(body(0.0)) },
            DESERT_PROTECTOR => if face_up { None } else { Some(body(0.0) + 300.0) },
            BEE => {
                let other = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && !ctx.is(c, BEE) && ctx.view_data(c).race & races::INSECT != 0).map(|c| price(&ctx, c)).min_by(f64::total_cmp);
                if face_up { other.filter(|p| *p <= 900.0).map(|p| 3000.0 - p) } else { Some(100.0) }
            }
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(choice.code()?) {
            ANTEATER => {
                // Two cards that have done their work.
                let mut prices: Vec<i32> = ctx.spell_traps(ctx.me).into_iter().map(|c| if c.position.face_up { 500 } else { value(self, &ctx, None, Some(c)) }).collect();
                prices.sort_unstable();
                Some(prices.len() >= 2 && prices[0] + prices[1] < 1700 + if ctx.spell_traps(ctx.opp).is_empty() { 0 } else { 700 })
            }
            _ => None,
        }
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let here: Vec<Body> = bodies(t).into_iter().filter(|b| b.by.is_none()).collect();
        let found = tuned(&ctx, &here, &|c| if c == code { self.worth(&ctx, c) } else { -90_000.0 }, &|c, tuner, others| self.fits(&ctx, c, tuner, others))?;
        Some((found.gain >= 700.0 && !attack_first(t, code, &found.of)).then_some(found.gain + 3000.0))
    }

    fn allow_staple(&self, t: &Turn, code: u32) -> bool {
        let ctx = t.ctx;
        // Not for any card of theirs when the hand holds only what the plan needs.
        let least = || ctx.hand().into_iter().filter_map(|c| c.code).map(|c| -self.throwaway(&ctx, ctx.canonical(c))).min_by(f64::total_cmp);
        ctx.canonical(code) != RAIGEKI_BREAK || ctx.opp_best_attack() >= 1900 || least().is_none_or(|v| v <= 1600.0)
    }

    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        code == PINCH_HOPPER && big(ctx).is_some()
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = t.ctx;
        ![SHIELD_WORM, WARM_WORM, DESERT_PROTECTOR, GROUND_SPIDER, INFORMER, SCARABS, NEEDLE_WORM, MORPHING_JAR].iter().any(|k| ctx.is(card, *k)) || card.position.face_up && card.position.attack
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let attack = ctx.incoming_attack();
        let hurts = attack.is_some_and(|(a, target)| ctx.attack_hurts(a, target));
        let lost = attack.and_then(|(a, target)| target.filter(|x| ctx.attack_hurts(a, Some(x)))).map(|c| c.at).or_else(|| aimed(&ctx));
        let last = ctx.phase() == Some(Phase::End);
        Some(match code {
            HOWLING | GOKIPON | DANIPON | PINCH_HOPPER | SANCTUARY | SHIELD_WORM | WARM_WORM | INFORMER | GROUND_SPIDER | BRAIN_CRUSHER | INSECT_QUEEN | COCKROACH_KNIGHT => Response::new(124.0),
            SPIDER_EGG => Response::new(76.0),
            DESERT_PROTECTOR => {
                let better = lost.and_then(|at| ctx.card(at)).is_some_and(|c| price(&ctx, c) > 900.0);
                if better { Response::new(90.0) } else { Response::no() }
            }
            ECLIPSE => {
                let used = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && [NEEDLE_WORM, SCARABS, MORPHING_JAR].iter().any(|k| ctx.is(c, *k))).count();
                if hurts && (used > 0 || ctx.opp_attack_potential() >= 2500 || ctx.my_lp() <= 3000) { Response::new(70.0) } else { Response::no() }
            }
            ASSAULT_ON_GHQ if !ctx.my_turn() || lost.is_some() => {
                let gone = lost.filter(|at| ctx.card(*at).is_some_and(|c| c.position.face_up || !matches!(ctx.canonical(c.code.unwrap_or(0)), NEEDLE_WORM | MORPHING_JAR)));
                let worm = up(&ctx, WARM_WORM).filter(|_| last).map(|c| c.at);
                match gone.or(worm) {
                    Some(at) => Response::targeting(58.0, vec![at]),
                    None => Response::no(),
                }
            }
            ETAQUA if waits(&ctx, TRAGEDY) => {
                let swept: i32 = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack).map(|c| ctx.sweep_worth(c)).sum();
                if swept >= 1700 { Response::new(86.0) } else { Response::no() }
            }
            SCARABS | BEE | ARACHNID | INFERNITY_BEETLE | WORM_BAIT | RELINQUISHED | SPIDERS_LAIR => Response::no(),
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
            Hint::AddToHand => self.need(t, code, false),
            Hint::SpecialSummon if place == Location::Hand => ctx.data(code).attack as f64 - if code == INSECT_QUEEN { 1500.0 } else { 0.0 },
            Hint::SpecialSummon if source == Some(IMITATION) => ctx.data(code).attack as f64,
            Hint::SpecialSummon if source == Some(ONE_FOR_ONE) => if code == BEE { 5000.0 } else { 1000.0 },
            Hint::SpecialSummon if place == Location::Deck => self.need(t, code, true),
            Hint::ToGraveyard if place == Location::Deck => match code {
                COCKROACH_KNIGHT => 0.0,
                HOWLING => 2000.0,
                _ => 1500.0 - ctx.data(code).attack as f64 * 0.3,
            },
            Hint::Discard | Hint::ToGraveyard if place == Location::Hand => self.throwaway(&ctx, code),
            Hint::Banish if place == Location::Graveyard => match code {
                DOOM_DOZER | AZTEKIPEDE => 2000.0,
                CHAINSAW | GRASSCHOPPER | BRAIN_CRUSHER => 0.0,
                _ => 1500.0 - ctx.data(code).attack as f64 * 0.2,
            },
            Hint::Tribute | Hint::Release => 2000.0 - price(&ctx, view?),
            Hint::SynchroMaterial => 3000.0 - price(&ctx, view?),
            Hint::ToGraveyard if place == Location::SpellTrapZone => {
                let card = view?;
                2000.0 - if card.position.face_up { 400.0 } else { value(self, &ctx, None, Some(card)) as f64 }
            }
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let subject = t.decision.subject.map(|c| t.ctx.canonical(c))?;
        matches!(subject, HOWLING | GOKIPON | DANIPON | PINCH_HOPPER | SANCTUARY | GROUND_SPIDER | INFORMER | BRAIN_CRUSHER | INFERNITY_BEETLE | SPIDER_EGG).then_some(true)
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        t.memory.last_activated.map(|c| t.ctx.canonical(c)) == Some(INFERNITY_BEETLE)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        Some(match ctx.canonical(code) {
            SHIELD_WORM | WARM_WORM | GROUND_SPIDER | INFORMER | DESERT_PROTECTOR | BEE | DARK_SPIDER | RELINQUISHED | NEEDLE_WORM => Position::FACE_UP_DEFENSE,
            // They fall again, and in Defense Position for nothing.
            HOWLING | GOKIPON | DANIPON | PINCH_HOPPER if !before_battle(t) => Position::FACE_UP_DEFENSE,
            DOOM_DOZER | CHAINSAW => Position::FACE_UP_ATTACK,
            _ => return None,
        })
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        match t.ctx.canonical(code) {
            ECLIPSE | LAIR_WIRE | SPIDER_EGG | TRAGEDY | ASSAULT_ON_GHQ => Some(true),
            SANCTUARY | PARALYZING_CHAIN | SERVANT | SPIDERS_LAIR | WORM_BAIT | IMITATION | TAIYOU => Some(false),
            _ => None,
        }
    }
}
