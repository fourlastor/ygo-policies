//! Wild pack: Beasts that do something when they fall, tuned or Tributed once they have done it.
//!
//! The turn is one count, made before its first card is spent: which Synchro Monster is there with what lies face-up, what can
//! be turned up, what comes for nothing (Gallis, Monoceros for a Spell, a Trap that revives) and the one Normal Summon
//! ([`tuned`]). If there is one, its pieces come in the order that risks least, the uncertain ones first; else the Normal
//! Summon is weighed as a body ([`stands`]): the battle it wins now, and whether it is still there after their turn. Rescue Cat
//! is always a Synchro Monster or three cards from two more Lacoodas; what revives, revives him. Super-Nimble Mega Hamster
//! holds the first turns and fetches the Tuner that makes the most with himself. Behemoth is paid with what is spent, and takes
//! it back; Gallis is shown again after each Tribute. Baboons are discarded gladly: they come from the Graveyard.
use std::cell::Cell;

use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Position};
use ygo_policies::staples;
use crate::common::battle::before_battle;
use crate::common::tuning::{asks, attack_first, bodies, tuned, Body, Tuned};
use crate::common::worth::{boss, spent, stands};

const LACOODA: u32 = 86988864;
const AUSSA: u32 = 29139104;
const BEAST_STRIKER: u32 = 21362970;
const BEHEMOTH: u32 = 22996376;
const BERSERK_GORILLA: u32 = 39168895;
const BUBONIC_VERMIN: u32 = 6104968;
const CATNIPPED_KITTY: u32 = 96501677;
const ELEPHUN: u32 = 88845345;
const GALLIS: u32 = 30915572;
const GIANT_RAT: u32 = 97017120;
const GRAVITY_BEHEMOTH: u32 = 56931015;
const GREEN_BABOON: u32 = 46668237;
const HYENA: u32 = 22873798;
const INABA_WHITE_RABBIT: u32 = 77084837;
const KEY_MOUSE: u32 = 135598;
const KING_OF_THE_BEASTS: u32 = 67757079;
const LOCK_CAT: u32 = 52346240;
const MAJI_GIRE_PANDA: u32 = 60102563;
const MILUS_RADIANT: u32 = 7489323;
const MOJA: u32 = 94878265;
const MONOCEROS: u32 = 58807980;
const MORMOLITH: u32 = 71717923;
const MOMONGA: u32 = 22567609;
const RESCUE_CAT: u32 = 14878871;
const HAMSTER: u32 = 5220687;
const TROJAN_HORSE: u32 = 38479725;
const TWINHEADED_BEAST: u32 = 82035781;
const AIRBELLUM: u32 = 90508760;
const YELLOW_BABOON: u32 = 65303664;
const BAZOO: u32 = 40133511;
const WORM_BEAST: u32 = 6285791;
const MARRON: u32 = 11548522;

const INFERNO_RECKLESS_SUMMON: u32 = 12247206;
const BEAST_RAGE: u32 = 9999961;
const UNICORN_BEACON: u32 = 63595262;
const ANCIENT_FOREST: u32 = 87624166;
const FOREST: u32 = 87430998;
const HOWL_OF_THE_WILD: u32 = 97922283;
const ROARING_EARTH: u32 = 4587638;
const PHALANX_PIKE: u32 = 42709949;
const POISON_FANGS: u32 = 76539047;
const SOLIDARITY: u32 = 86780027;
const WILD_NATURES_RELEASE: u32 = 61166988;
const BERSERKING: u32 = 56535497;
const GRACEFUL_REVIVAL: u32 = 98273947;
const LIMIT_REVERSE: u32 = 27551;
const KUROGANE: u32 = 70156997;
const ONE_FOR_ONE: u32 = 2295440;
const FOOLISH_BURIAL: u32 = 81439173;

pub const GOYO_GUARDIAN: u32 = 7391448;
pub const ARMORY_ARM: u32 = 29071332;
pub const NATURIA_BEAST: u32 = 33198837;
pub const NATURIA_BARKION: u32 = 2956282;
const THUNDER_UNICORN: u32 = 77506119;

#[derive(Clone, Default)]
pub struct Pilot {
    /// The two Rescue Cat brings, chosen together and picked one after the other.
    pair: Cell<Option<(u32, u32)>>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn is_beast(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).race & races::BEAST != 0
}

fn grave(ctx: &Ctx, code: u32) -> usize {
    ctx.count_in(ctx.me, Location::Graveyard, code)
}

fn face_up<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, code))
}

/// The Spell of the hand that Monoceros costs least, with what it is worth now.
fn spell_price(s: &Pilot, ctx: &Ctx) -> Option<f64> {
    ctx.hand().into_iter().filter(|c| ctx.view_data(c).is_spell()).filter_map(|c| c.code).map(|c| spell_worth(s, ctx, c)).min_by(f64::total_cmp)
}

fn spell_worth(s: &Pilot, ctx: &Ctx, code: u32) -> f64 {
    let base = value(s, ctx, Some(code), None) as f64;
    // A second copy, or one that has no work on this field.
    let idle = match ctx.canonical(code) {
        FOOLISH_BURIAL => 200.0,
        ONE_FOR_ONE => 500.0,
        staples::SMASHING_GROUND | staples::LIGHTNING_VORTEX if ctx.monsters(ctx.opp).is_empty() => 700.0,
        staples::SWORDS_OF_REVEALING_LIGHT | WILD_NATURES_RELEASE => 600.0,
        staples::MYSTICAL_SPACE_TYPHOON | staples::GIANT_TRUNADE if ctx.spell_traps(ctx.opp).is_empty() => 600.0,
        _ => base,
    };
    idle.min(base)
}

impl Pilot {
    fn worth(&self, ctx: &Ctx, code: u32) -> f64 {
        let solid = ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, SOLIDARITY)).count() as f64;
        let ours = ctx.monsters(ctx.me).len() as f64;
        boss(ctx, code)
            + if is_beast(ctx, code) { 800.0 * solid } else { -500.0 * solid }
            + match code {
                // It takes 500 from their best for each monster of ours.
                THUNDER_UNICORN => {
                    let threat = ctx.opp_best_attack() as f64;
                    if threat >= 2200.0 && threat - 500.0 * (ours - 1.0).max(1.0) < 2200.0 { 1300.0 } else { 100.0 }
                }
                // On one of ours that stands: 1000 more, and the damage of what it destroys.
                ARMORY_ARM => {
                    let bearer = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && c.position.attack).map(|c| c.attack).max().unwrap_or(0);
                    if bearer >= 1500 { 300.0 } else { -900.0 }
                }
                _ => 0.0,
            }
    }

    /// The best Synchro Monster of this turn. `normal`: with the Normal Summon, `false`: with what is there or comes for nothing.
    fn plan(&self, t: &Turn) -> Option<Tuned> {
        let ctx = t.ctx;
        let mut free: Vec<Body> = Vec::new();
        let zones = ctx.free_monster_zones(ctx.me);
        if zones > 0 {
            if let Some(i) = t.activate_from(GALLIS, Location::Hand) {
                free.push(Body { code: GALLIS, level: 3, price: 250.0, by: Some((i, None)) });
            }
        }
        free.extend(bodies(t));
        if zones > 0 {
            // A Trap that lies there, or Monster Reborn: the Tuner or the partner that is missing.
            for code in [GRACEFUL_REVIVAL, LIMIT_REVERSE, staples::CALL_OF_THE_HAUNTED, staples::MONSTER_REBORN] {
                let Some(i) = t.activate(code) else { continue };
                if ctx.valley() {
                    break;
                }
                let price = if code == staples::MONSTER_REBORN { 900.0 } else { 400.0 };
                let dead = ctx.graveyard(ctx.me).into_iter().filter(|c| {
                    let d = ctx.view_data(c);
                    d.is_monster() && !d.is_extra() && d.level <= 4 && (code != GRACEFUL_REVIVAL || d.level <= 2) && (code != LIMIT_REVERSE || d.attack <= 1000) && !ctx.is(c, MONOCEROS)
                });
                let mut seen = Vec::new();
                for card in dead {
                    let Some(c) = card.code.map(|c| ctx.canonical(c)) else { continue };
                    if !seen.contains(&c) {
                        seen.push(c);
                        free.push(Body { code: c, level: ctx.data(c).level, price, by: Some((i, Some(card.at))) });
                    }
                }
            }
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(MONOCEROS), Some(Location::Hand)) {
                if let Some(price) = spell_price(self, &ctx) {
                    free.push(Body { code: MONOCEROS, level: 3, price: 200.0 + price * 0.6, by: Some((i, None)) });
                }
            }
        }
        // At most one card of each play: a Trap raises one monster.
        let worth = |code: u32| self.worth(&ctx, code);
        let fits = |code: u32, tuner: u32, others: &[u32]| asks(&ctx, code, tuner, others);
        let count = |bodies: &[Body]| {
            let mut found = tuned(&ctx, bodies, &worth, &fits)?;
            let plays: Vec<usize> = found.of.iter().filter_map(|b| b.by.map(|b| b.0)).collect();
            if plays.iter().enumerate().any(|(i, p)| plays[..i].contains(p)) {
                return None;
            }
            // Monoceros gives a Beast Tuner back.
            if let (Some(_), Some(tuner)) = (found.of.iter().find(|b| b.code == MONOCEROS), found.of.iter().find(|b| ctx.data(b.code).is_tuner())) {
                if is_beast(&ctx, tuner.code) && !ctx.valley() {
                    found.gain += 500.0 + ctx.data(tuner.code).attack as f64 * 0.5;
                }
            }
            Some(found)
        };
        let mut best = count(&free);
        if zones > 0 {
            for (i, choice) in t.choices().filter(|(i, c)| c.kind == ChoiceKind::NormalSummon && t.fresh(*i)) {
                let Some(code) = choice.code().map(|c| ctx.canonical(c)).filter(|c| ctx.data(*c).tributes() == 0 && *c != RESCUE_CAT) else { continue };
                let mut with = free.clone();
                with.push(Body { code, level: ctx.data(code).level, price: ctx.data(code).attack as f64 * 0.5 + 150.0, by: Some((i, None)) });
                if code == LOCK_CAT && grave(&ctx, KEY_MOUSE) > 0 && !ctx.valley() && !ctx.effects_drained() {
                    with.push(Body { code: KEY_MOUSE, level: 1, price: 50.0, by: None });
                }
                if let Some(found) = count(&with) {
                    if best.as_ref().is_none_or(|b| found.gain > b.gain) {
                        best = Some(found);
                    }
                }
            }
        }
        best.filter(|b| b.gain >= 700.0)
    }

    /// The Beasts for a Tribute, those that have done their work first.
    fn price(&self, ctx: &Ctx, card: &CardView) -> f64 {
        let Some(code) = card.code.map(|c| ctx.canonical(c)) else { return 900.0 };
        match code {
            // He comes again from the hand, and burns again.
            GALLIS => -500.0,
            // Dead in the End Phase, or a body no more.
            _ if card.negated => 50.0,
            TROJAN_HORSE => 300.0,
            HAMSTER if card.position.face_up => 300.0,
            HYENA | MOMONGA | LACOODA | KEY_MOUSE | MOJA | BUBONIC_VERMIN => 350.0,
            _ => spent(ctx, card) * 1.6,
        }
    }

    /// Behemoth over the monsters he would cost: how many, and what he then is.
    fn behemoth(&self, t: &Turn) -> Option<(usize, f64)> {
        let ctx = t.ctx;
        let mut prices: Vec<f64> = ctx.monsters(ctx.me).into_iter().map(|c| self.price(&ctx, c)).collect();
        prices.sort_by(f64::total_cmp);
        let one = *prices.first()?;
        let threat = ctx.opp_best_attack();
        let as_body = |attack: i32| attack as f64 + if attack > threat { 600.0 } else { -600.0 };
        let single = as_body(2000) + 700.0 - one;
        let double = prices.get(1).map(|two| as_body(2700) + 1400.0 - one - two);
        Some(match double {
            Some(double) if double > single => (2, double),
            _ => (1, single),
        })
    }

    /// Our monster, and the blow it wins with Wild Nature's Release.
    fn release(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        if !before_battle(t) {
            return None;
        }
        let theirs = ctx.monsters(ctx.opp);
        let ours: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).collect();
        let sum: i32 = ours.iter().map(|c| c.attack).sum();
        let best = ctx.my_best_attack();
        let baboon = (ctx.in_hand(GREEN_BABOON) || grave(&ctx, GREEN_BABOON) > 0) && ctx.my_lp() > 1500 && ctx.free_monster_zones(ctx.me) > 0;
        ours.iter()
            .filter(|c| ctx.view_data(c).race & (races::BEAST | races::BEAST_WARRIOR) != 0)
            .filter_map(|c| {
                let grown = c.attack + c.defense;
                if theirs.is_empty() {
                    return (sum < ctx.opp_lp() && sum + c.defense >= ctx.opp_lp()).then_some((9000.0, c.at));
                }
                let twice = if ctx.is(c, TWINHEADED_BEAST) { 2 } else { 1 };
                let mut taken: Vec<i32> = theirs.iter().filter(|x| x.position.face_up && ctx.battle_stat(x) < grown && ctx.battle_stat(x) >= best && !ctx.battle_proof(x)).map(|x| ctx.threat(x)).collect();
                taken.sort_unstable_by(|a, b| b.cmp(a));
                let gain: i32 = taken.iter().take(twice).sum();
                let price = value(self, &ctx, None, Some(c)) - if baboon { 2600 } else { 0 };
                (gain >= 1500 && gain >= price).then_some(((gain - price) as f64, c.at))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, at)| at)
    }

    /// What a search or a revival should bring now.
    fn need(&self, t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        let hand = |c: u32| ctx.in_hand(c);
        let data = ctx.data(code);
        let held = ctx.hand().iter().filter(|c| ctx.is(c, code)).count() as f64;
        let tuner = ctx.hand().iter().any(|c| ctx.view_data(c).is_tuner()) || ctx.monsters(ctx.me).iter().any(|c| ctx.view_data(c).is_tuner());
        let spell = ctx.hand().iter().any(|c| ctx.view_data(c).is_spell());
        let base = match code {
            GALLIS => 5000.0,
            RESCUE_CAT => 6500.0,
            MONOCEROS if spell => if tuner { 5200.0 } else { 3800.0 },
            MONOCEROS => 1200.0,
            LOCK_CAT if grave(&ctx, KEY_MOUSE) > 0 || hand(KEY_MOUSE) => 4200.0,
            AIRBELLUM => if tuner { 2600.0 } else { 4600.0 },
            ELEPHUN => if tuner { 1800.0 } else { 3400.0 },
            KEY_MOUSE => if tuner { 1500.0 } else { 3000.0 },
            HAMSTER => 3600.0,
            BERSERK_GORILLA => 3000.0,
            GREEN_BABOON | BEHEMOTH => 1500.0,
            _ => 500.0 + data.attack.max(data.defense) as f64,
        };
        base - 1500.0 * held
    }

    /// What the Hamster, or the first of a pack, puts face-down beside itself.
    fn fetched(&self, t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        let threat = ctx.battle_attacker().filter(|c| c.at.controller == ctx.opp).map_or(0, |c| c.attack);
        let falls = threat > 1800;
        let level = |code: u32| ctx.data(code).level;
        // The Tuner that makes the most with the Hamster next turn, if he is still there.
        if ctx.data(code).is_tuner() && !ctx.in_hand(code) {
            let mut there: Vec<u32> = ctx.monsters(ctx.me).iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).filter(|c| !ctx.data(*c).is_tuner()).collect();
            if falls {
                there.retain(|c| *c != HAMSTER);
            }
            let made = there
                .iter()
                .flat_map(|other| {
                    let sum = level(*other) + level(code);
                    ctx.pile(ctx.me, Location::Extra).into_iter().filter_map(|c| c.code).filter(move |e| ctx.data(*e).level == sum && asks(&ctx, *e, code, &[*other]))
                })
                .map(|e| self.worth(&ctx, e))
                .fold(0.0, f64::max);
            let held = ctx.hand().iter().any(|c| ctx.view_data(c).is_tuner());
            if made > 0.0 {
                return made + if held { 0.0 } else { 1500.0 };
            }
        }
        match code {
            HYENA => 3300.0,
            CATNIPPED_KITTY => 3200.0,
            MOMONGA => if falls || ctx.my_lp() < 4000 { 3600.0 } else { 3000.0 },
            LACOODA => 3100.0 + if ctx.in_hand(RESCUE_CAT) { 900.0 } else { 0.0 },
            GALLIS if ctx.in_hand(BEHEMOTH) => 3200.0,
            BUBONIC_VERMIN => 2500.0,
            LOCK_CAT => 2300.0,
            KEY_MOUSE => 2400.0,
            _ => 1000.0 + ctx.data(code).defense as f64,
        }
    }

    /// How gladly a card is thrown away.
    fn throwaway(&self, t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        let copies = ctx.hand().iter().filter(|c| ctx.is(c, code)).count();
        match code {
            MARRON => 6500.0,
            GREEN_BABOON => 6000.0,
            KING_OF_THE_BEASTS => 7000.0,
            KEY_MOUSE if ctx.in_hand(LOCK_CAT) => 5000.0,
            INFERNO_RECKLESS_SUMMON | PHALANX_PIKE | BERSERKING => 500.0,
            YELLOW_BABOON => 400.0,
            _ => -(value(self, &ctx, Some(code), None) as f64) + if copies > 1 { 600.0 } else { 0.0 },
        }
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
        match code {
            WILD_NATURES_RELEASE => self.release(t).is_none(),
            PHALANX_PIKE => {
                // 900 for each fallen copy of its name.
                !ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.code.is_some_and(|k| {
                    let k = ctx.canonical(k);
                    grave(&ctx, k) + ctx.count_in(ctx.opp, Location::Graveyard, k) > 0
                }))
            }
            BAZOO => {
                let fed = ctx.graveyard(ctx.me).iter().any(|c| c.code.is_some_and(|k| eaten(&ctx, ctx.canonical(k))));
                let host = t.view(choice).is_some_and(|c| c.position.attack);
                !(fed && host && before_battle(t))
            }
            // The best of the banished for the card that does least.
            UNICORN_BEACON => {
                let best = banished(&ctx).into_iter().filter(|c| ctx.view_data(c).level <= 5).map(|c| ctx.view_data(c).attack).max().unwrap_or(0);
                let paid = ctx.hand().into_iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).filter(|c| *c != UNICORN_BEACON).map(|c| -self.throwaway(t, c)).min_by(f64::total_cmp);
                best < 1500 || ctx.free_monster_zones(ctx.me) == 0 || paid.is_none_or(|p| p > 1500.0)
            }
            BEAST_RAGE => {
                let each = 200 * banished(&ctx).len() as i32;
                let ours: Vec<i32> = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).collect();
                let best = ours.iter().copied().max().unwrap_or(0);
                let passes = ctx.monsters(ctx.opp).into_iter().any(|c| (best..best + each).contains(&ctx.battle_stat(c)));
                !(before_battle(t) && !ours.is_empty() && each >= 400 && (passes || each * ours.len() as i32 >= 1200))
            }
            FOREST => ctx.face_up_on_field(ctx.me, FOREST),
            // Whoever attacks falls: for the side that only holds.
            ANCIENT_FOREST => ctx.face_up_on_field(ctx.me, FOREST) || ctx.my_best_attack() >= ctx.opp_best_attack() || ctx.opp_best_attack() < 1900,
            // It asks for one of theirs, which they then have more of.
            INFERNO_RECKLESS_SUMMON => ctx.my_turn() && !ctx.event_is(LACOODA) && !ctx.event_is(HYENA),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            RESCUE_CAT => 3000,
            GALLIS => 1900,
            MONOCEROS => 1700,
            HAMSTER => 1700,
            AIRBELLUM => 1800,
            ELEPHUN => 1200,
            KEY_MOUSE => 900,
            LOCK_CAT => 1300,
            LACOODA => 1100,
            HYENA | MOMONGA => 1100,
            GREEN_BABOON => 900,
            BEHEMOTH => 2000,
            KING_OF_THE_BEASTS => 1000,
            SOLIDARITY => 1900,
            POISON_FANGS => 1300,
            GOYO_GUARDIAN => 3300,
            NATURIA_BEAST => 2700,
            NATURIA_BARKION => 2700,
            WILD_NATURES_RELEASE => 900,
            INFERNO_RECKLESS_SUMMON => 300,
            _ if ctx.data(code).is(types::SYNCHRO) => return None,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Three Lacoodas: two for three cards.
        if let Some(i) = t.activate_from(LACOODA, Location::MonsterZone) {
            return t.pick(i);
        }
        // Her Spells give 800 to all before anything is weighed.
        for code in [SOLIDARITY, POISON_FANGS] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                let race = |c: &CardView| ctx.view_data(c).race;
                let mixed = ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).is_monster()).any(|c| race(c) != races::BEAST);
                if code == POISON_FANGS || !mixed {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = t.activate_from(FOREST, Location::Hand).or_else(|| t.activate_from(ANCIENT_FOREST, Location::Hand)) {
            return t.pick(i);
        }
        let fights = before_battle(t) && !ctx.monsters(ctx.opp).is_empty() && ctx.monsters(ctx.me).iter().any(|c| ctx.can_attack(c));
        for code in [ROARING_EARTH, HOWL_OF_THE_WILD] {
            if let Some(i) = t.activate_from(code, Location::SpellTrapZone).filter(|_| fights) {
                return t.pick(i);
            }
        }
        if !ctx.effects_drained() {
            if let Some(i) = t.activate_from(BAZOO, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(UNICORN_BEACON) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(BEAST_RAGE) {
            return t.pick(i);
        }
        // Gallis for nothing: a body and some 800 of burn, again after each Tribute.
        if let Some(i) = t.activate_from(GALLIS, Location::Hand) {
            if ctx.deck_size(ctx.me) > 3 && ctx.free_monster_zones(ctx.me) > 1 {
                return t.pick(i);
            }
        }
        if ctx.free_monster_zones(ctx.me) > 1 {
            // What revives, revives the Cat.
            let cat = ctx.graveyard(ctx.me).into_iter().find(|c| ctx.is(c, RESCUE_CAT)).map(|c| c.at);
            if let Some(at) = cat.filter(|_| !ctx.valley() && !ctx.effects_drained() && !t.memory.activated.contains(&RESCUE_CAT) && !ctx.in_hand(RESCUE_CAT)) {
                for code in [LIMIT_REVERSE, staples::CALL_OF_THE_HAUNTED, staples::MONSTER_REBORN] {
                    if let Some(i) = t.activate(code) {
                        return t.pick_targeting(i, vec![at]);
                    }
                }
            }
        }
        if let Some(i) = t.activate_from(RESCUE_CAT, Location::MonsterZone) {
            // What lies Set and tunes with what he brings, first.
            return t.pick(i);
        }
        if let Some(plan) = self.plan(t) {
            if let Some(i) = staples::clear_backrow(self, t) {
                return Some(i);
            }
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
        if let (Some(i), Some(at)) = (t.activate(WILD_NATURES_RELEASE), self.release(t)) {
            return t.pick_targeting(i, vec![at]);
        }
        // One card for the King of the Beasts, thrown away and called back.
        if let Some(i) = t.activate_from(BEAST_STRIKER, Location::MonsterZone) {
            if ctx.in_hand(KING_OF_THE_BEASTS) || grave(&ctx, KING_OF_THE_BEASTS) > 0 || ctx.in_hand(GREEN_BABOON) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(KING_OF_THE_BEASTS), None) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(AUSSA, Location::MonsterZone) {
            let giant = ctx.in_hand(BEHEMOTH) || ctx.in_hand(GREEN_BABOON);
            let cheap = ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.is(c, AUSSA)).any(|c| self.price(&ctx, c) < 900.0);
            if giant && cheap {
                return t.pick(i);
            }
        }
        // A Defense that battle cannot pass, for this turn.
        if let Some(i) = t.activate_from(CATNIPPED_KITTY, Location::MonsterZone) {
            let best = ctx.my_best_attack();
            let wall = ctx.monsters(ctx.opp).into_iter().filter(|c| !c.position.attack && ctx.battle_stat(c) >= best.min(1500)).max_by_key(|c| ctx.battle_stat(c));
            if let Some(wall) = wall.filter(|_| before_battle(t)) {
                return t.pick_targeting(i, vec![wall.at]);
            }
        }
        // Their best loses 500 for each monster of ours, and she alone attacks.
        if let Some(i) = t.activate_from(THUNDER_UNICORN, Location::MonsterZone) {
            let hers = face_up(&ctx, THUNDER_UNICORN).map_or(2200, |c| c.attack);
            let less = 500 * ctx.monsters(ctx.me).len() as i32;
            let target = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack && c.attack >= hers && c.attack - less < hers).max_by_key(|c| ctx.threat(c));
            if let Some(target) = target.filter(|_| before_battle(t)) {
                return t.pick_targeting(i, vec![target.at]);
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
        let solid = 800 * ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, SOLIDARITY)).count() as i32;
        let more = if is_beast(&ctx, code) && !ctx.graveyard(ctx.me).is_empty() { solid } else { 0 };
        let other = |test: &dyn Fn(u32) -> bool| t.choices().any(|(_, c)| c.kind == ChoiceKind::NormalSummon && c.code().map(|c| ctx.canonical(c)).is_some_and(|c| c != code && test(c)));
        let works = !ctx.effects_drained();
        Some(match code {
            RESCUE_CAT if works => up.then_some(7000.0),
            BEHEMOTH if up => self.behemoth(t).filter(|(_, worth)| *worth >= 1500.0).map(|(_, worth)| worth + 600.0),
            BEHEMOTH => None,
            GREEN_BABOON | YELLOW_BABOON | KING_OF_THE_BEASTS | TWINHEADED_BEAST | GRAVITY_BEHEMOTH => {
                let need = ctx.data(code).tributes() as usize;
                let mut prices: Vec<f64> = ctx.monsters(ctx.me).into_iter().map(|c| self.price(&ctx, c)).collect();
                prices.sort_by(f64::total_cmp);
                let cost: f64 = prices.iter().take(need).sum();
                let twice = if code == TWINHEADED_BEAST { 700.0 } else { 0.0 };
                if !up || prices.len() < need && code != GRAVITY_BEHEMOTH {
                    None
                } else {
                    let worth = stands(t, code, true, more, 0.0) + twice - cost - if need > 1 { 600.0 } else { 0.0 };
                    (worth >= 1500.0).then_some(worth)
                }
            }
            // He must attack, and dies in face-up Defense Position.
            BERSERK_GORILLA => {
                let prey = theirs.iter().any(|c| c.position.face_up && ctx.battle_stat(c) < 2000 + more);
                (up && (threat < 2000 + more || prey && threat <= 2300 || theirs.is_empty())).then(|| stands(t, code, true, more, 0.0))
            }
            HAMSTER if works => (!up).then(|| stands(t, code, false, 0, 1300.0)),
            BUBONIC_VERMIN if works => (!up).then(|| stands(t, code, false, 0, 700.0)),
            // The pack comes when one falls.
            HYENA => {
                let left = 3usize.saturating_sub(grave(&ctx, HYENA) + ctx.count_in(ctx.me, Location::Hand, HYENA) + ctx.count_in(ctx.me, Location::MonsterZone, HYENA));
                Some(stands(t, code, up, more, 450.0 * left as f64))
            }
            MOMONGA => {
                let left = 3usize.saturating_sub(grave(&ctx, code) + ctx.count_in(ctx.me, Location::Hand, code) + ctx.count_in(ctx.me, Location::MonsterZone, code));
                Some(stands(t, code, up, more, 350.0 + 350.0 * left as f64))
            }
            GIANT_RAT => Some(stands(t, code, up, more, 900.0)),
            KEY_MOUSE => (!up || !ctx.monsters(ctx.me).is_empty()).then(|| stands(t, code, up, 0, 700.0) - 300.0),
            ELEPHUN => Some(stands(t, code, up, 0, 100.0) - 300.0),
            // Kept for its partner while another can go.
            AIRBELLUM => Some(stands(t, code, up, more, 0.0) - if other(&|c| !ctx.data(c).is_tuner() && ctx.data(c).tributes() == 0) { 500.0 } else { 0.0 }),
            LACOODA => {
                let cat = ctx.in_hand(RESCUE_CAT) && !t.has(ChoiceKind::EnterBattle);
                Some(if up { 200.0 } else { stands(t, code, false, 0, if cat { 1500.0 } else { 0.0 }) })
            }
            // It hits past whatever stands there, and is back in the hand before they can answer.
            INABA_WHITE_RABBIT => {
                let fangs = ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, POISON_FANGS)).count() as f64;
                (up && before_battle(t)).then_some(1500.0 + 500.0 * fangs + if theirs.is_empty() { -300.0 } else { 300.0 })
            }
            WORM_BEAST => {
                let prey = theirs.is_empty() || theirs.iter().any(|c| ctx.battle_stat(c) < 1400 + more);
                (up && prey && before_battle(t)).then_some(2000.0)
            }
            MARRON => (!up).then_some(100.0),
            CATNIPPED_KITTY => {
                let beside = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && is_beast(&ctx, ctx.canonical(c.code.unwrap_or(0))));
                let wall = theirs.iter().any(|c| !c.position.attack && ctx.battle_stat(c) >= 1200);
                Some(if up { if beside && wall && works { 2600.0 } else { -500.0 } } else { stands(t, code, false, 0, 0.0) })
            }
            MOJA | GALLIS => Some(stands(t, code, up, 0, 0.0) - 600.0),
            // Beside others before the crashes, never alone.
            MILUS_RADIANT | MAJI_GIRE_PANDA => {
                let beside = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && c.position.attack).count();
                Some(stands(t, code, up, more, 0.0) + if up { 400.0 * beside as f64 - 500.0 } else { 0.0 })
            }
            MORMOLITH | AUSSA => Some(stands(t, code, up, 0, 0.0) - 200.0),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        match code {
            // Not for a body alone: he costs a Spell.
            MONOCEROS => {
                let price = spell_price(self, &ctx).unwrap_or(2000.0);
                let bare = ctx.monsters(ctx.me).is_empty() && !t.has(ChoiceKind::NormalSummon);
                Some(bare && price <= 700.0)
            }
            KING_OF_THE_BEASTS => Some(true),
            _ => None,
        }
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        if !ctx.data(code).is(types::SYNCHRO) {
            return None;
        }
        let here: Vec<Body> = bodies(t).into_iter().filter(|b| b.by.is_none()).collect();
        let worth = |c: u32| if c == code { self.worth(&ctx, c) } else { -90_000.0 };
        let found = tuned(&ctx, &here, &worth, &|e, tuner, others| asks(&ctx, e, tuner, others))?;
        // What dies in the End Phase is given for anything.
        let dying = found.of.iter().any(|b| ctx.monsters(ctx.me).iter().any(|c| c.negated && ctx.is(c, b.code)));
        Some((found.gain >= if dying { -500.0 } else { 700.0 } && !attack_first(t, code, &found.of)).then_some(found.gain + 3000.0))
    }

    fn brings(&self, _: &Ctx, code: u32) -> bool {
        matches!(code, GALLIS | RESCUE_CAT | MONOCEROS)
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // A Hyena that falls in our own Battle Phase is two that attack after her: where something smaller is left for them.
        if !ctx.is(attacker, HYENA) || !target.position.face_up || !target.position.attack || target.attack <= attacker.attack || ctx.battle_proof(target) {
            return None;
        }
        let left = 3usize.saturating_sub(grave(ctx, HYENA) + ctx.count_in(ctx.me, Location::Hand, HYENA) + ctx.count_in(ctx.me, Location::MonsterZone, HYENA));
        let prey = ctx.monsters(ctx.opp).iter().filter(|c| c.at != target.at && ctx.battle_stat(c) < attacker.attack).count();
        let dear = target.attack - attacker.attack;
        (left >= 1 && prey >= 1 && dear <= 900 && ctx.my_lp() > 3000 + dear).then_some(Outcome::Trade)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        Some(match code {
            HAMSTER | HYENA | MOMONGA | KEY_MOUSE | ELEPHUN | GIANT_RAT | LOCK_CAT | BUBONIC_VERMIN | MONOCEROS | MOJA | BEHEMOTH if at.location != Location::Hand => Response::new(120.0),
            GREEN_BABOON | YELLOW_BABOON => if ctx.my_lp() > 1500 { Response::new(110.0) } else { Response::no() },
            // Lacooda alone on the field: her sisters, for three cards.
            INFERNO_RECKLESS_SUMMON => {
                if ctx.event_is(LACOODA) || ctx.event_is(HYENA) { Response::new(110.0) } else { Response::no() }
            }
            // A Trap that raises a Tuner or the Cat waits for our own turn.
            GRACEFUL_REVIVAL | LIMIT_REVERSE if !ctx.my_turn() => {
                let going = staples::before_it_goes(&ctx, code, at);
                return Some(going.unwrap_or_else(Response::no));
            }
            // One that falls anyway is the price of a better one.
            KUROGANE => {
                let falls = ctx.incoming_attack().and_then(|(a, target)| target.filter(|x| ctx.attack_hurts(a, Some(x))));
                let best = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).level <= 4 && ctx.view_data(c).is_monster()).map(|c| ctx.view_data(c).attack.max(ctx.view_data(c).defense)).max().unwrap_or(0);
                match falls {
                    Some(x) if best >= 1600 && ctx.view_data(x).attribute & attributes::EARTH != 0 => Response::targeting(70.0, vec![x.at]),
                    _ => Response::no(),
                }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(member.code?);
        if member.at.controller != ctx.me {
            return None;
        }
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let view = ctx.card(member.at);
        let place = member.at.location;
        match t.decision.hint {
            Hint::Banish if source == Some(BAZOO) && place == Location::Graveyard => Some(if eaten(&ctx, code) { 1000.0 + if ctx.data(code).level <= 5 { ctx.data(code).attack as f64 * 0.1 } else { 0.0 } } else { -1000.0 }),
            Hint::Banish | Hint::Discard if source == Some(UNICORN_BEACON) && place == Location::Hand => Some(self.throwaway(t, code)),
            _ if source == Some(UNICORN_BEACON) && place == Location::Banished => Some(ctx.data(code).attack as f64),
            Hint::Discard => Some(self.throwaway(t, code)),
            Hint::ToGraveyard if place == Location::Hand && ctx.data(code).is_spell() => Some(-spell_worth(self, &ctx, code)),
            Hint::Banish if place == Location::Hand => Some(-spell_worth(self, &ctx, code)),
            Hint::ToGraveyard if place == Location::Hand => Some(self.throwaway(t, code)),
            // Buried, the Mouse waits for Lock Cat, the Baboon for the first Beast that falls.
            Hint::ToGraveyard if place == Location::Deck => Some(match code {
                KEY_MOUSE => 5000.0,
                GREEN_BABOON => 4000.0,
                KING_OF_THE_BEASTS => 3500.0,
                ELEPHUN => 2500.0,
                _ => 0.0,
            }),
            Hint::Tribute | Hint::Release => {
                let view = view?;
                Some(1000.0 - self.price(&ctx, view))
            }
            Hint::SynchroMaterial => {
                let view = view?;
                let again = if code == MONOCEROS { 1500.0 } else { 0.0 };
                Some(3000.0 + again - spent(&ctx, view) + if view.negated { 900.0 } else { 0.0 })
            }
            Hint::ReturnToHand | Hint::AddToHand if place == Location::Graveyard => Some(self.need(t, code)),
            Hint::AddToHand => Some(self.need(t, code)),
            Hint::SpecialSummon if source == Some(RESCUE_CAT) => Some(self.litter(t, code)),
            Hint::SpecialSummon if place == Location::Deck => Some(match source {
                Some(HAMSTER) => self.fetched(t, code),
                Some(GIANT_RAT) => match code {
                    HYENA => if ctx.my_turn() { 4500.0 } else { 3500.0 },
                    GIANT_RAT => 3000.0,
                    HAMSTER => if ctx.my_turn() { 1000.0 } else { 2500.0 },
                    MOMONGA => 2800.0,
                    AIRBELLUM => 0.0,
                    _ => ctx.data(code).attack as f64,
                },
                Some(ONE_FOR_ONE) => if code == KEY_MOUSE { 5000.0 } else { 0.0 },
                _ => return None,
            }),
            Hint::Target | Hint::SpecialSummon if place == Location::Graveyard && matches!(source, Some(GRACEFUL_REVIVAL | LIMIT_REVERSE)) => {
                Some(if code == RESCUE_CAT { 9000.0 } else { self.need(t, code) })
            }
            _ => None,
        }
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        if t.memory.last_activated.map(|c| t.ctx.canonical(c)) == Some(BAZOO) && t.decision.hint == Hint::Banish {
            let there = t.ctx.graveyard(t.ctx.me).iter().filter(|c| c.code.is_some_and(|k| eaten(&t.ctx, t.ctx.canonical(k)))).count();
            return t.decision.selected.len() < there.min(3);
        }
        // Two Tributes for Behemoth, when the second has done its work.
        t.decision.hint == Hint::Tribute && self.behemoth(t).is_some_and(|(n, _)| n == 2)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        let attacks = before_battle(t) || ctx.my_turn() && ctx.phase().is_some_and(|p| p.is_battle());
        match code {
            HYENA | MOMONGA if attacks => {
                let prey = ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) < ctx.data(code).attack) || ctx.monsters(ctx.opp).is_empty();
                Some(if prey { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE })
            }
            HYENA | MOMONGA | LACOODA => Some(Position::FACE_UP_DEFENSE),
            GALLIS => Some(if ctx.monsters(ctx.opp).is_empty() && attacks { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE }),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = t.ctx;
        // A Tuner is turned up for what it makes, a pack beast for what it beats.
        !(ctx.is(card, BERSERK_GORILLA) && card.position.face_up)
            && !(!card.position.face_up && [KEY_MOUSE, ELEPHUN, LACOODA, CATNIPPED_KITTY].iter().any(|c| ctx.is(card, *c)))
    }
}

impl Pilot {
    /// What the Cat brings: a pair that tunes, alone or with what lies there, or the sisters of a Lacooda.
    fn litter(&self, t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        let first = t.decision.selected.is_empty();
        if first {
            let mut offered: Vec<u32> = t.choices().flat_map(|(_, c)| c.card.iter().chain(c.members.iter())).filter_map(|m| m.code).map(|c| ctx.canonical(c)).collect();
            offered.sort_unstable();
            let mut best: Option<(f64, (u32, u32))> = None;
            for (i, a) in offered.iter().enumerate() {
                for b in &offered[i + 1..] {
                    let worth = self.litter_worth(t, *a, *b);
                    if best.is_none_or(|found| worth > found.0) {
                        best = Some((worth, (*a, *b)));
                    }
                }
            }
            self.pair.set(best.map(|(_, pair)| pair));
        }
        let wanted = self.pair.get().map(|(a, b)| if first { a } else { b });
        if wanted == Some(code) { 9000.0 } else { ctx.data(code).attack as f64 / 10.0 }
    }

    fn litter_worth(&self, t: &Turn, a: u32, b: u32) -> f64 {
        let ctx = t.ctx;
        let mut there: Vec<Body> = bodies(t).into_iter().filter(|b| b.by.is_none()).collect();
        let lacoodas = there.iter().filter(|b| b.code == LACOODA).count() + [a, b].iter().filter(|c| **c == LACOODA).count();
        for code in [a, b] {
            there.push(Body { code, level: ctx.data(code).level, price: 0.0, by: None });
        }
        let worth = |code: u32| self.worth(&ctx, code);
        let made = tuned(&ctx, &there, &worth, &|e, tuner, others| asks(&ctx, e, tuner, others)).map_or(0.0, |m| m.gain);
        let cards = if lacoodas >= 3 { 3400.0 } else { 0.0 };
        made.max(cards) + (ctx.data(a).attack + ctx.data(b).attack) as f64 / 20.0
    }
}

/// The dead Bazoo may eat: not those that come back from the Graveyard.
fn eaten(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).is_monster() && !matches!(code, GREEN_BABOON | YELLOW_BABOON | KING_OF_THE_BEASTS | RESCUE_CAT)
}

fn banished<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.pile(ctx.me, Location::Banished).into_iter().filter(|c| c.code.is_some_and(|k| is_beast(ctx, k))).collect()
}

/// The monster whose Summon opened this window.
trait Event {
    fn event_is(&self, code: u32) -> bool;
}

impl Event for Ctx<'_> {
    fn event_is(&self, code: u32) -> bool {
        self.obs.event_cards.iter().any(|(at, c)| at.controller == self.me && c.map(|c| self.canonical(c)) == Some(code))
    }
}
