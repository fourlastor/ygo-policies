//! The `lightsworn-rearguard` theme: the Deck goes to the Graveyard, and the
//! Graveyard wins: four different Lightsworn there let Judgment Dragon come.
//!
//! What the pilot does. The Dragon comes as soon as he may; he sweeps the
//! field when they lose more by it than we do, and what else the turn has
//! follows him. Cards that mill come before the Summon, Wulf pays every
//! discard, and Lumina calls back the best attacker, Wulf himself if he was
//! the price. A Lightsworn that has done its work is the Tribute for Celestia,
//! Monster Gate or Vanquishing Light. Every play that sends cards from the
//! Deck asks first how many turns the rest lasts ([`lasts`]): two are enough,
//! one if they are nearly beaten.
//!
//! Below it stands the hand-made deck's strategy (`decks::lightsworn`).
use ygo_policies::agent::{Outcome, Response, Turn};
use ygo_policies::cards::{attributes, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::lightsworn::Lightsworn;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;
use ygo_policies::tactics::default_outcome;
use ygo_policies::Strategy;

const AURKUS: u32 = 7183277;
const BECKONING_LIGHT: u32 = 16255442;
const BLASTING_THE_RUINS: u32 = 21466326;
const CARD_TROOPER: u32 = 85087012;
const CELESTIA: u32 = 94381039;
const CHAOS_SORCERER: u32 = 9596126;
const CHARGE_OF_THE_LIGHT_BRIGADE: u32 = 94886282;
const EHREN: u32 = 44178886;
const FIEND_COMEDIAN: u32 = 81172176;
const GAROTH: u32 = 59019082;
const GLORIOUS_ILLUSION: u32 = 61962135;
const GRAGONITH: u32 = 21785144;
const HONEST: u32 = 37742478;
const JAIN: u32 = 96235275;
const JENIS: u32 = 83725008;
const JUDGMENT_DRAGON: u32 = 57774843;
const LIGHTSWORN_BARRIER: u32 = 22201234;
const LIGHTSWORN_SABRE: u32 = 30502181;
const LIGHT_SPIRAL: u32 = 35577420;
const LUMINA: u32 = 95503687;
const LYLA: u32 = 22624373;
const MONSTER_GATE: u32 = 43040603;
const MONSTER_REINCARNATION: u32 = 74848038;
const NECRO_GARDNA: u32 = 4906301;
const NEEDLEBUG_NEST: u32 = 84968490;
const PLAGUESPREADER: u32 = 33420078;
const POT_OF_BENEVOLENCE: u32 = 51790181;
const RAY_OF_HOPE: u32 = 82529174;
const REALM_OF_LIGHT: u32 = 36099620;
const REASONING: u32 = 58577036;
const RINYAN: u32 = 38815069;
const RYKO: u32 = 21502796;
const SHIRE: u32 = 2420921;
const SOLAR_RECHARGE: u32 = 691925;
const THE_TRANSMIGRATION_PROPHECY: u32 = 46652477;
const VANQUISHING_LIGHT: u32 = 32233746;
const WULF: u32 = 58996430;
const SET_LIGHTSWORN: u16 = 0x38;

fn is_sworn(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).is_monster() && ctx.data(code).in_set(SET_LIGHTSWORN)
}

/// Cards a face-up copy sends from our Deck in each of our End Phases.
fn mills(code: u32) -> i32 {
    match code {
        JUDGMENT_DRAGON => 4,
        LYLA | LUMINA | EHREN | GRAGONITH => 3,
        JAIN | AURKUS | SHIRE => 2,
        _ => 0,
    }
}

fn face_up<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).collect()
}

fn stands(ctx: &Ctx, code: u32) -> bool {
    face_up(ctx).into_iter().any(|c| ctx.is(c, code))
}

/// Cards our next End Phase takes, as the field stands. Garoth sends two
/// more, and draws, for every other Lightsworn that sends some.
fn pending(ctx: &Ctx) -> i32 {
    let ours = face_up(ctx);
    let garoth = ours.iter().filter(|c| ctx.is(c, GAROTH)).count() as i32;
    let millers = ours.iter().filter_map(|c| c.code.map(|k| ctx.canonical(k))).filter(|k| mills(*k) > 0);
    let illusions = ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, GLORIOUS_ILLUSION)).count() as i32;
    millers.map(|k| mills(k) + if k == JUDGMENT_DRAGON { 0 } else { 3 * garoth }).sum::<i32>() + 2 * illusions
}

/// How many turns of ours after this one the Deck lasts, if `now` cards go at
/// once and `each` in every End Phase.
fn lasts(ctx: &Ctx, now: i32, each: i32) -> i32 {
    let left = ctx.deck_size(ctx.me) as i32 - now - each;
    if left < 1 { 0 } else { 1 + (left - 1) / (each + 1) }
}

/// The turns our attackers need for their Life Points, `more` ATK added, if
/// what stands before them takes a third of it.
fn needs(ctx: &Ctx, more: i32) -> i32 {
    let ours: i32 = face_up(ctx).into_iter().filter(|c| c.position.attack).map(|c| c.attack.max(0)).sum::<i32>() + more;
    let through = if ctx.monsters(ctx.opp).is_empty() { ours } else { ours * 2 / 3 };
    (ctx.opp_lp() + through.max(500) - 1) / through.max(500)
}

/// The Deck can pay `now` cards at once and `each` more in every End Phase.
fn affords(ctx: &Ctx, now: i32, each: i32) -> bool {
    let turns = lasts(ctx, now, pending(ctx) + each);
    turns >= 2 || turns == 1 && needs(ctx, 0) <= 2
}

/// The different Lightsworn in our Graveyard.
fn names(ctx: &Ctx) -> Vec<u32> {
    let mut names: Vec<u32> = ctx.graveyard(ctx.me).into_iter().filter_map(|c| c.code.map(|k| ctx.canonical(k))).filter(|k| is_sworn(ctx, *k)).collect();
    names.sort_unstable();
    names.dedup();
    names
}

fn buried(ctx: &Ctx, code: u32) -> usize {
    ctx.count_in(ctx.me, Location::Graveyard, code)
}

fn held(ctx: &Ctx, code: u32) -> usize {
    ctx.count_in(ctx.me, Location::Hand, code)
}

/// ATK that Realm of Light gives each Lightsworn.
fn glow(ctx: &Ctx) -> i32 {
    ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, REALM_OF_LIGHT)).map(|c| 100 * c.counters as i32).sum()
}

/// ATK it attacks with once it stands.
fn strikes(ctx: &Ctx, code: u32) -> i32 {
    let base = ctx.data(code).attack;
    base + if is_sworn(ctx, code) { glow(ctx) } else { 0 }
        + match code {
            JAIN => 300,
            GRAGONITH | SHIRE => 300 * names(ctx).len() as i32,
            CARD_TROOPER if ctx.main1() => 1500,
            _ => 0,
        }
}

fn beats(ctx: &Ctx, attack: i32, target: &CardView) -> bool {
    attack > ctx.battle_stat(target) && !ctx.battle_proof(target)
}

/// What the Dragon's sweep takes from them, less what it takes from us, in cards.
fn sweep(ctx: &Ctx) -> f64 {
    let theirs: f64 = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, JUDGMENT_DRAGON, false, true)).map(|c| {
        if c.position.face_up { (c.attack.max(c.defense) as f64 / 1700.0).clamp(0.5, 2.0) } else { 0.9 }
    }).sum::<f64>()
        + ctx.spell_traps(ctx.opp).into_iter().map(|c| if ctx.is_attack_lock(c) { 1.8 } else if c.position.face_up { 0.6 } else { 0.9 }).sum::<f64>();
    let hungry = lasts(ctx, 0, pending(ctx)) < 2;
    let ours: f64 = ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.is(c, JUDGMENT_DRAGON)).map(|c| {
        let mills = c.code.map_or(0, |k| mills(ctx.canonical(k)));
        if hungry && mills > 0 && c.position.face_up { 0.2 } else { (c.attack.max(500) as f64 / 2000.0).min(1.5) }
    }).sum::<f64>()
        + ctx.spell_traps(ctx.me).into_iter().map(|c| if c.position.face_up { 0.3 } else { 0.8 }).sum::<f64>();
    theirs - ours
}

/// ATK a Normal Summon of this turn would still add.
fn follows(ctx: &Ctx) -> i32 {
    if ctx.obs.summon_used {
        return 0;
    }
    ctx.hand_codes().into_iter().map(|k| ctx.canonical(k)).filter(|k| ctx.data(*k).is_monster() && ctx.data(*k).level <= 4 && *k != WULF).map(|k| strikes(ctx, k)).max().unwrap_or(0)
}

/// The Dragon, on the field or about to be, should sweep it.
fn sweeps(ctx: &Ctx, dragons: i32) -> bool {
    if ctx.my_lp() <= 1000 || !ctx.main1() && ctx.phase() != Some(Phase::Main2) {
        return false;
    }
    let gain = sweep(ctx);
    let wins = ctx.main1() && ctx.obs.turn > 1 && !(ctx.monsters(ctx.opp).is_empty() && ctx.attack_locks().is_empty()) && 3000 * dragons + follows(ctx) >= ctx.opp_lp();
    // What stands above him goes no other way.
    let above = ctx.opp_best_attack() >= 3000 || ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_proof(c));
    wins || gain >= 0.9 || gain >= 0.3 && (ctx.my_lp() > 3000 || above)
}

/// The Dragon in the hand may be Summoned, and the Deck bears him.
fn dragon_comes(ctx: &Ctx) -> bool {
    let open = ctx.monsters(ctx.opp).is_empty() && ctx.attack_locks().is_empty();
    let ours: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
    if ctx.main1() && open && ours + 3000 >= ctx.opp_lp() {
        return true;
    }
    let turns = lasts(ctx, 0, pending(ctx) + 4);
    turns >= 2 || turns >= 1 && needs(ctx, 3000) <= 2 || lasts(ctx, 0, 4) >= 1 && sweeps(ctx, 1)
}

/// How gladly a card leaves the hand; below zero it is worth more than what it pays for.
fn spare(ctx: &Ctx, code: u32) -> f64 {
    let names = names(ctx);
    let double = held(ctx, code) > 1;
    let summons = ctx.hand_codes().into_iter().filter(|k| ctx.data(*k).is_monster() && ctx.data(*k).level <= 4 && ctx.canonical(*k) != WULF).count();
    match code {
        WULF => 1000.0,
        NECRO_GARDNA => 900.0,
        PLAGUESPREADER => 850.0,
        REALM_OF_LIGHT => if double || ctx.face_up_on_field(ctx.me, REALM_OF_LIGHT) { 800.0 } else { -100.0 },
        LIGHTSWORN_SABRE => if double { 600.0 } else { 350.0 },
        CELESTIA | GRAGONITH => if names.contains(&code) { 200.0 } else { 450.0 },
        JUDGMENT_DRAGON => if double && names.len() < 4 { 50.0 } else if names.len() < 2 { -50.0 } else { -2000.0 },
        HONEST => -200.0,
        FIEND_COMEDIAN | LIGHT_SPIRAL | NEEDLEBUG_NEST | BLASTING_THE_RUINS | RAY_OF_HOPE | THE_TRANSMIGRATION_PROPHECY | POT_OF_BENEVOLENCE => 150.0,
        CHAOS_SORCERER => if double { 100.0 } else { -300.0 },
        _ if is_sworn(ctx, code) => {
            let base = if summons > 2 { 500.0 } else if summons > 1 { 300.0 } else { -20.0 };
            base + if names.contains(&code) { 0.0 } else { 120.0 } + if double { 150.0 } else { 0.0 } - strikes(ctx, code) as f64 / 50.0
        }
        _ if ctx.data(code).is_monster() => 0.0,
        _ => -100.0,
    }
}

/// What a Lightsworn is worth that comes back from the Graveyard now.
fn raised(ctx: &Ctx, code: u32) -> f64 {
    let theirs = ctx.monsters(ctx.opp);
    let backrow = ctx.spell_traps(ctx.opp).len();
    let waits = held(ctx, JUDGMENT_DRAGON) > 0 && names(ctx).len() == 4 && buried(ctx, code) == 1;
    let hungry = lasts(ctx, 0, pending(ctx) + mills(code)) < 2;
    strikes(ctx, code) as f64
        + match code {
            GAROTH => 100.0,
            LYLA => 250.0 * backrow.min(2) as f64,
            EHREN if theirs.iter().any(|c| !c.position.attack) => 700.0,
            LUMINA if ctx.hand_codes().iter().any(|k| spare(ctx, ctx.canonical(*k)) > 0.0) => 1200.0,
            JENIS => 700.0,
            GRAGONITH => -300.0,
            _ => 0.0,
        }
        - if waits { 1800.0 } else { 0.0 }
        - if hungry { 350.0 * mills(code) as f64 } else { 0.0 }
}

/// The best Lightsworn of the Graveyard, up to a Level.
fn best_raised<'a>(ctx: &Ctx<'a>, level: u32) -> Option<&'a CardView> {
    ctx.graveyard(ctx.me)
        .into_iter()
        .filter(|c| c.code.map_or(false, |k| is_sworn(ctx, k)) && ctx.view_data(c).level <= level)
        .max_by(|a, b| raised(ctx, ctx.canonical(a.code.unwrap_or(0))).total_cmp(&raised(ctx, ctx.canonical(b.code.unwrap_or(0)))))
}

/// Lyla lies down for a card of theirs, and does not rise in our next turn
/// either: two attacks. She strikes first, and keeps standing when that is
/// what wins, or when the Deck has no time for it.
fn lyla_fights(ctx: &Ctx, lyla: &CardView) -> bool {
    let theirs = ctx.monsters(ctx.opp);
    if ctx.obs.turn == 1 || !ctx.attack_locks().is_empty() || !lyla.position.attack {
        return false;
    }
    let open = theirs.is_empty();
    let short = lasts(ctx, 0, pending(ctx)) <= 2 || ctx.opp_lp() <= 2 * lyla.attack;
    if !ctx.main1() {
        return open && short;
    }
    let others: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| c.at != lyla.at && ctx.can_attack(c)).map(|c| c.attack).sum();
    let strikes = open || theirs.iter().any(|m| beats(ctx, lyla.attack, m));
    ctx.can_attack(lyla) && strikes && (others < 3000 || open && short)
}

/// What a monster of ours is worth staying: who has done its work goes first.
fn stays(ctx: &Ctx, card: &CardView) -> f64 {
    let code = ctx.canonical(card.code.unwrap_or(0));
    let done = match code {
        RYKO if card.position.face_up => -400.0,
        LUMINA if ctx.obs.summon_used => -200.0,
        LYLA if !card.position.attack => -900.0,
        _ => 0.0,
    };
    let hungry = lasts(ctx, 0, pending(ctx)) < 2;
    card.attack.max(ctx.data(code).attack).max(if code == JENIS { 1500 } else { 0 }) as f64 + done - if hungry { 400.0 * mills(code) as f64 } else { 0.0 }
}

/// The Lightsworn we would rather lose than another.
fn fodder<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.monsters(ctx.me)
        .into_iter()
        .filter(|c| c.code.map_or(false, |k| is_sworn(ctx, k)))
        .min_by(|a, b| stays(ctx, a).total_cmp(&stays(ctx, b)))
}

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Lightsworn>::default()]))
}

impl Pilot {
    /// What Beckoning Light would change the hand into, and what for.
    fn beckons(&self, ctx: &Ctx) -> f64 {
        let worth = |code: u32, nth: usize| match ctx.canonical(code) {
            JUDGMENT_DRAGON => if names(ctx).len() >= 4 { 3000.0 } else { 1000.0 },
            HONEST => if nth == 0 { 1500.0 } else { 700.0 },
            CELESTIA => 800.0,
            GRAGONITH => 700.0,
            WULF => 100.0,
            _ if ctx.data(code).is_monster() => ctx.data(code).attack as f64 / [1.3, 3.0, 6.0][nth.min(2)],
            _ => 700.0,
        };
        let sum = |codes: &[u32]| {
            let mut bodies = 0;
            codes.iter().map(|k| {
                let k = ctx.canonical(*k);
                let nth = codes.iter().take_while(|c| **c != k).count().min(0) + bodies;
                if ctx.data(k).is_monster() && ctx.data(k).level <= 4 && k != HONEST { bodies += 1; }
                worth(k, if k == HONEST { 0 } else { nth })
            }).sum::<f64>()
        };
        let hand = ctx.hand_codes();
        let light = |k: &u32| ctx.data(*k).is_monster() && ctx.data(*k).attribute & attributes::LIGHT != 0;
        let mut pile: Vec<u32> = ctx.graveyard(ctx.me).into_iter().filter_map(|c| c.code).chain(hand.iter().copied()).filter(light).collect();
        pile.sort_by(|a, b| worth(*b, 0).total_cmp(&worth(*a, 0)));
        // Four names stay behind for the Dragon.
        pile.truncate(hand.len());
        let mut before = hand.clone();
        before.sort_by(|a, b| worth(*b, 0).total_cmp(&worth(*a, 0)));
        sum(&pile) - sum(&before)
    }

    /// How a Normal Summon does against what stands there.
    fn attacks(&self, ctx: &Ctx, code: u32) -> f64 {
        let theirs = ctx.monsters(ctx.opp);
        let backrow = ctx.spell_traps(ctx.opp).len();
        let light = ctx.data(code).attribute & attributes::LIGHT != 0;
        let strikes = strikes(ctx, code) + if light && held(ctx, HONEST) > 0 { ctx.opp_best_attack() } else { 0 };
        let shuffles = code == EHREN && theirs.iter().any(|c| !c.position.attack);
        let result = if theirs.is_empty() || theirs.iter().all(|c| beats(ctx, strikes, c)) {
            900.0
        } else if theirs.iter().any(|c| beats(ctx, strikes, c)) || shuffles {
            500.0
        } else {
            -100.0
        };
        1000.0 + result + strikes.min(3000) as f64 / 10.0
            + match code {
                LYLA => 200.0 * backrow.min(2) as f64,
                GAROTH if face_up(ctx).iter().any(|c| c.code.map_or(false, |k| mills(ctx.canonical(k)) > 0)) => 150.0,
                EHREN if shuffles => 300.0,
                _ => 0.0,
            }
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            JUDGMENT_DRAGON => 3300,
            CHAOS_SORCERER => 2300,
            CARD_TROOPER => 1500,
            JENIS => 1500,
            REALM_OF_LIGHT => if ctx.face_up_on_field(ctx.me, REALM_OF_LIGHT) { 200 } else { 1200 },
            LIGHTSWORN_SABRE => 900,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|k| ctx.canonical(k)) else { return false };
        let main = ctx.my_turn() && matches!(ctx.phase(), Some(Phase::Main1 | Phase::Main2));
        if !main || choice.kind != ChoiceKind::Activate {
            return false;
        }
        let from = choice.at().map(|at| at.location);
        match code {
            JUDGMENT_DRAGON => from == Some(Location::MonsterZone) && !sweeps(&ctx, 1),
            LYLA => t.view(choice).map_or(false, |c| lyla_fights(&ctx, c)),
            SOLAR_RECHARGE | CHARGE_OF_THE_LIGHT_BRIGADE => !affords(&ctx, 4, 0),
            REALM_OF_LIGHT => from == Some(Location::Hand) && ctx.face_up_on_field(ctx.me, REALM_OF_LIGHT),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if t.decision.kind != DecisionKind::Idle {
            return None;
        }
        // The Dragon first: what comes after him survives his sweep.
        if let Some(i) = t.activate_from(JUDGMENT_DRAGON, Location::MonsterZone).filter(|_| sweeps(&ctx, face_up(&ctx).iter().filter(|c| ctx.is(c, JUDGMENT_DRAGON)).count() as i32)) {
            return t.pick(i);
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(JUDGMENT_DRAGON), Some(Location::Hand)) {
            if dragon_comes(&ctx) {
                return t.pick(i);
            }
        }
        let empty = ctx.deck_size(ctx.me) as i32;
        // Cards go back before the Deck is empty.
        if empty <= 12 {
            for code in [POT_OF_BENEVOLENCE, THE_TRANSMIGRATION_PROPHECY, RAY_OF_HOPE] {
                if let Some(i) = t.activate(code).filter(|_| empty <= 8 || buried(&ctx, JUDGMENT_DRAGON) > 0) {
                    return t.pick(i);
                }
            }
        }
        if !ctx.face_up_on_field(ctx.me, REALM_OF_LIGHT) {
            if let Some(i) = t.activate_from(REALM_OF_LIGHT, Location::Hand) {
                return t.pick(i);
            }
        }
        let hand: Vec<u32> = ctx.hand_codes().into_iter().map(|k| ctx.canonical(k)).collect();
        let bodies = hand.iter().filter(|k| is_sworn(&ctx, **k) && ctx.data(**k).level <= 4 && **k != WULF).count();
        let discards = hand.iter().filter(|k| is_sworn(&ctx, **k)).count();
        if affords(&ctx, 4, 0) {
            let price = hand.contains(&WULF) || bodies >= 2 || discards >= 1 && (ctx.obs.summon_used || bodies == 0 || !face_up(&ctx).is_empty());
            if let Some(i) = t.activate(SOLAR_RECHARGE).filter(|_| price) {
                return t.pick(i);
            }
            if let Some(i) = t.activate(CHARGE_OF_THE_LIGHT_BRIGADE) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(MONSTER_REINCARNATION) {
            let ready = names(&ctx).len() >= 4;
            let best = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.is(c, JUDGMENT_DRAGON) && ready || ctx.is(c, CHAOS_SORCERER) || ctx.is(c, HONEST)).max_by_key(|c| (ctx.is(c, JUDGMENT_DRAGON), ctx.view_data(c).attack));
            if let Some(best) = best.filter(|_| hand.iter().any(|k| *k != MONSTER_REINCARNATION && spare(&ctx, *k) > 0.0)) {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        if let Some(i) = t.activate(BECKONING_LIGHT).filter(|_| self.beckons(&ctx) >= 1300.0) {
            return t.pick(i);
        }
        // More of the Deck, while there is one.
        let theirs = ctx.graveyard(ctx.opp).len() as i32;
        if let Some(i) = t.activate(FIEND_COMEDIAN).filter(|_| theirs >= 3 && affords(&ctx, theirs, 0) && empty - theirs >= 12) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(NEEDLEBUG_NEST).filter(|_| empty >= 18) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(BLASTING_THE_RUINS) {
            return t.pick(i);
        }
        if ctx.main1() && empty >= 14 {
            if let Some(i) = t.activate(REASONING) {
                return t.pick(i);
            }
        }
        // Someone back from the Graveyard, for an attack or a Tribute.
        if ctx.main1() && ctx.obs.turn > 1 && ctx.free_monster_zones(ctx.me) > 0 && affords(&ctx, 0, 2) {
            if let Some(i) = t.activate(GLORIOUS_ILLUSION) {
                if let Some(best) = best_raised(&ctx, 12).filter(|c| raised(&ctx, ctx.canonical(c.code.unwrap_or(0))) >= 1500.0) {
                    return t.pick_targeting(i, vec![best.at]);
                }
            }
        }
        if let Some(i) = t.activate_from(LUMINA, Location::MonsterZone).filter(|_| ctx.main1() || ctx.monsters(ctx.me).len() < 2) {
            let price = hand.iter().copied().max_by(|a, b| spare(&ctx, *a).total_cmp(&spare(&ctx, *b)));
            let back = best_raised(&ctx, 4).map_or(0.0, |c| raised(&ctx, ctx.canonical(c.code.unwrap_or(0))));
            let back = if price == Some(WULF) { back.max(raised(&ctx, WULF)) } else { back };
            if price.map_or(false, |k| back + spare(&ctx, k) >= 1400.0) && affords(&ctx, 0, 0) {
                return t.pick(i);
            }
        }
        if ctx.main1() && empty >= 14 && ctx.obs.turn > 1 {
            if let Some(i) = t.activate(MONSTER_GATE) {
                let spent = ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.is(c, JUDGMENT_DRAGON)).min_by(|a, b| stays(&ctx, a).total_cmp(&stays(&ctx, b)));
                if let Some(spent) = spent.filter(|c| stays(&ctx, c) <= 1300.0) {
                    return t.pick_targeting(i, vec![spent.at]);
                }
            }
        }
        if let Some(i) = t.activate_from(LYLA, Location::MonsterZone) {
            if let Some(target) = ctx.spell_traps(ctx.opp).into_iter().filter(|c| ctx.reaches(c, LYLA, true, true)).max_by_key(|c| ctx.threat(c)) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        // A LIGHT and a DARK monster that nobody waits for.
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(CHAOS_SORCERER), Some(Location::Hand)) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(CHAOS_SORCERER, Location::MonsterZone) {
            let target = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, CHAOS_SORCERER, true, false)).max_by_key(|c| ctx.threat(c));
            if let Some(target) = target.filter(|c| c.attack >= 2300 || !ctx.main1() || ctx.battle_proof(c)) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        let up = c.kind == ChoiceKind::NormalSummon;
        let theirs = ctx.monsters(ctx.opp);
        let cards = theirs.len() + ctx.spell_traps(ctx.opp).len();
        let names = names(&ctx).len() as i32;
        // Anyone will do for the last attack.
        let ours: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
        if up && ctx.data(code).level <= 4 && ctx.main1() && ctx.obs.turn > 1 && theirs.is_empty() && ctx.attack_locks().is_empty() && ours + strikes(&ctx, code) >= ctx.opp_lp() {
            return Some(Some(6000.0 - ctx.data(code).attack as f64 / 10.0));
        }
        if up && is_sworn(&ctx, code) && !affords(&ctx, 0, mills(code) + if code == GAROTH { 2 } else { 0 }) {
            return Some(None);
        }
        Some(match code {
            LUMINA if up => {
                let price = ctx.hand_codes().into_iter().map(|k| ctx.canonical(k)).filter(|k| *k != LUMINA).max_by(|a, b| spare(&ctx, *a).total_cmp(&spare(&ctx, *b)));
                let back = best_raised(&ctx, 4).map_or(0.0, |c| raised(&ctx, ctx.canonical(c.code.unwrap_or(0))));
                let back = if price == Some(WULF) { back.max(raised(&ctx, WULF)) } else { back };
                Some(if price.map_or(false, |k| back + spare(&ctx, k) >= 1400.0) { 2900.0 } else if theirs.is_empty() { 1500.0 } else { 700.0 })
            }
            LUMINA => None,
            CELESTIA if up => fodder(&ctx).filter(|c| cards >= 2 && stays(&ctx, c) <= 2100.0 || cards == 1 && !theirs.is_empty() && stays(&ctx, c) <= 1600.0).map(|c| 3400.0 - stays(&ctx, c) / 10.0),
            GRAGONITH if up => ctx.monsters(ctx.me).into_iter().map(|c| stays(&ctx, c)).min_by(f64::total_cmp).filter(|cost| (2000 + 300 * names + glow(&ctx)) as f64 >= cost + 900.0).map(|_| 2100.0 + 300.0 * names as f64),
            CELESTIA | GRAGONITH | WULF | CHAOS_SORCERER | JUDGMENT_DRAGON => None,
            RYKO if up => None,
            RYKO => Some(if cards > 0 { 1750.0 } else { 1300.0 }),
            JENIS if up => None,
            JENIS => Some(1600.0),
            AURKUS if up => None,
            AURKUS => Some(900.0),
            RINYAN if up => None,
            RINYAN => Some(if ctx.deck_size(ctx.me) <= 15 { 1650.0 } else { 500.0 }),
            SHIRE if up => (names >= 4).then(|| self.attacks(&ctx, code)),
            SHIRE => Some(600.0),
            CARD_TROOPER if up => Some(if ctx.main1() && affords(&ctx, 3, 0) { self.attacks(&ctx, code) + 300.0 } else { 600.0 }),
            JAIN | GAROTH | LYLA | EHREN if up => Some(self.attacks(&ctx, code)),
            JAIN | GAROTH | LYLA | EHREN => None,
            HONEST | PLAGUESPREADER => None,
            NECRO_GARDNA if up => None,
            NECRO_GARDNA => (ctx.monsters(ctx.me).is_empty() && !theirs.is_empty()).then_some(500.0),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(c.code()?) {
            JUDGMENT_DRAGON => Some(dragon_comes(&ctx)),
            CHAOS_SORCERER => Some(true),
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        if matches!(code, JENIS | AURKUS) {
            return Some(Position::FACE_UP_DEFENSE);
        }
        if !is_sworn(&ctx, code) && code != JUDGMENT_DRAGON {
            return None;
        }
        let theirs = ctx.monsters(ctx.opp);
        let strikes = strikes(&ctx, code);
        // A field another attacker opens is open for this one too.
        let opened = ctx.my_best_attack() > ctx.opp_best_attack() && theirs.len() <= ctx.monsters(ctx.me).len();
        let now = ctx.my_turn() && ctx.main1() && ctx.obs.turn > 1 && (opened || theirs.iter().any(|c| beats(&ctx, strikes, c)));
        Some(if now || theirs.is_empty() || strikes >= ctx.opp_best_attack() { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE })
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let code = ctx.canonical(attacker.code?);
        let trick = self.attack_trick(ctx, attacker);
        if code == EHREN && !target.position.attack {
            return Some(Outcome::Win { trick: false });
        }
        if code == JAIN {
            let mut brave = attacker.clone();
            brave.attack += 300;
            return Some(default_outcome(ctx, &brave, target, trick));
        }
        Some(default_outcome(ctx, attacker, target, trick))
    }

    fn attack_trick(&self, ctx: &Ctx, attacker: &CardView) -> i32 {
        let light = ctx.view_data(attacker).attribute & attributes::LIGHT != 0;
        if light && held(ctx, HONEST) > 0 { ctx.opp_best_attack() } else { 0 }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let from = choice.at().map(|at| at.location);
        let set = t.view(choice).map_or(false, |c| !c.position.face_up);
        Some(match code {
            LIGHTSWORN_BARRIER => match ctx.incoming_attack() {
                Some((a, Some(target))) if affords(&ctx, 2, 0) && (ctx.attack_hurts(a, Some(target)) || a.attack >= ctx.my_lp()) => Response::targeting(75.0, vec![a.at]),
                _ => Response::no(),
            },
            VANQUISHING_LIGHT => {
                let Some((card, theirs)) = staples::opponent_summoning(&ctx) else { return Some(Response::no()) };
                let data = ctx.data(theirs);
                let threat = card.attack.max(data.attack) + if data.is(types::EXTRA) { 700 } else if data.is(types::EFFECT) { 200 } else { 0 };
                let price = fodder(&ctx).map_or(5000.0, |c| stays(&ctx, c));
                if threat >= 1900 && threat as f64 >= price || threat >= 1500 && price <= 1000.0 { Response::new(80.0) } else { Response::no() }
            }
            GLORIOUS_ILLUSION if set => {
                let Some(best) = best_raised(&ctx, 12).filter(|_| ctx.free_monster_zones(ctx.me) > 0 && affords(&ctx, 0, 2)) else { return Some(Response::no()) };
                let direct = matches!(ctx.incoming_attack(), Some((a, None)) if a.attack >= 1500 || a.attack >= ctx.my_lp());
                let ending = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
                if direct || ending { Response::targeting(if direct { 60.0 } else { 30.0 }, vec![best.at]) } else { Response::no() }
            }
            // The sweep first, if he waits in the hand; else at the price of nothing.
            BECKONING_LIGHT => {
                let ending = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
                if ending && self.beckons(&ctx) >= 2200.0 { Response::new(28.0) } else { Response::no() }
            }
            NEEDLEBUG_NEST => if !ctx.my_turn() && ctx.phase() == Some(Phase::End) && ctx.deck_size(ctx.me) >= 18 { Response::new(27.0) } else { Response::no() },
            BLASTING_THE_RUINS => Response::new(200.0),
            FIEND_COMEDIAN | RAY_OF_HOPE | THE_TRANSMIGRATION_PROPHECY => Response::no(),
            LIGHT_SPIRAL => if ctx.phase() == Some(Phase::End) { Response::new(15.0) } else { Response::no() },
            // Milled, it finds its bearer.
            LIGHTSWORN_SABRE if from == Some(Location::Graveyard) => {
                let bearer = face_up(&ctx).into_iter().filter(|c| c.code.map_or(false, |k| is_sworn(&ctx, k))).max_by_key(|c| (c.position.attack, c.attack));
                bearer.map_or(Response::no(), |c| Response::targeting(90.0, vec![c.at]))
            }
            NECRO_GARDNA if from == Some(Location::Graveyard) => match ctx.incoming_attack() {
                Some((a, target)) if a.attack >= ctx.my_lp() && target.is_none() => Response::new(90.0),
                Some((a, target)) if ctx.attack_hurts(a, target) && !(target.map_or(false, |c| stays(&ctx, c) <= 700.0)) => Response::new(55.0),
                _ => Response::no(),
            },
            CELESTIA => {
                let cards = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
                if cards > 0 && lasts(&ctx, 4, pending(&ctx)) >= 1 { Response::new(110.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        (ctx.canonical(t.decision.subject?) == CELESTIA).then(|| lasts(&ctx, 4, pending(&ctx)) >= 1 && ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len() > 0)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let last = t.memory.last_activated.map(|k| ctx.canonical(k));
        let backrow = ctx.spell_traps(ctx.opp).len();
        match (t.decision.hint, member.at.location) {
            (Hint::AddToHand, Location::Deck) if is_sworn(&ctx, code) => {
                let hand = ctx.hand_codes();
                let pays = hand.iter().any(|k| spare(&ctx, ctx.canonical(*k)) > 0.0);
                Some(match code {
                    LUMINA if pays && !stands(&ctx, LUMINA) => 3000.0,
                    WULF => if held(&ctx, SOLAR_RECHARGE) > 0 && !hand.iter().any(|k| is_sworn(&ctx, *k)) { 2500.0 } else { 100.0 },
                    LYLA => if backrow > 0 { 2300.0 } else { 1900.0 },
                    GAROTH => if face_up(&ctx).iter().any(|c| c.code.map_or(false, |k| mills(ctx.canonical(k)) > 0)) { 2400.0 } else { 2100.0 },
                    JAIN => 2200.0,
                    LUMINA => 2050.0,
                    EHREN => if ctx.monsters(ctx.opp).iter().any(|c| !c.position.attack) { 2350.0 } else { 1700.0 },
                    RYKO => if ctx.opp_best_attack() > 2100 { 2360.0 } else { 1500.0 },
                    _ => 800.0,
                } - if held(&ctx, code) > 0 { 500.0 } else { 0.0 })
            }
            (Hint::Discard, Location::Hand) => Some(spare(&ctx, code)),
            (Hint::ToGraveyard, Location::Hand) => Some(spare(&ctx, code)),
            (Hint::SpecialSummon | Hint::Target, Location::Graveyard) if matches!(last, Some(LUMINA | GLORIOUS_ILLUSION)) => Some(raised(&ctx, code)),
            // What Beckoning Light and Reincarnation bring home.
            (Hint::AddToHand | Hint::ReturnToHand, Location::Graveyard) => Some(match code {
                JUDGMENT_DRAGON => 5000.0,
                HONEST => 3000.0,
                CHAOS_SORCERER => 2500.0,
                LUMINA => 2600.0,
                CELESTIA => 2000.0,
                WULF => 300.0,
                _ if is_sworn(&ctx, code) => strikes(&ctx, code) as f64 - if buried(&ctx, code) == 1 && names(&ctx).len() <= 4 { 900.0 } else { 0.0 },
                _ => 500.0,
            }),
            // Back into the Deck: the Dragon, then doubles.
            (Hint::ToDeck | Hint::Target, Location::Graveyard) if matches!(last, Some(POT_OF_BENEVOLENCE | RAY_OF_HOPE | THE_TRANSMIGRATION_PROPHECY)) => Some(match code {
                JUDGMENT_DRAGON => 5000.0,
                HONEST => 3000.0,
                _ if is_sworn(&ctx, code) && buried(&ctx, code) > 1 => 2500.0,
                _ if is_sworn(&ctx, code) => 100.0,
                NECRO_GARDNA => 50.0,
                SOLAR_RECHARGE => 400.0,
                _ => 1000.0,
            }),
            (Hint::ToDeck | Hint::Target, Location::Graveyard) if last == Some(RINYAN) => Some(if buried(&ctx, code) > 1 { 2000.0 } else { 0.0 } + ctx.data(code).attack as f64 / 10.0),
            // The price of Chaos Sorcerer: never the fourth name.
            (Hint::Banish, Location::Graveyard) => Some(match code {
                PLAGUESPREADER => -100.0,
                NECRO_GARDNA => -300.0,
                CHAOS_SORCERER => -50.0,
                HONEST => -100.0,
                JUDGMENT_DRAGON => -600.0,
                _ if is_sworn(&ctx, code) && buried(&ctx, code) > 1 => -20.0,
                _ if is_sworn(&ctx, code) && names(&ctx).len() > 4 => -200.0,
                _ if is_sworn(&ctx, code) => -900.0,
                _ => return None,
            }),
            (Hint::Release | Hint::Tribute, Location::MonsterZone) => ctx.card(member.at).map(|c| if ctx.is(c, JUDGMENT_DRAGON) { -9000.0 } else { -stays(&ctx, c) }),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            // Both hands of one plan stay together: a card that mills is not worth a zone at the end.
            LIGHT_SPIRAL => Some(ctx.set_backrow(ctx.me).len() < 3),
            BLASTING_THE_RUINS => Some(ctx.graveyard(ctx.me).len() >= 22),
            _ => None,
        }
    }
}
