//! Instant Fusion: a Fusion Monster for 1000 Life Points that cannot attack
//! and falls the same evening, so it is only called for what takes it at
//! once.
//!
//! [`Pilot::plan`] counts the Synchro Summon of a turn before its pieces are
//! spent: what stands there, the Normal Summon with what it brings along,
//! the Fusion and Plaguespreader Zombie. The Tuner is Summoned first and
//! Instant Fusion comes last, when nothing can go wrong any more
//! ([`Pilot::instant`]). Without a Synchro Summon the Fusion is a Monarch's
//! Tribute, the monster that Creature Swap gives away, or Reaper on the
//! Nightmare, whom Book of Life or Mezuki raise for good. What Autonomous
//! Action Unit takes attacks first and is the Tribute afterwards; Enemy
//! Controller takes their best monster for the Fusion, and Soul Exchange
//! Tributes it ([`king`] weighs what the Monarch then still finds).
//!
//! Underneath lie the hand-made pilots of the Monarchs, the Zombies and the
//! Spellcasters, each only in the lists that play its cards ([`Under`]).
//!
//! The Synchro Summon is weighed by what it does on this field
//! ([`synchro_value`]).
use ygo_policies::agent::{Outcome, Response, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::{monarch::Monarch, spellcaster::Spellcaster, zombie::Zombie};
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::Strategy;
use crate::common::battle::before_battle;
use crate::common::copies::{count, plays};
use crate::common::magical_dimension::{dimension, dimension_answers};
use crate::common::naturia::denies;
use crate::common::synchro::{best_synchro, bodies, body_cost, synchro_value, Body, Synchro};

pub const PLAGUESPREADER: u32 = 33420078;

pub const NATURIA_BEAST: u32 = 33198837;
pub const NATURIA_BARKION: u32 = 2956282;
pub const TEMPEST_MAGICIAN: u32 = 63101919;
pub const ARCANITE: u32 = 31924889;
pub const NATURIA_EXTERIO: u32 = 99916754;

const INSTANT_FUSION: u32 = 1845204;
const MIRACLE_SYNCHRO: u32 = 36484016;
const SPELL_ECONOMICS: u32 = 4259068;
const ACTION_UNIT: u32 = 71453557;
const CREATURE_SWAP: u32 = 31036355;
const BOOK_OF_LIFE: u32 = 2204140;
const PLASMA_ZONE: u32 = 18161786;
const SPIRIT_BARRIER: u32 = 53239672;
const MAGICAL_DIMENSION: u32 = 28553439;
const MAGICIANS_CIRCLE: u32 = 50755;
const FOOLISH_BURIAL: u32 = 81439173;
const REINFORCE_TRUTH: u32 = 10118318;
const REINFORCEMENT: u32 = 32807846;
const CAIUS: u32 = 9748752;
const RAIZA: u32 = 73125233;
const MOBIUS: u32 = 4929256;
const ZABORG: u32 = 51945556;
const CANNON_SOLDIER: u32 = 11384280;
const BATTLE_FADER: u32 = 19665973;
const DANDYLION: u32 = 15341821;
const SANGAN: u32 = 26202165;
const GORZ: u32 = 44330098;
const TOMATO: u32 = 83011277;
const DARK_HEX: u32 = 52101615;
const SPIRIT_REAPER: u32 = 23205979;
const NIGHTMARE_REAPER: u32 = 85684223;
const MEZUKI: u32 = 92826944;
const ZOMBIE_MASTER: u32 = 17259470;
const GOBLIN_ZOMBIE: u32 = 63665875;
const PYRAMID_TURTLE: u32 = 77044671;
const DON_ZALOOG: u32 = 76922029;
const FUSIONIST: u32 = 15839054;
const JUNK_SYNCHRON: u32 = 63977008;
const NIGHTS_END: u32 = 36107810;
const APPRENTICE: u32 = 9156135;
const VINDICTIVE: u32 = 45141844;
const CRYSTAL_SEER: u32 = 82099401;
const GEMINI_ELF: u32 = 69140098;
const VALKYRIA: u32 = 80304126;
const VEILER: u32 = 97268402;
const SUPREME_ARCANITE: u32 = 21113684;
const CAPTAIN: u32 = 2460565;
const AIRBELLUM: u32 = 90508760;
const TUNE_WARRIOR: u32 = 74093656;
const ATTACK_GAINER: u32 = 31175914;
const ELEPHUN: u32 = 88845345;
const MOMONGA: u32 = 22567609;
const GIGANTES: u32 = 47606319;
const EXILED_FORCE: u32 = 74131780;
const CONTROLLER: u32 = 98045062;
const SOUL_EXCHANGE: u32 = 68005187;

/// How a monster still comes for a Synchro Summon this turn.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Step {
    /// The Normal Summon.
    Summon(u32),
    /// Beside the Summoned one: Marauding Captain's, Junk Synchron's.
    Beside(u32),
    Instant(u32),
    /// Plaguespreader Zombie out of the Graveyard.
    Plague,
}

#[derive(Clone, Debug)]
struct Plan {
    steps: Vec<Step>,
    synchro: Synchro,
}

/// What Instant Fusion is for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Use {
    Material(u32),
    Tribute(u32),
    Swap(u32),
    /// The price of Enemy Controller, who brings a monster of theirs over.
    Control(u32),
    /// Reaper on the Nightmare, whom the Graveyard gives back.
    Bury,
}

impl Use {
    fn code(self) -> u32 {
        match self {
            Use::Material(code) | Use::Tribute(code) | Use::Swap(code) | Use::Control(code) => code,
            Use::Bury => NIGHTMARE_REAPER,
        }
    }
}

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

fn monarch(code: u32) -> bool {
    matches!(code, CAIUS | RAIZA | MOBIUS | ZABORG)
}

/// Will this Life Points' price be paid?
fn affords(ctx: &Ctx, price: i32) -> bool {
    up(ctx, SPELL_ECONOMICS) || ctx.my_lp() > price + 500
}

/// The Fusion Monsters Instant Fusion can bring.
fn small_fusions(ctx: &Ctx) -> Vec<u32> {
    let mut all: Vec<u32> = ctx.pile(ctx.me, Location::Extra).iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).filter(|c| ctx.data(*c).is(types::FUSION) && ctx.data(*c).level <= 5).collect();
    all.sort_unstable();
    all.dedup();
    all
}

/// A monster of this turn only: it cannot attack and falls by itself.
fn passing(ctx: &Ctx, card: &CardView) -> bool {
    let data = ctx.view_data(card);
    data.is(types::FUSION) && data.level <= 5 && !ctx.can_attack(card) && !ctx.is(card, NIGHTMARE_REAPER)
}

/// What a Monarch does here once this monster of theirs is gone too, in ATK:
/// `None` where his effect could only hit our own.
fn king(ctx: &Ctx, code: u32, gone: Option<CardRef>) -> Option<f64> {
    let monsters: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| Some(c.at) != gone).collect();
    let row = ctx.spell_traps(ctx.opp);
    let best = |cards: &[&CardView]| cards.iter().map(|c| ctx.threat(c)).max().unwrap_or(0) as f64;
    let all: Vec<&CardView> = monsters.iter().chain(row.iter()).copied().collect();
    match code {
        CAIUS => (!all.is_empty()).then(|| 2600.0 + 0.8 * best(&all)),
        RAIZA => (!all.is_empty()).then(|| 2500.0 + 0.7 * best(&all)),
        ZABORG => (!monsters.is_empty()).then(|| 2500.0 + 0.75 * best(&monsters)),
        MOBIUS => Some(2400.0 + 700.0 * row.len().min(2) as f64),
        _ => None,
    }
}

/// The best of the Monarchs in the hand.
fn best_king(ctx: &Ctx, gone: Option<CardRef>) -> Option<f64> {
    if ctx.obs.summon_used {
        return None;
    }
    ctx.hand().iter().filter_map(|c| c.code).filter_map(|c| king(ctx, ctx.canonical(c), gone)).max_by(f64::total_cmp)
}

/// The monster of theirs that Enemy Controller brings over: it attacks for
/// us, and is then a Monarch's Tribute instead of ours.
fn stolen(ctx: &Ctx) -> Option<CardRef> {
    let best = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, CONTROLLER, true, false)).max_by_key(|c| ctx.threat(c).max(c.attack))?;
    (ctx.threat(best) >= 1600 && best_king(ctx, Some(best.at)).is_some()).then_some(best.at)
}

/// A monster out of their Graveyard, by Autonomous Action Unit, or off their
/// field, by Enemy Controller.
fn taken(ctx: &Ctx, card: &CardView) -> bool {
    (up(ctx, ACTION_UNIT) || plays(ctx, CONTROLLER) && !card.code.map_or(false, |c| plays(ctx, ctx.canonical(c))))
        && card.code.map_or(false, |c| !matches!(ctx.canonical(c), CAIUS | RAIZA | MOBIUS | ZABORG | CANNON_SOLDIER | BATTLE_FADER | DANDYLION | SANGAN | GORZ | TOMATO))
        && !ctx.view_data(card).is(types::TOKEN)
        && !passing(ctx, card)
}

#[derive(Clone, Default)]
pub struct Pilot {
    plan: Option<Plan>,
    instant: Option<Use>,
    /// Enemy Controller is played for its second effect.
    controls: bool,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![
        Box::<Pilot>::default(),
        Box::new(Under(CAIUS, Monarch)),
        Box::new(Under(ZOMBIE_MASTER, Zombie)),
        Box::new(Under(GEMINI_ELF, Spellcaster::default())),
    ]))
}

/// Its ATK on the field, with Mystic Plasma Zone up or in the hand.
fn lifted(ctx: &Ctx, code: u32) -> i32 {
    let data = ctx.data(code);
    let zone = up(ctx, PLASMA_ZONE) || ctx.in_hand(PLASMA_ZONE);
    data.attack + if zone && data.attribute & attributes::DARK != 0 { 500 } else { 0 }
}

/// Summoned now, it attacks into an open field or beats what stands there.
fn strikes(ctx: &Ctx, code: u32) -> bool {
    let theirs = ctx.monsters(ctx.opp);
    let attack = lifted(ctx, code);
    theirs.is_empty() || attack > ctx.opp_best_attack() && theirs.iter().any(|c| ctx.battle_stat(c) < attack)
}

/// The hand-made pilot of an archetype under this one, in the lists that play
/// its card.
#[derive(Clone)]
pub struct Under<S>(pub u32, pub S);

impl<S: Strategy> Under<S> {
    fn here(&self, ctx: &Ctx) -> bool {
        plays(ctx, self.0)
    }
}

impl<S: Strategy> Strategy for Under<S> {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        self.here(&t.ctx) && self.1.leaves(t, choice)
    }
    fn times(&self, t: &Turn, choice: &Choice) -> bool {
        self.here(&t.ctx) && self.1.times(t, choice)
    }
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        if self.here(ctx) { self.1.value(ctx, code) } else { None }
    }
    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        if self.here(&t.ctx) { self.1.main_phase(t) } else { None }
    }
    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        if self.here(&t.ctx) { self.1.main_phase_late(t) } else { None }
    }
    fn allow_staple(&self, t: &Turn, code: u32) -> bool {
        !self.here(&t.ctx) || self.1.allow_staple(t, code)
    }
    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        if self.here(&t.ctx) { self.1.summon_score(t, choice) } else { None }
    }
    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        if self.here(&t.ctx) { self.1.special_summon(t, choice) } else { None }
    }
    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        if self.here(&t.ctx) { self.1.extra_summon_score(t, choice) } else { None }
    }
    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        !self.here(&t.ctx) || self.1.allow_reposition(t, card)
    }
    fn wants_battle(&self, t: &Turn) -> Option<bool> {
        if self.here(&t.ctx) { self.1.wants_battle(t) } else { None }
    }
    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        if self.here(&t.ctx) { self.1.battle(t) } else { None }
    }
    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        if self.here(ctx) { self.1.attack_outcome(ctx, attacker, target) } else { None }
    }
    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        if self.here(&t.ctx) { self.1.chain(t, index) } else { None }
    }
    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        if self.here(&t.ctx) { self.1.select(t, member) } else { None }
    }
    fn yes_no(&self, t: &Turn) -> Option<bool> {
        if self.here(&t.ctx) { self.1.yes_no(t) } else { None }
    }
    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        if self.here(&t.ctx) { self.1.position(t, code) } else { None }
    }
    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        if self.here(&t.ctx) { self.1.set_spell_trap(t, code) } else { None }
    }
    fn option(&self, t: &Turn) -> Option<usize> {
        if self.here(&t.ctx) { self.1.option(t) } else { None }
    }
}

impl Pilot {
    /// The best Synchro Summon of this turn and the steps to it: whatever
    /// stands there with the Normal Summon, the Fusion of Instant Fusion and
    /// Plaguespreader Zombie.
    fn plan(ctx: &Ctx) -> Option<Plan> {
        let held: Vec<u32> = ctx.hand_codes().into_iter().map(|c| ctx.canonical(c)).collect();
        let mut summons: Vec<Vec<Step>> = vec![Vec::new()];
        if !ctx.obs.summon_used {
            let mut codes = held.clone();
            codes.sort_unstable();
            codes.dedup();
            for &code in codes.iter().filter(|c| ctx.data(**c).is_monster() && ctx.data(**c).tributes() == 0 && **c != GIGANTES) {
                summons.push(vec![Step::Summon(code)]);
                match code {
                    CAPTAIN => {
                        for &other in codes.iter().filter(|c| ctx.data(**c).is_monster() && ctx.data(**c).level <= 4 && (**c != CAPTAIN || held.iter().filter(|h| **h == CAPTAIN).count() > 1) && **c != GIGANTES) {
                            summons.push(vec![Step::Summon(code), Step::Beside(other)]);
                        }
                    }
                    JUNK_SYNCHRON => {
                        let mut back: Vec<u32> = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 2 && !ctx.view_data(c).is_tuner()).filter_map(|c| c.code).map(|c| ctx.canonical(c)).collect();
                        back.sort_unstable();
                        back.dedup();
                        summons.extend(back.into_iter().map(|other| vec![Step::Summon(code), Step::Beside(other)]));
                    }
                    _ => {}
                }
            }
        }
        let mut fusions: Vec<Option<u32>> = vec![None];
        if ctx.in_hand(INSTANT_FUSION) && affords(ctx, 1000) {
            fusions.extend(small_fusions(ctx).into_iter().map(Some));
        }
        let plague = count(ctx, Location::Graveyard, PLAGUESPREADER) > 0 && ctx.hand_size(ctx.me) >= 2;
        let standing = bodies(ctx);
        let mut best: Option<Plan> = None;
        let mut best_worth = 0.0;
        for summon in &summons {
            for fusion in &fusions {
                for dead in [false, true] {
                    if dead && !plague {
                        continue;
                    }
                    let mut steps = summon.clone();
                    if dead {
                        steps.push(Step::Plague);
                    }
                    steps.extend(fusion.map(Step::Instant));
                    if steps.len() > ctx.free_monster_zones(ctx.me) {
                        continue;
                    }
                    let mut pool = standing.clone();
                    pool.extend(steps.iter().map(|step| match *step {
                        Step::Summon(code) => Body::new(ctx, code, 250.0 + 0.2 * ctx.data(code).attack as f64),
                        Step::Beside(code) => Body::new(ctx, code, if summon[0] == Step::Summon(JUNK_SYNCHRON) { 0.0 } else { 250.0 + 0.2 * ctx.data(code).attack as f64 }),
                        // A card and 1000 Life Points.
                        Step::Instant(code) => Body::new(ctx, code, if up(ctx, SPELL_ECONOMICS) { 400.0 } else if ctx.my_lp() <= 3000 { 1000.0 } else { 700.0 }),
                        Step::Plague => Body::new(ctx, PLAGUESPREADER, 500.0),
                    }));
                    let ask = |chosen: &[Body]| chosen.iter().filter(|b| b.at.is_none()).count() == steps.len();
                    let value = |code: u32, used: &[Body]| {
                        // He brings a Fusion Spell along.
                        let fetches = used.iter().any(|b| b.code == FUSIONIST) && [INSTANT_FUSION, MIRACLE_SYNCHRO].iter().any(|c| count(ctx, Location::Deck, *c) > 0 || ctx.deck_size(ctx.me) > 15);
                        Some(synchro_value(ctx, code, used) + if fetches { 500.0 } else { 0.0 } + if used.iter().any(|b| b.code == ATTACK_GAINER) && !ctx.monsters(ctx.opp).is_empty() { 250.0 } else { 0.0 })
                    };
                    if let Some(synchro) = best_synchro(ctx, &pool, &ask, &value) {
                        if synchro.worth > 800.0 && synchro.worth > best_worth {
                            best_worth = synchro.worth;
                            best = Some(Plan { steps, synchro });
                        }
                    }
                }
            }
        }
        best
    }

    /// What Instant Fusion does now, if anything.
    fn instant(ctx: &Ctx, plan: Option<&Plan>) -> Option<Use> {
        if !affords(ctx, 1000) {
            return None;
        }
        if let Some(plan) = plan {
            // The last to come: whatever stops the others leaves it held.
            if let [Step::Instant(code)] = plan.steps[..] {
                return Some(Use::Material(code));
            }
            if plan.steps.iter().any(|s| matches!(s, Step::Instant(_))) {
                return None;
            }
        }
        let fusions = small_fusions(ctx);
        let weakest = fusions.iter().copied().filter(|c| *c != NIGHTMARE_REAPER).min_by_key(|c| ctx.data(*c).attack);
        let theirs = ctx.monsters(ctx.opp);
        let ours = ctx.monsters(ctx.me);
        if let Some(code) = weakest {
            // Their only monster for one that falls tonight.
            if ctx.in_hand(CREATURE_SWAP) && !theirs.is_empty() && theirs.iter().all(|c| ctx.threat(c) >= 1700) && theirs.len() <= 2 {
                return Some(Use::Swap(code));
            }
            let cheap = ours.iter().any(|c| c.attack < 800 || passing(ctx, c) || taken(ctx, c) && !ctx.can_attack(c));
            let cards = theirs.len() + ctx.spell_traps(ctx.opp).len();
            let king = !ctx.obs.summon_used
                && !cheap
                && ctx.hand().iter().filter_map(|c| c.code).any(|c| match ctx.canonical(c) {
                    CAIUS | RAIZA => cards > 0,
                    MOBIUS => !ctx.spell_traps(ctx.opp).is_empty(),
                    ZABORG => !theirs.is_empty(),
                    _ => false,
                });
            // Their best monster is the Tribute, and the Fusion its price.
            let prize = ctx.in_hand(CONTROLLER) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, CONTROLLER) && !c.position.face_up);
            if prize && stolen(ctx).is_some() && !ours.iter().any(|c| passing(ctx, c)) && ctx.free_monster_zones(ctx.me) > 1 {
                return Some(Use::Control(code));
            }
            // One we took attacks first and is the Tribute then.
            let waits = ctx.main1() && ours.iter().any(|c| taken(ctx, c) && ctx.can_attack(c));
            if king && !waits {
                return Some(Use::Tribute(code));
            }
        }
        let raised = ctx.in_hand(BOOK_OF_LIFE) && ctx.graveyard(ctx.opp).iter().any(|c| ctx.view_data(c).is_monster()) || count(ctx, Location::Graveyard, MEZUKI) > 0;
        if fusions.contains(&NIGHTMARE_REAPER) && raised && !up(ctx, NIGHTMARE_REAPER) && count(ctx, Location::Graveyard, NIGHTMARE_REAPER) == 0 {
            return Some(Use::Bury);
        }
        None
    }

    /// Dark Hex-Sealed and Spirit Reaper together.
    fn seals(ctx: &Ctx, more: Option<u32>) -> bool {
        let here = |code: u32| count(ctx, Location::MonsterZone, code) > 0 || more == Some(code);
        here(DARK_HEX) && here(SPIRIT_REAPER) && !up(ctx, NIGHTMARE_REAPER) && count(ctx, Location::Extra, NIGHTMARE_REAPER) > 0
    }

    /// The monster of ours that Book of Life or Mezuki raises.
    fn raises(ctx: &Ctx, code: u32) -> f64 {
        match code {
            NIGHTMARE_REAPER => if up(ctx, NIGHTMARE_REAPER) { 1000.0 } else { 5000.0 },
            _ => ctx.data(code).attack as f64,
        }
    }

    fn raise(ctx: &Ctx, least: f64) -> Option<CardRef> {
        // He is worth waiting for.
        let waits = count(ctx, Location::Graveyard, NIGHTMARE_REAPER) == 0 && count(ctx, Location::Extra, NIGHTMARE_REAPER) > 0 && ctx.in_hand(INSTANT_FUSION) && affords(ctx, 1000);
        let best = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).race & races::ZOMBIE != 0 && ctx.view_data(c).is_monster()).filter_map(|c| Some((Self::raises(ctx, ctx.canonical(c.code?)), c.at))).max_by(|a, b| a.0.total_cmp(&b.0))?;
        (best.0 >= least && !waits).then_some(best.1)
    }

    /// A Spell Counter of the Magicians for a card of theirs: 1000 of their
    /// ATK, which they do without once there is nothing left to attack.
    fn arcane(ctx: &Ctx, attack: i32, ahead: bool) -> Option<CardRef> {
        let theirs: Vec<&CardView> = ctx.monsters(ctx.opp);
        let best = theirs.iter().max_by_key(|c| ctx.sweep_worth(c))?;
        let worth = ctx.sweep_worth(best);
        let bigger = ctx.battle_stat(best) >= attack;
        if bigger || worth >= 1800 || !ahead && worth >= 1000 && ctx.opp_best_attack() >= attack - 1000 {
            return Some(best.at);
        }
        None
    }

    fn banked(ctx: &Ctx, ahead: bool, attack: i32) -> Option<CardRef> {
        if let Some(at) = Self::arcane(ctx, attack, ahead) {
            return Some(at);
        }
        // Set cards before the attack, with a counter to spare.
        let set = ctx.set_backrow(ctx.opp);
        (attack >= 2400 && !set.is_empty() || !ahead && attack >= 1400 && !ctx.spell_traps(ctx.opp).is_empty()).then(|| set.first().copied().or(ctx.spell_traps(ctx.opp).first().copied()).map(|c| c.at)).flatten()
    }

    /// Their monster that fights for us: it beats what stands there, or
    /// nothing does.
    fn unit(ctx: &Ctx) -> Option<CardRef> {
        if !affords(ctx, 1500) || !up(ctx, SPELL_ECONOMICS) && ctx.my_lp() <= 2500 {
            return None;
        }
        let best = ctx.graveyard(ctx.opp).into_iter().filter(|c| ctx.view_data(c).is_monster()).max_by_key(|c| ctx.view_data(c).attack)?;
        let attack = ctx.view_data(best).attack;
        let king = !ctx.obs.summon_used && ctx.hand().iter().any(|c| c.code.map_or(false, |k| monarch(ctx.canonical(k))));
        let fights = ctx.main1() && ctx.obs.turn > 1 && attack > ctx.opp_best_attack() && (ctx.monsters(ctx.opp).is_empty() || ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) < attack));
        (fights && attack >= 1600 || king && (fights && attack >= 1200 || ctx.my_lp() > 4000)).then_some(best.at)
    }

    fn fetched(ctx: &Ctx, code: u32) -> f64 {
        let held = count(ctx, Location::Hand, code) as f64;
        let magicians = ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).is(types::SYNCHRO) && ctx.view_data(c).race & races::SPELLCASTER != 0);
        let score = match code {
            INSTANT_FUSION => 3000.0,
            MIRACLE_SYNCHRO => if magicians { 3400.0 } else { 1500.0 },
            CAPTAIN => 2500.0 + if ctx.in_hand(AIRBELLUM) || ctx.in_hand(TUNE_WARRIOR) { 1200.0 } else { 0.0 },
            ATTACK_GAINER => if ctx.in_hand(INSTANT_FUSION) || bodies(ctx).iter().any(|b| b.level == 4) { 3300.0 } else { 1200.0 },
            TUNE_WARRIOR => if ctx.in_hand(CAPTAIN) || count(ctx, Location::MonsterZone, MOMONGA) > 0 || ctx.in_hand(INSTANT_FUSION) { 3200.0 } else { 1500.0 },
            EXILED_FORCE => if ctx.opp_best_attack() >= 2300 { 4000.0 } else { 900.0 },
            _ => ctx.data(code).attack as f64,
        };
        score - 1000.0 * held
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if choice.kind != ChoiceKind::Activate || !ctx.my_turn() {
            return false;
        }
        let from = choice.at().map(|at| at.location);
        let ours = ctx.monsters(ctx.me);
        match code {
            // Asked before `main_phase` has made this turn's plan.
            INSTANT_FUSION => Self::instant(ctx, Self::plan(ctx).as_ref()).is_none(),
            ACTION_UNIT if from == Some(Location::Hand) => Self::unit(ctx).is_none(),
            SPELL_ECONOMICS => up(ctx, SPELL_ECONOMICS),
            SOUL_EXCHANGE => {
                let best = ctx.monsters(ctx.opp).into_iter().max_by_key(|c| ctx.threat(c));
                best.map_or(true, |c| best_king(ctx, Some(c.at)).is_none())
            }
            // Only something small goes over.
            CREATURE_SWAP => {
                let gift = ours.iter().map(|c| if passing(ctx, c) { 0 } else { c.attack.max(ctx.view_data(c).attack) }).min().unwrap_or(9999);
                let halves = ours.iter().any(|c| ctx.is(c, SPIRIT_REAPER)) && (ctx.in_hand(DARK_HEX) || up(ctx, DARK_HEX));
                halves || gift > 1100 || ctx.monsters(ctx.opp).iter().any(|c| ctx.threat(c) < gift + 700)
            }
            CANNON_SOLDIER => ctx.opp_lp() > 500 * ours.len() as i32 && (ctx.main1() || !ours.iter().any(|c| passing(ctx, c))),
            DARK_HEX if from == Some(Location::MonsterZone) => !Self::seals(ctx, None),
            BOOK_OF_LIFE => Self::raise(ctx, 1400.0).is_none(),
            MEZUKI => Self::raise(ctx, 1700.0).is_none(),
            PLAGUESPREADER => !Self::plan(ctx).map_or(false, |p| p.steps.contains(&Step::Plague)),
            PLASMA_ZONE => {
                let dark = |player: u8| ctx.monsters(player).iter().filter(|c| c.position.face_up && ctx.view_data(c).attribute & attributes::DARK != 0).count();
                up(ctx, PLASMA_ZONE) || dark(ctx.opp) > dark(ctx.me) || dark(ctx.me) == 0
            }
            MAGICAL_DIMENSION => dimension(ctx).is_none(),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let dead = |code: u32| count(ctx, Location::Graveyard, code) > 0;
        Some(match code {
            INSTANT_FUSION => if ctx.my_lp() <= 1000 && !up(ctx, SPELL_ECONOMICS) { 100 } else { 1900 },
            MIRACLE_SYNCHRO => if dead(ARCANITE) || dead(TEMPEST_MAGICIAN) || dead(NATURIA_BEAST) && dead(NATURIA_BARKION) { 2600 } else { 600 },
            CAIUS | RAIZA | MOBIUS | ZABORG => 2000,
            SPELL_ECONOMICS => if up(ctx, SPELL_ECONOMICS) { 0 } else { 700 },
            // They do more in the Graveyard than in the hand.
            MEZUKI => 200,
            PLAGUESPREADER => 250,
            FUSIONIST if ctx.in_hand(JUNK_SYNCHRON) => 150,
            DANDYLION => 300,
            BOOK_OF_LIFE => 1700,
            SPIRIT_REAPER | DARK_HEX => 1500,
            AIRBELLUM | TUNE_WARRIOR | JUNK_SYNCHRON => 1700,
            ATTACK_GAINER | NIGHTS_END => 1400,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let ahead = before_battle(t);
        self.controls = false;
        self.plan = Self::plan(&ctx);
        self.instant = if ctx.in_hand(INSTANT_FUSION) { Self::instant(&ctx, self.plan.as_ref()) } else { None };
        for code in [SPELL_ECONOMICS, REINFORCEMENT] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        // The Magicians spend their counters before anyone attacks.
        for code in [SUPREME_ARCANITE, ARCANITE] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                let attack = t.choice(i).at().and_then(|at| ctx.card(at)).map_or(0, |c| c.attack);
                if let Some(at) = Self::banked(&ctx, ahead, attack) {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        if let Some(i) = t.activate(MIRACLE_SYNCHRO) {
            let dead = |code: u32| count(&ctx, Location::Graveyard, code) > 0;
            let magicians = [ARCANITE, TEMPEST_MAGICIAN].iter().any(|c| dead(*c)) && ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).race & races::SPELLCASTER != 0).count() >= 2;
            // A Magician without counters has done his work.
            let spent = ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, ARCANITE) && c.attack <= 1400);
            let beasts = dead(NATURIA_BEAST) && dead(NATURIA_BARKION) || (dead(NATURIA_BEAST) || dead(NATURIA_BARKION)) && ctx.opp_best_attack() >= 2200;
            if magicians || spent || beasts {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(DARK_HEX, Location::MonsterZone) {
            return t.pick(i);
        }
        if Self::seals(&ctx, None) {
            if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at().and_then(|at| ctx.card(at)).map_or(false, |c| ctx.is(c, DARK_HEX) && !c.position.face_up)) {
                return t.pick(i);
            }
        }
        for (code, least) in [(MEZUKI, 1700.0), (BOOK_OF_LIFE, 1400.0)] {
            if let Some(i) = t.activate(code) {
                if Self::raise(&ctx, least).is_some() {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = t.activate_from(ACTION_UNIT, Location::Hand) {
            if let Some(at) = Self::unit(&ctx) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate_from(INSTANT_FUSION, Location::Hand) {
            if self.instant.is_some() {
                return t.pick(i);
            }
        }
        // A small monster of ours for their best one, which a Monarch takes
        // afterwards.
        if plays(&ctx, CAIUS) {
            if let (Some(i), Some(at)) = (t.activate(CONTROLLER), stolen(&ctx)) {
                let price = ctx.monsters(ctx.me).into_iter().filter(|c| passing(&ctx, c) || c.attack <= 1400 && !taken(&ctx, c)).min_by_key(|c| if passing(&ctx, c) { -1 } else { c.attack });
                if let Some(price) = price {
                    self.controls = true;
                    return t.pick_targeting(i, vec![price.at, at]);
                }
            }
            // Soul Exchange costs the attack: for a monster worth it, with
            // something left for the Monarch to take.
            if let Some(i) = t.activate(SOUL_EXCHANGE) {
                let best = ctx.monsters(ctx.opp).into_iter().max_by_key(|c| ctx.threat(c));
                let own = ctx.monsters(ctx.me).iter().any(|c| c.attack <= 1400 || passing(&ctx, c) || taken(&ctx, c));
                if let Some(best) = best.filter(|c| ctx.threat(c) >= if own { 2200 } else { 1500 } && best_king(&ctx, Some(c.at)).is_some()) {
                    return t.pick_targeting(i, vec![best.at]);
                }
            }
        }
        // The Fusion goes over to them, and falls there.
        if let Some(i) = t.activate_from(CREATURE_SWAP, Location::Hand) {
            if let Some(card) = ctx.monsters(ctx.me).into_iter().find(|c| passing(&ctx, c)) {
                if ctx.monsters(ctx.opp).iter().all(|c| ctx.threat(c) >= 1000) {
                    return t.pick_targeting(i, vec![card.at]);
                }
            }
        }
        if let Some(i) = t.activate(MAGICAL_DIMENSION) {
            if let Some(at) = dimension(&ctx) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        // Summoned and Set monsters turn up when the plan asks for nothing
        // else, and Plaguespreader comes once the rest stands.
        if let Some(plan) = &self.plan {
            if plan.steps.first() == Some(&Step::Plague) {
                if let Some(i) = t.activate_from(PLAGUESPREADER, Location::Graveyard) {
                    return t.pick(i);
                }
            }
            if plan.steps.is_empty() {
                if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(plan.synchro.code), Some(Location::Extra)) {
                    return t.pick(i);
                }
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate_from(PLASMA_ZONE, Location::Hand) {
            return t.pick(i);
        }
        // The Fusion that falls tonight is 500 damage.
        if let Some(i) = t.activate_from(CANNON_SOLDIER, Location::MonsterZone) {
            return t.pick(i);
        }
        // Reaper on the Nightmare attacks past everything.
        if before_battle(t) && (ctx.my_lp() > 2500 || up(&ctx, SPIRIT_BARRIER) || ctx.opp_best_attack() <= 800) {
            if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at().and_then(|at| ctx.card(at)).map_or(false, |c| ctx.is(c, NIGHTMARE_REAPER) && !c.position.attack)) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let normal = choice.kind == ChoiceKind::NormalSummon;
        let ours = ctx.monsters(ctx.me);
        let threat = ctx.opp_best_attack();
        if normal {
            if let Some(plan) = &self.plan {
                if plan.steps.first() == Some(&Step::Summon(code)) {
                    return Some(Some(4000.0 + plan.synchro.worth));
                }
            }
        }
        if monarch(code) {
            // Not one whose effect would take our own card; what we took
            // attacks before it is the Tribute.
            let score = king(&ctx, code, None).filter(|_| normal && !ours.is_empty());
            let waits = before_battle(t) && ours.iter().any(|c| taken(&ctx, c) && ctx.can_attack(c)) && !ours.iter().any(|c| passing(&ctx, c));
            return Some(score.filter(|_| !waits));
        }
        Some(match code {
            DARK_HEX if normal && Self::seals(&ctx, Some(code)) => Some(3500.0),
            SPIRIT_REAPER if normal && Self::seals(&ctx, Some(code)) && up(&ctx, DARK_HEX) => Some(3500.0),
            // The recruiter brings the next Tribute.
            TOMATO if plays(&ctx, CAIUS) => if normal { (ctx.monsters(ctx.opp).is_empty() || threat < 1400).then_some(1960.0) } else { Some(1950.0) },
            SANGAN if plays(&ctx, CAIUS) && !normal => Some(1700.0),
            DANDYLION if plays(&ctx, CAIUS) && !normal => Some(1600.0),
            DARK_HEX => (!normal).then_some(900.0),
            // Mystic Plasma Zone lifts the small ones over what stands there.
            GOBLIN_ZOMBIE | DON_ZALOOG | TOMATO | SANGAN | MEZUKI if normal && plays(&ctx, ZOMBIE_MASTER) && before_battle(t) && strikes(&ctx, code) => {
                Some(2100.0 + lifted(&ctx, code) as f64 / 10.0 + if code == DON_ZALOOG { 120.0 } else { 0.0 })
            }
            // It falls, and Spirit Reaper is in the hand.
            GOBLIN_ZOMBIE if !normal && (threat > 0 || ctx.main1()) => Some(2050.0),
            PYRAMID_TURTLE if !normal => Some(1900.0),
            GOBLIN_ZOMBIE | PYRAMID_TURTLE => ctx.monsters(ctx.opp).is_empty().then_some(1300.0),
            SPIRIT_REAPER => (!normal || before_battle(t) && ctx.monsters(ctx.opp).is_empty()).then_some(1600.0),
            // Tuners wait for what they tune.
            ATTACK_GAINER | VEILER => None,
            ELEPHUN | NIGHTS_END | FUSIONIST | PLAGUESPREADER => (!normal && ours.is_empty() && threat > 0).then_some(150.0),
            APPRENTICE | VINDICTIVE | CRYSTAL_SEER | MOMONGA => (!normal).then_some(if code == APPRENTICE && threat > 1800 { 1950.0 } else { 1850.0 }),
            TUNE_WARRIOR | JUNK_SYNCHRON if threat > 1600 && !ours.is_empty() => None,
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let code = t.ctx.canonical(choice.code()?);
        (code == GIGANTES).then_some(true)
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        if !ctx.data(code).is(types::SYNCHRO) {
            return None;
        }
        Some(self.plan.as_ref().filter(|plan| plan.steps.is_empty() && plan.synchro.code == code).map(|plan| plan.synchro.worth))
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        match t.ctx.canonical(code) {
            NIGHTMARE_REAPER if t.ctx.my_turn() && t.ctx.main1() && t.ctx.obs.turn > 1 => Some(Position::FACE_UP_ATTACK),
            // 400 and 1400 ATK are printed on them, two counters add 2000.
            ARCANITE | SUPREME_ARCANITE if t.ctx.my_turn() && (t.ctx.main1() && t.ctx.obs.turn > 1 || t.ctx.opp_best_attack() < 2400) => Some(Position::FACE_UP_ATTACK),
            SPIRIT_REAPER | DARK_HEX | FUSIONIST | PLAGUESPREADER | ATTACK_GAINER => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = t.ctx;
        // He strikes first; only with few Life Points left he hides.
        !(ctx.is(card, NIGHTMARE_REAPER) && (ctx.my_lp() > 2500 || up(&ctx, SPIRIT_BARRIER)))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        if let Some(response) = denies(t, code) {
            return Some(response);
        }
        let closing = !ctx.my_turn() && ctx.phase() == Some(Phase::End) && ctx.obs.chain.is_empty();
        Some(match code {
            JUNK_SYNCHRON | FUSIONIST | ATTACK_GAINER | NIGHTS_END | CAPTAIN | GOBLIN_ZOMBIE | APPRENTICE | ARCANITE | SUPREME_ARCANITE | NIGHTMARE_REAPER => Response::new(120.0),
            MAGICAL_DIMENSION => dimension_answers(t),
            // Never our own.
            MOBIUS if ctx.spell_traps(ctx.opp).is_empty() => Response::no(),
            MAGICIANS_CIRCLE => {
                let struck = ctx.incoming_attack().map_or(false, |(a, b)| b.is_none() && a.attack >= 1500);
                Response::new(if ctx.my_turn() && ctx.phase() == Some(Phase::Battle) || struck { 86.0 } else { 0.0 })
            }
            // Their turn: the Tuner is there when ours begins.
            REINFORCE_TRUTH => Response::new(if closing && !bodies(&ctx).iter().any(|b| b.tuner) && ctx.monsters(ctx.me).iter().any(|c| ctx.view_data(c).level >= 4) || closing && ctx.in_hand(INSTANT_FUSION) { 80.0 } else { 0.0 }),
            _ => return None,
        })
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        if self.controls && t.ctx.my_turn() && t.memory.last_activated.map(|c| t.ctx.canonical(c)) == Some(CONTROLLER) {
            return t.choices().max_by_key(|(_, c)| c.description).map(|(i, _)| i);
        }
        // Supreme Arcanite Magician destroys, the first of her effects.
        if t.memory.last_activated.map(|c| t.ctx.canonical(c)) != Some(SUPREME_ARCANITE) {
            return None;
        }
        t.choices().min_by_key(|(_, c)| c.description).map(|(i, _)| i)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        (t.ctx.canonical(code) == CONTROLLER).then_some(true)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let mine = member.at.controller == ctx.me;
        let code = ctx.canonical(member.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let hint = t.decision.hint;
        let data = ctx.data(code);
        let attack = data.attack as f64;
        let card = ctx.card(member.at);
        let field = member.at.location == Location::MonsterZone;
        if !mine {
            return None;
        }
        if hint == Hint::SynchroMaterial {
            let plan = self.plan.as_ref()?;
            return Some(if plan.synchro.uses(member.at) { 20_000.0 } else { -attack - 500.0 });
        }
        if member.at.location == Location::Extra && source == Some(INSTANT_FUSION) {
            return Some(if self.instant.map(Use::code) == Some(code) { 20_000.0 } else { attack });
        }
        if source == Some(MIRACLE_SYNCHRO) {
            return Some(match member.at.location {
                Location::Extra => attack + if matches!(code, SUPREME_ARCANITE | NATURIA_EXTERIO) { 5000.0 } else { 0.0 },
                Location::Graveyard => 5000.0 - attack,
                _ => card.map_or(0.0, |c| -body_cost(&ctx, c)),
            });
        }
        if field && matches!(hint, Hint::Tribute | Hint::Release) {
            let card = card?;
            let price = if passing(&ctx, card) {
                -5000.0
            } else if data.is(types::TOKEN) || code == BATTLE_FADER {
                -4000.0
            } else if taken(&ctx, card) && !(before_battle(t) && ctx.can_attack(card)) {
                -3000.0
            } else if matches!(code, DANDYLION | SANGAN) {
                -2000.0
            } else {
                card.attack.max(0) as f64
            };
            return Some(-price);
        }
        if field && source == Some(CREATURE_SWAP) {
            return Some(if passing(&ctx, card?) { 9000.0 } else { -(card?.attack as f64) });
        }
        match hint {
            Hint::AddToHand if matches!(source, Some(FUSIONIST | REINFORCEMENT)) => Some(Self::fetched(&ctx, code)),
            Hint::Target | Hint::SpecialSummon if source == Some(JUNK_SYNCHRON) => {
                let planned = self.plan.as_ref().map_or(false, |p| p.steps.contains(&Step::Beside(code)));
                Some(if planned { 9000.0 } else { match code { FUSIONIST => 3000.0, _ => data.level as f64 * 100.0 } })
            }
            Hint::SpecialSummon if source == Some(CAPTAIN) => {
                let planned = self.plan.as_ref().map_or(false, |p| p.steps.contains(&Step::Beside(code)));
                planned.then_some(9000.0)
            }
            Hint::Target | Hint::SpecialSummon if matches!(source, Some(BOOK_OF_LIFE | MEZUKI)) => Some(Self::raises(&ctx, code)),
            Hint::SpecialSummon if source == Some(REINFORCE_TRUTH) => Some(if code == ATTACK_GAINER { 5000.0 } else { attack }),
            Hint::SpecialSummon if source == Some(APPRENTICE) => Some(match code {
                VINDICTIVE if !ctx.monsters(ctx.opp).is_empty() => 5000.0,
                APPRENTICE => 3000.0,
                CRYSTAL_SEER => 2500.0,
                _ => 1000.0,
            }),
            Hint::SpecialSummon if source == Some(MAGICIANS_CIRCLE) => Some(match code { GEMINI_ELF => 3000.0, VALKYRIA => 2000.0, _ => attack }),
            // The two halves of Reaper on the Nightmare, the one that no
            // battle destroys first.
            Hint::SpecialSummon | Hint::AddToHand if matches!(source, Some(TOMATO | PYRAMID_TURTLE | GOBLIN_ZOMBIE | SANGAN)) => {
                let have = |code: u32| count(&ctx, Location::MonsterZone, code) + count(&ctx, Location::Hand, code) > 0;
                match code {
                    SPIRIT_REAPER if !have(SPIRIT_REAPER) => Some(4000.0),
                    DARK_HEX if !have(DARK_HEX) && have(SPIRIT_REAPER) => Some(4100.0),
                    MEZUKI if source == Some(GOBLIN_ZOMBIE) => Some(2300.0),
                    ZOMBIE_MASTER => Some(2500.0),
                    DON_ZALOOG if source == Some(TOMATO) && ctx.monsters(ctx.opp).is_empty() => Some(3000.0),
                    _ => None,
                }
            }
            Hint::ToGraveyard if source == Some(FOOLISH_BURIAL) => match code {
                FUSIONIST if ctx.in_hand(JUNK_SYNCHRON) => Some(9000.0),
                NIGHTMARE_REAPER => Some(9000.0),
                MEZUKI if count(&ctx, Location::Graveyard, NIGHTMARE_REAPER) > 0 || ctx.in_hand(INSTANT_FUSION) => Some(8000.0),
                _ => None,
            },
            _ => None,
        }
    }
}
