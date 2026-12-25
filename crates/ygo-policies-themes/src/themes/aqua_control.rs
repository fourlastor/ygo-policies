//! The `aqua-control` theme: WATER monsters that send theirs back to the hand, hold them in place or forbid them to come.
//!
//! What the deck wants: Penguin Soldier and his kin turned up in our own turn, two of their monsters gone and the way open
//! for Abyss Soldier; two Ice Barrier monsters side by side, before which nothing of Level 4 or more attacks; the Barrier
//! Statue behind Umiiruka; or Wetlands, under which the smallest hit hardest.
//!
//! How the pilot goes about it: what turns up is Set and waits for our own turn, unless only our monsters would be there
//! to take; Degenerate Circuit comes down only when a bounce follows it, and never twice; a discard is what Salvage takes
//! back; Blizzard Dragon holds what the battle left; Cryomancer finds a partner when their attackers are the bigger ones.
//!
//! Beside the Circuit the Abyss Soldier's effect is ours to time (`times`): the shared rules would hide it until something
//! large stands there.
use ygo_policies::agent::{Hostile, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use crate::shared::planner::{Deck, Planner, Rest};
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;
use crate::common::copies::plays;
use crate::common::layers::Under;

const ABYSS_SOLDIER: u32 = 18318842;
const PENGUIN: u32 = 93920745;
const NIGHTMARE: u32 = 81306586;
const GALE_LIZARD: u32 = 77491079;
const SNOWMAN: u32 = 91133740;
const GRIZZLY: u32 = 57839750;
const YOMI_SHIP: u32 = 51534754;
const MOBIUS: u32 = 4929256;
const BLIZZARD: u32 = 61802346;
const ENCHANTER: u32 = 24661486;
const ICE_MASTER: u32 = 32750510;
const DRAGON_ICE: u32 = 64262809;
const NUMBING_GRUB: u32 = 92065772;
const REESE: u32 = 30276969;
const CRYOMANCER: u32 = 23950192;
const SAMURAI: u32 = 64926005;
const SHOCK_TROOPS: u32 = 38528901;
const SACRED_SPIRIT: u32 = 44877690;
const DEFENDER: u32 = 82498947;
const SECRET_GUARDS: u32 = 27527047;
const MEDIUM: u32 = 88494899;
const ROYAL_KNIGHT: u32 = 66661678;
const DEWDARK: u32 = 90311614;
const FROG: u32 = 63948258;
const STAR_BOY: u32 = 8201910;
const TESTUDO: u32 = 74952447;
const STATUE: u32 = 10963799;
const SEA_PANTHER: u32 = 74576482;
const AQUA_SPIRIT: u32 = 40916023;
const SKREECH: u32 = 27655513;
const FENRIR: u32 = 218704;

const CIRCUIT: u32 = 36995273;
const SUNLIGHT: u32 = 93747864;
const TAIYOU: u32 = 38699854;
const DEVICE: u32 = 94192409;
const MEDALLION: u32 = 84206435;
const SALVAGE: u32 = 96947648;
const FROZEN_SOUL: u32 = 57069605;
const WETLANDS: u32 = 2084239;
const UMIIRUKA: u32 = 82999629;
const TERRAFORMING: u32 = 73628505;
const WATER_HAZARD: u32 = 49669730;
const AEGIS: u32 = 7935043;

const ICE_BARRIER: u16 = 0x2f;

#[derive(Clone, Default)]
pub struct Pilot;

/// What the planner cannot know of these decks.
#[derive(Clone)]
struct Mine;

impl Deck for Mine {}

/// The list of the Ice Counters plans its whole turn; the other two with tuners were no better for it.
const TUNED: &[u32] = &[ENCHANTER];

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![
        Box::new(Under(TUNED, Planner::new(Mine))),
        Box::<Pilot>::default(),
        Box::new(Under(TUNED, Rest(Planner::new(Mine)))),
    ]))
}

type Play = Option<(i32, Vec<CardRef>)>;

fn can_battle(t: &Turn) -> bool {
    t.ctx.main1() && t.has(ChoiceKind::EnterBattle)
}

fn water(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).attribute & attributes::WATER != 0
}

fn field_up(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code) || ctx.face_up_on_field(ctx.opp, code)
}

/// ATK a monster of ours has once it stands on the field.
fn body(ctx: &Ctx, code: u32) -> i32 {
    let data = ctx.data(code);
    let mut attack = data.attack.max(0);
    if !water(ctx, code) {
        return attack;
    }
    if data.race == races::AQUA && data.level <= 2 && field_up(ctx, WETLANDS) {
        attack += 1200;
    }
    if field_up(ctx, UMIIRUKA) {
        attack += 500;
    }
    attack + 500 * ctx.count_in(ctx.me, Location::MonsterZone, STAR_BOY) as i32
}

fn beats_something(ctx: &Ctx, attack: i32) -> bool {
    let theirs = ctx.monsters(ctx.opp);
    theirs.is_empty() || theirs.iter().any(|c| !c.position.face_up || (ctx.battle_stat(c) < attack && !ctx.battle_proof(c)))
}

fn ice(ctx: &Ctx, c: &CardView) -> bool {
    c.position.face_up && ctx.view_data(c).in_set(ICE_BARRIER)
}

/// Our face-up Ice Barrier monsters beside the one at `but`.
fn partners(ctx: &Ctx, but: Option<CardRef>) -> usize {
    ctx.monsters(ctx.me).into_iter().filter(|c| ice(ctx, c) && Some(c.at) != but).count()
}

/// Nothing of Level 4 or higher attacks.
fn locked(ctx: &Ctx) -> bool {
    ctx.monsters(ctx.me).iter().any(|c| ice(ctx, c) && ctx.is(c, CRYOMANCER) && !c.negated && partners(ctx, Some(c.at)) > 0)
}

fn circuit(ctx: &Ctx) -> bool {
    field_up(ctx, CIRCUIT)
}

/// What sending this card of theirs back to the hand is worth: one that is Summoned again is only put off, unless the
/// Circuit takes it for good or our attackers go through this turn.
fn bounce_worth(t: &Turn, c: &CardView) -> i32 {
    let ctx = t.ctx;
    let data = ctx.view_data(c);
    let threat = ctx.threat(c);
    if c.at.location == Location::SpellTrapZone {
        return if c.position.face_up { threat } else { 500 };
    }
    if circuit(&ctx) || data.is_extra() || data.is(types::TOKEN) {
        return threat;
    }
    if data.level >= 5 { threat * 4 / 5 } else { threat / 2 }
}

/// Damage our attackers do once these monsters of theirs are gone, when nothing else stands there.
fn opened(t: &Turn, gone: usize) -> i32 {
    let ctx = t.ctx;
    if !can_battle(t) || ctx.monsters(ctx.opp).len() > gone {
        return 0;
    }
    ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c) && c.position.attack && c.position.face_up).map(|c| c.attack.max(0)).sum()
}

fn reachable<'a>(t: &Turn<'a>, by: u32, spells: bool) -> Vec<(i32, &'a CardView)> {
    let ctx = t.ctx;
    let mut theirs: Vec<&CardView> = ctx.monsters(ctx.opp);
    if spells {
        theirs.extend(ctx.spell_traps(ctx.opp));
    }
    let mut worths: Vec<(i32, &CardView)> = theirs.into_iter().filter(|c| ctx.reaches(c, by, true, false)).map(|c| (bounce_worth(t, c), c)).collect();
    worths.sort_by_key(|(worth, _)| -worth);
    worths
}

/// What one of our monsters is still good for: the least is the Tribute.
fn spent(t: &Turn, c: &CardView) -> i32 {
    let ctx = t.ctx;
    let data = ctx.view_data(c);
    let code = c.code.map_or(0, |k| ctx.canonical(k));
    let done = c.battles > 0 || (ctx.my_turn() && !can_battle(t));
    if data.is(types::TOKEN) {
        return 10;
    }
    if !c.position.face_up {
        return if data.is(types::FLIP) || matches!(code, SNOWMAN | NIGHTMARE) { 1500 } else { 800 };
    }
    match code {
        SNOWMAN => 250,
        PENGUIN => 300,
        GALE_LIZARD => 400,
        YOMI_SHIP => 550,
        GRIZZLY => 600,
        REESE | NUMBING_GRUB | SECRET_GUARDS => 600,
        STATUE => 2000,
        CRYOMANCER | DEFENDER if partners(&ctx, Some(c.at)) > 0 => 1900,
        _ => c.attack.max(data.attack) - if done { 400 } else { 0 },
    }
}

/// What a card of the hand costs us when it is discarded.
fn price(ctx: &Ctx, code: u32) -> i32 {
    let data = ctx.data(code);
    let twin = ctx.count_in(ctx.me, Location::Hand, code) > 1;
    let cost = match code {
        // It comes back from the Graveyard for the next discard.
        DRAGON_ICE => 100,
        SNOWMAN | YOMI_SHIP | REESE | NUMBING_GRUB | SECRET_GUARDS | SKREECH => 650,
        PENGUIN | GRIZZLY | NIGHTMARE | GALE_LIZARD => 900,
        CRYOMANCER | DEFENDER => if partners(ctx, None) > 0 { 1500 } else { 800 },
        ICE_MASTER => 900,
        ROYAL_KNIGHT | TESTUDO => 500,
        MEDIUM => 700,
        CIRCUIT if circuit(ctx) || twin => 50,
        WETLANDS | UMIIRUKA if twin || field_up(ctx, code) => 60,
        TERRAFORMING if field_up(ctx, WETLANDS) || ctx.in_hand(WETLANDS) => 80,
        WATER_HAZARD if !ctx.monsters(ctx.me).is_empty() => 700,
        FROZEN_SOUL => 500,
        _ if data.is_monster() => data.attack.max(600),
        _ => 1500,
    };
    let back = data.is_monster() && water(ctx, code) && data.attack <= 1500 && ctx.in_hand(SALVAGE);
    let feeds = water(ctx, code) && data.is_monster() && (ctx.in_hand(AQUA_SPIRIT) || ctx.in_hand(FENRIR));
    if back { cost / 3 } else if feeds || twin { cost * 2 / 3 } else { cost }
}

fn cheapest_discard(ctx: &Ctx, fits: impl Fn(u32) -> bool) -> Option<i32> {
    ctx.hand().into_iter().filter_map(|c| c.code).map(|k| ctx.canonical(k)).filter(|k| fits(*k)).map(|k| price(ctx, k)).min()
}

/// The turn of a Set monster of ours that has an effect when it is turned up: what it takes, and whether that is worth it.
fn turns_up(t: &Turn, code: u32) -> Option<Vec<CardRef>> {
    let ctx = t.ctx;
    let (count, least, spells) = match code {
        PENGUIN => (2, 1100, false),
        NIGHTMARE => (1, 800, true),
        GALE_LIZARD => (1, 900, false),
        SNOWMAN => {
            let prey = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, SNOWMAN, true, true)).max_by_key(|c| ctx.threat(c))?;
            return (ctx.threat(prey) >= 1000).then(|| vec![prey.at]);
        }
        _ => return None,
    };
    let mut taken = reachable(t, code, spells);
    taken.truncate(count);
    let worth: i32 = taken.iter().map(|(worth, _)| worth).sum();
    let gone = taken.iter().filter(|(_, c)| c.at.location == Location::MonsterZone).count();
    (!taken.is_empty() && (worth >= least || opened(t, gone) >= 1500)).then(|| taken.iter().map(|(_, c)| c.at).collect())
}

/// The card Abyss Soldier sends back, when it is worth the discard.
fn sent_back(t: &Turn) -> Option<CardRef> {
    let ctx = t.ctx;
    let price = cheapest_discard(&ctx, |k| water(&ctx, k) && ctx.data(k).is_monster())?;
    let (worth, card) = reachable(t, ABYSS_SOLDIER, true).into_iter().next()?;
    let way = opened(t, 1);
    if card.at.location == Location::MonsterZone && way > 0 && (way >= ctx.opp_lp() || way + worth >= price + 1800) {
        return Some(card.at);
    }
    // The way to them is worth more than what lies behind.
    let last = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, ABYSS_SOLDIER, true, false)).next().filter(|_| way >= price + 1500 || way >= ctx.opp_lp());
    last.map(|c| c.at).or_else(|| (worth >= price + 500).then_some(card.at))
}

impl Pilot {
    fn flips(&self, t: &Turn) -> bool {
        t.choices().any(|(_, c)| c.kind == ChoiceKind::ChangePosition && t.view(c).map_or(false, |v| !v.position.face_up) && c.code().map_or(false, |k| turns_up(t, t.ctx.canonical(k)).is_some()))
    }

    fn plan(&self, t: &Turn, choice: &Choice) -> Option<Play> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let card = ctx.card(at);
        let plain = |order: i32| Some(Some((order, Vec::new())));
        let threat = ctx.opp_best_attack();
        let behind = threat > ctx.my_best_attack();
        if choice.kind == ChoiceKind::ChangePosition {
            let card = card?;
            if !card.position.face_up {
                if matches!(code, PENGUIN | NIGHTMARE | GALE_LIZARD | SNOWMAN) {
                    let order = match code { PENGUIN => 804, SNOWMAN => 803, GALE_LIZARD => 802, _ => 801 };
                    return Some(turns_up(t, code).map(|targets| (order, targets)));
                }
                // Two of them side by side hold their attackers.
                let forms = match code {
                    CRYOMANCER => partners(&ctx, None) > 0 || (!ctx.obs.summon_used && ctx.hand().iter().any(|c| ctx.view_data(c).in_set(ICE_BARRIER) && c.level <= 4)),
                    _ if ctx.view_data(card).in_set(ICE_BARRIER) => {
                        !locked(&ctx) && (ctx.monsters(ctx.me).iter().any(|c| ice(&ctx, c) && ctx.is(c, CRYOMANCER)) || (!ctx.obs.summon_used && ctx.in_hand(CRYOMANCER)))
                    }
                    _ => false,
                };
                return (forms && behind).then(|| Some((760, Vec::new())));
            }
            if code == SAMURAI && card.position.attack {
                // He falls and leaves a card.
                let falls = !can_battle(t) && threat >= card.attack && !locked(&ctx);
                return Some(falls.then(|| (20, Vec::new())));
            }
            return None;
        }
        if choice.kind == ChoiceKind::SetSpellTrap && matches!(code, WETLANDS | UMIIRUKA) {
            return Some(None);
        }
        if choice.kind != ChoiceKind::Activate {
            return None;
        }
        match code {
            WETLANDS | UMIIRUKA if at.location == Location::Hand => Some((!ctx.face_up_on_field(ctx.me, code)).then(|| (1000, Vec::new()))),
            TERRAFORMING => {
                let there = |k: u32| ctx.in_hand(k) || ctx.face_up_on_field(ctx.me, k);
                Some((!there(WETLANDS) && !there(UMIIRUKA)).then(|| (990, Vec::new())))
            }
            MEDALLION => plain(980),
            SALVAGE => plain(700),
            CIRCUIT => {
                let device = ctx.count_in(ctx.me, Location::SpellTrapZone, DEVICE) > 0 && threat >= 1500;
                let soldier = ctx.face_up_on_field(ctx.me, ABYSS_SOLDIER) && !ctx.monsters(ctx.opp).is_empty() && cheapest_discard(&ctx, |k| water(&ctx, k)).map_or(false, |p| p <= 1000);
                let follows = !ctx.monsters(ctx.opp).is_empty() && (self.flips(t) || soldier || device);
                Some((!ctx.face_up_on_field(ctx.me, CIRCUIT) && follows && ctx.my_lp() > 2000).then(|| (900, Vec::new())))
            }
            ABYSS_SOLDIER => Some(sent_back(t).map(|target| (780, vec![target]))),
            BLIZZARD => {
                // What the battle may still take is held only once it is over.
                let best = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, BLIZZARD, true, false)).max_by_key(|c| if c.position.face_up { c.attack } else { 1000 });
                Some(best.filter(|c| !can_battle(t) || c.attack >= ctx.my_best_attack()).map(|c| (100, vec![c.at])))
            }
            ENCHANTER => {
                let Some(me) = card else { return Some(None) };
                let price = cheapest_discard(&ctx, |_| true).unwrap_or(9999);
                let wins = |by: i32| ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && !ctx.battle_proof(c) && ctx.battle_stat(c) >= me.attack && ctx.battle_stat(c) < me.attack + by).max_by_key(|c| ctx.threat(c));
                let target = if can_battle(t) && ctx.can_attack(me) && me.position.attack {
                    wins(300).filter(|c| ctx.threat(c) >= price + 300).or_else(|| wins(600).filter(|c| ctx.threat(c) >= 2 * price + 600))
                } else {
                    None
                };
                Some(target.map(|c| (650, vec![c.at])))
            }
            ICE_MASTER => {
                let Some(me) = card else { return Some(None) };
                let marked: i32 = ctx.monsters(ctx.opp).iter().filter(|c| c.counters > 0).map(|c| ctx.threat(c)).sum();
                let ours: i32 = ctx.monsters(ctx.me).iter().filter(|c| c.counters > 0 && c.at != at).map(|c| spent(t, c)).sum();
                if choice.description & 0xf == 1 {
                    let beaten = threat >= me.attack;
                    let after = ctx.monsters(ctx.opp).iter().all(|c| c.counters > 0) && opened(t, 5) - me.attack >= ctx.opp_lp();
                    return Some((after || marked >= ours + if beaten { 1800 } else { 3800 }).then(|| (640, Vec::new())));
                }
                let next = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.counters == 0 && ctx.reaches(c, ICE_MASTER, true, false)).max_by_key(|c| ctx.threat(c));
                Some(next.map(|c| (645, vec![c.at])))
            }
            SHOCK_TROOPS => {
                let prey = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.code.map_or(false, |k| water(&ctx, k)) && ctx.reaches(c, SHOCK_TROOPS, true, true)).max_by_key(|c| ctx.threat(c));
                Some(prey.filter(|c| ctx.threat(c) >= 900).map(|c| (660, vec![c.at])))
            }
            TAIYOU => {
                // The one Set this turn is turned up at once.
                let stuck = |at: CardRef| !t.choices().any(|(_, c)| c.kind == ChoiceKind::ChangePosition && c.at() == Some(at));
                let ours = ctx.monsters(ctx.me).into_iter().find(|c| !c.position.face_up && stuck(c.at) && c.code.map_or(false, |k| turns_up(t, ctx.canonical(k)).is_some()));
                Some(ours.map(|c| (805, vec![c.at])))
            }
            WATER_HAZARD if at.location == Location::Hand => {
                let bodies = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4).count();
                Some((ctx.monsters(ctx.me).is_empty() && bodies > 0 && !ctx.face_up_on_field(ctx.me, WATER_HAZARD)).then(|| (950, Vec::new())))
            }
            WATER_HAZARD => plain(940),
            SUNLIGHT | FROZEN_SOUL | AEGIS => Some(None),
            _ => None,
        }
    }

    /// The Ice Barrier monster the hand and the field still lack.
    fn wanted(&self, t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        let have = |k: u32| ctx.in_hand(k) || ctx.count_in(ctx.me, Location::MonsterZone, k) > 0;
        let others = ctx.hand().iter().chain(ctx.monsters(ctx.me).iter()).filter(|c| ctx.view_data(c).in_set(ICE_BARRIER) && !ctx.is(c, CRYOMANCER)).count();
        let small = field_up(&ctx, WETLANDS) || ctx.in_hand(WETLANDS);
        let behind = ctx.opp_best_attack() > ctx.my_best_attack();
        match code {
            CRYOMANCER if !have(CRYOMANCER) && (others > 0 || small) => 6000.0,
            DEFENDER if !have(DEFENDER) && !have(CRYOMANCER) && others > 0 && behind => 5500.0,
            DEWDARK if !have(DEWDARK) => 5000.0,
            SAMURAI if !have(SAMURAI) => 4500.0,
            SACRED_SPIRIT if others > 0 && !have(SACRED_SPIRIT) && !ctx.monsters(ctx.opp).is_empty() => 4400.0,
            SAMURAI | DEWDARK => 3000.0,
            CRYOMANCER => 2500.0,
            SHOCK_TROOPS => 2400.0,
            _ => 1000.0,
        }
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            PENGUIN => 1700,
            NIGHTMARE => 1600,
            SNOWMAN => 1500,
            CRYOMANCER => 1800,
            WETLANDS => if field_up(ctx, WETLANDS) { 700 } else { 2500 },
            STATUE => 1700,
            _ => return None,
        })
    }

    /// With the Circuit in the list a bounced monster is gone for good: there the Soldier's effect goes by our own plan and
    /// not by the shared rules, which hide it until something large stands there. Elsewhere it cost more cards than it won.
    fn times(&self, t: &Turn, choice: &Choice) -> bool {
        plays(&t.ctx, CIRCUIT) && choice.kind == ChoiceKind::Activate && choice.code().map_or(false, |k| t.ctx.canonical(k) == ABYSS_SOLDIER) && matches!(self.plan(t, choice), Some(Some(_)))
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let ours = ctx.my_turn() && matches!(ctx.phase(), Some(Phase::Main1 | Phase::Main2)) && ctx.obs.chain.is_empty();
        ours && matches!(self.plan(t, choice), Some(None))
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let mut best: Option<(i32, usize, Vec<CardRef>)> = None;
        for (i, choice) in t.choices() {
            let Some(Some((order, targets))) = self.plan(t, choice) else { continue };
            if t.fresh(i) && best.as_ref().map_or(true, |b| order > b.0) {
                best = Some((order, i, targets));
            }
        }
        let (_, i, targets) = best?;
        t.pick_targeting(i, targets)
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        // The list of the Ice Counters does as well by the plain rules, or better.
        if plays(&ctx, ENCHANTER) {
            return None;
        }
        let code = ctx.canonical(choice.code()?);
        let summon = choice.kind == ChoiceKind::NormalSummon;
        let stands = body(&ctx, code);
        let threat = ctx.opp_best_attack();
        let theirs = ctx.monsters(ctx.opp);
        let behind = threat > ctx.my_best_attack().max(stands);
        let fits = stands >= threat || (can_battle(t) && beats_something(&ctx, stands));
        let partner = partners(&ctx, None) > 0;
        let small = ctx.data(code).race == races::AQUA && ctx.data(code).level <= 2 && field_up(&ctx, WETLANDS);
        let guarded = ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up);
        let direct = ctx.monsters(ctx.me).iter().all(|c| !c.position.face_up || c.level <= 2);
        if matches!(code, MOBIUS | ROYAL_KNIGHT) {
            let cost = ctx.monsters(ctx.me).iter().map(|c| spent(t, c)).min();
            let gain = if code == MOBIUS && !ctx.spell_traps(ctx.opp).is_empty() { 1300 } else { 700 };
            return Some(cost.filter(|cost| summon && *cost <= gain).map(|cost| 3000.0 - cost as f64));
        }
        Some(match (summon, code) {
            (_, MEDIUM | ICE_MASTER) => None,
            (false, PENGUIN) => Some(if theirs.is_empty() { 1650.0 } else { 2000.0 }),
            (false, NIGHTMARE) => Some(if theirs.is_empty() { 1600.0 } else { 1750.0 }),
            (false, GALE_LIZARD) => Some(if theirs.is_empty() { 1300.0 } else { 1700.0 }),
            (false, SNOWMAN) => Some(if theirs.is_empty() { 1550.0 } else { 1720.0 }),
            // On an open field the penguin takes its damage; otherwise it waits.
            (true, PENGUIN | NIGHTMARE | GALE_LIZARD | SNOWMAN) if !small => None,
            (true, CRYOMANCER) if partner && !locked(&ctx) && threat > ctx.my_best_attack() => Some(4000.0),
            (true, DEFENDER) if partner && threat >= 1600 && !locked(&ctx) => Some(3800.0),
            (true, _) if ctx.data(code).in_set(ICE_BARRIER) && ctx.data(code).level <= 4 && !locked(&ctx) && threat > ctx.my_best_attack() && ctx.monsters(ctx.me).iter().any(|c| ice(&ctx, c) && ctx.is(c, CRYOMANCER)) => {
                Some(3600.0 + stands as f64 / 10.0)
            }
            (true, SACRED_SPIRIT) if partner && !theirs.is_empty() => Some(3000.0),
            (true, SACRED_SPIRIT) => (theirs.is_empty() && can_battle(t)).then_some(1500.0),
            (true, DEWDARK) if direct && can_battle(t) && !theirs.is_empty() && (stands >= 2000 || locked(&ctx) || threat <= stands) => Some(stands as f64 + 900.0),
            (true, CRYOMANCER | DEWDARK | FROG) if small => Some(stands as f64 + if code == CRYOMANCER { 200.0 } else { 0.0 }),
            (true, DEWDARK | CRYOMANCER) => (theirs.is_empty() || threat <= stands).then_some(900.0),
            (true, SECRET_GUARDS | DEFENDER | NUMBING_GRUB | REESE | TESTUDO | YOMI_SHIP) => None,
            (false, SECRET_GUARDS | DEFENDER | NUMBING_GRUB) => Some(if behind { 1650.0 } else { 1000.0 }),
            (false, REESE | TESTUDO) => Some(if behind { 1500.0 } else { 700.0 }),
            (true, STAR_BOY) => {
                let friends = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c) && c.position.attack).count();
                (can_battle(t) && (small || friends > 0)).then_some(stands as f64 + 600.0 + 400.0 * friends as f64)
            }
            (true, STATUE) => (stands >= threat || (guarded && threat <= stands + 800)).then_some(1750.0),
            (true, SEA_PANTHER) if fits => {
                let shown = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster()).count() >= 2;
                Some(if shown { stands as f64 } else { stands as f64 - 700.0 })
            }
            (true, SAMURAI | BLIZZARD | ABYSS_SOLDIER) if fits => Some(stands as f64 + if code == SAMURAI { 60.0 } else { 0.0 }),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(choice.code()?) {
            MEDIUM | AQUA_SPIRIT | FENRIR => Some(true),
            ICE_MASTER => {
                let mut costs: Vec<i32> = ctx.monsters(ctx.me).iter().filter(|c| c.code.map_or(false, |k| water(&ctx, k))).map(|c| spent(t, c)).collect();
                costs.sort_unstable();
                Some(costs.iter().take(2).sum::<i32>() <= if ctx.opp_best_attack() > ctx.my_best_attack() { 2600 } else { 1500 })
            }
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let threat = ctx.opp_best_attack();
        Some(match code {
            PENGUIN | NIGHTMARE | GALE_LIZARD => {
                let taken = reachable(t, code, code == NIGHTMARE);
                if taken.is_empty() { Response::no() } else { Response::targeting(125.0, taken.iter().take(if code == PENGUIN { 2 } else { 1 }).map(|(_, c)| c.at).collect()) }
            }
            DRAGON_ICE => {
                let price = cheapest_discard(&ctx, |k| k != DRAGON_ICE || ctx.count_in(ctx.me, Location::Hand, DRAGON_ICE) > 1 || choice.at().map_or(false, |at| at.location == Location::Graveyard));
                let bare = ctx.monsters(ctx.me).len() <= 1 || threat > ctx.my_best_attack();
                if bare && price.map_or(false, |p| p <= 900) { Response::new(112.0) } else { Response::no() }
            }
            SUNLIGHT => {
                let sets = ctx.monsters(ctx.me).into_iter().filter(|c| !c.position.face_up && c.code.map_or(false, |k| turns_up(t, ctx.canonical(k)).is_some())).count();
                let saves = matches!(t.hostile_top(), Hostile::Link(link) if ctx.monsters(ctx.me).iter().any(|c| !c.position.face_up && staples::doomed(&ctx, link, c.at)));
                let time = saves || ctx.incoming_attack().is_some() || ctx.phase() == Some(Phase::End);
                if !ctx.my_turn() && time && sets >= if saves || ctx.phase() == Some(Phase::End) { 1 } else { 2 } { Response::new(96.0) } else { Response::no() }
            }
            FROZEN_SOUL => {
                let hurts = ctx.opp_attack_potential() >= 1000 && !locked(&ctx);
                let time = !ctx.my_turn() && matches!(ctx.phase(), Some(Phase::Draw | Phase::Standby | Phase::Main1));
                if hurts && time { Response::new(70.0) } else { Response::no() }
            }
            AQUA_SPIRIT => {
                let best = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack && ctx.reaches(c, AQUA_SPIRIT, true, false)).max_by_key(|c| c.attack);
                match best {
                    Some(c) if c.attack >= 1000 => Response::targeting(120.0, vec![c.at]),
                    _ => Response::no(),
                }
            }
            DEVICE if circuit(&ctx) && ctx.obs.chain.is_empty() => {
                let best = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, DEVICE, true, false)).max_by_key(|c| ctx.threat(c));
                match best {
                    Some(c) if ctx.threat(c) >= 1700 => Response::targeting(98.0, vec![c.at]),
                    _ => return None,
                }
            }
            AEGIS => {
                let lost = |at: CardRef| ctx.card(at).map_or(false, |c| c.position.face_up && c.level <= 3 && c.attack >= 1000);
                let saved = match (t.hostile_top(), ctx.incoming_attack()) {
                    (Hostile::Link(link), _) => ctx.monsters(ctx.me).iter().any(|c| staples::doomed(&ctx, link, c.at) && lost(c.at)),
                    (_, Some((attacker, Some(target)))) => attacker.attack >= ctx.battle_stat(target) && lost(target.at),
                    _ => false,
                };
                if saved { Response::new(108.0) } else { Response::no() }
            }
            GRIZZLY | SKREECH | SNOWMAN | YOMI_SHIP | MOBIUS => Response::new(125.0),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let source = t.memory.last_activated.map(|k| ctx.canonical(k));
        match t.decision.hint {
            Hint::Tribute | Hint::Release if m.at.location == Location::MonsterZone => Some(5000.0 - spent(t, ctx.card(m.at)?) as f64),
            Hint::Discard | Hint::ToDeck if m.at.location == Location::Hand => Some(5000.0 - price(&ctx, code) as f64),
            // What Salvage cannot take back goes first.
            Hint::Banish if m.at.location == Location::Graveyard => Some(if ctx.data(code).attack > 1500 { 3000.0 } else { 2000.0 - ctx.data(code).attack as f64 }),
            Hint::AddToHand if m.at.location == Location::Deck && ctx.data(code).in_set(ICE_BARRIER) => Some(self.wanted(t, code)),
            Hint::ToGraveyard if source == Some(SKREECH) => Some(match code {
                PENGUIN => 3000.0,
                YOMI_SHIP | SNOWMAN => 2800.0,
                _ if ctx.data(code).attack <= 1500 => 2000.0,
                _ => 500.0,
            }),
            Hint::SpecialSummon if m.at.location == Location::Hand => Some(body(&ctx, code) as f64),
            Hint::SpecialSummon if m.at.location == Location::Deck => {
                let threat = ctx.opp_best_attack();
                let stands = body(&ctx, code) as f64;
                let ours = ctx.my_turn();
                Some(match code {
                    CRYOMANCER if partners(&ctx, None) > 0 && !locked(&ctx) => 6000.0,
                    SECRET_GUARDS | DEWDARK if !locked(&ctx) && ctx.monsters(ctx.me).iter().any(|c| ice(&ctx, c) && ctx.is(c, CRYOMANCER)) => 5900.0 + stands / 10.0,
                    CRYOMANCER if field_up(&ctx, WETLANDS) => 5000.0,
                    DEWDARK if field_up(&ctx, WETLANDS) => if ours { 5100.0 } else { 4900.0 },
                    STATUE if ctx.count_in(ctx.me, Location::MonsterZone, STATUE) == 0 && body(&ctx, STATUE) + 500 >= threat => 4500.0,
                    YOMI_SHIP if !ours && threat >= 1500 => 3500.0,
                    GRIZZLY if !ours => 3300.0,
                    _ => stands,
                })
            }
            Hint::AddToHand | Hint::ReturnToHand | Hint::Target if m.at.location == Location::Graveyard && source == Some(SALVAGE) => Some(match code {
                CRYOMANCER | DEWDARK => 3500.0 + if field_up(&ctx, WETLANDS) { 1000.0 } else { 0.0 },
                PENGUIN => 3400.0,
                NIGHTMARE => 3300.0,
                STATUE => 3200.0,
                SNOWMAN => 3100.0,
                GALE_LIZARD | GRIZZLY => 3000.0,
                _ => ctx.data(code).attack as f64,
            }),
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let threat = ctx.opp_best_attack();
        match code {
            CRYOMANCER | DEWDARK | FROG | STAR_BOY if body(&ctx, code) >= threat.min(2000) => Some(Position::FACE_UP_ATTACK),
            SECRET_GUARDS | DEFENDER | YOMI_SHIP if threat > 0 => Some(Position::FACE_UP_DEFENSE),
            STATUE => Some(if body(&ctx, code) >= threat { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE }),
            _ => None,
        }
    }
}
