//! Alien invasion: A-Counters on their monsters, and cards that spend them.
//!
//! Every counter is counted before the first is spent. An Alien Normal Summoned brings Dog and two counters; Ammonite with a
//! Level 4 Alien, from the Graveyard, the field or Mysterious Triangle, is Cosmic Fortress Gol'gar, who destroys a card for two
//! counters each turn and takes back our spent Spells for new ones: they are played again at once. Counters then go, in this
//! order, for the monster no attacker of ours beats, for Overlord, for the Alien that Ruins raises. Planet Pollutant Virus comes
//! before the marks, since a counter saves a monster from it; the cards that take a marked monster (Beam, Warp, Mass Hypnosis)
//! after them. A marked monster is fought at 300 less a counter while an Alien with that text stands. Psychic comes when what
//! they have is marked, or is by the Dog who comes with her.
//! Orbital Bombardment is paid only with an Alien who goes in any case, and One for One brings Ammonite only when her Level 4
//! is there besides the card thrown away.
use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{staples, tactics};
use crate::common::battle::before_battle;
use crate::common::field::aimed;
use crate::common::offering::offering;
use crate::common::tuning::{asks, attack_first, bodies, tuned, Body, Tuned};
use crate::common::worth::{boss, spent, stands_by};

const AMMONITE: u32 = 652362;
const DOG: u32 = 15475415;
const GREY: u32 = 62437709;
const HUNTER: u32 = 62315111;
const HYPNO: u32 = 38468214;
const INFILTRATOR: u32 = 76573247;
const KID: u32 = 64160836;
const MARS: u32 = 99532708;
const MOTHER: u32 = 24104865;
const OVERLORD: u32 = 63253763;
const PSYCHIC: u32 = 58012107;
const SHOCKTROOPER: u32 = 97127906;
const TELEPATH: u32 = 91070115;
const WARRIOR: u32 = 98719226;
const GANGIEL: u32 = 51192573;
const MUUSIKI: u32 = 97697678;
const INVADER: u32 = 14729426;
const GOLGAR: u32 = 68319538;

const BREEDING_DEVICE: u32 = 34541863;
const INCUBATOR: u32 = 64163367;
const SCATTER_BURST: u32 = 73262676;
const RUINS: u32 = 99342953;
const CORRUPTION_CELL: u32 = 2561846;
const TRIANGLE: u32 = 53291093;
const A_ZONE: u32 = 60946968;
const BEAM: u32 = 59258334;
const CELL_EXPLOSION: u32 = 84491298;
const CROP_CIRCLES: u32 = 24082387;
const DETONATOR: u32 = 20985997;
const GRACEFUL_REVIVAL: u32 = 98273947;
const ORBITAL: u32 = 96875080;
const WARP: u32 = 57384901;
const LIMIT_REVERSE: u32 = 27551;
const MASS_HYPNOSIS: u32 = 21768554;
const OFFERING: u32 = 93217231;
const VIRUS: u32 = 39163598;
const FOOLISH_BURIAL: u32 = 81439173;
const ONE_FOR_ONE: u32 = 2295440;

const ARMORY_ARM: u32 = 29071332;

const SET_ALIEN: u16 = 0xc;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn alien(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).in_set(SET_ALIEN)
}

fn up<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, code))
}

fn held(ctx: &Ctx, code: u32) -> usize {
    ctx.count_in(ctx.me, Location::Hand, code)
}

/// Their face-up monsters.
fn theirs<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).collect()
}

/// Counters on the whole field.
fn counters(ctx: &Ctx) -> u32 {
    let ours = ctx.spell_traps(ctx.me).into_iter().filter(|c| ctx.is(c, RUINS) || ctx.is(c, INCUBATOR));
    ctx.monsters(ctx.opp).into_iter().chain(ours).map(|c| c.counters).sum()
}

/// One of ours whose text weakens a marked monster in battle with an Alien.
fn weakens(ctx: &Ctx) -> bool {
    !ctx.effects_drained() && ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && !c.negated && [WARRIOR, KID, TELEPATH, GREY, OVERLORD, GANGIEL].iter().any(|k| ctx.is(c, *k)))
}

/// Their monster as an Alien of ours meets it in battle.
fn met(ctx: &Ctx, target: &CardView, weakened: bool) -> CardView {
    let less = if weakened { 300 * target.counters as i32 } else { 0 } + if ctx.face_up_on_field(ctx.me, A_ZONE) && target.position.face_up { 300 } else { 0 };
    CardView { attack: (target.attack - less).max(0), defense: (target.defense - less).max(0), ..target.clone() }
}

fn wins(ctx: &Ctx, attacker: &CardView, target: &CardView, weakened: bool) -> bool {
    let target = if attacker.code.is_some_and(|c| alien(ctx, c)) { met(ctx, target, weakened) } else { target.clone() };
    matches!(tactics::default_outcome(ctx, attacker, &target, 0), Outcome::Win { trick: false })
}

/// Their strongest monster no attacker of ours takes this turn.
fn unbeaten<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    let ours: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).collect();
    let weakened = weakens(ctx);
    theirs(ctx).into_iter().filter(|c| !ours.iter().any(|a| wins(ctx, a, c, weakened))).max_by_key(|c| ctx.threat(c))
}

/// Ammonite in the Graveyard is a Tuner: a Trap that lies there raises her, and her Level 4 is at hand.
fn raised(ctx: &Ctx) -> bool {
    let four = |c: &&CardView| c.code.is_some_and(|k| alien(ctx, k) && ctx.data(k).level == 4);
    ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, LIMIT_REVERSE) || ctx.is(c, GRACEFUL_REVIVAL))
        && !ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, AMMONITE))
        && ctx.left(AMMONITE) > 0
        && ctx.monsters(ctx.me).into_iter().chain(ctx.hand()).any(|c| four(&c))
}

impl Pilot {
    fn worth(&self, ctx: &Ctx, code: u32) -> f64 {
        boss(ctx, code)
            + match code {
                GOLGAR => if counters(ctx) >= 2 || held(ctx, DOG) > 0 { 1300.0 } else { 700.0 },
                ARMORY_ARM => -900.0,
                _ => 0.0,
            }
    }

    /// The Synchro Monster this turn makes, the Normal Summon counted, and with it Dog and the Alien Ammonite raises.
    fn plan(&self, t: &Turn) -> Option<Tuned> {
        let ctx = t.ctx;
        let mut free = bodies(t);
        let zones = ctx.free_monster_zones(ctx.me);
        let fallen = |test: &dyn Fn(u32) -> bool| ctx.graveyard(ctx.me).into_iter().filter(|c| c.code.is_some_and(|k| alien(&ctx, k) && test(ctx.canonical(k)))).max_by_key(|c| ctx.view_data(c).attack);
        if zones > 0 && !ctx.valley() {
            for code in [GRACEFUL_REVIVAL, LIMIT_REVERSE, staples::CALL_OF_THE_HAUNTED, staples::MONSTER_REBORN] {
                let Some(i) = t.activate(code) else { continue };
                if let Some(card) = fallen(&|k| k == AMMONITE).filter(|_| up(&ctx, AMMONITE).is_none()) {
                    free.push(Body { code: AMMONITE, level: 1, price: if code == staples::MONSTER_REBORN { 800.0 } else { 300.0 }, by: Some((i, Some(card.at))) });
                }
                if code == staples::CALL_OF_THE_HAUNTED {
                    if let Some(card) = fallen(&|k| ctx.data(k).level == 4) {
                        free.push(Body { code: ctx.canonical(card.code.unwrap_or(0)), level: 4, price: 500.0, by: Some((i, Some(card.at))) });
                    }
                }
            }
            if let Some(i) = t.activate_from(RUINS, Location::SpellTrapZone) {
                for card in [fallen(&|k| k == AMMONITE), fallen(&|k| ctx.data(k).level == 4)].into_iter().flatten() {
                    let code = ctx.canonical(card.code.unwrap_or(0));
                    free.push(Body { code, level: ctx.data(code).level, price: 500.0, by: Some((i, Some(card.at))) });
                }
            }
        }
        if zones > 0 && ctx.graveyard(ctx.me).iter().filter(|c| ctx.is(c, AMMONITE)).count() < 3 {
            // A monster of the hand for the Tuner; what is thrown away may be the Level 4 she needs.
            if let Some(i) = t.activate(ONE_FOR_ONE).filter(|_| up(&ctx, AMMONITE).is_none() && !ctx.in_hand(AMMONITE)) {
                free.push(Body { code: AMMONITE, level: 1, price: 900.0, by: Some((i, None)) });
            }
        }
        let worth = |code: u32| self.worth(&ctx, code);
        let fits = |code: u32, tuner: u32, others: &[u32]| if code == GOLGAR { tuner == AMMONITE && others.iter().all(|c| alien(&ctx, *c)) } else { asks(&ctx, code, tuner, others) };
        let count = |bodies: &[Body]| {
            tuned(&ctx, bodies, &worth, &fits).filter(|found| {
                let plays: Vec<usize> = found.of.iter().filter_map(|b| b.by.map(|b| b.0)).collect();
                plays.iter().enumerate().all(|(i, p)| !plays[..i].contains(p))
            })
        };
        let mut best = count(&free);
        for (i, choice) in t.choices().filter(|(i, c)| zones > 0 && c.kind == ChoiceKind::NormalSummon && t.fresh(*i)) {
            let Some(code) = choice.code().map(|c| ctx.canonical(c)).filter(|c| alien(&ctx, *c) && ctx.data(*c).tributes() == 0) else { continue };
            let mut with = free.clone();
            let mut zones = zones - 1;
            with.push(Body { code, level: ctx.data(code).level, price: ctx.data(code).attack as f64 * 0.5 + 100.0, by: Some((i, None)) });
            if code == AMMONITE && zones > 0 && !ctx.valley() && !ctx.effects_drained() {
                if let Some(card) = fallen(&|k| ctx.data(k).level <= 4 && k != AMMONITE && ctx.data(k).level == 4) {
                    // It dies in the End Phase: a price of nothing.
                    with.push(Body { code: ctx.canonical(card.code.unwrap_or(0)), level: 4, price: 0.0, by: None });
                    zones -= 1;
                }
            }
            for _ in 0..held(&ctx, DOG).saturating_sub((code == DOG) as usize).min(zones) {
                with.push(Body { code: DOG, level: 3, price: 500.0, by: None });
            }
            if let Some(found) = count(&with).filter(|f| f.of.iter().any(|b| b.by.map(|b| b.0) == Some(i))) {
                if best.as_ref().is_none_or(|b| found.gain > b.gain) {
                    best = Some(found);
                }
            }
        }
        best.filter(|b| b.gain >= 700.0)
    }

    /// What the Virus destroys now: their face-up monsters without a counter.
    fn purged(&self, ctx: &Ctx) -> i32 {
        theirs(ctx).into_iter().filter(|c| c.counters == 0 && ctx.reaches(c, VIRUS, false, true)).map(|c| ctx.sweep_worth(c)).sum()
    }

    /// Our Alien least worth keeping.
    fn least<'a>(&self, ctx: &Ctx<'a>) -> Option<&'a CardView> {
        ctx.monsters(ctx.me).into_iter().filter(|c| c.code.is_some_and(|k| alien(ctx, k))).min_by(|a, b| spent(ctx, a).total_cmp(&spent(ctx, b)))
    }

    /// The marked monster most worth an effect of this card.
    fn marked<'a>(&self, ctx: &Ctx<'a>, by: u32, destroys: bool) -> Option<&'a CardView> {
        theirs(ctx).into_iter().filter(|c| c.counters > 0 && ctx.reaches(c, by, true, destroys)).max_by_key(|c| ctx.threat(c))
    }

    /// What a search or a revival should bring.
    fn need(&self, t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        let level4 = ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).in_set(SET_ALIEN) && ctx.view_data(c).level == 4);
        let locks = theirs(&ctx).len() as f64;
        let base = match code {
            OVERLORD if counters(&ctx) >= 2 && up(&ctx, OVERLORD).is_none() => 5200.0,
            DOG => if held(&ctx, DOG) == 0 { 5000.0 } else { 2500.0 },
            PSYCHIC if up(&ctx, PSYCHIC).is_none() => 3000.0 + 600.0 * locks,
            AMMONITE => if level4 { 4800.0 } else { 2600.0 },
            OVERLORD => 2800.0,
            WARRIOR => 3400.0,
            HUNTER => 3000.0,
            MARS => 2200.0,
            _ => 1000.0 + ctx.data(code).attack as f64,
        };
        base - 1500.0 * held(&ctx, code) as f64
    }

    fn price(&self, ctx: &Ctx, card: &CardView) -> f64 {
        // One of theirs goes back to them, or dies with the turn.
        let borrowed = card.code.is_some_and(|c| !alien(ctx, c) && !ctx.data(c).is_extra()) && !ctx.is(card, GANGIEL) && !ctx.is(card, MUUSIKI);
        if borrowed { -500.0 } else { spent(ctx, card) * 1.6 }
    }
}

/// On the turn it comes it has a battle to win: it does not lie down before what else stands there.
fn strikes(t: &Turn, code: u32) -> bool {
    let ctx = t.ctx;
    let attack = ctx.attack_once_up(code);
    ctx.my_turn() && ctx.main1() && ctx.obs.turn > 1 && ctx.attack_locks().is_empty() && attack >= 1000 && ctx.data(code).defense < ctx.opp_best_attack()
        && ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.battle_stat(c) < attack && !ctx.battle_proof(c))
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
            RUINS | BREEDING_DEVICE | INCUBATOR | A_ZONE if at.location == Location::Hand => ctx.face_up_on_field(ctx.me, code),
            // A counter alone, and nothing that wants it.
            CORRUPTION_CELL => {
                let now = counters(&ctx);
                let spends = up(&ctx, GOLGAR).is_some() || ctx.in_hand(OVERLORD) && up(&ctx, OVERLORD).is_none() || ctx.face_up_on_field(ctx.me, RUINS);
                let takes = [TRIANGLE, DETONATOR, BEAM, WARP, CELL_EXPLOSION].iter().any(|k| ctx.in_hand(*k) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, *k)));
                !(now == 1 && spends || now == 0 && takes)
            }
            MASS_HYPNOSIS if hidden => {
                let mut taken: Vec<i32> = theirs(&ctx).into_iter().filter(|c| c.counters > 0 && ctx.targetable(c, true)).map(|c| c.attack).collect();
                taken.sort_unstable_by(|a, b| b.cmp(a));
                taken.truncate(ctx.free_monster_zones(ctx.me).min(3));
                let ours: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
                let all = taken.len() == ctx.monsters(ctx.opp).len();
                let total = ours + taken.iter().sum::<i32>();
                !(before_battle(t) && !taken.is_empty() && (all && total >= ctx.opp_lp() || all && total >= 3500 || taken.len() >= 2))
            }
            WARP => {
                let cheap = self.least(&ctx).map(|c| value(self, &ctx, None, Some(c)));
                match (self.marked(&ctx, WARP, false), cheap) {
                    (Some(prize), Some(price)) => ctx.threat(prize) < price + 700,
                    _ => true,
                }
            }
            CROP_CIRCLES => {
                // Two bodies for one: when both have done their work, for Overlord.
                let levels: u32 = ctx.monsters(ctx.me).iter().map(|c| ctx.view_data(c).level).sum();
                let price: f64 = ctx.monsters(ctx.me).iter().map(|c| spent(&ctx, c)).sum();
                !(levels == 6 && price < 1500.0 && up(&ctx, OVERLORD).is_none() && !ctx.in_hand(OVERLORD))
            }
            // For an Alien that goes in any case.
            SCATTER_BURST => theirs(&ctx).is_empty() || ctx.my_turn() && ctx.obs.chain.is_empty(),
            // A card of the hand and herself for Gol'gar: the Level 4 must be there besides what is thrown away.
            ONE_FOR_ONE => {
                let four = |c: &CardView| c.code.is_some_and(|k| alien(&ctx, k) && ctx.data(k).level == 4);
                let stands = ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && four(c));
                let hand: Vec<&CardView> = ctx.hand().into_iter().filter(|c| ctx.view_data(c).is_monster()).collect();
                let next = t.has(ChoiceKind::NormalSummon) && hand.len() >= 2 && hand.iter().any(|c| four(c));
                ctx.in_hand(AMMONITE) || up(&ctx, AMMONITE).is_some() || ctx.left(AMMONITE) == 0 || !stands && !next
            }
            ORBITAL => t.planning(),
            FOOLISH_BURIAL => !raised(&ctx) && (!ctx.in_hand(AMMONITE) && !ctx.face_up_on_field(ctx.me, RUINS) || ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).in_set(SET_ALIEN) && ctx.view_data(c).level == 4)),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            GOLGAR => 3600,
            OVERLORD => 2500,
            AMMONITE => 1900,
            DOG => 1900,
            WARRIOR => 1900,
            PSYCHIC => 1500,
            RUINS => if ctx.face_up_on_field(ctx.me, RUINS) { 600 } else { 1800 },
            BREEDING_DEVICE => 1000,
            INCUBATOR => 600,
            A_ZONE => 900,
            VIRUS => 2200,
            CORRUPTION_CELL => 500,
            SCATTER_BURST | CROP_CIRCLES | MASS_HYPNOSIS => 700,
            GREY => 900,
            INVADER => 800,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let hostile = theirs(&ctx);
        // Before a counter saves them from it.
        if let Some(i) = t.activate_from(VIRUS, Location::SpellTrapZone) {
            let block = unbeaten(&ctx).is_some_and(|c| c.counters == 0);
            if let Some(price) = self.least(&ctx).filter(|_| before_battle(t) && block && self.purged(&ctx) >= 1500 && ctx.monsters(ctx.me).len() + t.has(ChoiceKind::NormalSummon) as usize >= 2) {
                return t.pick_targeting(i, vec![price.at]);
            }
        }
        for code in [RUINS, BREEDING_DEVICE, INCUBATOR, A_ZONE] {
            if !ctx.face_up_on_field(ctx.me, code) {
                if let Some(i) = t.activate_from(code, Location::Hand) {
                    return t.pick(i);
                }
            }
        }
        if ctx.effects_drained() {
            return None;
        }
        if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && t.view(c).is_some_and(|v| !v.position.face_up && ctx.is(v, GREY))) {
            if !hostile.is_empty() {
                return t.pick(i);
            }
        }
        if !hostile.is_empty() {
            for code in [OVERLORD, GANGIEL] {
                if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                    return t.pick(i);
                }
            }
            if let Some(i) = t.activate(CORRUPTION_CELL) {
                return t.pick(i);
            }
        }
        let gol = |which: u64| t.find_where(|c| c.kind == ChoiceKind::Activate && c.code() == Some(GOLGAR) && c.at().is_some_and(|a| a.location == Location::MonsterZone) && c.description == ((GOLGAR as u64) << 20) + which);
        // What he takes back is played again, and each card is a counter.
        if let Some(i) = gol(0).filter(|_| !hostile.is_empty()) {
            let holds = |code: u32| ctx.monsters(ctx.me).iter().any(|c| c.code.is_some_and(|k| match code {
                BEAM => !alien(&ctx, k),
                GRACEFUL_REVIVAL => ctx.data(k).level <= 2,
                _ => ctx.data(k).attack <= 1000,
            }));
            let spent_card = |c: &&CardView| {
                let code = ctx.canonical(c.code.unwrap_or(0));
                match code {
                    RUINS | INCUBATOR => c.counters == 0,
                    BREEDING_DEVICE | A_ZONE => true,
                    BEAM | LIMIT_REVERSE | GRACEFUL_REVIVAL => !holds(code),
                    _ => false,
                }
            };
            let mut back: Vec<CardRef> = ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up).filter(spent_card).map(|c| c.at).collect();
            back.extend(ctx.spell_traps(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, GOLGAR, true, false)).map(|c| c.at));
            if !back.is_empty() {
                return t.pick_targeting(i, back);
            }
        }
        let block = unbeaten(&ctx);
        if let Some(i) = gol(1) {
            let set = ctx.set_backrow(ctx.opp).into_iter().next();
            let target = block.filter(|c| ctx.reaches(c, GOLGAR, true, true)).or(set.filter(|_| before_battle(t))).or_else(|| {
                ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, GOLGAR, true, true)).max_by_key(|c| ctx.threat(c))
            });
            // Overlord for the same two, unless something has to go.
            let overlord = ctx.in_hand(OVERLORD) && up(&ctx, OVERLORD).is_none() && counters(&ctx) < 4;
            if let Some(target) = target.filter(|_| block.is_some() || !overlord) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(OVERLORD), Some(Location::Hand)) {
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
        if let Some(i) = t.activate_from(RUINS, Location::SpellTrapZone) {
            let fallen = ctx.graveyard(ctx.me).into_iter().filter(|c| c.code.is_some_and(|k| alien(&ctx, k))).filter(|c| !ctx.is(c, OVERLORD) || up(&ctx, OVERLORD).is_none());
            let best = fallen.max_by_key(|c| ctx.view_data(c).attack + if ctx.is(c, OVERLORD) { 800 } else { 0 });
            if let Some(best) = best.filter(|c| ctx.view_data(c).attack >= 1500) {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        if let Some(i) = t.activate_from(TELEPATH, Location::MonsterZone) {
            let target = ctx.spell_traps(ctx.opp).into_iter().filter(|c| ctx.reaches(c, TELEPATH, true, true)).max_by_key(|c| ctx.threat(c));
            if let Some(target) = target {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        // The marked monster changes sides, or falls and an Alien comes in its place.
        if before_battle(t) {
            for code in [BEAM, WARP] {
                if let (Some(i), Some(prize)) = (t.activate(code), self.marked(&ctx, code, false)) {
                    if ctx.threat(prize) >= 1700 && ctx.free_monster_zones(ctx.me) > 0 {
                        let mut intent = vec![prize.at];
                        if code == WARP {
                            intent.extend(self.least(&ctx).map(|c| c.at));
                        }
                        return t.pick_targeting(i, intent);
                    }
                }
            }
            if let Some(i) = t.activate(MASS_HYPNOSIS) {
                return t.pick(i);
            }
        }
        if let (Some(i), Some(prize)) = (t.activate(TRIANGLE), self.marked(&ctx, TRIANGLE, true)) {
            let tuner = up(&ctx, AMMONITE).is_some() || ctx.in_hand(AMMONITE) && t.has(ChoiceKind::NormalSummon);
            if ctx.threat(prize) >= 1500 || tuner || ctx.monsters(ctx.opp).len() == 1 && before_battle(t) {
                return t.pick_targeting(i, vec![prize.at]);
            }
        }
        if let (Some(i), Some(prize)) = (t.activate(DETONATOR), block.filter(|c| c.counters > 0 && ctx.reaches(c, DETONATOR, true, true))) {
            if ctx.my_lp() > 1000 && before_battle(t) && ctx.threat(prize) >= 1700 {
                return t.pick_targeting(i, vec![prize.at]);
            }
        }
        if ctx.opp_lp() <= 1000 && ctx.my_lp() > 1000 {
            if let Some(i) = t.activate(DETONATOR) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(OFFERING) {
            if let Some((gain, targets)) = offering(&ctx, None) {
                if gain >= if block.is_some_and(|c| targets.contains(&c.at)) { 2200 } else { 3200 } {
                    return t.pick_targeting(i, targets);
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let face_up = choice.kind == ChoiceKind::NormalSummon;
        if !alien(&ctx, code) && !matches!(code, GANGIEL | MUUSIKI | INVADER) {
            return None;
        }
        let hostile = theirs(&ctx);
        let works = !ctx.effects_drained();
        let dogs = held(&ctx, DOG).saturating_sub((code == DOG) as usize).min(ctx.free_monster_zones(ctx.me).saturating_sub(1));
        // With Dog come two counters, and with them the monster is weaker as it is fought.
        let weakened = weakens(&ctx) || matches!(code, WARRIOR | KID | TELEPATH | GREY);
        let marks = if dogs > 0 { 600 } else { 0 };
        let win = |a: &CardView, target: &CardView| {
            let less = if weakened && hostile.len() == 1 && target.position.face_up { marks } else { 0 };
            let target = CardView { attack: target.attack - less, defense: target.defense - less, ..target.clone() };
            wins(&ctx, a, &target, weakened)
        };
        let body = |falls: f64| stands_by(t, code, face_up, 0, falls, &win);
        let tribute = |need: usize| {
            let mut prices: Vec<f64> = ctx.monsters(ctx.me).into_iter().map(|c| self.price(&ctx, c)).collect();
            prices.sort_by(f64::total_cmp);
            (prices.len() >= need).then(|| prices.iter().take(need).sum::<f64>())
        };
        let dog = if face_up { 1700.0 * dogs as f64 } else { 0.0 };
        Some(match code {
            OVERLORD | MOTHER => {
                let twice = code == OVERLORD && up(&ctx, OVERLORD).is_some();
                let soon = code == OVERLORD && counters(&ctx) >= 2;
                tribute(1).filter(|_| face_up && !twice && !soon).map(|cost| body(0.0) + 500.0 - cost).filter(|w| *w >= 1300.0)
            }
            GANGIEL => {
                let owned = ctx.monsters(ctx.me).iter().any(|c| self.price(&ctx, c) < 0.0);
                tribute(if owned { 1 } else { 2 }).filter(|_| face_up).map(|cost| body(0.0) + 700.0 - cost).filter(|w| *w >= 1300.0)
            }
            MUUSIKI => tribute(1).filter(|_| !face_up).map(|cost| 2600.0 + if ctx.opp_best_attack() < 2000 { 400.0 } else { -400.0 } - cost).filter(|w| *w >= 1500.0),
            // With another Alien he comes for nothing: alone he waits, unless nothing else stands before them.
            DOG => {
                let others = t.choices().any(|(_, c)| c.kind == ChoiceKind::NormalSummon && c.code().map(|c| ctx.canonical(c)).is_some_and(|c| c != DOG && alien(&ctx, c) && ctx.data(c).tributes() == 0));
                if others {
                    None
                } else if dogs > 0 {
                    face_up.then(|| body(0.0) + dog)
                } else {
                    let bare = ctx.monsters(ctx.me).is_empty();
                    bare.then(|| body(0.0) - 300.0)
                }
            }
            AMMONITE => {
                let level4 = ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).in_set(SET_ALIEN) && ctx.view_data(c).level == 4);
                let bare = ctx.monsters(ctx.me).is_empty() && !t.choices().any(|(_, c)| c.kind == ChoiceKind::NormalSummon && c.code().map(|c| ctx.canonical(c)) != Some(AMMONITE));
                if face_up { (level4 && works || dogs > 0).then(|| 900.0 + dog + if level4 { 800.0 } else { 0.0 }) } else { bare.then_some(300.0) }
            }
            GREY => Some(if face_up { if dogs > 0 { 800.0 + dog } else { 0.0 } } else { stands_by(t, code, false, 0, 700.0, &win) + 300.0 }),
            // What they have must be marked, or be by the Dog who comes with her.
            PSYCHIC => {
                let bare = hostile.iter().filter(|c| c.counters == 0).count();
                let locked = !hostile.is_empty() && bare <= 2 * dogs;
                if face_up { (locked && works).then(|| 2600.0 + dog + 300.0 * hostile.len() as f64) } else { None }
            }
            MARS => {
                let marked = hostile.iter().filter(|c| c.counters > 0).count();
                Some(if face_up { if marked > 0 && works { 1500.0 + dog } else { dog + 200.0 } } else { stands_by(t, code, false, 0, 0.0, &win) - 300.0 })
            }
            INVADER => {
                // The damage is taken in full, and the attacker is ours.
                let threat = ctx.opp_best_attack();
                Some(if face_up { (threat >= 1900 && ctx.my_lp() > ctx.opp_attack_potential() + 200 && works).then_some(2300.0)? } else { 200.0 })
            }
            INFILTRATOR => Some(if face_up { 1100.0 + dog + if ctx.monsters(ctx.opp).is_empty() { 0.0 } else { 300.0 } } else { 400.0 }),
            HUNTER => {
                let marked = hostile.iter().filter(|c| c.counters > 0).count() as f64;
                Some(body(0.0) + dog + if face_up { 300.0 * marked } else { 0.0 })
            }
            // Summoned once more, he takes the best marked monster for as long as he stands.
            HYPNO if choice.at().is_some_and(|a| a.location == Location::MonsterZone) => {
                let prize = self.marked(&ctx, HYPNO, false).map_or(0, |c| ctx.threat(c));
                if works && prize >= 1500 { Some(2500.0 + prize as f64) } else if works { Some(150.0) } else { None }
            }
            WARRIOR | KID | TELEPATH | HYPNO | SHOCKTROOPER => {
                let bonus = match code {
                    WARRIOR => 300.0,
                    TELEPATH if works && !ctx.spell_traps(ctx.opp).is_empty() && (counters(&ctx) > 0 || dogs > 0) => 700.0,
                    KID => 100.0,
                    _ => 0.0,
                };
                Some(body(if code == WARRIOR { 400.0 } else { 0.0 }) + dog + if face_up { bonus } else { 0.0 })
            }
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        (t.ctx.canonical(choice.code()?) == OVERLORD).then_some(true)
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let here: Vec<Body> = bodies(t).into_iter().filter(|b| b.by.is_none()).collect();
        let worth = |c: u32| if c == code { self.worth(&ctx, c) } else { -90_000.0 };
        let fits = |code: u32, tuner: u32, others: &[u32]| if code == GOLGAR { tuner == AMMONITE && others.iter().all(|c| alien(&ctx, *c)) } else { asks(&ctx, code, tuner, others) };
        let found = tuned(&ctx, &here, &worth, &fits)?;
        Some((found.gain >= 700.0 && !attack_first(t, code, &found.of)).then_some(found.gain + 3000.0))
    }

    /// Monster Reborn waits for a body that is worth it.
    fn saves_reborn(&self) -> bool {
        true
    }

    fn brings(&self, _: &Ctx, code: u32) -> bool {
        matches!(code, AMMONITE | DOG | OVERLORD)
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let less = target.counters > 0 && weakens(ctx) || ctx.face_up_on_field(ctx.me, A_ZONE);
        if !less || !target.position.face_up || !attacker.code.is_some_and(|c| alien(ctx, c)) {
            return None;
        }
        Some(tactics::default_outcome(ctx, attacker, &met(ctx, target, weakens(ctx)), 0))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let attack = ctx.incoming_attack();
        let hurts = attack.is_some_and(|(a, target)| ctx.attack_hurts(a, target));
        let lost = attack.and_then(|(a, target)| target.filter(|x| ctx.attack_hurts(a, Some(x)))).map(|c| c.at).or_else(|| aimed(&ctx));
        Some(match code {
            DOG | AMMONITE | WARRIOR | GREY | KID | MOTHER | MUUSIKI => Response::new(120.0),
            GOLGAR | OVERLORD | TELEPATH | HYPNO | GANGIEL if ctx.my_turn() && ctx.obs.chain.is_empty() => Response::no(),
            RUINS => Response::no(),
            VIRUS => {
                let purged = self.purged(&ctx);
                let price = lost.filter(|at| ctx.card(*at).is_some_and(|c| c.code.is_some_and(|k| alien(&ctx, k)))).or_else(|| self.least(&ctx).map(|c| c.at));
                let ends = ctx.phase() == Some(Phase::End) && !ctx.my_turn();
                match price {
                    Some(price) if !ctx.my_turn() && purged >= 1500 && (hurts || ends && purged >= 2300 || ctx.phase() == Some(Phase::BattleStart) && purged >= 2300) => Response::targeting(88.0, vec![price]),
                    _ => Response::no(),
                }
            }
            CELL_EXPLOSION => Response::new(92.0),
            DETONATOR => {
                let attacker = attack.map(|(a, _)| a).filter(|a| hurts && a.counters > 0 && ctx.reaches(a, DETONATOR, true, true));
                match attacker {
                    Some(a) if ctx.my_lp() > 1000 && ctx.threat(a) >= 1500 => Response::targeting(66.0, vec![a.at]),
                    _ => Response::no(),
                }
            }
            BEAM if !ctx.my_turn() => match attack.map(|(a, _)| a).filter(|a| hurts && a.counters > 0 && ctx.targetable(a, true)) {
                Some(a) if ctx.free_monster_zones(ctx.me) > 0 => Response::targeting(80.0, vec![a.at]),
                _ => Response::no(),
            },
            TRIANGLE if !ctx.my_turn() => match attack.map(|(a, _)| a).filter(|a| hurts && a.counters > 0 && ctx.reaches(a, TRIANGLE, true, true)) {
                Some(a) if ctx.threat(a) >= 1900 => Response::targeting(60.0, vec![a.at]),
                _ => Response::no(),
            },
            OFFERING => match lost.and_then(|at| offering(&ctx, Some(at))).filter(|(gain, _)| *gain >= 1500).or_else(|| offering(&ctx, None).filter(|(gain, _)| *gain >= 3000)) {
                Some((_, targets)) => Response::targeting(75.0, targets),
                _ => Response::no(),
            },
            ORBITAL => {
                let prey = ctx.spell_traps(ctx.opp).into_iter().filter(|c| ctx.reaches(c, ORBITAL, true, true)).max_by_key(|c| ctx.threat(c));
                match (lost.filter(|at| ctx.card(*at).is_some_and(|c| c.code.is_some_and(|k| alien(&ctx, k)))), prey) {
                    (Some(at), Some(prey)) => Response::targeting(57.0, vec![at, prey.at]),
                    _ => Response::no(),
                }
            }
            // One that goes makes room for another of its Level.
            CROP_CIRCLES => match lost.filter(|at| ctx.card(*at).is_some_and(|c| matches!(ctx.view_data(c).level, 3 | 4 | 6))) {
                Some(at) => Response::targeting(62.0, vec![at]),
                None => Response::no(),
            },
            SCATTER_BURST => match lost.filter(|at| ctx.card(*at).is_some_and(|c| c.code.is_some_and(|k| alien(&ctx, k)) && ctx.view_data(c).level >= 3)) {
                Some(at) if !theirs(&ctx).is_empty() => Response::targeting(58.0, vec![at]),
                _ => Response::no(),
            },
            WARP if !ctx.my_turn() => match (attack.map(|(a, _)| a).filter(|a| hurts && a.counters > 0 && ctx.targetable(a, true) && ctx.threat(a) >= 1900), self.least(&ctx)) {
                (Some(a), Some(least)) => Response::targeting(64.0, vec![a.at, least.at]),
                _ => Response::no(),
            },
            GRACEFUL_REVIVAL if !ctx.my_turn() => staples::before_it_goes(&ctx, code, at).unwrap_or_else(Response::no),
            MASS_HYPNOSIS | WARP => Response::no(),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let view = ctx.card(member.at);
        let place = member.at.location;
        if member.at.controller != ctx.me {
            // Where the counters go: on what we then beat, take or lock.
            let counts = matches!(source, Some(DOG | GOLGAR | BREEDING_DEVICE | CORRUPTION_CELL | GREY | GANGIEL | SCATTER_BURST | WARRIOR)) && matches!(t.decision.hint, Hint::Other(_) | Hint::FaceUp | Hint::Target | Hint::None);
            let card = view.filter(|_| counts)?;
            let bare = card.counters == 0;
            let locks = up(&ctx, PSYCHIC).is_some() || up(&ctx, MARS).is_some() || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, CELL_EXPLOSION));
            let best = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).max().unwrap_or(0);
            let short = ctx.battle_stat(card) - best;
            let tips = weakens(&ctx) && (0..600).contains(&(short - 300 * card.counters as i32));
            return Some(ctx.threat(card) as f64 + if bare { if locks { 4000.0 } else { 300.0 } } else { 0.0 } + if tips { 1500.0 } else { 0.0 });
        }
        let code = ctx.canonical(member.code?);
        match t.decision.hint {
            Hint::SynchroMaterial => {
                let view = view?;
                Some(3000.0 - spent(&ctx, view) - if code == GOLGAR { 5000.0 } else { 0.0 })
            }
            Hint::Tribute | Hint::Release => Some(1000.0 - self.price(&ctx, view?)),
            Hint::ToGraveyard if place == Location::Deck => Some(match code {
                AMMONITE if raised(&ctx) => 6000.0,
                WARRIOR => 5000.0,
                _ if ctx.data(code).level == 4 && alien(&ctx, code) => 4000.0,
                _ => 0.0,
            }),
            Hint::Discard | Hint::ToGraveyard if place == Location::Hand => {
                let level4 = ctx.data(code).level == 4 && alien(&ctx, code);
                let first = !ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).in_set(SET_ALIEN) && ctx.view_data(c).level == 4);
                Some(-(value(self, &ctx, Some(code), None) as f64) + if level4 && first { 1500.0 } else { 0.0 })
            }
            Hint::AddToHand => Some(self.need(t, code)),
            Hint::SpecialSummon if source == Some(AMMONITE) => Some(ctx.data(code).attack as f64 + if ctx.data(code).level == 4 { 2000.0 } else { 0.0 }),
            Hint::SpecialSummon if source == Some(ONE_FOR_ONE) => Some(match code {
                AMMONITE => 5000.0,
                PSYCHIC if !theirs(&ctx).is_empty() && theirs(&ctx).iter().all(|c| c.counters > 0) => 6000.0,
                _ => 1000.0,
            }),
            Hint::SpecialSummon if place == Location::Deck => Some(ctx.data(code).attack as f64 + if code == HUNTER && theirs(&ctx).iter().any(|c| c.counters > 0) { 200.0 } else { 0.0 }),
            Hint::ReturnToHand if source == Some(GOLGAR) => Some(-3000.0),
            _ if source == Some(GOLGAR) && matches!(t.decision.hint, Hint::Other(_)) => Some(-3000.0),
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let subject = t.decision.subject.map(|c| t.ctx.canonical(c))?;
        matches!(subject, DOG | AMMONITE | MUUSIKI | TRIANGLE | MOTHER).then_some(true)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let attacks = before_battle(t);
        match ctx.canonical(code) {
            DOG if attacks => {
                let prey = ctx.monsters(ctx.opp).is_empty() || ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) < 1500 + if weakens(&ctx) { 600 } else { 0 });
                Some(if prey { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE })
            }
            AMMONITE => Some(Position::FACE_UP_DEFENSE),
            _ if strikes(t, code) => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }
}
