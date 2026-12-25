//! The `shield-wall` theme: monsters whose DEF is the weapon.
//!
//! A wall is Set and left to be attacked: the attacker pays the difference,
//! and D2 Shield, Cross Counter and Stone Statue of the Aztecs multiply it in
//! the Damage Step. That is not yet a win, so each list has one behind it and
//! plays it from the first turn: the HEROes fuse (The Shining out of the
//! Graveyard first, Gaia out of whatever has served), the Machines switch
//! their numbers (Weapon Change, Great Spirit, Shield & Sword) and Gear Golem
//! goes past every field with 2200, the mines burn (Minefield Eruption counts
//! the Mine Golems that lie face-up, Wave-Motion Cannon counts turns), and
//! the Normal Monsters draw until Exodia is in the hand. We stop defending
//! the turn a switched wall, a Fusion or an open field makes an attack pay.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::{heroes::Heroes, machina::Machina};
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;

const ADHESIVE_EXPLOSIVE: u32 = 53828396;
const BACKUP_SOLDIER: u32 = 36280194;
const BACKUP_WARRIOR: u32 = 95637655;
const BIG_SHIELD_GARDNA: u32 = 65240384;
const BROKEN_BLOCKER: u32 = 60930169;
const CASTLE_GATE: u32 = 36931229;
const CHORUS_OF_SANCTUARY: u32 = 81380218;
const COMMAND_KNIGHT: u32 = 10375182;
const COMMON_CHARITY: u32 = 40465719;
const CONTINUOUS_DESTRUCTION_PUNCH: u32 = 68057622;
const CROSS_COUNTER: u32 = 37083210;
const D2_SHIELD: u32 = 71249758;
const DARK_ROOM_OF_NIGHTMARE: u32 = 85562745;
const DD_WARRIOR_LADY: u32 = 7572887;
const DESTRUCTION_PUNCH: u32 = 5616412;
const EMERGENCY_CALL: u32 = 213326;
const EMISSARY_OF_THE_AFTERLIFE: u32 = 75043725;
const GAIA: u32 = 16304628;
const GEAR_GOLEM: u32 = 30190809;
const GHOST_GARDNA: u32 = 59965151;
const GIANT_RAT: u32 = 97017120;
const GOBLIN_ATTACK_FORCE: u32 = 78658564;
const GORA_TURTLE: u32 = 80233946;
const GREAT_SPIRIT: u32 = 92736188;
const GREAT_TORNADO: u32 = 3642509;
const HEART_OF_THE_UNDERDOG: u32 = 35762283;
const LIMITER_REMOVAL: u32 = 23171610;
const MACHINA_FORTRESS: u32 = 5556499;
const MACHINA_GEARFRAME: u32 = 42940404;
const MACHINA_PEACEKEEPER: u32 = 78349103;
const MAGICAL_MALLET: u32 = 85852291;
const MARSHMALLON: u32 = 31305911;
const MINE_GOLEM: u32 = 76321376;
const MINEFIELD_ERUPTION: u32 = 85519211;
const MIRACLE_FUSION: u32 = 45906428;
const NEOS_ALIUS: u32 = 69884162;
const POLYMERIZATION: u32 = 24094653;
const REINFORCEMENT_OF_THE_ARMY: u32 = 32807846;
const SHATTERED_AXE: u32 = 12117532;
const SHIELD_AND_SWORD: u32 = 52097679;
const SHIELD_WARRIOR: u32 = 95360850;
const STONE_STATUE: u32 = 31812496;
const STRATOS: u32 = 40044918;
const STRONGHOLD_GUARDIAN: u32 = 23535429;
const SUPER_JUNIOR_CONFRONTATION: u32 = 29590905;
const THE_SHINING: u32 = 22061412;
const WAVE_MOTION_CANNON: u32 = 38992735;
const WEAPON_CHANGE: u32 = 10035717;
const WHITE_ELEPHANTS_GIFT: u32 = 18756904;
const WOODBORG_INPACHI: u32 = 35322812;
const WOODSMAN: u32 = 75434695;
const ZERO_GARDNA: u32 = 93816465;
const ELEMENTAL_HERO: u16 = 0x3008;
/// The five parts, which win together in the hand.
const PARTS: &[u32] = &[33396948, 70903634, 7902349, 8124921, 44519536];

#[derive(Clone, Default)]
pub struct Pilot {
    /// The zone of each Wave-Motion Cannon and the turn it came.
    cannons: Vec<(u32, u32)>,
    /// The Set Spells and Traps and the turn each was seen first.
    lying: Vec<(u32, u32, u32)>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Heroes>::default(), Box::<Machina>::default()]))
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

fn rooms(ctx: &Ctx) -> i32 {
    ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, DARK_ROOM_OF_NIGHTMARE)).count() as i32
}

/// Copies of this card seen so far, wherever they are.
fn seen(ctx: &Ctx, code: u32) -> usize {
    [Location::Hand, Location::Graveyard, Location::Banished, Location::MonsterZone, Location::SpellTrapZone].into_iter().map(|l| ctx.count_in(ctx.me, l, code)).sum()
}

fn zones_used(ctx: &Ctx) -> usize {
    ctx.spell_traps(ctx.me).iter().filter(|c| c.at.sequence < 5).count()
}

/// A Set Spell or Trap of ours with this name.
fn lies(ctx: &Ctx, code: u32) -> bool {
    ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up && ctx.is(c, code))
}

fn is_part(ctx: &Ctx, code: u32) -> bool {
    PARTS.contains(&ctx.canonical(code))
}

/// This is the deck that draws for the five parts.
fn draws_to_win(ctx: &Ctx) -> bool {
    let ours = |c: &&CardView| PARTS.contains(&code_of(ctx, c)) || matches!(code_of(ctx, c), HEART_OF_THE_UNDERDOG | WHITE_ELEPHANTS_GIFT | MAGICAL_MALLET | EMISSARY_OF_THE_AFTERLIFE);
    ctx.hand().iter().chain(&ctx.monsters(ctx.me)).chain(&ctx.spell_traps(ctx.me)).chain(&ctx.graveyard(ctx.me)).any(ours)
}

/// The parts are not all in the hand, and some may still be in the Deck.
fn parts_missing(ctx: &Ctx) -> usize {
    PARTS.iter().filter(|p| seen(ctx, **p) == 0).count()
}

/// More DEF than ATK as it stands, and not much of an attacker.
fn is_wall(card: &CardView) -> bool {
    card.defense >= 1500 && card.attack < 1400 && card.defense > card.attack
}

/// Their attacks still to come this turn, or next turn's.
fn threat(ctx: &Ctx) -> i32 {
    let held = up(ctx, GORA_TURTLE);
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && !(held && c.attack >= 1900)).map(|c| c.attack).max().unwrap_or(0)
}

/// What one attack of this strength does now: the monster it takes and the
/// Life Points. `past`: it goes at the player whatever stands there.
fn blow(ctx: &Ctx, attack: i32, past: bool) -> i32 {
    let theirs = ctx.monsters(ctx.opp);
    if !ctx.attack_locks().is_empty() || attack <= 0 {
        return 0;
    }
    if theirs.is_empty() || past {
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

/// Gear Golem may be paid to go past everything.
fn goes_past(ctx: &Ctx, card: &CardView) -> bool {
    ctx.is(card, GEAR_GOLEM) && ctx.my_lp() > 1600 && !ctx.effects_drained()
}

fn turnable(t: &Turn, at: CardRef) -> Option<usize> {
    t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at() == Some(at))
}

/// The Set card of ours with this name, to be Flip Summoned.
fn turn_up(t: &Turn, code: u32) -> Option<usize> {
    let ctx = &t.ctx;
    t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at().and_then(|a| ctx.card(a)).map_or(false, |v| !v.position.face_up && ctx.is(v, code)))
}

/// The monster that Weapon Change makes the most of this turn.
fn weapon_change<'a>(ctx: &Ctx<'a>) -> Option<(&'a CardView, i32)> {
    ctx.monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up && ctx.view_data(c).race & (races::MACHINE | races::WARRIOR) != 0)
        // A second switch in one chain would undo the first.
        .filter(|c| !ctx.obs.chain.iter().any(|l| l.controller == ctx.me && l.targets.contains(&c.at)))
        .map(|c| {
            let kneels = ctx.is(c, GOBLIN_ATTACK_FORCE) && !c.position.attack;
            let best = ctx.opp_best_attack();
            if kneels {
                // He cannot stand up this turn or the next: then he is a wall.
                let holds = c.attack > best && best > 0;
                return (c, if holds { 1100 } else { 0 });
            }
            let now = blow(ctx, c.attack, false);
            let then = blow(ctx, c.defense, goes_past(ctx, c) && ctx.my_lp() > 2400);
            // Standing up he keeps the number through their next turn.
            let stands = if c.defense >= best && c.defense >= 2000 { 200 } else { 0 };
            (c, then - now + stands)
        })
        .filter(|(c, gain)| *gain >= 1000 && c.defense > 0)
        .max_by_key(|(c, gain)| (*gain, c.defense))
}

/// Great Spirit's best target: ours to attack with its DEF, or theirs laid
/// open to an attacker of ours.
fn spirits_target<'a>(t: &Turn<'a>) -> Option<(&'a CardView, i32)> {
    let ctx = t.ctx;
    let ready = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).max().unwrap_or(0);
    let ours = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && !ctx.is(c, GREAT_SPIRIT) && ctx.view_data(c).attribute == attributes::EARTH).filter_map(|c| {
        let data = ctx.view_data(c);
        // Once switched is enough.
        let fresh = c.attack < data.defense;
        let stands = ctx.can_attack(c) || (!c.position.attack && turnable(t, c.at).is_some());
        (fresh && stands).then(|| (c, blow(&ctx, data.defense, goes_past(&ctx, c)) - blow(&ctx, c.attack, false)))
    });
    let theirs = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack && ctx.view_data(c).attribute == attributes::EARTH).filter(|c| {
        let low = ctx.view_data(c).defense;
        c.attack >= ready && low < ready && ctx.targetable(c, false)
    });
    ours.chain(theirs.map(|c| (c, ctx.threat(c)))).filter(|(_, gain)| *gain >= 900).max_by_key(|(_, gain)| *gain)
}

/// Shield & Sword: what this turn's battle gains when all face-up numbers
/// are switched, against what it does as they stand.
fn sword(t: &Turn) -> i32 {
    let ctx = t.ctx;
    if !ctx.main1() || !t.has(ChoiceKind::EnterBattle) || !ctx.attack_locks().is_empty() {
        return 0;
    }
    let fights = |swap: bool| -> i32 {
        let mut ours: Vec<(i32, bool)> = ctx
            .monsters(ctx.me)
            .into_iter()
            .filter(|c| c.position.face_up)
            .filter(|c| ctx.can_attack(c) || (swap && !c.position.attack && turnable(t, c.at).is_some()))
            .map(|c| {
                let data = ctx.view_data(c);
                // Whoever Weapon Change has switched keeps those numbers.
                let kept = c.attack == data.defense && c.defense == data.attack;
                (if swap && !kept { c.attack - data.attack + data.defense } else { c.attack }, goes_past(&ctx, c))
            })
            .collect();
        ours.sort_unstable();
        let mut theirs: Vec<(i32, i32, i32)> = ctx
            .monsters(ctx.opp)
            .into_iter()
            .map(|c| {
                let data = ctx.view_data(c);
                if !c.position.face_up {
                    return (1500, 700, 0);
                }
                let (attack, defense) = if swap { (c.attack - data.attack + data.defense, c.defense - data.defense + data.attack) } else { (c.attack, c.defense) };
                (if c.position.attack { attack } else { defense }, ctx.threat(c), i32::from(c.position.attack))
            })
            .collect();
        theirs.sort_unstable_by_key(|c| -c.1);
        let mut total = 0;
        let mut golems = 0;
        let mut rest: Vec<i32> = Vec::new();
        for (attack, past) in ours {
            // The Golem of 2200 is better spent on the player.
            if past && attack >= 1500 && (800 * (golems + 1)) + 800 < ctx.my_lp() && !theirs.is_empty() {
                golems += 1;
                total += attack - 400;
            } else {
                rest.push(attack);
            }
        }
        for attack in rest {
            if let Some(k) = theirs.iter().position(|c| attack > c.0) {
                let (stat, worth, open) = theirs.remove(k);
                total += worth + if open == 1 { attack - stat } else { 0 };
            } else if theirs.is_empty() {
                total += attack;
            }
        }
        total
    };
    fights(true) - fights(false)
}

/// The three Fusion Monsters, by what each asks for beside a HERO.
const FUSIONS: [(u32, u32); 3] = [(THE_SHINING, attributes::LIGHT), (GREAT_TORNADO, attributes::WIND), (GAIA, attributes::EARTH)];

/// What it costs to use this card as material.
fn material(ctx: &Ctx, card: &CardView) -> f64 {
    match card.at.location {
        Location::Graveyard => 0.0,
        Location::MonsterZone if card.position.face_up && !ctx.can_attack(card) && !is_wall(card) => 350.0,
        Location::MonsterZone if !card.position.face_up => 900.0,
        Location::MonsterZone => f64::from(card.attack.max(card.defense)) * 0.7,
        _ => match code_of(ctx, card) {
            NEOS_ALIUS | GOBLIN_ATTACK_FORCE => 1000.0,
            STRATOS => 900.0,
            BIG_SHIELD_GARDNA => 800.0,
            _ => 600.0,
        },
    }
}

/// The best Fusion Summon there is with Miracle Fusion, or with
/// Polymerization: its worth less its price.
fn fusion(ctx: &Ctx, miracle: bool) -> Option<(f64, u32)> {
    let mut pool = ctx.monsters(ctx.me);
    pool.extend(if miracle { ctx.graveyard(ctx.me) } else { ctx.hand() });
    pool.retain(|c| c.known() && ctx.view_data(c).is_monster());
    let hero = |c: &CardView| ctx.view_data(c).in_set(ELEMENTAL_HERO);
    let banished = ctx.banished(ctx.me).into_iter().filter(|c| c.known() && hero(c)).count() as f64;
    let fresh = ctx.main1() && ctx.obs.turn > 1;
    let theirs: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).collect();
    let best = theirs.iter().map(|c| c.attack).max().unwrap_or(0) as f64;
    let mut found: Option<(f64, u32)> = None;
    for (code, attribute) in FUSIONS {
        for a in pool.iter().filter(|c| hero(c)) {
            for b in pool.iter().filter(|b| b.at != a.at && ctx.view_data(b).attribute & attribute != 0) {
                let heroes = 1.0 + f64::from(u8::from(hero(b)));
                let worth = match code {
                    THE_SHINING => 2900.0 + 300.0 * (banished + if miracle { heroes } else { 0.0 }),
                    GREAT_TORNADO => 2800.0 + if fresh { theirs.iter().map(|c| f64::from(c.attack)).sum::<f64>() / 4.0 } else { 0.0 },
                    _ => 2300.0 + if fresh { best / 2.0 } else { 0.0 } + if best >= 2300.0 && fresh { 400.0 } else { 0.0 } - if miracle { 100.0 * heroes } else { 0.0 },
                };
                let score = worth - material(ctx, a) - material(ctx, b);
                if found.map_or(true, |f| score > f.0) {
                    found = Some((score, code));
                }
            }
        }
    }
    found
}

/// Damage of all the Mine Golems that are face-up, and those that could be.
fn eruption(ctx: &Ctx, golems: usize) -> i32 {
    if golems == 0 { 0 } else { 1000 * golems as i32 + 300 * rooms(ctx) }
}

fn golems_up(ctx: &Ctx) -> usize {
    ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, MINE_GOLEM)).count()
}

/// The attack that is under way on a monster of ours in Defense Position.
fn on_a_wall<'a>(ctx: &Ctx<'a>) -> Option<(&'a CardView, &'a CardView)> {
    let (attacker, target) = ctx.incoming_attack()?;
    target.filter(|c| !c.position.attack).map(|c| (attacker, c))
}

impl Pilot {
    /// Keeps the turns our lasting cards were first seen.
    fn note(&mut self, ctx: &Ctx) {
        let here: Vec<(u32, u32, bool)> = ctx.spell_traps(ctx.me).iter().map(|c| (c.at.sequence, code_of(ctx, c), c.position.face_up)).collect();
        self.cannons.retain(|(seq, _)| here.iter().any(|(s, code, face_up)| s == seq && *code == WAVE_MOTION_CANNON && *face_up));
        self.lying.retain(|(seq, code, _)| here.iter().any(|(s, c, face_up)| s == seq && c == code && !face_up));
        for (seq, code, face_up) in here {
            if face_up && code == WAVE_MOTION_CANNON && !self.cannons.iter().any(|(s, _)| *s == seq) {
                self.cannons.push((seq, ctx.obs.turn));
            }
            if !face_up && !self.lying.iter().any(|(s, _, _)| *s == seq) {
                self.lying.push((seq, code, ctx.obs.turn));
            }
        }
    }

    /// The Standby Phases of ours this Cannon has seen.
    fn cannon(&self, ctx: &Ctx, seq: u32) -> i32 {
        let since = self.cannons.iter().find(|(s, _)| *s == seq).map_or(ctx.obs.turn, |(_, turn)| *turn);
        ((ctx.obs.turn.saturating_sub(since) + 1) / 2) as i32
    }

    fn cannons_damage(&self, ctx: &Ctx) -> i32 {
        self.cannons.iter().map(|(seq, _)| self.cannon(ctx, *seq)).filter(|n| *n > 0).map(|n| 1000 * n + 300 * rooms(ctx)).sum()
    }

    /// A Set Trap of this name that may be used now.
    fn ready(&self, ctx: &Ctx, code: u32) -> bool {
        self.lying.iter().any(|(_, c, turn)| *c == code && *turn < ctx.obs.turn)
    }
}

/// Our Main Phase, its open windows with it: what waits must be hidden there
/// too, because the plan of the Main Phase answers them.
fn planning(t: &Turn) -> bool {
    t.decision.kind == DecisionKind::Idle
        || matches!(t.decision.kind, DecisionKind::Chain { triggers: false, .. }) && t.ctx.my_turn() && t.ctx.obs.chain.is_empty() && matches!(t.ctx.phase(), Some(Phase::Main1 | Phase::Main2))
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            _ if is_part(ctx, code) => 100_000,
            HEART_OF_THE_UNDERDOG => 9000,
            // They stand for what they take with them, or for what is behind.
            BIG_SHIELD_GARDNA => 1700,
            WOODBORG_INPACHI => 500,
            ADHESIVE_EXPLOSIVE => 1000,
            STRONGHOLD_GUARDIAN | ZERO_GARDNA => 600,
            BACKUP_WARRIOR => 1500,
            GREAT_SPIRIT => 1100,
            GEAR_GOLEM => 1900,
            CASTLE_GATE => 1300,
            MINE_GOLEM => 1500,
            WEAPON_CHANGE => 1500,
            WAVE_MOTION_CANNON => 1800,
            MINEFIELD_ERUPTION => 1500,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        match choice.kind {
            // The parts are for the hand.
            ChoiceKind::NormalSummon | ChoiceKind::SetMonster if is_part(ctx, code) => true,
            ChoiceKind::Activate if choice.at().map_or(false, |a| a.controller == ctx.me) && planning(t) => match code {
                MIRACLE_FUSION => fusion(ctx, true).map_or(true, |f| f.0 < 1500.0),
                POLYMERIZATION => fusion(ctx, false).map_or(true, |f| f.0 < 1300.0),
                SHIELD_AND_SWORD => sword(t) < 1500,
                // More than two hold no more zones than they are worth.
                DARK_ROOM_OF_NIGHTMARE | WAVE_MOTION_CANNON if choice.at().map(|a| a.location) == Some(Location::Hand) => zones_used(ctx) >= 4 && ctx.hand().iter().any(|c| ctx.view_data(c).is_trap()),
                CHORUS_OF_SANCTUARY => up(ctx, CHORUS_OF_SANCTUARY),
                CONTINUOUS_DESTRUCTION_PUNCH => up(ctx, CONTINUOUS_DESTRUCTION_PUNCH),
                WEAPON_CHANGE if choice.at().map(|a| a.location) == Some(Location::Hand) => up(ctx, WEAPON_CHANGE) && zones_used(ctx) >= 2,
                GEAR_GOLEM => {
                    let golem = t.view(choice);
                    let paid = golem.map_or(false, |c| ctx.can_attack(c) && (c.attack >= 1500 && ctx.my_lp() > 1600 || c.attack >= ctx.opp_lp()));
                    !paid || ctx.monsters(ctx.opp).is_empty()
                }
                _ => false,
            },
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        self.note(&ctx);
        // What draws, burns or switches every turn comes first.
        for code in [HEART_OF_THE_UNDERDOG, DARK_ROOM_OF_NIGHTMARE, WAVE_MOTION_CANNON, CHORUS_OF_SANCTUARY, CONTINUOUS_DESTRUCTION_PUNCH, WEAPON_CHANGE] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                if code != HEART_OF_THE_UNDERDOG || zones_used(&ctx) < 4 {
                    return t.pick(i);
                }
            }
        }
        // The last Life Points, by effects alone.
        let set_golems: Vec<CardRef> = ctx.monsters(ctx.me).iter().filter(|c| !c.position.face_up && ctx.is(c, MINE_GOLEM) && turnable(t, c.at).is_some()).map(|c| c.at).collect();
        let golems = golems_up(&ctx) + set_golems.len();
        let erupts = if self.ready(&ctx, MINEFIELD_ERUPTION) { eruption(&ctx, golems) } else { 0 };
        let fired = self.cannons_damage(&ctx);
        if fired > 0 && (fired + erupts >= ctx.opp_lp() || self.cannons.iter().any(|(seq, _)| self.cannon(&ctx, *seq) >= 6)) {
            if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::Activate && c.at().map_or(false, |a| a.location == Location::SpellTrapZone && a.controller == ctx.me) && c.code().map(|x| ctx.canonical(x)) == Some(WAVE_MOTION_CANNON)) {
                return t.pick(i);
            }
        }
        // Two mines go off together before they are taken.
        if erupts >= 2000 || erupts >= ctx.opp_lp() {
            if let Some(at) = set_golems.first() {
                if let Some(i) = turnable(t, *at) {
                    return t.pick(i);
                }
            }
            if let Some(i) = t.activate(MINEFIELD_ERUPTION) {
                return t.pick(i);
            }
        }
        if let Some(i) = self.throw(t) {
            return Some(i);
        }
        if let Some(i) = draw(t) {
            return Some(i);
        }
        if let Some(i) = switch(t) {
            return Some(i);
        }
        // Stratos asks first; then the Fusion Summon, before the battle.
        if !(ctx.in_hand(STRATOS) && !ctx.obs.summon_used) && !ctx.in_hand(EMERGENCY_CALL) {
            for spell in [MIRACLE_FUSION, POLYMERIZATION] {
                if let Some(i) = t.activate(spell) {
                    return t.pick(i);
                }
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // A wall that stands and has nothing to attack lies down again.
        let waits = !(ctx.main1() && t.has(ChoiceKind::EnterBattle));
        let low = ctx.monsters(ctx.me).into_iter().find(|c| {
            let idle = waits || c.attack < 1000 || blow(&ctx, c.attack, false) == 0;
            let throws = ctx.is(c, CASTLE_GATE) && t.choices().any(|(_, k)| k.kind == ChoiceKind::Activate && k.at() == Some(c.at));
            c.position.face_up && c.position.attack && is_wall(c) && idle && !throws && turnable(t, c.at).is_some()
        });
        if let Some(i) = low.and_then(|c| turnable(t, c.at)) {
            return t.pick(i);
        }
        // What neither wins nor holds is changed for new cards.
        if let Some(i) = t.activate(MAGICAL_MALLET) {
            if ctx.hand().iter().filter(|c| returned(&ctx, c)).count() >= 2 {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        let data = ctx.data(code);
        let summons = choice.kind == ChoiceKind::NormalSummon;
        let threat = threat(ctx);
        let first = ctx.obs.turn == 1;
        let open = ctx.monsters(ctx.opp).is_empty();
        // A wall: what it holds, and what an attack on it pays.
        let pays = [D2_SHIELD, CROSS_COUNTER, DESTRUCTION_PUNCH].iter().any(|c| lies(ctx, *c) || ctx.in_hand(*c));
        let raised = if up(ctx, CHORUS_OF_SANCTUARY) { 500 } else { 0 };
        let lying = ctx.monsters(ctx.me).iter().filter(|c| !c.position.attack && c.defense.max(ctx.view_data(c).defense) >= 1500).count();
        let wall = |bonus: f64| -> Option<f64> {
            let defense = data.defense + raised;
            let holds = defense >= threat;
            (!summons).then_some(if holds { 2350.0 } else { 1100.0 } + f64::from(defense) / 10.0 + bonus + if pays { 200.0 } else { 0.0 } - 250.0 * lying as f64)
        };
        // An attacker: when its attack does something, or it stands above
        // what they have.
        let attacker = |attack: i32| -> Option<f64> {
            let does = if first { 0 } else { blow(ctx, attack, false) };
            if !summons {
                None
            } else if does >= 900 {
                Some(2850.0 + f64::from(does) / 10.0)
            } else if attack >= threat.max(1500) {
                Some(2200.0 + f64::from(attack) / 10.0)
            } else {
                None
            }
        };
        Some(match code {
            _ if is_part(ctx, code) => None,
            STRATOS => summons.then_some(3600.0),
            NEOS_ALIUS => attacker(1900).or(if !summons && threat > 0 && ctx.monsters(ctx.me).is_empty() { Some(500.0) } else { None }),
            GOBLIN_ATTACK_FORCE => attacker(2300),
            WOODSMAN => wall(if ctx.in_hand(POLYMERIZATION) { 0.0 } else { 200.0 }),
            BIG_SHIELD_GARDNA | STONE_STATUE => wall(150.0),
            GHOST_GARDNA | SHIELD_WARRIOR => wall(0.0),
            // Before a battle that takes nothing from us: one turn.
            ZERO_GARDNA => (summons && ctx.opp_attack_potential() >= 1500 && ctx.monsters(ctx.me).is_empty()).then_some(900.0),
            STRONGHOLD_GUARDIAN => (!summons && !open && ctx.monsters(ctx.me).is_empty()).then_some(800.0),
            MACHINA_GEARFRAME => summons.then_some(3500.0),
            GEAR_GOLEM => wall(if up(ctx, WEAPON_CHANGE) || ctx.in_hand(WEAPON_CHANGE) { 350.0 } else { 100.0 }),
            GREAT_SPIRIT => {
                let golem = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, GEAR_GOLEM));
                (!summons).then_some(if golem { 2900.0 } else if threat <= 1500 { 2300.0 } else { 1200.0 })
            }
            // Whoever attacks him is gone two turns later.
            ADHESIVE_EXPLOSIVE => (!summons).then_some(if open || first { 2560.0 } else { 2750.0 }),
            MACHINA_PEACEKEEPER => (!summons).then_some(1500.0),
            MINE_GOLEM => wall(if lies(ctx, BROKEN_BLOCKER) || ctx.in_hand(BROKEN_BLOCKER) { 250.0 } else { 100.0 }),
            GORA_TURTLE => {
                let theirs = ctx.monsters(ctx.opp);
                let held = theirs.iter().any(|c| c.position.face_up && c.attack >= 1900);
                let free = theirs.iter().any(|c| c.position.face_up && c.attack > 1100 && c.attack < 1900);
                if summons { (held && !free).then_some(3000.0) } else { Some(700.0) }
            }
            MARSHMALLON => (!summons).then_some(2500.0),
            // On an open field he attacks; else he is there to fall.
            GIANT_RAT if open && !first && summons => Some(2980.0),
            // Battle does not destroy it: for the Tribute of whoever has served.
            CASTLE_GATE => {
                let served = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && !is_wall(c) && !ctx.view_data(c).is_extra());
                (!summons && served && threat >= 1900 && !up(ctx, CASTLE_GATE)).then_some(2650.0)
            }
            EMISSARY_OF_THE_AFTERLIFE => {
                let missing = parts_missing(ctx) > 0;
                // He runs into something bigger, and a part comes.
                let runs = !first && !open && ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.position.attack && c.attack >= 1600 && c.attack <= 2800);
                if summons {
                    if (runs && missing && ctx.my_lp() > 3500) || (open && !first) { Some(3000.0) } else { attacker(1600).map(|s| s - 200.0) }
                } else {
                    missing.then_some(2700.0)
                }
            }
            _ if !data.is(types::EFFECT) && data.is_monster() && data.defense >= 1500 && data.attack < 1400 && data.tributes() == 0 => wall(0.0),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = &t.ctx;
        (ctx.canonical(choice.code()?) == BACKUP_WARRIOR).then_some(true)
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = &t.ctx;
        // A wall is turned up by whoever attacks it, never by us: the plans
        // above ask for the change themselves.
        let ends = ctx.monsters(ctx.opp).is_empty() && ctx.monsters(ctx.me).iter().map(|c| c.attack.max(0)).sum::<i32>() >= ctx.opp_lp();
        card.position.attack || !is_wall(card) || (ends && card.position.face_up)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = &t.ctx;
        let code = ctx.canonical(code);
        let data = ctx.data(code);
        let fights = ctx.my_turn() && ctx.main1() && ctx.obs.turn > 1;
        Some(match code {
            GAIA | THE_SHINING | GREAT_TORNADO if fights => Position::FACE_UP_ATTACK,
            GAIA if ctx.opp_best_attack() > 2200 => Position::FACE_UP_DEFENSE,
            MACHINA_FORTRESS => Position::FACE_UP_ATTACK,
            _ if data.defense >= 1500 && data.attack < 1400 => Position::FACE_UP_DEFENSE,
            _ => return None,
        })
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // His fall is a part in the hand.
        let runs = ctx.is(attacker, EMISSARY_OF_THE_AFTERLIFE) && parts_missing(ctx) > 0 && target.position.face_up && target.position.attack;
        let price = target.attack - attacker.attack;
        (runs && price >= 0 && price <= 1300 && ctx.my_lp() > 3000 + price).then_some(Outcome::Win { trick: false })
    }

    fn wants_battle(&self, t: &Turn) -> Option<bool> {
        let ctx = &t.ctx;
        // Walls of the drawing deck stay where they are.
        (draws_to_win(ctx) && ctx.monsters(ctx.me).iter().all(|c| !ctx.can_attack(c) || is_wall(c))).then_some(false)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = &t.ctx;
        let hint = t.decision.hint;
        let code = ctx.canonical(member.code?);
        let mine = member.at.controller == ctx.me;
        let by = t.memory.last_activated.map_or(0, |c| ctx.canonical(c));
        if !mine {
            return None;
        }
        if is_part(ctx, code) {
            return Some(if hint.is_gain() || member.at.location == Location::Graveyard { 50_000.0 } else { -100_000.0 });
        }
        if member.at.location == Location::Extra && matches!(hint, Hint::SpecialSummon | Hint::Confirm) {
            let best = fusion(ctx, by == MIRACLE_FUSION).map(|f| f.1);
            return Some(if best == Some(code) { 9000.0 } else { f64::from(ctx.data(code).attack) });
        }
        if hint == Hint::FusionMaterial {
            let card = ctx.card(member.at)?;
            let hero = ctx.view_data(card).in_set(ELEMENTAL_HERO);
            let destination = t.memory.fusion_selection.as_ref().map(|f| f.destination);
            // The Shining counts the HEROes banished; Gaia leaves them there.
            let kept = match destination {
                Some(THE_SHINING) if member.at.location == Location::Graveyard => if hero { 100.0 } else { 0.0 },
                _ => if hero { -100.0 } else { 0.0 },
            };
            return Some(kept - material(ctx, card));
        }
        match (by, hint) {
            (MAGICAL_MALLET, Hint::ToDeck) => {
                let card = ctx.card(member.at)?;
                Some(if returned(ctx, card) { 500.0 } else { -500.0 })
            }
            // A wall of the hand, the one that is worth least.
            (COMMON_CHARITY, Hint::Banish) => Some(-f64::from(ctx.data(code).defense)),
            (BACKUP_SOLDIER, _) if member.at.location == Location::Graveyard => Some(f64::from(ctx.data(code).defense)),
            (EMERGENCY_CALL | REINFORCEMENT_OF_THE_ARMY | STRATOS, Hint::AddToHand) => Some(self.fetch(ctx, code, by)),
            (GIANT_RAT, Hint::SpecialSummon) => rat(t, code),
            (CASTLE_GATE, Hint::Release) => {
                let card = ctx.card(member.at)?;
                Some(f64::from(ctx.view_data(card).attack) - if card.position.face_up { 0.0 } else { 900.0 } - if is_wall(card) { 600.0 } else { 0.0 })
            }
            _ => None,
        }
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        t.memory.last_activated.map(|c| t.ctx.canonical(c)) == Some(MAGICAL_MALLET) && t.decision.hint == Hint::ToDeck
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = &t.ctx;
        if t.memory.last_activated.map(|c| ctx.canonical(c)) != Some(STRATOS) {
            return None;
        }
        // Two of their Spells and Traps are worth the search, one is not.
        let others = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && ctx.view_data(c).in_set(0x8)).count().saturating_sub(1);
        let broken = others.min(ctx.spell_traps(ctx.opp).len());
        let wanted = if broken >= 2 { 1 } else { 2 };
        t.choices().find(|(_, c)| c.description & 0xf == wanted).map(|(i, _)| i)
    }

    fn allow_repeated_chain(&self, t: &Turn, index: usize) -> bool {
        t.choice(index).code().map(|c| t.ctx.canonical(c)) == Some(HEART_OF_THE_UNDERDOG) && t.ctx.phase() == Some(Phase::Draw)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = &t.ctx;
        self.note(ctx);
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let link = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp);
        let dies = link.map_or(false, |l| l.targets.contains(&at) || staples::destroys(ctx, l, at));
        let his_end = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
        let attack = ctx.incoming_attack();
        let hurts = attack.map_or(false, |(a, x)| ctx.attack_hurts(a, x));
        let on = |go: bool, score: f64| if go { Response::new(score) } else { Response::no() };
        Some(match code {
            HEART_OF_THE_UNDERDOG if at.location == Location::SpellTrapZone => {
                let pending = ctx.obs.chain.iter().filter(|l| l.controller == ctx.me && ctx.canonical(l.code) == HEART_OF_THE_UNDERDOG).count() as u32;
                on(ctx.deck_size(ctx.me) > pending + 1, 150.0)
            }
            WEAPON_CHANGE if at.location == Location::SpellTrapZone => match weapon_change(ctx) {
                Some((card, _)) if ctx.my_lp() > 1400 && ctx.phase() == Some(Phase::Standby) => Response::targeting(70.0, vec![card.at]),
                _ => Response::no(),
            },
            GREAT_SPIRIT => match spirits_target(t) {
                Some((card, _)) => Response::targeting(110.0, vec![card.at]),
                None => Response::no(),
            },
            // What the attacker pays grows by the wall's own DEF, and the
            // wall stands: on the one that is under attack.
            D2_SHIELD => match on_a_wall(ctx) {
                Some((attacker, wall)) if wall.position.face_up && attacker.attack > 0 => {
                    let base = ctx.view_data(wall).defense;
                    let twice = if ctx.is(wall, STONE_STATUE) { 2 } else { 1 };
                    let saved = attacker.attack >= wall.defense && 2 * base > attacker.attack;
                    let more = (2 * base - attacker.attack).max(0) * twice - (wall.defense - attacker.attack).max(0) * twice;
                    let doubled = wall.defense >= 2 * base;
                    if !doubled && (saved && base >= 1500 || more >= 1500 || more >= ctx.opp_lp()) { Response::targeting(92.0, vec![wall.at]) } else { Response::no() }
                }
                _ => Response::no(),
            },
            CROSS_COUNTER | DESTRUCTION_PUNCH => on(true, 82.0),
            STRONGHOLD_GUARDIAN => match on_a_wall(ctx) {
                Some((attacker, wall)) => {
                    let saved = attacker.attack > wall.defense && attacker.attack < wall.defense + 1500 && ctx.view_data(wall).defense >= 1000;
                    let ends = wall.defense + 1500 - attacker.attack >= ctx.opp_lp();
                    on(saved && !lies(ctx, D2_SHIELD) || ends, 60.0)
                }
                None => Response::no(),
            },
            SHIELD_WARRIOR if at.location == Location::Graveyard => {
                let ours = [ctx.battle_attacker(), ctx.battle_target()].into_iter().flatten().find(|c| c.at.controller == ctx.me);
                let theirs = [ctx.battle_attacker(), ctx.battle_target()].into_iter().flatten().find(|c| c.at.controller == ctx.opp);
                let falls = match (ours, theirs) {
                    (Some(a), Some(b)) => b.attack >= ctx.battle_stat(a) && (a.position.attack || b.attack > a.defense) && a.attack.max(a.defense) >= 1700,
                    _ => false,
                };
                on(falls, 72.0)
            }
            GHOST_GARDNA if at.location == Location::MonsterZone && attack.is_some() && ctx.obs.battle_target != Some(at) => {
                let ghost = ctx.card(at)?;
                let (attacker, target) = attack?;
                let worth = target.map_or(0, |c| c.attack.max(c.defense));
                let holds = !ghost.position.attack && ghost.defense >= attacker.attack;
                on(hurts && (holds || !ghost.position.attack && worth >= 1900), 88.0)
            }
            ZERO_GARDNA => on(hurts, 76.0),
            BROKEN_BLOCKER => on(true, 90.0),
            MINEFIELD_ERUPTION => {
                let golems = golems_up(ctx);
                let falls = attack.and_then(|(a, x)| x.filter(|c| ctx.is(c, MINE_GOLEM)).filter(|_| ctx.attack_hurts(a, x))).is_some();
                let swept = link.map_or(false, |l| ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, MINE_GOLEM) && (l.targets.contains(&c.at) || staples::doomed(ctx, l, c.at))));
                let alone = golems == 1 && lies(ctx, BROKEN_BLOCKER);
                let ends = eruption(ctx, golems) >= ctx.opp_lp();
                on(golems > 0 && (ends || dies || swept || golems >= 2 && (his_end || falls || ctx.my_turn()) || falls && !alone), 86.0)
            }
            SHATTERED_AXE => {
                let best = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.attack >= 1800 && ctx.targetable(c, true)).max_by_key(|c| c.attack);
                match best {
                    Some(c) if his_end || hurts || dies => Response::targeting(45.0, vec![c.at]),
                    _ => Response::no(),
                }
            }
            SUPER_JUNIOR_CONFRONTATION => {
                let theirs = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack).map(|c| c.attack).min().unwrap_or(0);
                let ours = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && !c.position.attack).map(|c| c.defense).min();
                // The whole Battle Phase ends with it.
                on(ours.is_some() && (hurts || ours.unwrap_or(0) >= theirs + 1000), 79.0)
            }
            BACKUP_SOLDIER => {
                let parts = ctx.graveyard(ctx.me).iter().filter(|c| c.known() && is_part(ctx, code_of(ctx, c))).count();
                let walls = ctx.graveyard(ctx.me).iter().filter(|c| c.known() && !ctx.view_data(c).is(types::EFFECT) && ctx.view_data(c).is_monster() && ctx.view_data(c).attack <= 1500).count();
                on(parts > 0 || dies || (his_end && walls >= 3 && ctx.hand().len() <= 3), 55.0)
            }
            _ => return None,
        })
    }
}

impl Pilot {
    /// Castle Gate throws whoever has served, a turn at a time.
    fn throw(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let i = t.activate(CASTLE_GATE)?;
        let ready: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.is(c, CASTLE_GATE) && ctx.view_data(c).level <= 5 && ctx.view_data(c).attack > 0).collect();
        let best = ready.iter().map(|c| ctx.view_data(c).attack).max().unwrap_or(0) + 300 * rooms(&ctx);
        let served = |c: &&&CardView| c.position.face_up && !is_wall(c) && !(ctx.is(c, GORA_TURTLE) && ctx.opp_best_attack() >= 1900);
        let after = !(ctx.main1() && t.has(ChoiceKind::EnterBattle)) || ctx.monsters(ctx.me).iter().all(|c| !ctx.can_attack(c) || blow(&ctx, c.attack, false) == 0);
        if best >= ctx.opp_lp() || (after && ready.iter().any(|c| served(&c))) {
            return t.pick(i);
        }
        None
    }

    /// What Emergency Call, Reinforcement of the Army and Stratos bring.
    fn fetch(&self, ctx: &Ctx, code: u32, by: u32) -> f64 {
        let fuses = ctx.in_hand(MIRACLE_FUSION) || ctx.in_hand(POLYMERIZATION);
        let big = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.attack >= 2300);
        let open = blow(ctx, 2300, false) >= 900;
        match code {
            STRATOS if by != STRATOS && !ctx.in_hand(STRATOS) => 9000.0,
            DD_WARRIOR_LADY if big => 6000.0,
            GOBLIN_ATTACK_FORCE if open && !ctx.in_hand(GOBLIN_ATTACK_FORCE) => 5500.0,
            NEOS_ALIUS => if ctx.in_hand(NEOS_ALIUS) { 3500.0 } else { 5000.0 },
            WOODSMAN => if fuses || ctx.in_hand(WOODSMAN) { 3000.0 } else { 4000.0 },
            BIG_SHIELD_GARDNA if !ctx.in_hand(BIG_SHIELD_GARDNA) => 4500.0,
            COMMAND_KNIGHT => 2000.0,
            _ => 1000.0,
        }
    }
}

/// A card Magical Mallet shuffles back: not a part, not an engine, not the
/// one wall this turn or the next needs.
fn returned(ctx: &Ctx, card: &CardView) -> bool {
    let code = code_of(ctx, card);
    if is_part(ctx, code) || matches!(code, HEART_OF_THE_UNDERDOG | WHITE_ELEPHANTS_GIFT | EMISSARY_OF_THE_AFTERLIFE | COMMON_CHARITY | MAGICAL_MALLET) {
        return false;
    }
    let data = ctx.view_data(card);
    if data.is_monster() {
        let better = ctx.hand().into_iter().filter(|c| ctx.view_data(c).is_monster() && !is_part(ctx, code_of(ctx, c)));
        let best = better.max_by_key(|c| (ctx.view_data(c).tributes() == 0, ctx.view_data(c).defense, c.at.sequence));
        return best.map(|c| c.at) != Some(card.at);
    }
    false
}

/// The deck of the five parts turns a wall into two cards.
fn draw(t: &mut Turn) -> Option<usize> {
    let ctx = t.ctx;
    let i = t.activate(WHITE_ELEPHANTS_GIFT);
    let normal = |c: &CardView| !ctx.view_data(c).is(types::EFFECT) && ctx.view_data(c).is_monster();
    if ctx.deck_size(ctx.me) < 3 {
        return None;
    }
    if let Some(i) = i {
        let worst = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && normal(c) && c.attack < 1500).min_by_key(|c| (c.defense, c.attack));
        if let Some(c) = worst {
            return t.pick_targeting(i, vec![c.at]);
        }
    }
    // One that lies Set is turned up for it when another takes its place.
    if ctx.in_hand(WHITE_ELEPHANTS_GIFT) && !ctx.wasted(WHITE_ELEPHANTS_GIFT) && draws_to_win(&ctx) {
        let next = !ctx.obs.summon_used && ctx.hand().iter().any(|c| normal(c) && ctx.view_data(c).tributes() == 0 && !is_part(&ctx, code_of(&ctx, c)));
        let lying = ctx.monsters(ctx.me).into_iter().filter(|c| !c.position.face_up && normal(c)).min_by_key(|c| ctx.view_data(c).defense)?;
        if next || ctx.monsters(ctx.me).len() >= 2 || ctx.monsters(ctx.opp).is_empty() {
            let i = turnable(t, lying.at)?;
            return t.pick(i);
        }
    }
    None
}

/// Weapon Change has asked already; the rest of the switches, and the blows
/// they are for.
fn switch(t: &mut Turn) -> Option<usize> {
    let ctx = t.ctx;
    if !ctx.main1() || !t.has(ChoiceKind::EnterBattle) {
        // He lies down again when his work is done.
        let i = t.activate_from(GREAT_SPIRIT, Location::MonsterZone)?;
        return t.pick(i);
    }
    // Whoever has the number of an attacker now stands up.
    let strong = ctx.monsters(ctx.me).into_iter().find(|c| {
        c.position.face_up && !c.position.attack && c.attack >= 1500 && turnable(t, c.at).is_some() && (goes_past(&ctx, c) || blow(&ctx, c.attack, false) > 0)
    });
    if let Some(i) = strong.and_then(|c| turnable(t, c.at)) {
        return t.pick(i);
    }
    if let Some((target, _)) = spirits_target(t) {
        if let Some(i) = turn_up(t, GREAT_SPIRIT) {
            // What is to attack stands first.
            if target.at.controller == ctx.me && !target.position.attack {
                if let Some(k) = turnable(t, target.at) {
                    return t.pick(k);
                }
            }
            return t.pick(i);
        }
    }
    if let Some(i) = t.activate_from(GREAT_SPIRIT, Location::MonsterZone) {
        return t.pick(i);
    }
    if sword(t) >= 1500 {
        if let Some(i) = t.activate(SHIELD_AND_SWORD) {
            let low = ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && !c.position.attack && ctx.view_data(c).defense >= 1500 && turnable(t, c.at).is_some());
            let step = low.and_then(|c| turnable(t, c.at)).unwrap_or(i);
            return t.pick(step);
        }
    }
    if let Some(i) = t.activate_from(GEAR_GOLEM, Location::MonsterZone) {
        return t.pick(i);
    }
    // Doubled, the Golems that go past everything end it.
    let past: i32 = t.memory.activated.iter().filter(|c| ctx.canonical(**c) == GEAR_GOLEM).count().min(1) as i32
        * ctx.monsters(ctx.me).into_iter().filter(|c| ctx.is(c, GEAR_GOLEM) && ctx.can_attack(c)).map(|c| c.attack).max().unwrap_or(0);
    if 2 * past >= ctx.opp_lp() && past < ctx.opp_lp() {
        if let Some(i) = t.activate(LIMITER_REMOVAL) {
            return t.pick(i);
        }
    }
    None
}

/// What Giant Rat brings: in our own turn a thrower or a mine, in theirs
/// something for the attackers that still come.
fn rat(t: &Turn, code: u32) -> Option<f64> {
    let ctx = &t.ctx;
    let coming = if ctx.my_turn() {
        ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up && c.attack >= 1500).count()
    } else {
        ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up && c.position.attack && c.battles == 0 && ctx.obs.battle_attacker != Some(c.at)).count()
    };
    let fodder = ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0 && ctx.view_data(c).attack >= 1000);
    let switches = up(ctx, WEAPON_CHANGE);
    Some(match code {
        GEAR_GOLEM if switches && coming == 0 => 9000.0,
        CASTLE_GATE if coming == 0 && !up(ctx, CASTLE_GATE) && fodder => 8800.0,
        GIANT_RAT if coming > 0 => 8500.0,
        MACHINA_PEACEKEEPER => 7000.0,
        MINE_GOLEM => 6000.0,
        GIANT_RAT => 5000.0,
        GREAT_SPIRIT => 4000.0,
        _ => return None,
    })
}
