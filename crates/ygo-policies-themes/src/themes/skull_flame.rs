//! The `skull-flame` theme: Zombies that come back, each turn one more.
//!
//! Zombie Master throws what works from the Graveyard and raises a small one,
//! Mezuki and Book of Life raise the largest, Goblin Zombie finds the next,
//! Pyramid Turtle falls for the best of the Deck. What wins is the attack of
//! the same turn, so everything is raised before the battle, not after it.
//! Around that engine each list has a finisher: Burning Skull Heads that burn
//! when they come from the hand, a Deal that puts Berserk Dragon in the place
//! of a fallen Skull Flame, the three Sarcophagi, Plague Wolves that double
//! and are used up as Synchro Material, Beasts of the Pharaoh that leave a
//! corpse behind. The walls (Spirit Reaper, Threatening Roar, Swords) only buy
//! the turns the Sarcophagi need; with an attack that pays we attack.
//!
//! The Turtle runs into something larger to fetch a better Zombie. The lists that live on Synchros are planned a turn at a time,
//! with the Zombies' hand-made pilot under our rules.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::races;
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::zombie::Zombie;
use ygo_policies::layers::{Layer, Layers};
use crate::shared::planner::{Deck, Planner, Rest};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::tactics;
use crate::common::layers::Under;

const A_DEAL_WITH_DARK_RULER: u32 = 6850209;
const BEAST_OF_THE_PHARAOH: u32 = 83903521;
const BERSERK_DRAGON: u32 = 85605684;
const BIG_BANG_SHOT: u32 = 61127349;
const BOOK_OF_LIFE: u32 = 2204140;
const BURNING_SKULL_HEAD: u32 = 26293219;
const CALL_OF_THE_HAUNTED: u32 = 97077563;
const CALL_OF_THE_MUMMY: u32 = 4861205;
const CATAPULT_TURTLE: u32 = 95727991;
const CLOWN_ZOMBIE: u32 = 92667214;
const CASTLE_OF_DARK_ILLUSIONS: u32 = 62121;
const DARK_RESONATOR: u32 = 97021916;
const DEAL_OF_PHANTOM: u32 = 69122763;
const DOOMKAISER_DRAGON: u32 = 6021033;
const EVERLIVING_UNDERWORLD_CANNON: u32 = 31467372;
const FOOLISH_BURIAL: u32 = 81439173;
const GOBLIN_ZOMBIE: u32 = 63665875;
const HAND_DESTRUCTION: u32 = 74519184;
const KREBONS: u32 = 59575539;
const LICH_LORD: u32 = 55818463;
const LIMIT_REVERSE: u32 = 27551;
const LINEAGE_OF_DESTRUCTION: u32 = 29307554;
const MEZUKI: u32 = 92826944;
const MONSTER_REBORN: u32 = 83764718;
const NECROVALLEY: u32 = 47355498;
const OVERPOWERING_EYE: u32 = 60577362;
const PALADIN_OF_THE_CURSED_DRAGON: u32 = 68670547;
const PLAGUE_WOLF: u32 = 55696885;
const PLAGUESPREADER_ZOMBIE: u32 = 33420078;
const PYRAMID_TURTLE: u32 = 77044671;
const PYRAMID_OF_WONDERS: u32 = 66835946;
const ROYAL_KEEPER: u32 = 16509093;
const RYU_KOKKI: u32 = 57281778;
const SHADOW_GHOUL: u32 = 30778711;
const SKULL_CONDUCTOR: u32 = 62782218;
const SKULL_FLAME: u32 = 99899504;
const SKULL_SERVANT: u32 = 32274490;
const SPIRIT_REAPER: u32 = 23205979;
const SPIRIT_OF_THE_PHARAOH: u32 = 25343280;
const SUPERSONIC_SKULL_FLAME: u32 = 63804806;
const TEMPLE_OF_THE_SUN: u32 = 91468551;
const THE_FIRST_SARCOPHAGUS: u32 = 31076103;
const THE_KICK_MAN: u32 = 90407382;
const THE_SECOND_SARCOPHAGUS: u32 = 4081094;
const THE_THIRD_SARCOPHAGUS: u32 = 78697395;
const TRADE_IN: u32 = 38120068;
const TRIANGLE_POWER: u32 = 32298781;
const TUTAN_MASK: u32 = 3149764;
const VAMPIRE_BABY: u32 = 56387350;
const ZOMBIE_MASTER: u32 = 17259470;
/// The plays of a Main Phase in their order, before the Normal Summon.
const PLAYS: &[u32] = &[
    EVERLIVING_UNDERWORLD_CANNON, A_DEAL_WITH_DARK_RULER, FOOLISH_BURIAL, TRADE_IN, CALL_OF_THE_MUMMY, SUPERSONIC_SKULL_FLAME, SKULL_CONDUCTOR, ZOMBIE_MASTER, CATAPULT_TURTLE,
    BOOK_OF_LIFE, MEZUKI, PLAGUESPREADER_ZOMBIE, TEMPLE_OF_THE_SUN, PYRAMID_OF_WONDERS,
];
/// And those that ask what stands on the field, after it.
const LATE: &[u32] = &[PLAGUE_WOLF, TRIANGLE_POWER, SKULL_FLAME, BURNING_SKULL_HEAD, ROYAL_KEEPER];

#[derive(Clone, Default)]
pub struct Pilot;

/// What the planner cannot know of these decks.
#[derive(Clone)]
struct Mine;

impl Deck for Mine {}

/// The lists that live on Synchros plan the whole turn.
const SYNCHROS: &[u32] = &[KREBONS, CASTLE_OF_DARK_ILLUSIONS, SUPERSONIC_SKULL_FLAME];

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![
        Box::new(Under(SYNCHROS, Planner::new(Mine))),
        Box::<Pilot>::default(),
        Box::new(Under(SYNCHROS, Zombie)),
        Box::new(Under(SYNCHROS, Rest(Planner::new(Mine)))),
    ]))
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

fn buried(ctx: &Ctx, code: u32) -> usize {
    ctx.count_in(ctx.me, Location::Graveyard, code)
}

fn zones_free(ctx: &Ctx) -> usize {
    5usize.saturating_sub(ctx.spell_traps(ctx.me).iter().filter(|c| c.at.sequence < 5).count())
}

fn zombie(ctx: &Ctx, card: &CardView) -> bool {
    card.known() && ctx.view_data(card).race & races::ZOMBIE != 0
}

/// Nothing leaves the Graveyard under Necrovalley.
fn sealed(ctx: &Ctx) -> bool {
    [ctx.me, ctx.opp].iter().any(|p| ctx.face_up_on_field(*p, NECROVALLEY))
}

/// The Second, the Third and their Spirit come from the hand or the Deck, one
/// of each: they are never thrown while the First may still call them.
fn part(ctx: &Ctx, code: u32) -> bool {
    matches!(code, THE_SECOND_SARCOPHAGUS | THE_THIRD_SARCOPHAGUS | SPIRIT_OF_THE_PHARAOH) && buried(ctx, SPIRIT_OF_THE_PHARAOH) == 0 && !up(ctx, SPIRIT_OF_THE_PHARAOH)
}

fn small_buried(ctx: &Ctx) -> usize {
    buried(ctx, SKULL_SERVANT) + buried(ctx, CLOWN_ZOMBIE)
}

/// The First Sarcophagus lies on the field or in the hand.
fn tomb(ctx: &Ctx) -> bool {
    ctx.in_hand(THE_FIRST_SARCOPHAGUS) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, THE_FIRST_SARCOPHAGUS))
}

fn cannons(ctx: &Ctx) -> i32 {
    800 * ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, EVERLIVING_UNDERWORLD_CANNON)).count() as i32
}

/// What still raises a large one: Book of Life, Monster Reborn, Mezuki.
fn raisers(ctx: &Ctx) -> usize {
    let his = ctx.graveyard(ctx.opp).iter().any(|c| c.known() && ctx.view_data(c).is_monster());
    let books = if his { ctx.count_in(ctx.me, Location::Hand, BOOK_OF_LIFE) } else { 0 };
    if sealed(ctx) { 0 } else { books + ctx.count_in(ctx.me, Location::Hand, MONSTER_REBORN) + buried(ctx, MEZUKI) }
}

/// The Deal can put Berserk Dragon on the field as soon as a Level 8 falls.
fn dealt(ctx: &Ctx) -> bool {
    let deal = ctx.in_hand(A_DEAL_WITH_DARK_RULER) || ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up && ctx.is(c, A_DEAL_WITH_DARK_RULER));
    let gone = buried(ctx, BERSERK_DRAGON) + ctx.count_in(ctx.me, Location::Banished, BERSERK_DRAGON) + ctx.monsters(ctx.me).iter().filter(|c| ctx.is(c, BERSERK_DRAGON)).count();
    deal && gone < 2
}

/// An attack this turn is still to come.
fn fights(t: &Turn) -> bool {
    let ctx = &t.ctx;
    let to_come = match ctx.phase() {
        Some(Phase::Main1) => t.decision.kind != DecisionKind::Idle || t.has(ChoiceKind::EnterBattle),
        Some(p) => p.is_battle(),
        None => false,
    };
    ctx.my_turn() && ctx.obs.turn > 1 && ctx.attack_locks().is_empty() && to_come
}

/// Our Main Phase, its open windows with it: what waits must be hidden there
/// too, because the plan of the Main Phase answers them.
fn planning(t: &Turn) -> bool {
    t.decision.kind == DecisionKind::Idle
        || matches!(t.decision.kind, DecisionKind::Chain { triggers: false, .. }) && t.ctx.my_turn() && t.ctx.obs.chain.is_empty() && matches!(t.ctx.phase(), Some(Phase::Main1 | Phase::Main2))
}

/// What one attack of this strength does now.
fn blow(ctx: &Ctx, attack: i32) -> i32 {
    let theirs = ctx.monsters(ctx.opp);
    if theirs.is_empty() {
        return attack;
    }
    theirs
        .iter()
        .map(|c| {
            if !c.position.face_up && !c.known() {
                if attack >= 1500 { 900 } else { 0 }
            } else if attack > ctx.battle_stat(c) && !ctx.battle_proof(c) {
                ctx.threat(c) + if c.position.attack { attack - c.attack } else { 0 }
            } else {
                0
            }
        })
        .max()
        .unwrap_or(0)
}

/// What the Battle Phase does with these attackers: each of his monsters
/// falls to the weakest that beats it, and the others hit him.
fn swing(ctx: &Ctx, mut ours: Vec<i32>) -> i32 {
    ours.sort_unstable();
    let mut theirs: Vec<(i32, i32, i32)> = ctx
        .monsters(ctx.opp)
        .into_iter()
        .map(|c| if c.known() || c.position.face_up { (if ctx.battle_proof(c) { 99999 } else { ctx.battle_stat(c) }, ctx.threat(c), if c.position.attack { c.attack } else { 99999 }) } else { (1400, 900, 99999) })
        .collect();
    theirs.sort_unstable();
    let mut total = 0;
    let mut open = true;
    for (stat, worth, attack) in theirs {
        match ours.iter().position(|a| *a > stat) {
            Some(i) => {
                let blade = ours.remove(i);
                total += worth + if attack < 99999 { (blade - attack).max(0) } else { 0 };
            }
            None => open = false,
        }
    }
    total + if open { ours.iter().sum() } else { 0 }
}

fn blades(ctx: &Ctx) -> Vec<i32> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.can_attack(c)).map(|c| c.attack.max(0)).collect()
}

/// His strength when he comes to the field now.
fn strength(ctx: &Ctx, code: u32, fights: bool) -> i32 {
    let dead = ctx.graveyard(ctx.me).iter().filter(|c| c.known() && ctx.view_data(c).is_monster()).count() as i32;
    let plain = match code {
        PLAGUE_WOLF if fights => 2000,
        SHADOW_GHOUL => 1600 + 100 * dead,
        THE_KICK_MAN if buried(ctx, BIG_BANG_SHOT) > 0 => 1700,
        BERSERK_DRAGON => 3500,
        _ => ctx.data(code).attack,
    };
    plain + if up(ctx, PYRAMID_OF_WONDERS) { 200 * ctx.monsters(ctx.opp).len() as i32 } else { 0 }
}

/// What this monster is worth on our field now, wherever it comes from.
fn arrives(t: &Turn, code: u32, from: Location) -> f64 {
    let ctx = &t.ctx;
    let battle = fights(t);
    let attack = strength(ctx, code, battle);
    let mut worth = f64::from(attack) + if battle { f64::from(blow(ctx, attack)) * 0.6 } else { f64::from(ctx.data(code).defense) * 0.3 };
    let danger = ctx.monsters(ctx.me).is_empty() && ctx.opp_attack_potential() >= 2000;
    worth += match code {
        ZOMBIE_MASTER if ctx.my_turn() && !sealed(ctx) && ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && thrown(ctx, code_of(ctx, c)) >= -500.0) => 1500.0,
        BURNING_SKULL_HEAD if from == Location::Hand => 2000.0 + f64::from(cannons(ctx)),
        GOBLIN_ZOMBIE => 700.0,
        PYRAMID_TURTLE => 500.0,
        SKULL_CONDUCTOR => if battle { -900.0 } else { -1900.0 },
        PLAGUE_WOLF if battle => -500.0,
        SPIRIT_REAPER if danger => 2200.0,
        // They do more from the Graveyard.
        MEZUKI if from == Location::Graveyard => -2500.0,
        PLAGUESPREADER_ZOMBIE => if tactics::synchro_with_tuner(&Pilot, ctx, 2).is_some() { 3500.0 } else { -800.0 },
        BEAST_OF_THE_PHARAOH if ctx.my_turn() && tuner_near(ctx) => 3200.0,
        _ => 0.0,
    };
    // Those who could be Normal Summoned as well wait for that.
    if from == Location::Hand && !ctx.obs.summon_used && ctx.data(code).tributes() == 0 && code != BURNING_SKULL_HEAD {
        worth -= 2500.0;
    }
    worth
}

/// A tuner that can meet the Beast this turn.
fn tuner_near(ctx: &Ctx) -> bool {
    let field = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner());
    let hand = !ctx.obs.summon_used && ctx.hand().iter().any(|c| ctx.view_data(c).is_tuner());
    field || hand || buried(ctx, PLAGUESPREADER_ZOMBIE) > 0 && !ctx.hand().is_empty() && !sealed(ctx)
}

/// What it is worth to throw this card of the hand, the more the sooner.
fn thrown(ctx: &Ctx, code: u32) -> f64 {
    let several = ctx.count_in(ctx.me, Location::Hand, code) >= 2;
    let raised = raisers(ctx) > 0;
    match code {
        _ if part(ctx, code) => -9000.0,
        MEZUKI => 6000.0,
        PLAGUESPREADER_ZOMBIE => 5000.0,
        SKULL_SERVANT | CLOWN_ZOMBIE => if tomb(ctx) && small_buried(ctx) < 4 { 5500.0 } else { 2500.0 },
        // The Mummy brings one from an empty field, else somebody raises him.
        SKULL_FLAME if (up(ctx, CALL_OF_THE_MUMMY) || ctx.in_hand(CALL_OF_THE_MUMMY)) && ctx.monsters(ctx.me).is_empty() && !several => -2600.0,
        SKULL_FLAME => if raised || ctx.in_hand(SUPERSONIC_SKULL_FLAME) { 4500.0 } else { 700.0 },
        RYU_KOKKI | LICH_LORD => if raised { 4000.0 } else { -600.0 },
        BERSERK_DRAGON => if buried(ctx, BERSERK_DRAGON) == 0 && !ctx.monsters_banished() { 3000.0 } else { -2000.0 },
        BEAST_OF_THE_PHARAOH => 1500.0,
        BURNING_SKULL_HEAD => if up(ctx, SKULL_FLAME) || up(ctx, SUPERSONIC_SKULL_FLAME) { 1500.0 } else { -300.0 },
        PLAGUE_WOLF => if several { 1200.0 } else { 300.0 },
        ZOMBIE_MASTER if several || up(ctx, ZOMBIE_MASTER) => 900.0,
        BIG_BANG_SHOT => if ctx.in_hand(THE_KICK_MAN) { 1000.0 } else { -300.0 },
        _ if several => 400.0,
        _ if ctx.data(code).is_monster() => -f64::from(ctx.data(code).attack) / 2.0,
        _ => -1200.0,
    }
}

/// The best this Graveyard gives, for a card that raises only small ones or
/// any of ours.
fn best_dead(t: &Turn, any: bool) -> f64 {
    let ctx = &t.ctx;
    let mut dead: Vec<&CardView> = ctx.graveyard(ctx.me);
    if !any {
        dead.extend(ctx.graveyard(ctx.opp));
    }
    dead.into_iter()
        .filter(|c| zombie(ctx, c) && (any || ctx.view_data(c).level <= 4) && !matches!(code_of(ctx, c), SPIRIT_OF_THE_PHARAOH | SUPERSONIC_SKULL_FLAME | BERSERK_DRAGON))
        .map(|c| arrives(t, code_of(ctx, c), Location::Graveyard))
        .fold(-1.0, f64::max)
}

/// The Zombie that attacks past everybody.
fn eye(t: &Turn) -> Option<CardRef> {
    let ctx = &t.ctx;
    if !fights(t) || ctx.monsters(ctx.opp).is_empty() {
        return None;
    }
    let best = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && zombie(ctx, c) && c.attack <= 2000 && ctx.can_attack(c)).max_by_key(|c| (c.attack, !ctx.is(c, ZOMBIE_MASTER)))?;
    (best.attack >= ctx.opp_lp() || best.attack >= 1700 && best.attack >= blow(ctx, best.attack) + 300).then_some(best.at)
}

fn turn_up(t: &Turn, code: u32) -> Option<usize> {
    let ctx = &t.ctx;
    t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at().and_then(|a| ctx.card(a)).map_or(false, |v| !v.position.face_up && ctx.is(v, code)))
}

/// The Head comes back in the place of the draw while attacks do less.
fn head_back(t: &Turn) -> bool {
    let ctx = &t.ctx;
    !sealed(ctx) && !ctx.in_hand(BURNING_SKULL_HEAD) && (ctx.opp_lp() <= 1000 + cannons(ctx) || swing(ctx, blades(ctx)) < 1000 + cannons(ctx))
}

impl Pilot {
    /// Whether a play of our Main Phase is left alone for now.
    fn waits(&self, t: &Turn, choice: &Choice, code: u32) -> bool {
        let ctx = &t.ctx;
        let from = choice.at().map(|a| a.location);
        let hand = from == Some(Location::Hand);
        let battle = fights(t);
        let bare = ctx.monsters(ctx.me).is_empty();
        let room = ctx.free_monster_zones(ctx.me) > 0;
        // Zombie Master is Summoned before anything is raised without him.
        let master = ctx.in_hand(ZOMBIE_MASTER) && t.has(ChoiceKind::NormalSummon) && !ctx.obs.summon_used;
        match code {
            EVERLIVING_UNDERWORLD_CANNON => zones_free(ctx) == 0,
            TEMPLE_OF_THE_SUN | PYRAMID_OF_WONDERS => up(ctx, code) || bare || zones_free(ctx) <= 1,
            FOOLISH_BURIAL => false,
            A_DEAL_WITH_DARK_RULER => !room,
            TRADE_IN => !ctx.hand().iter().any(|c| ctx.view_data(c).level == 8 && thrown(ctx, code_of(ctx, c)) > 0.0),
            CALL_OF_THE_MUMMY if hand => up(ctx, CALL_OF_THE_MUMMY) || !bare || zones_free(ctx) == 0,
            CALL_OF_THE_MUMMY => !bare || !ctx.hand().iter().any(|c| zombie(ctx, c) && arrives(t, code_of(ctx, c), Location::Hand) >= -600.0),
            SKULL_CONDUCTOR => {
                let heads = ctx.count_in(ctx.me, Location::Hand, BURNING_SKULL_HEAD);
                let wolves = ctx.count_in(ctx.me, Location::Hand, PLAGUE_WOLF);
                let pair = heads >= 2 || wolves >= 2 && battle || ctx.in_hand(THE_KICK_MAN) && ctx.in_hand(VAMPIRE_BABY) && battle;
                !hand || ctx.free_monster_zones(ctx.me) < 2 || !pair
            }
            ZOMBIE_MASTER => {
                let fodder = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster()).map(|c| thrown(ctx, code_of(ctx, c))).fold(-9999.0, f64::max);
                let itself = ctx.hand().iter().filter(|c| zombie(ctx, c) && ctx.view_data(c).level <= 4).map(|c| arrives(t, code_of(ctx, c), Location::Graveyard)).fold(-1.0, f64::max);
                let best = best_dead(t, false).max(itself);
                sealed(ctx) || !room || best < 700.0 || best + fodder.min(1500.0) < 1600.0
            }
            BOOK_OF_LIFE | MEZUKI => {
                let needed = battle || bare && !ctx.main1() || ctx.obs.turn == 1 && bare;
                sealed(ctx) || !room || master || !needed || best_dead(t, true) < if code == MEZUKI { 2300.0 } else { 2100.0 }
            }
            PLAGUESPREADER_ZOMBIE => sealed(ctx) || !room || tactics::synchro_with_tuner(self, ctx, 2).is_none(),
            CATAPULT_TURTLE => {
                let half = ctx.monsters(ctx.me).into_iter().map(|c| c.attack / 2).max().unwrap_or(0);
                let level_eight = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.level >= 8 && (!ctx.is(c, BERSERK_DRAGON) || c.attack <= 2000));
                half < ctx.opp_lp() && !(battle && level_eight && dealt(ctx)) && !(!ctx.main1() && ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, BERSERK_DRAGON) && c.attack <= 1500))
            }
            PLAGUE_WOLF => {
                let wolf = choice.at().and_then(|a| ctx.card(a));
                !battle || !wolf.map_or(false, |c| ctx.can_attack(c)) || !(blow(ctx, 2000) >= blow(ctx, 1000) + 400 || ctx.in_hand(OVERPOWERING_EYE))
            }
            OVERPOWERING_EYE => eye(t).is_none(),
            TRIANGLE_POWER => {
                let mut with = blades(ctx);
                let servants = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, SKULL_SERVANT) && ctx.can_attack(c)).count();
                with.extend(std::iter::repeat(2300).take(servants));
                !battle || servants == 0 || swing(ctx, with) < swing(ctx, blades(ctx)) + 1500
            }
            SKULL_FLAME => {
                let burn = 1000 + cannons(ctx);
                burn < ctx.opp_lp() && battle && swing(ctx, blades(ctx)) >= burn + 200
            }
            // The Flame back into the Graveyard, for one who raises him.
            BURNING_SKULL_HEAD => raisers(ctx) == 0 || buried(ctx, SKULL_FLAME) > 0,
            // He lies down again when his battle is over.
            ROYAL_KEEPER => battle,
            THE_FIRST_SARCOPHAGUS => true,
            LINEAGE_OF_DESTRUCTION | DEAL_OF_PHANTOM => true,
            _ => false,
        }
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            _ if part(ctx, code) => 4000,
            SKULL_FLAME => 2600,
            BURNING_SKULL_HEAD => 1300,
            SUPERSONIC_SKULL_FLAME => 2700,
            ZOMBIE_MASTER => 2300,
            GOBLIN_ZOMBIE => 1700,
            PYRAMID_TURTLE => 1600,
            MEZUKI => 1500,
            PLAGUESPREADER_ZOMBIE => 1400,
            BEAST_OF_THE_PHARAOH => 1500,
            PLAGUE_WOLF => 1400,
            BOOK_OF_LIFE => 2300,
            CALL_OF_THE_MUMMY => if up(ctx, code) { 500 } else { 1700 },
            EVERLIVING_UNDERWORLD_CANNON => 1700,
            A_DEAL_WITH_DARK_RULER => 2000,
            THE_FIRST_SARCOPHAGUS => if ctx.spell_traps(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, code)) { 3500 } else { 2500 },
            OVERPOWERING_EYE => 1500,
            TRADE_IN => 1500,
            CLOWN_ZOMBIE => 900,
            SKULL_SERVANT => 500,
            DOOMKAISER_DRAGON => 2500,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        choice.kind == ChoiceKind::Activate && planning(t) && choice.at().map_or(false, |a| a.controller == ctx.me) && self.waits(t, choice, code)
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in PLAYS {
            // He throws first, so he is Summoned before the others are raised.
            if *code == ZOMBIE_MASTER && ctx.in_hand(ZOMBIE_MASTER) {
                let grist = ctx.hand().iter().any(|c| !ctx.is(c, ZOMBIE_MASTER) && ctx.view_data(c).is_monster() && thrown(&ctx, code_of(&ctx, c)) > 0.0);
                let summon = t.find(ChoiceKind::NormalSummon, Some(ZOMBIE_MASTER), Some(Location::Hand)).filter(|_| grist && !sealed(&ctx) && ctx.free_monster_zones(ctx.me) > 1);
                if let Some(i) = summon {
                    return t.pick(i);
                }
            }
            if let Some(i) = t.activate(*code) {
                return t.pick(i);
            }
        }
        // Up he is 1900, and he lies down again after the battle.
        if fights(t) && blow(&ctx, 1900) > 500 {
            if let Some(i) = turn_up(t, ROYAL_KEEPER) {
                return t.pick(i);
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        for code in LATE {
            if let Some(i) = t.activate(*code) {
                return t.pick(i);
            }
        }
        if let (Some(i), Some(at)) = (t.activate(OVERPOWERING_EYE), eye(t)) {
            return t.pick_targeting(i, vec![at]);
        }
        None
    }

    /// The Turtle runs into something larger and brings a better one.
    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let damage = target.attack - attacker.attack;
        let ours = attacker.at.controller == ctx.me && ctx.is(attacker, PYRAMID_TURTLE) && !attacker.negated;
        (ours && target.position.face_up && target.position.attack && (0..=1500).contains(&damage) && damage * 3 <= ctx.my_lp()).then_some(Outcome::Trade)
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        let summons = choice.kind == ChoiceKind::NormalSummon;
        let battle = fights(t);
        let open = ctx.monsters(ctx.opp).is_empty();
        let does = |attack: i32| if battle { f64::from(blow(ctx, attack)) } else { 0.0 };
        let falls = ctx.monsters(ctx.me).is_empty() && ctx.opp_attack_potential() >= ctx.my_lp();
        Some(match code {
            ZOMBIE_MASTER => summons.then(|| {
                let targets = best_dead(t, false) >= 700.0 && ctx.hand().iter().any(|c| !ctx.is(c, ZOMBIE_MASTER) && ctx.view_data(c).is_monster());
                2500.0 + does(1800) / 5.0 + if targets && !sealed(ctx) { 900.0 } else { 0.0 }
            }),
            GOBLIN_ZOMBIE => if summons { (does(1100) > 0.0).then(|| 2500.0 + does(1100) / 5.0) } else { Some(2400.0) },
            // He is Summoned to run into something larger.
            PYRAMID_TURTLE => if summons { (battle && (open || ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.position.attack && c.attack >= 1200 && c.attack <= 2600 && ctx.my_lp() > c.attack))).then_some(2850.0) } else { Some(2450.0) },
            PLAGUE_WOLF => if summons { (does(2000) >= 1000.0).then(|| 2450.0 + does(2000) / 5.0) } else { falls.then_some(600.0) },
            SKULL_CONDUCTOR => (summons && does(2000) >= 1400.0 && !(ctx.in_hand(BURNING_SKULL_HEAD) || ctx.count_in(ctx.me, Location::Hand, PLAGUE_WOLF) >= 2)).then(|| 2200.0 + does(2000) / 6.0),
            // They burn only when they are Special Summoned.
            BURNING_SKULL_HEAD => (!summons && falls).then_some(400.0),
            MEZUKI => if summons { (does(1700) > 0.0).then(|| 2100.0 + does(1700) / 8.0) } else { Some(1900.0) },
            PLAGUESPREADER_ZOMBIE | KREBONS | DARK_RESONATOR => {
                let level = if code == DARK_RESONATOR { 3 } else { 2 };
                if summons && tactics::synchro_with_tuner(self, ctx, level).is_some() {
                    Some(4000.0)
                } else if code == PLAGUESPREADER_ZOMBIE {
                    (!summons && falls).then_some(500.0)
                } else {
                    (!summons).then_some(if code == DARK_RESONATOR { 2100.0 } else { 1800.0 })
                }
            }
            BEAST_OF_THE_PHARAOH => {
                let tuner = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner());
                if summons { tuner.then_some(3900.0) } else { Some(1200.0) }
            }
            ROYAL_KEEPER => (!summons).then_some(2350.0),
            SPIRIT_REAPER => if summons { (battle && open).then_some(2300.0) } else { Some(2420.0) },
            // A wall for one attack, and then he lies where the Spirit wants him.
            SKULL_SERVANT | CLOWN_ZOMBIE => {
                if summons { (code == CLOWN_ZOMBIE && does(1350) >= 1000.0).then_some(1700.0) } else { (!open || falls).then_some(if tomb(ctx) { 1600.0 } else { 1000.0 }) }
            }
            THE_KICK_MAN | VAMPIRE_BABY => {
                let attack = ctx.data(code).attack;
                if summons { (does(attack) >= 700.0).then(|| 1800.0 + does(attack) / 8.0) } else { (!open || falls).then_some(700.0) }
            }
            SHADOW_GHOUL => {
                let attack = strength(ctx, code, battle);
                let price = ctx.monsters(ctx.me).into_iter().map(|c| if ctx.is(c, PLAGUE_WOLF) && c.attack >= 2000 && !battle { 0 } else { c.attack.max(500) }).min().unwrap_or(9999);
                (summons && attack >= price + 900).then(|| 2000.0 + f64::from(attack - price) / 3.0)
            }
            CATAPULT_TURTLE => {
                let flame = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.level >= 8 && !ctx.is(c, BERSERK_DRAGON));
                (summons && flame && dealt(ctx) && battle).then_some(4500.0)
            }
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        (t.ctx.canonical(choice.code()?) == SUPERSONIC_SKULL_FLAME).then_some(true)
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        code_of(&t.ctx, card) != ROYAL_KEEPER
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = &t.ctx;
        let code = ctx.canonical(code);
        if ctx.data(code).race & races::ZOMBIE == 0 {
            return None;
        }
        // Raised in his End Phase they attack in our turn.
        if !ctx.my_turn() && ctx.phase() == Some(Phase::End) {
            return Some(Position::FACE_UP_ATTACK);
        }
        if !fights(t) {
            return None;
        }
        let attack = strength(ctx, code, true);
        Some(if blow(ctx, attack) > 0 || code == PYRAMID_TURTLE || attack >= 2400 { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE })
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = &t.ctx;
        match ctx.canonical(code) {
            THE_FIRST_SARCOPHAGUS => Some(!ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, THE_FIRST_SARCOPHAGUS)) || zones_free(ctx) >= 4),
            A_DEAL_WITH_DARK_RULER => Some(ctx.monsters(ctx.me).iter().any(|c| c.level >= 8) || ctx.count_in(ctx.me, Location::Hand, A_DEAL_WITH_DARK_RULER) >= 2 && zones_free(ctx) >= 3),
            THE_SECOND_SARCOPHAGUS | THE_THIRD_SARCOPHAGUS => Some(false),
            _ => None,
        }
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = &t.ctx;
        let by = t.memory.last_activated.map_or(0, |c| ctx.canonical(c));
        let hint = t.decision.hint;
        let code = ctx.canonical(member.code?);
        let from = member.at.location;
        let ours = member.at.controller == ctx.me;
        let data = ctx.data(code);
        if ours && from == Location::Hand && (matches!(hint, Hint::Discard | Hint::ToGraveyard) || by == HAND_DESTRUCTION) && hint != Hint::SpecialSummon {
            return Some(thrown(ctx, code));
        }
        match (by, hint) {
            (FOOLISH_BURIAL, _) if from == Location::Deck => {
                let raised = raisers(ctx) > 0 && ctx.free_monster_zones(ctx.me) > 0;
                Some(match code {
                    SKULL_FLAME if raised || ctx.in_hand(SUPERSONIC_SKULL_FLAME) => 6500.0,
                    RYU_KOKKI | LICH_LORD if raised => 6300.0,
                    SKULL_SERVANT | CLOWN_ZOMBIE if tomb(ctx) && small_buried(ctx) < 3 && buried(ctx, MEZUKI) > 0 => 6100.0,
                    MEZUKI => 6000.0,
                    PLAGUESPREADER_ZOMBIE => 5000.0,
                    SKULL_FLAME => 4500.0,
                    _ if part(ctx, code) => -9000.0,
                    _ if data.is_monster() => f64::from(data.attack),
                    _ => 0.0,
                })
            }
            (GOBLIN_ZOMBIE, Hint::AddToHand) => {
                let tuner = ctx.hand().iter().chain(ctx.monsters(ctx.me).iter()).any(|c| c.known() && ctx.view_data(c).is_tuner()) || buried(ctx, PLAGUESPREADER_ZOMBIE) > 0;
                let master = ctx.in_hand(ZOMBIE_MASTER) || up(ctx, ZOMBIE_MASTER);
                let heads = ctx.count_in(ctx.me, Location::Hand, BURNING_SKULL_HEAD);
                let wolves = ctx.count_in(ctx.me, Location::Hand, PLAGUE_WOLF);
                Some(match code {
                    SKULL_CONDUCTOR if heads >= 2 || wolves >= 2 => 5700.0,
                    BURNING_SKULL_HEAD if heads == 1 && ctx.in_hand(SKULL_CONDUCTOR) => 5600.0,
                    BURNING_SKULL_HEAD if heads == 0 && (up(ctx, SKULL_FLAME) || up(ctx, CALL_OF_THE_MUMMY)) => 5400.0,
                    ZOMBIE_MASTER if !master => 5200.0,
                    BEAST_OF_THE_PHARAOH if tuner && !ctx.in_hand(BEAST_OF_THE_PHARAOH) => 5000.0,
                    MEZUKI if master && buried(ctx, MEZUKI) == 0 => 4900.0,
                    CLOWN_ZOMBIE if tomb(ctx) && small_buried(ctx) < 3 => 4700.0,
                    PLAGUE_WOLF if wolves == 0 => 4500.0,
                    BURNING_SKULL_HEAD => 3000.0,
                    ZOMBIE_MASTER => 3600.0,
                    GOBLIN_ZOMBIE => 3400.0,
                    BERSERK_DRAGON => 50.0,
                    _ => f64::from(data.attack),
                })
            }
            (SKULL_CONDUCTOR, _) if ours && from == Location::Hand => Some(match code {
                BURNING_SKULL_HEAD => 9000.0,
                PLAGUE_WOLF => 8000.0,
                THE_KICK_MAN | VAMPIRE_BABY => 7000.0,
                _ => 100.0,
            }),
            (SPIRIT_OF_THE_PHARAOH, _) if from == Location::Graveyard => Some(if code == SKULL_SERVANT && ctx.in_hand(TRIANGLE_POWER) { 2300.0 } else { f64::from(data.attack) + 100.0 }),
            (BOOK_OF_LIFE, _) if !ours => Some(f64::from(data.attack.max(200 * data.level as i32))),
            (_, Hint::SpecialSummon) if data.race & races::ZOMBIE != 0 => Some(arrives(t, code, from).max(1.0)),
            (_, Hint::SynchroMaterial) if ours => Some(match code {
                BEAST_OF_THE_PHARAOH => 3000.0,
                PLAGUE_WOLF => 2500.0,
                BURNING_SKULL_HEAD => 2000.0,
                GOBLIN_ZOMBIE => 1800.0,
                SKULL_SERVANT | CLOWN_ZOMBIE => 1500.0,
                MEZUKI => 1200.0,
                PYRAMID_TURTLE => 300.0,
                _ if data.is_tuner() => 0.0,
                _ => -f64::from(ctx.card(member.at).map_or(data.attack, |c| c.attack)),
            }),
            (CATAPULT_TURTLE, Hint::Release | Hint::Tribute) if ours => {
                let card = ctx.card(member.at)?;
                let ends = card.attack / 2 >= ctx.opp_lp();
                Some(if ends { 9000.0 } else if card.level >= 8 && dealt(ctx) { 8000.0 } else { -f64::from(card.attack) })
            }
            (_, Hint::Tribute | Hint::Release) if ours => {
                let card = ctx.card(member.at)?;
                Some(match code {
                    PLAGUE_WOLF if card.attack >= 2000 => 500.0,
                    BURNING_SKULL_HEAD => 300.0,
                    GOBLIN_ZOMBIE => 400.0,
                    _ => -f64::from(card.attack),
                })
            }
            _ => None,
        }
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        t.memory.last_activated.map_or(false, |c| matches!(t.ctx.canonical(c), SPIRIT_OF_THE_PHARAOH | SKULL_CONDUCTOR | THE_FIRST_SARCOPHAGUS))
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let about = t.decision.subject.map(|c| t.ctx.canonical(c));
        (about == Some(SKULL_FLAME) && t.ctx.phase() == Some(Phase::Draw)).then(|| head_back(t))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = &t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let on = |go: bool, score: f64| if go { Response::new(score) } else { Response::no() };
        let link = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp);
        Some(match code {
            SKULL_FLAME if ctx.phase() == Some(Phase::Draw) => on(head_back(t), 150.0),
            GOBLIN_ZOMBIE | PYRAMID_TURTLE | BEAST_OF_THE_PHARAOH | SUPERSONIC_SKULL_FLAME | SPIRIT_OF_THE_PHARAOH | VAMPIRE_BABY | EVERLIVING_UNDERWORLD_CANNON | BURNING_SKULL_HEAD
                if at.location != Location::Hand && !(code == BURNING_SKULL_HEAD && planning(t)) =>
            {
                Response::new(180.0)
            }
            THE_KICK_MAN => on(buried(ctx, BIG_BANG_SHOT) > 0, 170.0),
            // He needs two of his End Phases: up as soon as his turn begins.
            THE_FIRST_SARCOPHAGUS => {
                let face_up = ctx.card(at).map_or(false, |c| c.position.face_up);
                on(face_up || !ctx.my_turn() && !up(ctx, THE_FIRST_SARCOPHAGUS) && buried(ctx, SPIRIT_OF_THE_PHARAOH) == 0, 150.0)
            }
            THE_SECOND_SARCOPHAGUS | THE_THIRD_SARCOPHAGUS => Response::new(150.0),
            A_DEAL_WITH_DARK_RULER => on(ctx.free_monster_zones(ctx.me) > 0, 170.0),
            TUTAN_MASK => on(link.is_some(), 160.0),
            LINEAGE_OF_DESTRUCTION => {
                let best = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.position.attack && c.level == 8).max_by_key(|c| c.attack);
                match best {
                    Some(c) if ctx.my_turn() && blow(ctx, c.attack) >= 1000 => Response::targeting(90.0, vec![c.at]),
                    _ => Response::no(),
                }
            }
            DEAL_OF_PHANTOM => {
                let more = 100 * ctx.graveyard(ctx.me).iter().filter(|c| c.known() && ctx.view_data(c).is_monster()).count() as i32;
                let pair = ctx.obs.battle_attacker.zip(ctx.obs.battle_target).and_then(|(a, b)| Some((ctx.card(a)?, ctx.card(b)?)));
                match pair {
                    Some((a, b)) => {
                        let (mine, his) = if a.at.controller == ctx.me { (a, b) } else { (b, a) };
                        let stat = if his.position.attack { his.attack } else { his.defense };
                        let own = if mine.position.attack { mine.attack } else { return Some(Response::no()) };
                        if his.position.face_up && own <= stat && own + more > stat { Response::targeting(85.0, vec![mine.at]) } else { Response::no() }
                    }
                    None => {
                        let direct = ctx.obs.battle_attacker.filter(|a| a.controller == ctx.me && ctx.obs.battle_target.is_none()).and_then(|a| ctx.card(a));
                        match direct {
                            Some(c) if ctx.monsters(ctx.opp).is_empty() && c.attack < ctx.opp_lp() && c.attack + more >= ctx.opp_lp() => Response::targeting(95.0, vec![c.at]),
                            _ => Response::no(),
                        }
                    }
                }
            }
            ZOMBIE_MASTER | MEZUKI | PLAGUESPREADER_ZOMBIE | BOOK_OF_LIFE | FOOLISH_BURIAL | CATAPULT_TURTLE | ROYAL_KEEPER | PLAGUE_WOLF => Response::no(),
            LIMIT_REVERSE | CALL_OF_THE_HAUNTED | PALADIN_OF_THE_CURSED_DRAGON => return None,
            _ => return None,
        })
    }
}
