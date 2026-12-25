//! The `roids` theme: small Machines that come back.
//!
//! Expressroid takes two other roids of the Graveyard to the hand whenever it
//! is Summoned, so it waits until two lie there, and whatever Summons it
//! again (Machine Duplication, Kurogane, Monster Reborn) is worth two cards.
//! Roids pay the discards. Steamroid attacks for 500 more and defends for 500
//! less, so it is Set until it can attack; Drillroid takes what lies in
//! Defense; Submarineroid goes round the rest. Jetroid is bait: while it
//! stands in Attack the Traps stay in the hand and are played from there.
//! Future Fusion names UFOroid Fighter, or Barbaroid for the five roids it
//! sends to the Graveyard. Chain Material and then Vehicroid Connection Zone
//! make a Super Vehicroid out of the Deck that no card effect destroys.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Position};
use ygo_policies::{staples, tactics};
use crate::common::battle::{before_battle, wins_now};
use crate::common::choices::{asker, card_of, place};
use crate::common::copies::seen;
use crate::common::field::faces;

const ARMOROID: u32 = 73333463;
const BARBAROID_THE_ULTIMATE_BATTLE_MACHINE: u32 = 54702678;
const BLACK_ROSE_DRAGON: u32 = 73580471;
const BLACK_SALVO: u32 = 88671720;
const CHAIN_MATERIAL: u32 = 39980304;
const CHANGER_SYNCHRON: u32 = 25652655;
const CHANGING_DESTINY: u32 = 24673894;
const DIFFERENT_DIMENSION_CAPSULE: u32 = 11961740;
const DRILLROID: u32 = 71218746;
const EXPRESSROID: u32 = 984114;
const FUSION_SAGE: u32 = 26902560;
const FUTURE_FUSION: u32 = 77565204;
const GENEX_ALLY_BIRDMAN: u32 = 64034255;
const GENEX_ALLY_TRIFORCE: u32 = 52709508;
const GOBLIN_ATTACK_FORCE: u32 = 78658564;
const GYROID: u32 = 18325492;
const JETROID: u32 = 43697559;
const KARAKURI_SHOGUN_MDL_00_BUREI: u32 = 23874409;
const MACHINE_ASSEMBLY_LINE: u32 = 25518020;
const MACHINE_DUPLICATION: u32 = 63995093;
const MIST_WURM: u32 = 27315304;
const POLYMERIZATION: u32 = 24094653;
const POWER_BOND: u32 = 37630732;
const RE_FUSION: u32 = 74694807;
const SHREDDDER: u32 = 3603242;
const SOLIDARITY: u32 = 86780027;
const SPIRITUAL_EARTH_ART_KUROGANE: u32 = 70156997;
const STEALTHROID: u32 = 98049038;
const STEAMROID: u32 = 44729197;
const SUBMARINEROID: u32 = 99861526;
const SUPERCHARGE: u32 = 97705809;
const SUPER_VEHICROID_JUMBO_DRILL: u32 = 36256625;
const SUPER_VEHICROID_STEALTH_UNION: u32 = 3897065;
const TRISHULA_DRAGON_OF_THE_ICE_BARRIER: u32 = 52687916;
const TRUCKROID: u32 = 61538782;
const UFOROID: u32 = 7602840;
const UFOROID_FIGHTER: u32 = 32752319;
const VEHICROID_CONNECTION_ZONE: u32 = 23299957;
const ZOMBYRA_THE_DARK: u32 = 88472456;

const ROID: u16 = 0x16;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

/// This turn's Normal Summon is still to be made.
fn summon_open(t: &Turn) -> bool {
    !t.ctx.obs.summon_used
}

/// Their card we want gone most, among those `by` can take.
fn their_worst<'a>(ctx: &Ctx<'a>, by: u32, destroys: bool, fits: impl Fn(&CardView) -> bool) -> Option<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| fits(c) && ctx.reaches(c, by, true, destroys)).max_by_key(|c| ctx.threat(c))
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

/// Nothing stands between theirs and Life Points that run low: any monster
/// Set there is worth its card.
fn blocks(t: &Turn, c: &Choice) -> bool {
    let ctx = t.ctx;
    c.kind == ChoiceKind::SetMonster && ctx.monsters(ctx.me).is_empty() && !ctx.monsters(ctx.opp).is_empty() && ctx.my_lp() - ctx.opp_attack_potential() < 4000
}

/// Roids in our Graveyard that Expressroid can take back.
fn fallen(ctx: &Ctx) -> usize {
    ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).in_set(ROID) && !ctx.view_data(c).is_extra() && !ctx.is(c, EXPRESSROID)).count()
}

/// Jetroid stands in Attack, or comes this turn, with a Trap to play from the hand.
fn bait(t: &Turn) -> bool {
    let ctx = t.ctx;
    let traps = ctx.hand().iter().any(|c| ctx.view_data(c).is_trap());
    let stands = ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, JETROID) && c.position.face_up && c.position.attack);
    traps && (stands || (summon_open(t) && ctx.in_hand(JETROID)))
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

/// Levels of our face-up monsters that may go into a Synchro Monster.
fn bodies(ctx: &Ctx, but: Option<CardRef>) -> Vec<u32> {
    faces(ctx, ctx.me).iter().filter(|c| Some(c.at) != but && !ctx.view_data(c).is_tuner() && !ctx.view_data(c).is_extra() && c.attack <= 2300).map(|c| c.level).collect()
}

/// The monster Genex Ally Birdman returns for a Synchro Monster of this turn:
/// Expressroid first, whose Summon can then be made again.
fn birdman(t: &Turn) -> Option<CardRef> {
    let ctx = t.ctx;
    faces(&ctx, ctx.me)
        .into_iter()
        .filter(|c| !ctx.view_data(c).is_extra() && c.attack <= 1800 && synchro_sum(&bodies(&ctx, Some(c.at)), 3, &[7]).is_some())
        .max_by_key(|c| if ctx.is(c, EXPRESSROID) { 5000 } else { -c.attack })
        .map(|c| c.at)
}

/// A Synchro Monster this Tuner Level makes with what stands is worth it now.
fn tunes(ctx: &Ctx, tuner: u32) -> bool {
    let ours = bodies(ctx, None);
    let theirs = ctx.monsters(ctx.opp);
    if synchro_sum(&ours, tuner, &[9]).is_some() && ours.len() >= 2 {
        return theirs.len() + ctx.spell_traps(ctx.opp).len() >= 2;
    }
    let behind = ctx.opp_best_attack() >= ctx.my_best_attack() && !theirs.is_empty();
    synchro_sum(&ours, tuner, &[7]).is_some() || (behind && synchro_sum(&ours, tuner, &[5]).is_some())
}

/// Vehicroid Connection Zone is there for Chain Material.
fn zone_ready(ctx: &Ctx) -> bool {
    ctx.free_monster_zones(ctx.me) > 0 && (ctx.in_hand(VEHICROID_CONNECTION_ZONE) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, VEHICROID_CONNECTION_ZONE)))
}

/// The monster of ours to give up for Kurogane, and the one it brings back.
fn kurogane(ctx: &Ctx, lost: Option<&CardView>) -> Option<Vec<CardRef>> {
    let earth = |c: &CardView| ctx.view_data(c).attribute & attributes::EARTH != 0;
    let given = match lost {
        Some(c) => ctx.monsters(ctx.me).into_iter().find(|m| m.at == c.at && earth(m))?,
        None => our_least(ctx, |c| c.position.face_up && earth(c) && ctx.view_data(c).in_set(ROID) && c.attack <= 1800)?,
    };
    let roids = fallen(ctx) + (ctx.view_data(given).in_set(ROID) && !ctx.is(given, EXPRESSROID)) as usize;
    let back = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).is_monster() && earth(c) && ctx.view_data(c).level <= 4).max_by_key(|c| {
        if ctx.is(c, EXPRESSROID) { if roids >= 2 { 9000 } else { 0 } } else { ctx.view_data(c).attack }
    })?;
    if lost.is_none() && !(ctx.is(back, EXPRESSROID) && roids >= 2) {
        return None;
    }
    Some(vec![given.at, back.at])
}

/// The ATK of the UFOroid Fighter our hand and field make.
fn fighter(ctx: &Ctx) -> Option<i32> {
    let own: Vec<&CardView> = ctx.hand().into_iter().chain(faces(ctx, ctx.me)).collect();
    let warrior = own.iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).race & races::WARRIOR != 0).map(|c| ctx.view_data(c).attack).max()?;
    own.iter().any(|c| ctx.is(c, UFOROID)).then_some(warrior + 1200)
}

/// A Fusion Monster doubled by Power Bond ends the duel with one attack: we
/// pay its ATK otherwise.
fn bond_wins(t: &Turn) -> bool {
    let ctx = t.ctx;
    let own: Vec<&CardView> = ctx.hand().into_iter().chain(faces(&ctx, ctx.me)).collect();
    let drill = [STEAMROID, DRILLROID, SUBMARINEROID].iter().all(|k| own.iter().any(|c| ctx.is(c, *k)));
    let theirs = ctx.monsters(ctx.opp);
    let through = drill || theirs.iter().all(|c| c.position.face_up && c.position.attack);
    let weakest = theirs.iter().map(|c| if c.known() { ctx.battle_stat(c) } else { 1800 }).min().unwrap_or(0);
    let whole = fighter(&ctx).unwrap_or(0).max(if drill { 3000 } else { 0 });
    before_battle(t) && ctx.attack_locks().is_empty() && through && 2 * whole - weakest >= ctx.opp_lp()
}

impl Pilot {
    fn synchro_plays(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Copies of Expressroid: each takes two roids back, and two of them
        // with a small Tuner are a Level 9.
        if seen(&ctx, EXPRESSROID) < 3 && ctx.free_monster_zones(ctx.me) > 0 {
            if let (Some(i), Some(c)) = (t.activate(MACHINE_DUPLICATION), faces(&ctx, ctx.me).into_iter().find(|c| ctx.is(c, EXPRESSROID))) {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        if let (Some(i), Some(back)) = (t.activate_from(GENEX_ALLY_BIRDMAN, Location::Hand), birdman(t)) {
            return t.pick_targeting(i, vec![back]);
        }
        None
    }

    fn fuse(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if zone_ready(&ctx) {
            // No attack in the turn of Chain Material: not when one wins.
            if !wins_now(t, 0) {
                if let Some(i) = t.activate(CHAIN_MATERIAL) {
                    return t.pick(i);
                }
            }
            let chained = t.memory.activated.contains(&CHAIN_MATERIAL);
            let waits = ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up && ctx.is(c, CHAIN_MATERIAL));
            if chained || (!waits && ctx.hand_size(ctx.me) >= 4 && ctx.opp_best_attack() >= ctx.my_best_attack()) {
                if let Some(i) = t.activate(VEHICROID_CONNECTION_ZONE) {
                    return t.pick(i);
                }
            }
        }
        // UFOroid Fighter: the ATK of both its materials, twice that with
        // Power Bond when it ends the duel.
        if bond_wins(t) {
            if let Some(i) = t.activate(POWER_BOND) {
                return t.pick(i);
            }
        }
        if fighter(&ctx).map_or(false, |attack| attack > ctx.my_best_attack()) {
            if let Some(i) = t.activate(POLYMERIZATION) {
                return t.pick(i);
            }
        }
        None
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let back = ctx.in_hand(EXPRESSROID);
        let roid = |worth: i32| if back { worth - 900 } else { worth };
        Some(match code {
            // Two roids in the Graveyard are two cards with the next one.
            EXPRESSROID => if ctx.count_in(ctx.me, Location::Hand, EXPRESSROID) >= 2 { 1400 } else { 2600 },
            STEAMROID => roid(1900),
            DRILLROID => roid(1800),
            SUBMARINEROID => roid(1500),
            JETROID => 1700,
            TRUCKROID => roid(1300),
            STEALTHROID => roid(1100),
            GYROID => roid(1000),
            ARMOROID => 900,
            UFOROID => if ctx.in_hand(POLYMERIZATION) || ctx.in_hand(POWER_BOND) { 2400 } else { 1000 },
            GOBLIN_ATTACK_FORCE => 2200,
            CHANGER_SYNCHRON => 1200,
            BLACK_SALVO => 1700,
            GENEX_ALLY_BIRDMAN => 1500,
            VEHICROID_CONNECTION_ZONE | CHAIN_MATERIAL => if ctx.count_in(ctx.me, Location::Hand, code) >= 2 { 900 } else { 2500 },
            FUTURE_FUSION => if ctx.face_up_on_field(ctx.me, code) { 900 } else { 2900 },
            SOLIDARITY => if ctx.face_up_on_field(ctx.me, code) { 900 } else { 2000 },
            MACHINE_DUPLICATION => if ctx.in_hand(EXPRESSROID) || ctx.face_up_on_field(ctx.me, EXPRESSROID) { 2100 } else { 900 },
            SUPERCHARGE => 1900,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = card_of(t, c) else { return false };
        match (c.kind, code) {
            (ChoiceKind::Activate, SHREDDDER) if place(c) == Some(Location::MonsterZone) => shred(self, &ctx, false).is_none(),
            (ChoiceKind::Activate, GENEX_ALLY_BIRDMAN) => birdman(t).is_none(),
            (ChoiceKind::Activate, CHAIN_MATERIAL) => !ctx.my_turn() || !ctx.main1() || !zone_ready(&ctx),
            (ChoiceKind::Activate, POWER_BOND) => !bond_wins(t),
            (ChoiceKind::Activate, MACHINE_DUPLICATION) => !ctx.face_up_on_field(ctx.me, EXPRESSROID) || seen(&ctx, EXPRESSROID) >= 3,
            // Played from the hand when Jetroid is attacked.
            (ChoiceKind::SetSpellTrap, _) => ctx.data(code).is_trap() && bait(t) && ctx.hand_size(ctx.me) <= 7,
            // Its own Spell and Trap go with theirs.
            (ChoiceKind::Attack, STEALTHROID) => {
                !ctx.spell_traps(ctx.me).is_empty() && ctx.spell_traps(ctx.opp).is_empty() && faces(&ctx, ctx.me).len() >= 2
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
        if let Some(i) = t.activate(FUSION_SAGE) {
            return t.pick(i);
        }
        if let Some(i) = self.fuse(t) {
            return Some(i);
        }
        // A monster of theirs that is no Machine becomes its Equip, every turn.
        if let Some(i) = t.activate_from(SUPER_VEHICROID_STEALTH_UNION, Location::MonsterZone) {
            let taken = their_worst(&ctx, SUPER_VEHICROID_STEALTH_UNION, false, |c| c.at.location == Location::MonsterZone && c.position.face_up && ctx.view_data(c).race & races::MACHINE == 0);
            if let Some(target) = taken {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        for code in [SOLIDARITY, MACHINE_ASSEMBLY_LINE] {
            let useful = code != SOLIDARITY || !ctx.face_up_on_field(me, code) || ctx.monsters(me).len() >= 2;
            if useful && ctx.spell_traps(me).len() < 4 {
                if let Some(i) = t.activate_from(code, Location::Hand) {
                    return t.pick(i);
                }
            }
        }
        if let Some((cost, target)) = shred(self, &ctx, false) {
            if let Some(i) = t.activate_from(SHREDDDER, Location::MonsterZone) {
                return t.pick_targeting(i, vec![cost.at, target.at]);
            }
        }
        if let Some(i) = self.synchro_plays(t) {
            return Some(i);
        }
        // Up from Defense, 800 past everything, and down again.
        if before_battle(t) && ctx.attack_locks().is_empty() {
            let up = t.find_where(|c| {
                c.kind == ChoiceKind::ChangePosition && c.code().map(|k| ctx.canonical(k)) == Some(SUBMARINEROID)
                    && c.at().and_then(|at| ctx.card(at)).map_or(false, |v| !v.position.attack)
            });
            if let Some(i) = up {
                return t.pick(i);
            }
        }
        // Reborn is for Expressroid when two others lie beside it.
        if fallen(&ctx) >= 2 {
            if let Some(back) = ctx.graveyard(me).into_iter().find(|c| ctx.is(c, EXPRESSROID)) {
                let small = !ctx.graveyard(me).iter().chain(ctx.graveyard(ctx.opp).iter()).any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).attack >= 2400);
                if small {
                    if let Some(i) = t.activate(staples::MONSTER_REBORN) {
                        return t.pick_targeting(i, vec![back.at]);
                    }
                }
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate(RE_FUSION) {
            if ctx.my_lp() > 1500 {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(DIFFERENT_DIMENSION_CAPSULE) {
            return t.pick(i);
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
        let theirs = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
        Some(match card_of(t, c)? {
            TRISHULA_DRAGON_OF_THE_ICE_BARRIER => (theirs + ctx.hand_size(ctx.opp) as usize >= 2).then_some(6000.0),
            MIST_WURM => (theirs >= 2).then_some(5800.0),
            KARAKURI_SHOGUN_MDL_00_BUREI => Some(4600.0),
            GENEX_ALLY_TRIFORCE => Some(4500.0),
            BLACK_ROSE_DRAGON => (ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 1500).then_some(5000.0),
            _ => return None,
        })
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        if attacker.negated || ctx.effects_drained() {
            return None;
        }
        let code = ctx.canonical(attacker.code?);
        let as_if = |attack: i32| Some(tactics::default_outcome(ctx, &CardView { attack, ..attacker.clone() }, target, 0));
        match code {
            DRILLROID if !target.position.attack && ctx.reaches(target, DRILLROID, false, true) => Some(Outcome::Win { trick: false }),
            STEAMROID => as_if(attacker.attack + 500),
            SUPER_VEHICROID_STEALTH_UNION => as_if(attacker.attack / 2),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        let code = card_of(t, c)?;
        Some(match code {
            EXPRESSROID => Response::new(if fallen(&ctx) >= 2 { 140.0 } else { 0.0 }),
            BLACK_SALVO | UFOROID => Response::new(130.0),
            // Two cards for their attack, before the Trap that answers it.
            SUPERCHARGE => Response::new(150.0),
            CHANGING_DESTINY => {
                let hurts = ctx.incoming_attack().map_or(false, |(a, b)| ctx.attack_hurts(a, b));
                if hurts { Response::new(78.0) } else { Response::no() }
            }
            CHAIN_MATERIAL | VEHICROID_CONNECTION_ZONE | MACHINE_DUPLICATION => Response::no(),
            SPIRITUAL_EARTH_ART_KUROGANE => {
                let struck = ctx.incoming_attack().and_then(|(a, b)| b.filter(|b| ctx.attack_hurts(a, Some(b))));
                let aimed = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp).and_then(|l| ctx.monsters(ctx.me).into_iter().find(|m| staples::doomed(&ctx, l, m.at)));
                let end = !ctx.my_turn() && ctx.phase() == Some(ygo_policies::model::Phase::End);
                match struck.or(aimed) {
                    Some(lost) => kurogane(&ctx, Some(lost)).map_or(Response::no(), |at| Response::targeting(94.0, at)),
                    None if end || (ctx.my_turn() && ctx.main1() && ctx.obs.chain.is_empty()) => kurogane(&ctx, None).map_or(Response::no(), |at| Response::targeting(60.0, at)),
                    None => Response::no(),
                }
            }
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        match t.ctx.canonical(code) {
            UFOROID_FIGHTER | SUPER_VEHICROID_STEALTH_UNION => Some(Position::FACE_UP_ATTACK),
            EXPRESSROID => Some(if t.ctx.monsters(t.ctx.opp).is_empty() && !t.ctx.my_turn() { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE }),
            _ => None,
        }
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        asker(t) == Some(EXPRESSROID)
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let by = asker(t)?;
        let data = ctx.data(code);
        let worth = self.value(&ctx, code).unwrap_or(data.attack) as f64;
        if m.at.location == Location::Extra {
            return Some(match code {
                UFOROID_FIGHTER => 9600.0,
                // Five roids for Expressroid, or a monster of theirs a turn.
                BARBAROID_THE_ULTIMATE_BATTLE_MACHINE if by == FUTURE_FUSION && seen(&ctx, EXPRESSROID) > 0 => 9400.0,
                SUPER_VEHICROID_STEALTH_UNION => 9200.0,
                SUPER_VEHICROID_JUMBO_DRILL => 9000.0,
                BARBAROID_THE_ULTIMATE_BATTLE_MACHINE => 8000.0,
                _ => return None,
            });
        }
        // Roids that Expressroid takes to the hand: what the next play lacks.
        if by == EXPRESSROID && m.at.location == Location::Graveyard {
            let have = |code: u32| ctx.in_hand(code);
            let lying = ctx.monsters(ctx.opp).iter().any(|c| !c.position.attack);
            return Some(match code {
                DRILLROID if lying && !have(DRILLROID) => 5200.0,
                STEAMROID if !have(STEAMROID) => 5000.0,
                DRILLROID if !have(DRILLROID) => 4500.0,
                JETROID if !have(JETROID) => 4400.0,
                SUBMARINEROID => 3500.0,
                STEAMROID => 3400.0,
                DRILLROID => 3300.0,
                TRUCKROID => 3000.0,
                STEALTHROID => if ctx.in_hand(BLACK_SALVO) { 100.0 } else { 2500.0 },
                _ => 1000.0,
            });
        }
        match t.decision.hint {
            Hint::FusionMaterial if by == FUTURE_FUSION => Some(match code {
                GOBLIN_ATTACK_FORCE => 6000.0,
                ZOMBYRA_THE_DARK => 5500.0,
                STEALTHROID => 5000.0,
                STEAMROID => 4600.0,
                DRILLROID => 4500.0,
                SUBMARINEROID => 4000.0,
                TRUCKROID => 3800.0,
                EXPRESSROID => 1000.0,
                _ => 2000.0,
            }),
            // With Chain Material out of the Deck and the Graveyard, not the hand.
            Hint::FusionMaterial | Hint::Banish if by == VEHICROID_CONNECTION_ZONE || by == CHAIN_MATERIAL => Some(match m.at.location {
                Location::Deck => 5000.0 - worth / 10.0,
                Location::Graveyard => 4000.0 - worth / 10.0,
                _ => -worth,
            }),
            // The strongest Warrior: UFOroid Fighter has the ATK of both.
            Hint::FusionMaterial if data.race & races::WARRIOR != 0 => Some(data.attack as f64 - if m.at.location == Location::MonsterZone { 200.0 } else { 0.0 }),
            Hint::Banish if by == DIFFERENT_DIMENSION_CAPSULE => Some(match code {
                CHAIN_MATERIAL if !ctx.in_hand(CHAIN_MATERIAL) && !ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, CHAIN_MATERIAL)) => 5000.0,
                VEHICROID_CONNECTION_ZONE if !ctx.in_hand(VEHICROID_CONNECTION_ZONE) => 4800.0,
                EXPRESSROID => 3000.0,
                staples::MONSTER_REBORN => 3500.0,
                _ => 0.0,
            }),
            Hint::ToGraveyard if m.at.location == Location::Deck => Some(match code {
                STEALTHROID if ctx.in_hand(BLACK_SALVO) => 5000.0,
                EXPRESSROID if ctx.in_hand(staples::MONSTER_REBORN) || ctx.in_hand(SPIRITUAL_EARTH_ART_KUROGANE) => 4500.0,
                STEAMROID => 4000.0,
                DRILLROID => 3900.0,
                _ if data.in_set(ROID) => 3000.0,
                _ => 0.0,
            }),
            Hint::SpecialSummon if by == BLACK_SALVO => Some(3000.0 - data.attack as f64),
            Hint::Release | Hint::Tribute => Some(match code {
                EXPRESSROID => 3000.0,
                _ => -(ctx.card(m.at).map_or(data.attack, |v| v.attack) as f64),
            }),
            Hint::SynchroMaterial => Some(-(data.attack as f64) - if data.is_extra() { 3000.0 } else { 0.0 }),
            _ => None,
        }
    }

    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        (code == EXPRESSROID && fallen(ctx) >= 2) || (code == SHREDDDER && shred(self, ctx, true).is_some())
    }
}

impl Pilot {
    /// What our Normal Summon goes to, and what is Set: `None` for no opinion,
    /// `Some(None)` for a monster that stays in the hand.
    fn rank(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let set = c.kind == ChoiceKind::SetMonster;
        let attacks = before_battle(t);
        let open = ctx.monsters(ctx.opp).is_empty();
        let best = ctx.opp_best_attack();
        let lying = ctx.monsters(ctx.opp).iter().any(|c| !c.position.attack);
        Some(match code {
            EXPRESSROID if !set && fallen(&ctx) >= 2 => Some(4200.0),
            // Material for a Level 9 or 7, or the Tribute of Armoroid.
            // Two more out of the Deck: three bodies for a Tuner or a Tribute.
            EXPRESSROID if !set => (ctx.in_hand(MACHINE_DUPLICATION) && seen(&ctx, EXPRESSROID) <= 2 && ctx.free_monster_zones(ctx.me) >= 3)
                .then_some(if ctx.in_hand(CHANGER_SYNCHRON) || ctx.in_hand(GENEX_ALLY_BIRDMAN) || ctx.in_hand(ARMOROID) { 2800.0 } else { 2200.0 }),
            EXPRESSROID => ctx.monsters(ctx.me).is_empty().then_some(300.0),
            // 2300 when it attacks, 1300 when it is attacked.
            STEAMROID if !set => (attacks && (open || ctx.monsters(ctx.opp).iter().any(|c| c.known() && ctx.battle_stat(c) < 2300))).then_some(2300.0),
            STEAMROID => Some(1500.0),
            DRILLROID if !set => (attacks && (open || lying || ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) < 1600))).then_some(if lying { 2700.0 } else { 1700.0 }),
            DRILLROID => Some(1250.0),
            TRUCKROID => set.then_some(1750.0),
            SUBMARINEROID if set => Some(if attacks { 1550.0 } else { 1800.0 }),
            SUBMARINEROID => (attacks && best < 1800).then_some(1200.0),
            STEALTHROID if !set => (attacks && !ctx.spell_traps(ctx.opp).is_empty() && !faces(&ctx, ctx.me).is_empty() && (open || best < 1200)).then_some(1900.0),
            STEALTHROID => None,
            JETROID if !set => bait(t).then_some(2600.0),
            JETROID => Some(1600.0),
            GYROID => set.then_some(1100.0),
            UFOROID | ARMOROID if set => None,
            ARMOROID => {
                let theirs = ctx.spell_traps(ctx.opp).len();
                let cost: i32 = {
                    let mut ours: Vec<i32> = faces(&ctx, ctx.me).iter().map(|c| c.attack).collect();
                    ours.sort_unstable();
                    ours.iter().take(2).sum()
                };
                (theirs >= 2 && theirs > ctx.spell_traps(ctx.me).len() && cost <= 2500 || (best >= 2000 && best < 2700 && cost <= 1500)).then_some(3500.0)
            }
            SHREDDDER if !set => match shred(self, &ctx, true) {
                Some((_, target)) if target.attack >= 1800 => Some(3800.0),
                Some(_) => Some(2400.0),
                None => return None,
            },
            BLACK_SALVO if !set => {
                let dark = ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).level == 4 && ctx.view_data(c).race & races::MACHINE != 0 && ctx.view_data(c).attribute & attributes::DARK != 0);
                (dark || tunes(&ctx, 3)).then_some(4000.0)
            }
            CHANGER_SYNCHRON if !set => tunes(&ctx, 1).then_some(3900.0),
            GENEX_ALLY_BIRDMAN if !set && tunes(&ctx, 3) => Some(3800.0),
            CHANGER_SYNCHRON | BLACK_SALVO => None,
            _ => return opening(t, c),
        })
    }
}
