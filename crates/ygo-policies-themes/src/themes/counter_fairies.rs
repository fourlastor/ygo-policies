//! The `counter-fairies` theme: beside the right Fairy a Counter Trap pays
//! twice.
//!
//! What the pilot does. Each Counter Trap has a price ([`price`]): the card,
//! what it costs besides (Life Points, a card of the hand, the card they
//! draw), less what Artemis, Meltiel, Layard and Voltanis give for it once it
//! has resolved ([`pays`]). What it would stop is weighed in the same coin,
//! an activation by what it takes from us or gives them ([`stopped`]), a
//! Summon by what the monster is ([`arrival`]); the Trap goes when that is
//! more, and of several the one with the most left over. So a Trap waits for
//! the play that matters while no Fairy stands there, and goes at nearly
//! anything beside one.
//!
//! In its own turn: The Sanctuary in the Sky by Zeradias, the Fairy that
//! draws while she can stand there, else the body that holds, and the Traps
//! Set, the best first ([`readiness`]). Voltanis comes when what
//! he destroys is worth the Fairies he costs ([`verdict`]); Nova Summoner
//! attacks whatever stands there under the Sanctuary, for Airknight Parshath.
use ygo_policies::agent::{self, Hostile, Outcome, Response, Turn};
use ygo_policies::cards::{attributes, effect_categories as cat, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, ChainLink, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase};
use ygo_policies::{knowledge, staples, Strategy};
use crate::common::battle::before_battle;
use crate::common::copies::left;

const AIRKNIGHT: u32 = 18036057;
const ARTEMIS: u32 = 32296881;
const BANISHER: u32 = 94853057;
const BLACK_HORN: u32 = 50323155;
const CARDS_FROM_THE_SKY: u32 = 54977057;
const CELESTIAL_TRANSFORMATION: u32 = 28890974;
const CHAOS_TRAP_HOLE: u32 = 11593137;
const CHIVALRY: u32 = 56532632;
const COUNTER_COUNTER: u32 = 42309337;
const DAMAGE_POLARIZER: u32 = 46031686;
const DARK_BRIBE: u32 = 77538567;
const DIMENSIONAL_FISSURE: u32 = 81674782;
const DIVINE_PUNISHMENT: u32 = 81066751;
const DIVINE_WRATH: u32 = 49010598;
const DRASTIC_DROP_OFF: u32 = 4440873;
const FORCED_BACK: u32 = 43340443;
const GIANT_TRUNADE: u32 = 42703248;
const HARVEST: u32 = 85399281;
const HEAVY_STORM: u32 = 19613556;
const HONEST: u32 = 37742478;
const HYSTERIC_FAIRY: u32 = 21297224;
const KELBEK: u32 = 54878498;
const LAYARD: u32 = 67468948;
const LIGHT_OF_REDEMPTION: u32 = 2362787;
const MACRO_COSMOS: u32 = 30241314;
const MAGIC_DRAIN: u32 = 59344077;
const MELTIEL: u32 = 49905576;
const NEGATE_ATTACK: u32 = 14315573;
const NEO_PARSHATH: u32 = 12510878;
const NOVA_SUMMONER: u32 = 48783998;
const OHKA: u32 = 69303178;
const PULLING_THE_RUG: u32 = 34717238;
const ROYAL_SURRENDER: u32 = 56058888;
const SANCTUARY: u32 = 56433456;
const SELECTION: u32 = 30888983;
const SOLEMN_JUDGMENT: u32 = 41420027;
const SOLEMN_WARNING: u32 = 84749824;
const SPELL_VANISHING: u32 = 29735721;
const SPELL_STOPPING_STATUTE: u32 = 10069180;
const SWALLOW_FLIP: u32 = 10651797;
const TRAP_OF_BOARD_ERASER: u32 = 3055837;
const VANDALGYON: u32 = 24857466;
const VOLTANIS: u32 = 20951752;
const ZERADIAS: u32 = 12171659;

/// The Counter Traps that negate, weighed here and nowhere below.
const COUNTERS: &[u32] = &[
    BLACK_HORN,
    COUNTER_COUNTER,
    DAMAGE_POLARIZER,
    ROYAL_SURRENDER,
    SPELL_STOPPING_STATUTE,
    TRAP_OF_BOARD_ERASER,
    CHAOS_TRAP_HOLE,
    CHIVALRY,
    DARK_BRIBE,
    DIVINE_PUNISHMENT,
    DIVINE_WRATH,
    FORCED_BACK,
    MAGIC_DRAIN,
    PULLING_THE_RUG,
    SELECTION,
    SOLEMN_JUDGMENT,
    SOLEMN_WARNING,
    SPELL_VANISHING,
    SWALLOW_FLIP,
];

/// One card, in the coin all is weighed in.
const CARD: i32 = 1000;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn fairy(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).race & races::FAIRY != 0
}

/// Face-up monsters of ours by this name, with their effects.
fn standing(ctx: &Ctx, code: u32) -> i32 {
    if ctx.effects_drained() {
        return 0;
    }
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && !c.negated && ctx.is(c, code)).count() as i32
}

fn sanctuary(ctx: &Ctx) -> bool {
    ctx.face_up_on_field(ctx.me, SANCTUARY) || ctx.face_up_on_field(ctx.opp, SANCTUARY)
}

/// Whatever goes to the Graveyard is banished: Layard's supply.
fn exiled(ctx: &Ctx) -> bool {
    [DIMENSIONAL_FISSURE, MACRO_COSMOS].iter().any(|c| ctx.face_up_on_field(ctx.me, *c)) || standing(ctx, BANISHER) > 0
}

fn away(ctx: &Ctx) -> usize {
    ctx.banished(ctx.me).into_iter().filter(|c| c.position.face_up && fairy(ctx, c)).count()
}

fn is_set(ctx: &Ctx, code: u32) -> bool {
    ctx.spell_traps(ctx.me).into_iter().any(|c| !c.position.face_up && ctx.is(c, code))
}

/// What one of our cards is worth where it lies.
fn worth(ctx: &Ctx, card: &CardView) -> i32 {
    agent::value(&Pilot, ctx, None, Some(card))
}

/// Their cards, dearest first.
fn dearest(ctx: &Ctx) -> Vec<i32> {
    let mut all: Vec<i32> = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).map(|c| ctx.threat(c)).collect();
    all.sort_by_key(|w| -w);
    all
}

/// What Voltanis wins now: as many of their cards as the Fairies he costs,
/// and his own 2800 ATK, less those Fairies and himself.
fn verdict(ctx: &Ctx) -> i32 {
    let ours = ctx.monsters(ctx.me);
    let fairies = ours.iter().filter(|c| fairy(ctx, c)).count();
    if ours.is_empty() || fairies == 0 {
        return -CARD;
    }
    let struck = dearest(ctx);
    let taken: i32 = struck.iter().take(fairies).sum();
    // Alone against one small card he is not spent.
    if struck.len() < 2 && struck.first().map_or(true, |w| *w < 1900) {
        return -CARD;
    }
    taken + 2400 - ours.iter().map(|c| worth(ctx, c)).sum::<i32>() - 900
}

/// What our Fairies give once a Counter Trap has resolved.
fn pays(ctx: &Ctx) -> i32 {
    let there = !dearest(ctx).is_empty();
    let mut gain = CARD * standing(ctx, ARTEMIS);
    gain += standing(ctx, MELTIEL) * (300 + if sanctuary(ctx) && there { CARD } else { 0 });
    if standing(ctx, LAYARD) > 0 && away(ctx) >= 2 {
        gain += 2 * CARD - 600;
    }
    if ctx.in_hand(VOLTANIS) && verdict(ctx) >= 600 {
        gain += 900;
    }
    if ctx.in_hand(VANDALGYON) && !ctx.obs.chain.is_empty() {
        gain += 1500;
    }
    gain
}

/// Life Points in the same coin: dearer the fewer there are.
fn life(ctx: &Ctx, points: i32) -> i32 {
    let after = ctx.my_lp() - points;
    if after <= 0 {
        return 20_000;
    }
    let rate = if after < 1500 { 90 } else if after < 3500 { 55 } else { 35 };
    points * rate / 100
}

/// What a card of the hand is worth as a discard: little when it is stuck.
fn discard(ctx: &Ctx, code: u32) -> i32 {
    let more = ctx.count_in(ctx.me, Location::Hand, code) > 1;
    let returns = exiled(ctx) && (standing(ctx, LAYARD) > 0 || ctx.in_hand(LAYARD)) && ctx.data(code).race & races::FAIRY != 0;
    let plain = match code {
        SANCTUARY => if sanctuary(ctx) || more { 50 } else { 1500 },
        VOLTANIS | VANDALGYON => if more { 200 } else { 800 },
        NEO_PARSHATH => if more { 250 } else { 700 },
        ZERADIAS => if sanctuary(ctx) { 1000 } else { 1600 },
        HONEST => 1500,
        ARTEMIS => if more { 1100 } else { 1700 },
        HYSTERIC_FAIRY => 500,
        CELESTIAL_TRANSFORMATION => 200,
        _ => if more { 900 } else { 1100 },
    };
    if returns { plain.min(400) } else { plain }
}

fn cheapest(ctx: &Ctx, count: usize) -> i32 {
    let mut hand: Vec<i32> = ctx.hand_codes().into_iter().map(|c| discard(ctx, c)).collect();
    hand.sort();
    hand.into_iter().take(count).sum()
}

/// What a Counter Trap costs us now, all told.
fn price(ctx: &Ctx, code: u32) -> i32 {
    let besides = match code {
        DARK_BRIBE => 800,
        MAGIC_DRAIN => 250,
        DIVINE_WRATH => cheapest(ctx, 1),
        SPELL_VANISHING => cheapest(ctx, 2),
        SELECTION => life(ctx, 1000),
        CHAOS_TRAP_HOLE | SOLEMN_WARNING => life(ctx, 2000),
        SOLEMN_JUDGMENT => life(ctx, ctx.my_lp() / 2),
        // The monster is Summoned again next turn.
        FORCED_BACK => 400,
        _ => 0,
    };
    let ready = ctx.spell_traps(ctx.me).into_iter().filter(|c| !c.position.face_up).count() as i32;
    // One that stands alone keeps watch; the fourth is spent more easily.
    let few = if ready <= 1 { 400 } else { -200 * (ready - 2).max(0) };
    CARD + besides + few - pays(ctx)
}

fn categories(ctx: &Ctx, code: u32) -> u64 {
    ctx.db.effects(code).iter().fold(0, |all, effect| all | effect.category)
}

/// Our attack ends the duel if nothing stops it.
fn winning(ctx: &Ctx) -> bool {
    let Some(attacker) = ctx.battle_attacker().filter(|a| a.at.controller == ctx.me) else { return false };
    let through = match ctx.battle_target() {
        None => attacker.attack,
        Some(c) if c.position.face_up && c.position.attack => attacker.attack - c.attack,
        Some(_) => 0,
    };
    let open = ctx.battle_target().is_none() && ctx.monsters(ctx.opp).is_empty();
    let more: i32 = ctx.monsters(ctx.me).iter().filter(|c| open && c.at != attacker.at && ctx.can_attack(c)).map(|c| c.attack.max(0)).sum();
    through + more >= ctx.opp_lp()
}

/// What it is worth that this link of theirs does nothing.
fn stopped(t: &Turn, link: &ChainLink, spent: Option<CardRef>) -> i32 {
    let ctx = t.ctx;
    let code = ctx.canonical(link.code);
    let data = ctx.data(code);
    let does = categories(&ctx, code);
    if winning(&ctx) {
        return 8000;
    }
    let ours: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me)).filter(|c| Some(c.at) != spent).collect();
    let sets = ctx.spell_traps(ctx.me).into_iter().filter(|c| Some(c.at) != spent).count() as i32;
    let lost = match code {
        HEAVY_STORM => 1100 * sets - 900 * (ctx.spell_traps(ctx.opp).len() as i32 - 1).max(0),
        GIANT_TRUNADE => 700 * sets + 600,
        _ => {
            let aimed = |c: &&&CardView| link.targets.contains(&c.at) && does & (cat::CONTROL | cat::TO_HAND | cat::TO_DECK | cat::REMOVE | cat::DESTROY) != 0;
            ours.iter().filter(|c| staples::doomed(&ctx, link, c.at) || aimed(c)).map(|c| worth(&ctx, c)).sum::<i32>() + if does & cat::CONTROL != 0 { 800 } else { 0 }
        }
    };
    // Our own link under it would be lost.
    let under = ctx.obs.chain.iter().rev().nth(1).map_or(false, |l| l.controller == ctx.me);
    let undone = if under && (does & (cat::NEGATE | cat::DISABLE) != 0 || data.is(types::COUNTER)) { 1900 } else { 0 };
    // A battle that it turns.
    let turned = if does & (cat::ATK_CHANGE | cat::DEF_CHANGE) != 0 && ctx.battle_attacker().is_some() && ctx.battle_target().is_some() {
        let ours = [ctx.battle_attacker(), ctx.battle_target()].into_iter().flatten().find(|c| c.at.controller == ctx.me);
        ours.map_or(0, |c| worth(&ctx, c) + 700)
    } else {
        0
    };
    let given = if does & cat::SPECIAL_SUMMON != 0 {
        let back = link.targets.iter().filter_map(|at| ctx.card(*at)).filter(|c| c.at.controller == ctx.opp || c.at.location == Location::Graveyard).map(|c| ctx.view_data(c).attack + 300).max();
        back.unwrap_or(if data.is(types::FUSION) { 2400 } else { 1700 })
    } else if does & cat::DRAW != 0 {
        1300
    } else if does & (cat::SEARCH | cat::TO_HAND) != 0 {
        1200
    } else if does & cat::EQUIP != 0 {
        1000
    } else {
        600
    };
    let burnt = if does & cat::DAMAGE != 0 && ctx.my_lp() <= 1000 { 4000 } else { 0 };
    let mut gain = lost.max(undone).max(turned).max(given).max(knowledge::owner_worth(code)).max(burnt);
    // Their attacks may end the duel, and this helps them.
    if !ctx.my_turn() && staples::at_stake(&ctx, None) && does & (cat::SPECIAL_SUMMON | cat::ATK_CHANGE | cat::DESTROY | cat::CONTROL) != 0 {
        gain += 1500;
    }
    // The monster whose effect it is falls too.
    if data.is_monster() {
        gain += ctx.card(link.source).filter(|c| c.at.location == Location::MonsterZone && c.position.face_up).map_or(0, |c| ctx.threat(c) * 3 / 4);
    }
    gain
}

/// What it is worth that this monster of theirs does not arrive.
fn arrival(t: &Turn, card: &CardView, code: u32) -> i32 {
    let ctx = t.ctx;
    let data = ctx.data(code);
    let attack = card.attack.max(data.attack);
    let mut gain = attack.max(ctx.threat(card));
    if data.is_extra() {
        gain += 1200;
    } else if data.level >= 5 {
        gain += 800;
    }
    // A Tuner beside another monster is a Synchro Monster.
    if data.is_tuner() && ctx.monsters(ctx.opp).into_iter().any(|c| c.at != card.at && c.position.face_up) {
        gain += 1200;
    }
    let ours = ctx.monsters(ctx.me);
    if !ours.is_empty() && attack > ctx.my_best_attack() {
        gain += 500;
    } else if staples::battle_takes(t, card) {
        gain -= 800;
    }
    if staples::at_stake(&ctx, None) {
        gain += 1500;
    }
    gain
}

/// Which Trap of the hand is wanted on the field first.
fn readiness(ctx: &Ctx, code: u32) -> i32 {
    let plain = match code {
        MACRO_COSMOS => 2500,
        DIVINE_PUNISHMENT => if sanctuary(ctx) { 1950 } else { 200 },
        DRASTIC_DROP_OFF => if pays(ctx) >= CARD { 1900 } else { 1250 },
        staples::MIRROR_FORCE => 1850,
        SOLEMN_JUDGMENT => 1800,
        DARK_BRIBE => 1700,
        staples::DIMENSIONAL_PRISON => 1650,
        FORCED_BACK => 1600,
        SOLEMN_WARNING => 1550,
        DIVINE_WRATH => if ctx.hand_size(ctx.me) >= 2 { 1500 } else { 300 },
        MAGIC_DRAIN => 1450,
        BLACK_HORN => 1400,
        CHAOS_TRAP_HOLE => 1350,
        SELECTION => 1300,
        NEGATE_ATTACK => 1200,
        PULLING_THE_RUG | SPELL_VANISHING => 900,
        SWALLOW_FLIP | ROYAL_SURRENDER | COUNTER_COUNTER => 800,
        CHIVALRY | SPELL_STOPPING_STATUTE | DAMAGE_POLARIZER | TRAP_OF_BOARD_ERASER => 700,
        _ => 1300,
    };
    plain - if is_set(ctx, code) { 250 } else { 0 }
}

/// Something of ours attacks to a purpose this turn.
fn strikes(t: &Turn) -> bool {
    let ctx = t.ctx;
    let theirs = ctx.monsters(ctx.opp);
    let least = theirs.iter().map(|c| ctx.battle_stat(c)).min();
    let beats = |attack: i32| least.map_or(true, |stat| attack > stat);
    before_battle(t) && (ctx.monsters(ctx.me).into_iter().any(|c| ctx.can_attack(c) && beats(c.attack)) || t.choices().any(|(_, c)| c.kind == ChoiceKind::NormalSummon && c.code().map_or(false, |k| ctx.data(k).level <= 4 && beats(ctx.data(k).attack))))
}

/// The banished monster that Light of Redemption takes back.
fn redeemed(ctx: &Ctx) -> Option<CardRef> {
    let light = |c: &&CardView| c.position.face_up && ctx.view_data(c).attribute & attributes::LIGHT != 0 && ctx.view_data(c).is_monster();
    ctx.banished(ctx.me).into_iter().filter(light).max_by_key(|c| recovered(ctx, c.code.map_or(0, |k| ctx.canonical(k)))).filter(|c| recovered(ctx, c.code.map_or(0, |k| ctx.canonical(k))) >= 1700).map(|c| c.at)
}

/// What a banished or buried card is worth back in the hand.
fn recovered(ctx: &Ctx, code: u32) -> i32 {
    let held = ctx.in_hand(code) || standing(ctx, code) > 0;
    match code {
        ARTEMIS => if held { 1700 } else { 2600 },
        LAYARD => if held { 900 } else { 2200 },
        OHKA => 2400,
        MELTIEL => if held { 1200 } else { 1800 },
        HONEST => 2000,
        BANISHER => if exiled(ctx) { 1000 } else { 1700 },
        _ => ctx.data(code).attack.min(1900) - 100,
    }
}

impl Pilot {
    /// A Counter Trap that negates, for the window at hand.
    fn counters(t: &Turn, code: u32, at: Option<CardRef>) -> Response {
        let ctx = t.ctx;
        if t.own_top() {
            return Response::no();
        }
        let gain = match t.hostile_top() {
            Hostile::Link(link) => {
                // Solemn Warning answers an activation only if it Special Summons.
                stopped(t, link, at)
            }
            Hostile::No => match staples::opponent_summoning(&ctx) {
                Some((card, summoned)) => arrival(t, card, summoned),
                None => return Response::no(),
            },
            Hostile::Unseen => return Response::no(),
        };
        let over = gain - price(&ctx, code);
        if over > 0 { Response::new((62.0 + over as f64 / 120.0).min(98.0)) } else { Response::no() }
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            ARTEMIS => 2600,
            MELTIEL => if sanctuary(ctx) { 2500 } else { 1900 },
            LAYARD => if exiled(ctx) || away(ctx) >= 2 { 2300 } else { 1400 },
            HARVEST => 1500,
            ZERADIAS => if sanctuary(ctx) { 2000 } else { 1700 },
            KELBEK => 1500,
            NOVA_SUMMONER => 1000,
            BANISHER => 1700,
            VOLTANIS => 2600,
            HONEST => 1900,
            SANCTUARY => if sanctuary(ctx) { 900 } else { 2000 },
            DIMENSIONAL_FISSURE | MACRO_COSMOS => 1700,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        match code {
            HYSTERIC_FAIRY => true,
            SANCTUARY => sanctuary(&ctx),
            ZERADIAS => sanctuary(&ctx) || ctx.in_hand(SANCTUARY),
            DIMENSIONAL_FISSURE => exiled(&ctx) && standing(&ctx, BANISHER) == 0,
            CARDS_FROM_THE_SKY => !t.planning() || strikes(t),
            LIGHT_OF_REDEMPTION => ctx.my_lp() <= 1500 || redeemed(&ctx).is_none(),
            CELESTIAL_TRANSFORMATION => ctx.my_turn(),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        if t.decision.kind != DecisionKind::Idle {
            return None;
        }
        for code in [SANCTUARY, ZERADIAS, DIMENSIONAL_FISSURE, LIGHT_OF_REDEMPTION, CARDS_FROM_THE_SKY] {
            let from = if code == ZERADIAS { Location::Hand } else { Location::SpellTrapZone };
            let offered = t.activate_from(code, from).or_else(|| if code == ZERADIAS { None } else { t.activate(code) });
            let Some(i) = offered else { continue };
            if self.leaves(t, t.choice(i)) {
                continue;
            }
            if code == LIGHT_OF_REDEMPTION {
                let at = redeemed(&t.ctx)?;
                return t.pick_targeting(i, vec![at]);
            }
            return t.pick(i);
        }
        // Honest goes back to the hand, where he works.
        let i = t.activate_from(HONEST, Location::MonsterZone)?;
        t.pick(i)
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let ours = ctx.monsters(ctx.me);
        let theirs = ctx.monsters(ctx.opp);
        let threat = ctx.opp_best_attack();
        let holds = |attack: i32| theirs.is_empty() || attack >= threat;
        let ahead = before_battle(t);
        let guarded = ctx.spell_traps(ctx.me).into_iter().filter(|c| !c.position.face_up).count();
        // Nothing of ours stands in the way of a direct attack.
        let bare = ours.is_empty() && !theirs.is_empty();
        Some(match code {
            ARTEMIS if up => if holds(1600) { Some(3000.0) } else if guarded >= 2 && ctx.my_lp() > 3000 { Some(1450.0) } else { None },
            ARTEMIS => (bare && !holds(1600)).then_some(1500.0),
            MELTIEL if up => holds(1600).then_some(if sanctuary(&ctx) { 2800.0 } else { 2100.0 }),
            MELTIEL => (bare && !holds(1600)).then_some(1000.0),
            LAYARD if up => holds(1400).then_some(if away(&ctx) >= 2 { 2900.0 } else if exiled(&ctx) { 2300.0 } else { 1400.0 }),
            LAYARD => (bare && !holds(1400)).then_some(1100.0),
            HARVEST if up => {
                let gives = ctx.graveyard(ctx.me).into_iter().any(|c| ctx.view_data(c).is(types::COUNTER));
                if holds(1800) { Some(2400.0) } else { (gives && (sanctuary(&ctx) || ctx.my_lp() > 4000)).then_some(1550.0) }
            }
            HARVEST => (bare && !holds(1800)).then_some(1200.0),
            // Without the Sanctuary she destroys herself.
            ZERADIAS => if up && sanctuary(&ctx) { Some(if holds(2100) { 2600.0 } else { 1600.0 }) } else { None },
            NOVA_SUMMONER if up => {
                let parshath = sanctuary(&ctx) && left(&ctx, AIRKNIGHT, 2) > 0;
                let meets = theirs.iter().any(|c| c.position.face_up && c.position.attack && c.attack >= 1400);
                if ahead && parshath && meets { Some(2850.0) } else { (ahead && holds(1400)).then_some(1600.0) }
            }
            NOVA_SUMMONER => Some(1580.0),
            KELBEK => if up { (holds(1500) && ahead).then_some(1500.0) } else { Some(if theirs.is_empty() { 1350.0 } else { 1900.0 }) },
            BANISHER => if up && holds(1600) { Some(if exiled(&ctx) { 1700.0 } else { 2500.0 }) } else { None },
            HYSTERIC_FAIRY => if up { holds(1800).then_some(1900.0) } else { None },
            OHKA if up => {
                let falls = theirs.iter().any(|c| ctx.battle_stat(c) < 2400);
                (ahead && (theirs.is_empty() || falls)).then_some(2700.0)
            }
            // The Paladin waits for him in the hand, or he strikes himself.
            AIRKNIGHT if up => {
                let cheap = ours.iter().map(|c| worth(&ctx, c)).min().unwrap_or(0);
                let least = theirs.iter().map(|c| ctx.battle_stat(c)).min().unwrap_or(0);
                if ctx.in_hand(NEO_PARSHATH) && cheap <= 2100 { Some(2950.0) } else { (ahead && holds(1900) && least < 1900 && cheap <= 1600).then_some(2650.0) }
            }
            AIRKNIGHT => None,
            OHKA | VOLTANIS | VANDALGYON | NEO_PARSHATH | HONEST => None,
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        (ctx.canonical(choice.code()?) == NEO_PARSHATH).then_some(true)
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // Under the Sanctuary she costs nothing and Airknight Parshath comes.
        let falls = target.position.face_up && target.position.attack && target.attack >= attacker.attack;
        let calls = ctx.is(attacker, NOVA_SUMMONER) && !attacker.negated && sanctuary(ctx) && left(ctx, AIRKNIGHT, 2) > 0 && !exiled(ctx);
        (calls && falls).then_some(Outcome::Win { trick: false })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at();
        if COUNTERS.contains(&code) {
            return Some(Self::counters(t, code, at));
        }
        Some(match code {
            VANDALGYON => Response::new(130.0),
            VOLTANIS => if verdict(&ctx) >= 600 { Response::new(120.0) } else { Response::no() },
            HARVEST => {
                let best = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).is(types::COUNTER)).max_by_key(|c| readiness(&ctx, c.code.map_or(0, |k| ctx.canonical(k))));
                best.map_or(Response::new(120.0), |c| Response::targeting(120.0, vec![c.at]))
            }
            DRASTIC_DROP_OFF => {
                let drawn = ctx.phase() == Some(Phase::Draw);
                let again = is_set(&ctx, code) && ctx.count_in(ctx.me, Location::Hand, code) > 0 || ctx.spell_traps(ctx.me).into_iter().filter(|c| ctx.is(c, code)).count() > 1;
                // Of a hand of one or two cards the drawn one is the next play.
                let gain = if drawn { 1200 } else { 1900 } + if ctx.hand_size(ctx.opp) <= 2 { 500 } else { 0 } + if again { 400 } else { 0 };
                if gain + pays(&ctx) >= 1700 { Response::new(72.0) } else { Response::no() }
            }
            NEGATE_ATTACK => match ctx.incoming_attack() {
                Some((attacker, target)) => {
                    let lost = if ctx.attack_hurts(attacker, target) { target.map_or(attacker.attack / 2, |c| worth(&ctx, c)) } else { 0 };
                    let more = ctx.monsters(ctx.opp).into_iter().filter(|c| c.at != attacker.at && c.position.face_up && ctx.can_attack(c)).count() as i32;
                    let stake = if staples::at_stake(&ctx, Some(attacker)) { 3000 } else { 0 };
                    if lost + 400 * more + stake > CARD + 200 - pays(&ctx) && lost + stake > 0 { Response::new(66.0) } else { Response::no() }
                }
                None => Response::no(),
            },
            MACRO_COSMOS => if exiled(&ctx) || ctx.phase() == Some(Phase::Draw) { Response::no() } else { Response::new(58.0) },
            CELESTIAL_TRANSFORMATION => {
                // One Fairy more for Voltanis, just before the Trap that calls him.
                let ready = ctx.in_hand(VOLTANIS) && is_set(&ctx, DRASTIC_DROP_OFF) && !ctx.my_turn() && dearest(&ctx).len() >= 2;
                let more = ctx.hand().into_iter().any(|c| fairy(&ctx, c) && !ctx.is(c, VOLTANIS));
                if ready && more && ctx.phase() == Some(Phase::End) { Response::new(20.0) } else { Response::no() }
            }
            ZERADIAS | SANCTUARY => Response::no(),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        match (t.decision.hint, member.at.location) {
            (Hint::Discard | Hint::ToGraveyard, Location::Hand) => Some(-discard(&ctx, code) as f64),
            (Hint::Banish, Location::Hand) => Some(-discard(&ctx, code) as f64),
            (Hint::AddToHand, Location::Banished) => Some(recovered(&ctx, code) as f64),
            (Hint::AddToHand, Location::Graveyard) if ctx.data(code).is_trap() => Some(readiness(&ctx, code) as f64),
            (Hint::SpecialSummon, Location::Deck) if source == Some(NOVA_SUMMONER) => Some(match code {
                AIRKNIGHT => 5000.0,
                NOVA_SUMMONER => 2500.0,
                _ => ctx.data(code).attack as f64,
            }),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        if code == CELESTIAL_TRANSFORMATION {
            return Some(ctx.in_hand(VOLTANIS) && ctx.hand_size(ctx.me) >= 5);
        }
        if !ctx.data(code).is_trap() {
            return None;
        }
        let mine = readiness(&ctx, code);
        let better = ctx.hand_codes().into_iter().any(|c| ctx.data(c).is_trap() && readiness(&ctx, c) > mine && t.choices().any(|(_, o)| o.kind == ChoiceKind::SetSpellTrap && o.code().map(|k| ctx.canonical(k)) == Some(c)));
        Some(!better && (mine >= 300 || ctx.hand_size(ctx.me) >= 7))
    }
}
