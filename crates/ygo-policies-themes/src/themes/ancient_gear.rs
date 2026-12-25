//! The `ancient-gear` theme: big Machines no Spell or Trap stops while they
//! attack, and Geartown, under which they cost one Tribute less.
//!
//! The plan is to break Geartown ourselves: destroyed, it brings an Ancient
//! Gear Gadjiltron Dragon from the Deck, the hand or the Graveyard. A second
//! Field Spell does it when it is Set over it (activated, Geartown misses its
//! moment), Ancient Gear Drill Sets one from the Deck, and Double Cyclone,
//! Mystical Space Typhoon, Magical Hats and two Synchro Monsters do it too.
//! The free Level 6 or the one-Tribute Level 8 of the turn comes first. The
//! Dragon pays every discard, for Geartown finds it in the Graveyard.
//! Mausoleum of the Emperor pays Life Points for a 3000 ATK monster a turn,
//! Ancient Gear Castle is itself a Tribute, the small gears are material for
//! a Synchro Monster or for Spell Gear, and Future Fusion, Polymerization and
//! a Power Bond that wins make Ultimate Ancient Gear Golem.
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member};
use ygo_policies::staples;
use crate::common::battle::{before_battle, wins_now};
use crate::common::choices::{asker, card_of, place};
use crate::common::copies::seen;
use crate::common::field::faces;

const ANCIENT_FAIRY_DRAGON: u32 = 25862681;
const ANCIENT_GEAR: u32 = 31557782;
const ANCIENT_GEAR_BEAST: u32 = 10509340;
const ANCIENT_GEAR_CASTLE: u32 = 92001300;
const ANCIENT_GEAR_DRILL: u32 = 67829249;
const ANCIENT_GEAR_ENGINEER: u32 = 1953925;
const ANCIENT_GEAR_GADJILTRON_CHIMERA: u32 = 86321248;
const ANCIENT_GEAR_GADJILTRON_DRAGON: u32 = 50933533;
const ANCIENT_GEAR_GOLEM: u32 = 83104731;
const ANCIENT_GEAR_WORKSHOP: u32 = 59811955;
const BLACK_ROSE_DRAGON: u32 = 73580471;
const DOUBLE_CYCLONE: u32 = 75652080;
const FUTURE_FUSION: u32 = 77565204;
const GAIA_POWER: u32 = 56594520;
const GEARTOWN: u32 = 37694547;
const GENEX_ALLY_BIRDMAN: u32 = 64034255;
const KARAKURI_SHOGUN_MDL_00_BUREI: u32 = 23874409;
const KING_OF_THE_SWAMP: u32 = 79109599;
const LIMITER_REMOVAL: u32 = 23171610;
const MACHINE_DUPLICATION: u32 = 63995093;
const MAGICAL_HATS: u32 = 81210420;
const MAUSOLEUM_OF_THE_EMPEROR: u32 = 80921533;
const MINEFIELDRILLER: u32 = 24419823;
const MIST_WURM: u32 = 27315304;
const PERFECT_MACHINE_KING: u32 = 18891691;
const POLYMERIZATION: u32 = 24094653;
const POWER_BOND: u32 = 37630732;
const RIVALRY_OF_WARLORDS: u32 = 90846359;
const SHREDDDER: u32 = 3603242;
const SOLIDARITY: u32 = 86780027;
const SPELL_GEAR: u32 = 313513;
const TERRAFORMING: u32 = 73628505;
const THE_BIG_SATURN: u32 = 34004470;
const TRADE_IN: u32 = 38120068;
const TRISHULA_DRAGON_OF_THE_ICE_BARRIER: u32 = 52687916;
const ULTIMATE_ANCIENT_GEAR_GOLEM: u32 = 12652643;
const WHITE_ELEPHANTS_GIFT: u32 = 18756904;
const ZOLGA: u32 = 16268841;

const GEAR: u16 = 0x7;
/// Field Spells of ours to Set over Geartown, the one to keep first.
const FIELDS: [u32; 3] = [GEARTOWN, MAUSOLEUM_OF_THE_EMPEROR, GAIA_POWER];

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

/// The card in a player's Field Zone, face-up or Set.
fn field_zone<'a>(ctx: &Ctx<'a>, player: u8) -> Option<&'a CardView> {
    ctx.spell_traps(player).into_iter().find(|c| c.at.sequence == 5)
}

/// This turn's Normal Summon is still to be made.
fn summon_open(t: &Turn) -> bool {
    !t.ctx.obs.summon_used
}

/// Our monster of the least worth, among those that fit.
fn our_least<'a>(ctx: &Ctx<'a>, fits: impl Fn(&CardView) -> bool) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| fits(c)).min_by_key(|c| c.attack.max(c.defense))
}

/// Some of these Levels, one at least, add up to `sum`.
fn adds_up(levels: &[u32], sum: u32) -> bool {
    sum > 0 && (0..levels.len()).any(|i| levels[i] == sum || (levels[i] < sum && adds_up(&levels[i + 1..], sum - levels[i])))
}

/// Synchro Monsters for a Tuner of ours: its Level and the others' come to one of these.
fn synchro_sum(others: &[u32], tuner: u32, wanted: &[u32]) -> Option<u32> {
    wanted.iter().copied().find(|w| *w > tuner && adds_up(others, *w - tuner))
}

/// A play of this kind of this card from there, where there is one.
fn play(t: &mut Turn, kind: ChoiceKind, code: u32, from: Location) -> Option<usize> {
    let i = t.find(kind, Some(code), Some(from))?;
    t.pick(i)
}

/// A small monster is Set where it cannot attack this turn and nothing of
/// theirs is there yet: face-up it only costs Life Points. The score of a Set
/// one, `None` for a monster this says nothing of.
fn opening(t: &Turn, c: &Choice) -> Option<Option<f64>> {
    let ctx = t.ctx;
    let data = ctx.data(card_of(t, c)?);
    if before_battle(t) || !ctx.monsters(ctx.opp).is_empty() || data.tributes() > 0 || data.attack >= 1500 {
        return None;
    }
    Some((c.kind == ChoiceKind::SetMonster).then_some(900.0 + data.defense.max(0) as f64 / 3.0))
}

/// A Normal Monster of ours for White Elephant's Gift: one that has made its
/// attack, or that theirs will take.
fn gift(t: &Turn) -> Option<CardRef> {
    let ctx = t.ctx;
    let late = !ctx.main1() || !t.has(ChoiceKind::EnterBattle);
    let best = ctx.opp_best_attack();
    let given = our_least(&ctx, |c| c.position.face_up && ctx.view_data(c).is(types::NORMAL) && !ctx.view_data(c).is(types::TOKEN) && (late || c.attack < best))?;
    // The last one stays where theirs would end the duel without it.
    if ctx.monsters(ctx.me).len() == 1 && ctx.opp_attack_potential() >= ctx.my_lp() {
        return None;
    }
    (given.attack < best || (given.attack <= 1900 && ctx.hand_size(ctx.me) <= 2)).then_some(given.at)
}

/// How much Rivalry of Warlords is worth now: two Types of theirs are one
/// monster less, and one is all they Summon from here on.
fn rivalry(ctx: &Ctx) -> f64 {
    let mut kinds: Vec<u32> = faces(ctx, ctx.opp).iter().map(|c| ctx.view_data(c).race).collect();
    kinds.sort_unstable();
    kinds.dedup();
    match kinds.len() {
        0 => 0.0,
        1 => if !ctx.my_turn() && ctx.obs.chain.is_empty() { 45.0 } else { 0.0 },
        _ => 96.0,
    }
}

/// Nothing stands between theirs and Life Points that run low: any monster
/// Set there is worth its card.
fn blocks(t: &Turn, c: &Choice) -> bool {
    let ctx = t.ctx;
    c.kind == ChoiceKind::SetMonster && ctx.monsters(ctx.me).is_empty() && !ctx.monsters(ctx.opp).is_empty() && ctx.my_lp() - ctx.opp_attack_potential() < 4000
}

/// Geartown stands face-up on our side.
fn town<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    field_zone(ctx, ctx.me).filter(|c| c.position.face_up && ctx.is(c, GEARTOWN))
}

/// Tributes this monster still needs under what stands on the field.
fn price_of(ctx: &Ctx, code: u32) -> u32 {
    let data = ctx.data(code);
    let cheaper = data.in_set(GEAR) && (ctx.face_up_on_field(ctx.me, GEARTOWN) || ctx.face_up_on_field(ctx.opp, GEARTOWN));
    data.tributes().saturating_sub(cheaper as u32)
}

/// A Castle of ours with counters enough to be the whole Tribute.
fn castle(ctx: &Ctx, tributes: u32) -> bool {
    tributes > 0 && ctx.spell_traps(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, ANCIENT_GEAR_CASTLE) && c.counters >= tributes)
}

/// Geartown still has a Dragon to bring.
fn dragon_left(ctx: &Ctx) -> bool {
    ctx.free_monster_zones(ctx.me) > 0
        && ctx.count_in(ctx.me, Location::Banished, ANCIENT_GEAR_GADJILTRON_DRAGON) + ctx.count_in(ctx.me, Location::MonsterZone, ANCIENT_GEAR_GADJILTRON_DRAGON) < 3
}

/// Level 5 and higher monsters in our hand.
fn big_in_hand(ctx: &Ctx) -> usize {
    ctx.hand().iter().filter(|c| ctx.view_data(c).tributes() > 0).count()
}

/// What Shreddder sends and what it destroys, if that is a good trade.
fn shred<'a>(pilot: &Pilot, ctx: &Ctx<'a>, from_hand: bool) -> Option<(&'a CardView, &'a CardView)> {
    let mut hand: Vec<&CardView> = ctx.hand().into_iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).race & races::MACHINE != 0).collect();
    if from_hand {
        let own = hand.iter().position(|c| ctx.is(c, SHREDDDER))?;
        hand.remove(own);
    }
    let mut best: Option<(i32, &CardView, &CardView)> = None;
    for cost in hand {
        for target in faces(ctx, ctx.opp) {
            if target.level == 0 || target.level > ctx.view_data(cost).level || !ctx.reaches(target, SHREDDDER, true, true) {
                continue;
            }
            let paid = pilot.value(ctx, ctx.canonical(cost.code.unwrap_or(0))).unwrap_or(ctx.view_data(cost).attack);
            let stands = ctx.battle_stat(target) >= ctx.my_best_attack().max(1600);
            let net = ctx.threat(target) + if stands { 700 } else { -500 } - paid;
            if net > 0 && best.map_or(true, |b| net > b.0) {
                best = Some((net, cost, target));
            }
        }
    }
    best.map(|b| (b.1, b.2))
}

/// The Synchro Level Genex Ally Birdman makes this turn, and the monster of
/// ours he returns for it: a small gear that Summons itself again, or one
/// whose Summon can be made again.
fn birdman(t: &Turn) -> Option<(u32, CardRef)> {
    let ctx = t.ctx;
    let ours = faces(&ctx, ctx.me);
    let mut best: Option<(i32, u32, CardRef)> = None;
    for back in &ours {
        if ctx.view_data(back).is_extra() || back.attack >= 2300 {
            continue;
        }
        let mut levels: Vec<u32> = ours.iter().filter(|c| c.at != back.at && !ctx.view_data(c).is_tuner() && c.attack < 2300).map(|c| c.level).collect();
        let gears = ours.iter().filter(|c| c.at != back.at && ctx.is(c, ANCIENT_GEAR)).count();
        if gears > 0 {
            let waiting = ctx.count_in(ctx.me, Location::Hand, ANCIENT_GEAR) + ctx.is(back, ANCIENT_GEAR) as usize;
            levels.extend(std::iter::repeat(2).take(waiting));
        }
        let wide = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len() >= 2;
        let wanted: &[u32] = if wide { &[9, 7, 8] } else { &[7, 8] };
        if let Some(sum) = synchro_sum(&levels, 3, wanted) {
            let score = sum as i32 * 100 - ctx.view_data(back).attack / 10 + if ctx.is(back, ANCIENT_GEAR) { 300 } else { 0 };
            if best.map_or(true, |b| score > b.0) {
                best = Some((score, sum, back.at));
            }
        }
    }
    best.map(|b| (b.1, b.2))
}

/// The small gears have work to do this turn: a Synchro Monster, two Golems,
/// or the Tribute of a big one.
fn gears_wanted(ctx: &Ctx) -> bool {
    let tuner = ctx.in_hand(GENEX_ALLY_BIRDMAN) || faces(ctx, ctx.me).iter().any(|c| ctx.view_data(c).is_tuner());
    let tribute = !ctx.obs.summon_used && ctx.hand().iter().any(|c| c.code.map_or(false, |code| ctx.view_data(c).in_set(GEAR) && price_of(ctx, ctx.canonical(code)) == 1));
    tuner || ctx.in_hand(SPELL_GEAR) || tribute
}

/// Materials for Ultimate Ancient Gear Golem in the hand and on the field.
fn golem_ready(ctx: &Ctx) -> bool {
    let own: Vec<&CardView> = ctx.hand().into_iter().chain(ctx.monsters(ctx.me)).collect();
    let golem = own.iter().any(|c| ctx.is(c, ANCIENT_GEAR_GOLEM));
    let swamp = own.iter().any(|c| ctx.is(c, KING_OF_THE_SWAMP));
    let gears = own.iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).in_set(GEAR)).count();
    (golem && gears >= 3) || (swamp && gears >= 2) || (golem && swamp && gears >= 2)
}

impl Pilot {
    /// Break Geartown, once the Normal Summon it makes cheap has been made.
    fn break_town(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let town = town(&ctx)?;
        if !dragon_left(&ctx) {
            return None;
        }
        let cheap = t.choices().any(|(_, c)| {
            c.kind == ChoiceKind::NormalSummon
                && card_of(t, c).map_or(false, |code| ctx.data(code).in_set(GEAR) && ctx.data(code).level >= 5)
                && matches!(self.summon_score(t, c), Some(Some(_)))
        });
        for code in FIELDS {
            if code == GEARTOWN || !cheap {
                if let Some(i) = play(t, ChoiceKind::SetSpellTrap, code, Location::Hand) {
                    return Some(i);
                }
            }
        }
        if cheap {
            return None;
        }
        if ctx.hand_size(ctx.me) >= 2 {
            if let Some(i) = play(t, ChoiceKind::Activate, ANCIENT_GEAR_DRILL, Location::Hand) {
                return Some(i);
            }
        }
        let theirs = ctx.spell_traps(ctx.opp);
        if let Some(target) = theirs.iter().filter(|c| ctx.reaches(c, DOUBLE_CYCLONE, true, true)).max_by_key(|c| ctx.threat(c)) {
            if let Some(i) = t.activate(DOUBLE_CYCLONE) {
                return t.pick_targeting(i, vec![town.at, target.at]);
            }
        }
        if !theirs.is_empty() {
            if let Some(i) = t.activate(staples::HEAVY_STORM) {
                return t.pick(i);
            }
        }
        // A Typhoon on their Set card is worth as much, unless a body is what we need.
        if ctx.set_backrow(ctx.opp).is_empty() || ctx.my_best_attack() <= ctx.opp_best_attack() {
            if let Some(i) = t.activate(staples::MYSTICAL_SPACE_TYPHOON) {
                return t.pick_targeting(i, vec![town.at]);
            }
        }
        None
    }

    /// Mausoleum of the Emperor: Life Points for a monster of Level 5 or more.
    fn mausoleum(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let up = field_zone(&ctx, ctx.me).or(field_zone(&ctx, ctx.opp)).map_or(false, |c| c.position.face_up && ctx.is(c, MAUSOLEUM_OF_THE_EMPEROR));
        let cost = if ctx.hand().iter().any(|c| ctx.view_data(c).level >= 7) { 2000 } else { 1000 };
        let safe = ctx.my_lp() - cost >= 1500 && (ctx.my_best_attack() < 2800 || ctx.my_lp() - cost >= 3500 || wins_now(t, 2700));
        if !safe || big_in_hand(&ctx) == 0 || !summon_open(t) || ctx.free_monster_zones(ctx.me) == 0 {
            return None;
        }
        if up {
            return t.activate_from(MAUSOLEUM_OF_THE_EMPEROR, Location::SpellTrapZone).and_then(|i| t.pick(i));
        }
        if town(&ctx).is_none() {
            return t.activate(MAUSOLEUM_OF_THE_EMPEROR).and_then(|i| t.pick(i));
        }
        None
    }

    /// Ultimate Ancient Gear Golem out of the hand and the field.
    fn fuse(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !golem_ready(&ctx) {
            return None;
        }
        // Doubled it has 8800 ATK, and we take 4400 unless the duel is over.
        let weakest = ctx.monsters(ctx.opp).iter().map(|c| if c.known() { ctx.battle_stat(c) } else { 2000 }).min().unwrap_or(0);
        if before_battle(t) && ctx.attack_locks().is_empty() && 8800 - weakest >= ctx.opp_lp() {
            if let Some(i) = t.activate(POWER_BOND) {
                return t.pick(i);
            }
        }
        let lost: i32 = faces(&ctx, ctx.me).iter().filter(|c| ctx.view_data(c).in_set(GEAR) && c.attack < 4000).map(|c| c.attack).sum();
        let held = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster() && (ctx.view_data(c).in_set(GEAR) || ctx.is(c, KING_OF_THE_SWAMP))).count();
        if held >= 2 || lost <= 3000 {
            if let Some(i) = t.activate(POLYMERIZATION) {
                return t.pick(i);
            }
            if !ctx.in_hand(POLYMERIZATION) && !ctx.in_hand(POWER_BOND) && (ctx.count_in(ctx.me, Location::Hand, KING_OF_THE_SWAMP) >= 2 || ctx.in_hand(ANCIENT_GEAR_GOLEM)) {
                return play(t, ChoiceKind::Activate, KING_OF_THE_SWAMP, Location::Hand);
            }
        }
        None
    }

    /// Small gears, Machine Duplication, Birdman and Spell Gear.
    fn swarm(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let gears = ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).in_set(GEAR)).count()
            + faces(&ctx, ctx.me).iter().filter(|c| ctx.view_data(c).in_set(GEAR) && c.attack < 2300).count();
        let golems = ctx.count_in(ctx.me, Location::Graveyard, ANCIENT_GEAR_GOLEM) + ctx.count_in(ctx.me, Location::Banished, ANCIENT_GEAR_GOLEM);
        if gears >= 3 && golems < 2 && before_battle(t) {
            if let Some(i) = t.activate(SPELL_GEAR) {
                return t.pick(i);
            }
        }
        if ctx.face_up_on_field(ctx.me, ANCIENT_GEAR) && gears_wanted(&ctx) {
            if seen(&ctx, ANCIENT_GEAR) < 3 {
                if let Some(i) = t.activate(MACHINE_DUPLICATION) {
                    let small = faces(&ctx, ctx.me).into_iter().find(|c| ctx.is(c, ANCIENT_GEAR))?.at;
                    return t.pick_targeting(i, vec![small]);
                }
            }
            if let Some(i) = play(t, ChoiceKind::SpecialSummon, ANCIENT_GEAR, Location::Hand) {
                return Some(i);
            }
        }
        if let Some((_, back)) = birdman(t) {
            if let Some(i) = t.activate_from(GENEX_ALLY_BIRDMAN, Location::Hand) {
                return t.pick_targeting(i, vec![back]);
            }
        }
        None
    }
}


impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let town = town(ctx).is_some() || ctx.in_hand(GEARTOWN);
        let summoned = town || castle(ctx, 1) || ctx.in_hand(MAUSOLEUM_OF_THE_EMPEROR) || ctx.face_up_on_field(ctx.me, MAUSOLEUM_OF_THE_EMPEROR);
        Some(match code {
            // In the Graveyard Geartown finds it as well as in the hand.
            ANCIENT_GEAR_GADJILTRON_DRAGON if ctx.in_hand(code) => if town { 200 } else { 700 },
            ANCIENT_GEAR_GOLEM if ctx.in_hand(code) => {
                if big_in_hand(ctx) >= 2 && ctx.count_in(ctx.me, Location::Hand, code) >= 2 { 600 } else if summoned { 2500 } else { 1300 }
            }
            ANCIENT_GEAR_BEAST | ANCIENT_GEAR_GADJILTRON_CHIMERA if ctx.in_hand(code) => if summoned { 2200 } else { 1100 },
            THE_BIG_SATURN | PERFECT_MACHINE_KING if ctx.in_hand(code) => if summoned { 1900 } else { 800 },
            ANCIENT_GEAR_ENGINEER => 1000,
            ANCIENT_GEAR => 700,
            KING_OF_THE_SWAMP => 1300,
            ULTIMATE_ANCIENT_GEAR_GOLEM => 4400,
            GEARTOWN => if ctx.count_in(ctx.me, Location::Hand, GEARTOWN) >= 2 { 1300 } else { 2400 },
            TERRAFORMING => 1900,
            MAUSOLEUM_OF_THE_EMPEROR => if ctx.face_up_on_field(ctx.me, code) { 1000 } else { 2200 },
            GAIA_POWER | DOUBLE_CYCLONE => if town { 2100 } else { 1300 },
            ANCIENT_GEAR_DRILL => 1500,
            FUTURE_FUSION => 2800,
            SOLIDARITY => if ctx.face_up_on_field(ctx.me, code) { 900 } else { 1700 },
            ANCIENT_GEAR_CASTLE => 1300,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = card_of(t, c) else { return false };
        match (c.kind, code) {
            // Activated over Geartown it brings no Dragon: it is Set instead.
            (ChoiceKind::Activate, GEARTOWN | GAIA_POWER | MAUSOLEUM_OF_THE_EMPEROR) if place(c) == Some(Location::Hand) => town(&ctx).is_some(),
            (ChoiceKind::SetSpellTrap, GEARTOWN | GAIA_POWER | MAUSOLEUM_OF_THE_EMPEROR) => town(&ctx).is_none(),
            (ChoiceKind::SpecialSummon, ANCIENT_GEAR) => !gears_wanted(&ctx),
            (ChoiceKind::Activate, GENEX_ALLY_BIRDMAN) => birdman(t).is_none(),
            (ChoiceKind::Activate, MACHINE_DUPLICATION) => {
                seen(&ctx, ANCIENT_GEAR) >= 3 || !ctx.face_up_on_field(ctx.me, ANCIENT_GEAR) || !gears_wanted(&ctx)
            }
            (ChoiceKind::Activate, SHREDDDER) if place(c) == Some(Location::MonsterZone) => shred(self, &ctx, false).is_none(),
            (ChoiceKind::Activate, KING_OF_THE_SWAMP) => !golem_ready(&ctx),
            // It holds what beats it by less than 1000.
            (ChoiceKind::Activate, THE_BIG_SATURN) => {
                let best = ctx.opp_best_attack();
                !(before_battle(t) && ctx.my_lp() > 3000 && best >= 2800 && best < 3800) && !wins_now(t, 1000)
            }
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let me = ctx.me;
        if let Some(i) = t.activate(FUTURE_FUSION) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(TERRAFORMING) {
            return t.pick(i);
        }
        // A Level 8 too many is two cards, best the one Geartown brings back.
        if let Some(i) = t.activate(TRADE_IN) {
            let dragon = ctx.hand().into_iter().find(|c| ctx.is(c, ANCIENT_GEAR_GADJILTRON_DRAGON));
            let spare = ctx.hand().into_iter().filter(|c| ctx.view_data(c).level == 8).min_by_key(|c| self.value(&ctx, c.code.unwrap_or(0)).unwrap_or(1500));
            if let Some(c) = dragon.or(spare.filter(|_| big_in_hand(&ctx) >= 2 || town(&ctx).is_none())) {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        if let Some(i) = self.fuse(t) {
            return Some(i);
        }
        if town(&ctx).is_none() {
            // Over another Field Spell of ours only when it is broken again at once.
            let own = field_zone(&ctx, me).is_some();
            let breaker = ctx.hand().iter().any(|c| [GAIA_POWER, MAUSOLEUM_OF_THE_EMPEROR, DOUBLE_CYCLONE, ANCIENT_GEAR_DRILL].iter().any(|k| ctx.is(c, *k)))
                || ctx.count_in(me, Location::Hand, GEARTOWN) >= 2;
            if !own || breaker || field_zone(&ctx, me).map_or(false, |c| !c.position.face_up && ctx.is(c, GEARTOWN)) {
                if let Some(i) = t.activate(GEARTOWN) {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = self.mausoleum(t) {
            return Some(i);
        }
        if let Some(i) = self.break_town(t) {
            return Some(i);
        }
        if town(&ctx).is_none() {
            if let Some(i) = t.activate_from(GAIA_POWER, Location::SpellTrapZone).or_else(|| t.activate(GAIA_POWER)) {
                let earth = |player: u8| faces(&ctx, player).iter().filter(|c| ctx.view_data(c).attribute & attributes::EARTH != 0).count();
                if earth(me) >= earth(ctx.opp) && !ctx.face_up_on_field(me, MAUSOLEUM_OF_THE_EMPEROR) {
                    return t.pick(i);
                }
            }
        }
        if let Some((cost, target)) = shred(self, &ctx, false) {
            if let Some(i) = t.activate_from(SHREDDDER, Location::MonsterZone) {
                return t.pick_targeting(i, vec![cost.at, target.at]);
            }
        }
        if !ctx.face_up_on_field(me, ANCIENT_GEAR_CASTLE) {
            if let Some(i) = t.activate(ANCIENT_GEAR_CASTLE) {
                return t.pick(i);
            }
        }
        if let Some(i) = self.swarm(t) {
            return Some(i);
        }
        // Ancient Fairy Dragon and our Geartown: 1000 Life Points and a Dragon.
        if town(&ctx).is_some() && dragon_left(&ctx) {
            let id = (ANCIENT_FAIRY_DRAGON as u64) << 20 | 1;
            if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::Activate && c.code() == Some(ANCIENT_FAIRY_DRAGON) && c.description == id) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(ANCIENT_GEAR_WORKSHOP) {
            if golem_ready(&ctx) || town(&ctx).is_some() || castle(&ctx, 1) || ctx.in_hand(POLYMERIZATION) {
                return t.pick(i);
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Nothing to break yet: Drill Sets Geartown for the next turn.
        if town(&ctx).is_none() && !ctx.in_hand(GEARTOWN) && ctx.hand_size(ctx.me) >= 3 && seen(&ctx, GEARTOWN) < 3 {
            if let Some(i) = play(t, ChoiceKind::Activate, ANCIENT_GEAR_DRILL, Location::Hand) {
                return Some(i);
            }
        }
        if let (Some(i), Some(given)) = (t.activate(WHITE_ELEPHANTS_GIFT), gift(t)) {
            return t.pick_targeting(i, vec![given]);
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        match self.rank(t, c) {
            Some(None) if blocks(t, c) => Some(Some(120.0)),
            told => told,
        }
    }

    fn extra_summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let theirs = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
        let breaks = town(&ctx).is_some() && ctx.count_in(ctx.me, Location::Banished, ANCIENT_GEAR_GADJILTRON_DRAGON) < 3;
        Some(match code {
            BLACK_ROSE_DRAGON if breaks && theirs >= 2 && ctx.my_best_attack() < 2900 => Some(6000.0),
            ANCIENT_FAIRY_DRAGON if breaks => Some(5500.0),
            BLACK_ROSE_DRAGON if ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 1800 => Some(4000.0),
            BLACK_ROSE_DRAGON => None,
            TRISHULA_DRAGON_OF_THE_ICE_BARRIER => (theirs + ctx.hand_size(ctx.opp) as usize >= 2).then_some(5800.0),
            MIST_WURM => (theirs >= 2).then_some(5600.0),
            KARAKURI_SHOGUN_MDL_00_BUREI => Some(4500.0),
            _ => return None,
        })
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        Some(match card_of(t, c)? {
            GEARTOWN if place(c) == Some(Location::Graveyard) => Response::new(150.0),
            MINEFIELDRILLER | ULTIMATE_ANCIENT_GEAR_GOLEM => Response::new(130.0),
            RIVALRY_OF_WARLORDS => Response::new(rivalry(&ctx)),
            // Two Geartowns of the Deck as hats: destroyed, each brings a Dragon.
            MAGICAL_HATS if !ctx.my_turn() && seen(&ctx, GEARTOWN) <= 2 && dragon_left(&ctx) => {
                let coming = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.position.attack);
                Response::new(if coming { 95.0 } else { 0.0 })
            }
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        // The Field Spell Ancient Fairy Dragon would fetch comes last, and
        // Geartown then misses its moment.
        (asker(t) == Some(ANCIENT_FAIRY_DRAGON) && t.ctx.graveyard(t.ctx.me).iter().any(|c| t.ctx.is(c, GEARTOWN))).then_some(false)
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Mausoleum: 1000 for one Tribute, 2000 for two.
        (asker(t) == Some(MAUSOLEUM_OF_THE_EMPEROR) && t.decision.choices.len() == 2)
            .then(|| (ctx.my_lp() >= 3500 && ctx.hand().iter().any(|c| ctx.view_data(c).level >= 7)) as usize)
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let by = asker(t);
        let data = ctx.data(code);
        let held = |code: u32| ctx.in_hand(code) || ctx.face_up_on_field(ctx.me, code);
        match t.decision.hint {
            Hint::SpecialSummon if by == Some(GEARTOWN) => Some(match m.at.location {
                // The one stuck in the hand first, then one we would draw.
                Location::Hand => 300.0,
                Location::Deck => 200.0,
                _ => 0.0,
            } + 2.0 * data.attack as f64),
            Hint::SpecialSummon if by == Some(MAGICAL_HATS) => Some(if code == GEARTOWN { 9000.0 } else { -(self.value(&ctx, code).unwrap_or(1000) as f64) }),
            Hint::AddToHand if m.at.location == Location::Deck && data.is(types::FIELD) => Some(match code {
                GEARTOWN if !held(GEARTOWN) => 5000.0,
                MAUSOLEUM_OF_THE_EMPEROR if !held(code) => if big_in_hand(&ctx) > 0 { 4500.0 } else { 3500.0 },
                GAIA_POWER if !held(code) => 4000.0,
                GEARTOWN => 3800.0,
                _ => 1000.0,
            }),
            Hint::AddToHand if by == Some(MINEFIELDRILLER) => Some(if code == GEARTOWN { 5000.0 } else { 2000.0 }),
            Hint::AddToHand if by == Some(ANCIENT_GEAR_WORKSHOP) => Some(if code == ANCIENT_GEAR_GOLEM { 5000.0 } else { data.attack as f64 }),
            Hint::Set | Hint::Other(_) if by == Some(ANCIENT_GEAR_DRILL) && m.at.location == Location::Deck => Some(if town(&ctx).is_some() {
                match code {
                    GEARTOWN => 5000.0,
                    MAUSOLEUM_OF_THE_EMPEROR => 4600.0,
                    GAIA_POWER => 4500.0,
                    _ => if data.is(types::FIELD) { 4000.0 } else { 0.0 },
                }
            } else {
                match code {
                    GEARTOWN => 5000.0,
                    FUTURE_FUSION => 5200.0,
                    staples::HEAVY_STORM | staples::DARK_HOLE => 3000.0,
                    LIMITER_REMOVAL => 2500.0,
                    _ => 1000.0,
                }
            }),
            Hint::Summon => Some(match code {
                ANCIENT_GEAR_GOLEM => 5000.0,
                _ => data.attack as f64 + data.level as f64,
            }),
            Hint::Release | Hint::Tribute => Some(match code {
                ANCIENT_GEAR_CASTLE => 6000.0,
                ZOLGA => 5000.0,
                _ => -(ctx.card(m.at).map_or(data.attack, |v| v.attack) as f64),
            }),
            // Two Dragons for Geartown and Call of the Haunted.
            Hint::FusionMaterial if m.at.location == Location::Deck => Some(match code {
                ANCIENT_GEAR_GOLEM => if t.decision.selected.is_empty() { 5000.0 } else { 100.0 },
                ANCIENT_GEAR_GADJILTRON_DRAGON => 4500.0,
                KING_OF_THE_SWAMP => -500.0,
                _ => 500.0,
            }),
            Hint::FusionMaterial => Some(if m.at.location == Location::Hand { 1000.0 } else { 0.0 } - self.value(&ctx, code).unwrap_or(data.attack) as f64),
            Hint::ToGraveyard if by == Some(SPELL_GEAR) => Some(-(data.attack as f64)),
            Hint::SynchroMaterial => Some(-(data.attack as f64) - if data.is_extra() { 3000.0 } else { 0.0 }),
            _ => None,
        }
    }

    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        code == SHREDDDER && shred(self, ctx, true).is_some()
    }
}

impl Pilot {
    /// What our Normal Summon goes to, and what is Set: `None` for no opinion,
    /// `Some(None)` for a monster that stays in the hand.
    fn rank(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let data = ctx.data(code);
        let set = c.kind == ChoiceKind::SetMonster;
        let best = ctx.opp_best_attack();
        // Summoned again, Ancient Gear Knight stops Spells and Traps as it attacks.
        if place(c) == Some(Location::MonsterZone) {
            return Some((!ctx.set_backrow(ctx.opp).is_empty() && before_battle(t)).then_some(400.0));
        }
        if data.level >= 5 && data.is_monster() {
            let need = price_of(&ctx, code);
            if set {
                // It stands in Defense where it falls in Attack.
                return Some((need == 0 && data.attack < best && data.defense >= 2000).then_some(1900.0));
            }
            if need == 0 || castle(&ctx, need) {
                return Some(Some(2000.0 + data.attack as f64));
            }
            let mut ours: Vec<i32> = ctx.monsters(ctx.me).iter().map(|c| if ctx.is(c, ZOLGA) { 200 } else { c.attack.max(if c.position.face_up { 0 } else { 1000 }) }).collect();
            ours.sort_unstable();
            if ours.len() < need as usize {
                return Some(None);
            }
            let cost: i32 = ours.iter().take(need as usize).sum();
            let better = data.attack - cost;
            let needed = best >= ctx.my_best_attack() || need == 1;
            return Some((better >= 900 && needed).then_some(1500.0 + better as f64));
        }
        Some(match code {
            ANCIENT_GEAR if set => Some(50.0),
            ANCIENT_GEAR => {
                let others = ctx.count_in(ctx.me, Location::Hand, ANCIENT_GEAR) >= 2 || ctx.in_hand(MACHINE_DUPLICATION);
                (others && (ctx.in_hand(GENEX_ALLY_BIRDMAN) || ctx.in_hand(SPELL_GEAR))).then_some(3900.0)
            }
            SHREDDDER if !set => match shred(self, &ctx, true) {
                Some((_, target)) if target.attack >= 2000 => Some(4600.0),
                Some(_) => Some(3000.0),
                None => return None,
            },
            // The Tribute of the next turn's big one.
            ZOLGA if !set => Some(1700.0 + if big_in_hand(&ctx) > 0 { 200.0 } else { 0.0 }),
            GENEX_ALLY_BIRDMAN if set => None,
            GENEX_ALLY_BIRDMAN => {
                let levels: Vec<u32> = faces(&ctx, ctx.me).iter().filter(|c| !ctx.view_data(c).is_tuner() && c.attack < 2300).map(|c| c.level).collect();
                if synchro_sum(&levels, 3, &[7, 9, 8]).is_some() { Some(3600.0) } else { return None }
            }
            KING_OF_THE_SWAMP => if set && ctx.monsters(ctx.me).is_empty() { Some(300.0) } else { None },
            _ => return opening(t, c),
        })
    }
}
