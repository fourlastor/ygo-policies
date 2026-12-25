//! The `about-turn` theme: battle positions.
//!
//! An attacker laid down is nothing, a wall stood up is nothing, and three
//! kinds of cards live on it. The Clowns and Blade Rabbit destroy or return
//! a monster each time they turn themselves, so they are turned every turn
//! there is a way to (Stumbling at the Summon, Spirit Burner after the
//! attack, by hand every second turn, Desert Sunlight and Zero Gravity while
//! he attacks). Tragedy destroys all that lies once one of his is laid down,
//! by Jutte Fighter, Windstorm, Card Rotator or Stumbling. The lancers lay
//! down what is too large and run it through. Each way of turning is judged
//! by the battle that follows: what our attackers take and the Life Points
//! they reach, with his monsters turned and without. The plans win by
//! attacking the field they have cleared; nothing here waits.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::races;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase};
use ygo_policies::{staples, tactics};

const ACID_TRAP_HOLE: u32 = 41356845;
const AIRBELLUM: u32 = 90508760;
const AXE_DRAGONUTE: u32 = 84914462;
const BALLISTA: u32 = 242146;
const BARBAROS: u32 = 78651105;
const BERSERK_GORILLA: u32 = 39168895;
const BLADE_RABBIT: u32 = 58268433;
const BLIND_SPOT_STRIKE: u32 = 49267971;
const BLOCK_ATTACK: u32 = 25880422;
const CARD_ROTATOR: u32 = 72767833;
const CRASS_CLOWN: u32 = 93889755;
const DARK_ARMED_DRAGON: u32 = 65192027;
const DARK_PIERCING_LIGHT: u32 = 45895206;
const DD_WARRIOR_LADY: u32 = 7572887;
const DEFENDERS_INTERSECT: u32 = 71417170;
const DESERT_SUNLIGHT: u32 = 93747864;
const DREAM_CLOWN: u32 = 13215230;
const DRILLROID: u32 = 71218746;
const EARTHQUAKE_GIANT: u32 = 61864793;
const EBON_ARROW: u32 = 88341502;
const ENRAGED_BATTLE_OX: u32 = 76909279;
const EXARION_UNIVERSE: u32 = 63749102;
const EXILED_FORCE: u32 = 74131780;
const FINAL_ATTACK_ORDERS: u32 = 52503575;
const GIANT_ORC: u32 = 73698349;
const GIANT_RAT: u32 = 97017120;
const GOBLIN_ATTACK_FORCE: u32 = 78658564;
const GOBLIN_ELITE_ATTACK_FORCE: u32 = 85306040;
const GONOGO: u32 = 59797187;
const GRAVITIC_ORB: u32 = 29216198;
const JUTTE_FIGHTER: u32 = 60410769;
const LANCER_ARCHFIEND: u32 = 79418153;
const LANCER_DRAGONUTE: u32 = 11125718;
const LIGHTNING_VORTEX: u32 = 69162969;
const LITTLE_WINGUARD: u32 = 90790253;
const MANTICORE: u32 = 77121851;
const MESMERIC_CONTROL: u32 = 48642904;
const METEORAIN: u32 = 64274292;
const MICRO_RAY: u32 = 18190572;
const MYSTIC_SWORDSMAN: u32 = 47507260;
const MYSTIC_TOMATO: u32 = 83011277;
const PREVENTION_STAR: u32 = 94303232;
const REINFORCEMENT_OF_THE_ARMY: u32 = 32807846;
const SAMURAI_SWORD_BARON: u32 = 14344682;
const SANGAN: u32 = 26202165;
const SASUKE: u32 = 4041838;
const SASUKE_SAMURAI: u32 = 16222645;
const SHADOW_OF_EYES: u32 = 58621589;
const SKILL_DRAIN: u32 = 82732705;
const SPEAR_DRAGON: u32 = 31553716;
const SPELL_ABSORBING_LIFE: u32 = 99517131;
const SPIRIT_BURNER: u32 = 50418970;
const STOP_DEFENSE: u32 = 63102017;
const STUMBLING: u32 = 34646691;
const SWORDS_OF_CONCEALING_LIGHT: u32 = 12923641;
const TRAGEDY: u32 = 35686187;
const WARRIOR_LADY: u32 = 5438492;
const WARWOLF: u32 = 69247929;
const WILD_NATURES_RELEASE: u32 = 61166988;
const WINDSTORM_OF_ETAQUA: u32 = 59744639;
const ZERO_GRAVITY: u32 = 83133491;
const ZOMBYRA: u32 = 88472456;
/// They lie down after their attack and stay there for a turn.
const KNEELS: &[u32] = &[GIANT_ORC, GOBLIN_ATTACK_FORCE, GOBLIN_ELITE_ATTACK_FORCE];
/// Whoever ends the duel.
const WON: i32 = 100_000;

#[derive(Clone, Default)]
pub struct Pilot {
    /// The Set Spells and Traps and the turn each was seen first.
    lying: Vec<(u32, u32, u32)>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

fn has(ctx: &Ctx, code: u32) -> bool {
    ctx.in_hand(code) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, code))
}

fn left(ctx: &Ctx, code: u32, copies: usize) -> bool {
    let seen: usize = [Location::Hand, Location::Graveyard, Location::Banished, Location::MonsterZone].into_iter().map(|l| ctx.count_in(ctx.me, l, code)).sum();
    seen < copies
}

fn standing<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack).collect()
}

fn hidden<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| !c.position.face_up).collect()
}

fn ours_with<'a>(ctx: &Ctx<'a>, codes: &[u32]) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| codes.contains(&code_of(ctx, c))).collect()
}

fn turnable(t: &Turn, at: CardRef) -> Option<usize> {
    t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at() == Some(at))
}

/// The Main Phase before a battle of ours.
fn before_battle(t: &Turn) -> bool {
    t.ctx.main1() && t.has(ChoiceKind::EnterBattle) && t.ctx.attack_locks().is_empty()
}

/// Its attack goes through a monster in Defense Position.
fn pierces(ctx: &Ctx, card: &CardView) -> bool {
    let race = ctx.view_data(card).race;
    ctx.facts(card).striking.piercing
        || (ctx.is(card, LANCER_DRAGONUTE) || ctx.is(card, SPEAR_DRAGON)) && !ctx.effects_drained()
        || (up(ctx, ENRAGED_BATTLE_OX) && !ctx.effects_drained() && race & (races::BEAST | races::BEAST_WARRIOR | races::WINGED_BEAST) != 0)
}

/// A way of turning his monsters.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    None,
    /// One of them lies down, or stands up.
    Lay(CardRef),
    Stand(CardRef),
    /// All face-up ones change.
    Turn,
    /// All change, and what is Set stands up.
    Rotate,
    /// All that stand lie down; all that lie stand up.
    LayAll,
    StandAll,
    /// All are Set.
    Hide,
}

/// An attacker: its ATK and whether it pierces.
type Blade = (i32, bool);
/// A monster of theirs: what an attack must beat, whether it stands, and
/// what it is worth to take it.
type Foe = (i32, bool, i32);

fn blades(ctx: &Ctx) -> Vec<Blade> {
    let mut ours: Vec<Blade> = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c) && c.attack > 0).map(|c| (c.attack, pierces(ctx, c))).collect();
    // The Archfiend lends it to one attack a turn.
    if up(ctx, LANCER_ARCHFIEND) && !ctx.effects_drained() {
        if let Some(best) = ours.iter_mut().filter(|b| !b.1).max_by_key(|b| b.0) {
            best.1 = true;
        }
    }
    ours
}

fn foes(ctx: &Ctx, way: Way) -> Vec<Foe> {
    ctx.monsters(ctx.opp)
        .into_iter()
        .map(|c| {
            let known = c.known();
            let data = ctx.view_data(c);
            let (attack, defense) = if c.position.face_up { (c.attack, c.defense) } else if known { (data.attack, data.defense) } else { (1300, 1500) };
            let stands = match way {
                Way::Lay(at) if at == c.at => false,
                Way::Stand(at) if at == c.at => true,
                Way::Turn if c.position.face_up => !c.position.attack,
                Way::Rotate => !c.position.attack,
                Way::LayAll | Way::Hide => false,
                Way::StandAll => true,
                _ => c.position.attack,
            };
            let proof = c.position.face_up && ctx.battle_proof(c);
            (if proof { 99_999 } else if stands { attack } else { defense }, stands, if known { ctx.threat(c) } else { 900 })
        })
        .collect()
}

/// What our attackers take from this field, and the damage they do.
fn swing(mut ours: Vec<Blade>, mut theirs: Vec<Foe>) -> (i32, i32) {
    ours.sort_unstable();
    theirs.sort_unstable_by_key(|f| -f.2);
    let (mut taken, mut damage) = (0, 0);
    let mut stay = false;
    for (stat, stands, worth) in theirs {
        match ours.iter().position(|b| b.0 > stat) {
            Some(k) => {
                let (attack, through) = ours.remove(k);
                taken += worth;
                damage += if stands || through { attack - stat } else { 0 };
            }
            None => stay = true,
        }
    }
    if !stay {
        damage += ours.iter().map(|b| b.0).sum::<i32>();
    }
    (taken, damage)
}

fn battle_worth(ctx: &Ctx, ours: Vec<Blade>, way: Way) -> i32 {
    let (taken, damage) = swing(ours, foes(ctx, way));
    if damage >= ctx.opp_lp() { WON } else { taken + damage }
}

/// What this battle gains by turning them this way.
fn gain(ctx: &Ctx, way: Way) -> i32 {
    battle_worth(ctx, blades(ctx), way) - battle_worth(ctx, blades(ctx), Way::None)
}

/// The monster of theirs that is best laid down, or stood up, for the battle.
fn best_turn<'a>(ctx: &Ctx<'a>, lay: bool, aimed: bool) -> Option<(&'a CardView, i32)> {
    ctx.monsters(ctx.opp)
        .into_iter()
        .filter(|c| if lay { c.position.face_up && c.position.attack } else { !c.position.attack })
        .filter(|c| !aimed || ctx.targetable(c, false))
        .map(|c| (c, gain(ctx, if lay { Way::Lay(c.at) } else { Way::Stand(c.at) })))
        .max_by_key(|(c, g)| (*g, ctx.threat(c)))
}

/// All of his monsters that lie once those that stand are laid down.
fn tragic(ctx: &Ctx, all: bool) -> i32 {
    let mut worths: Vec<i32> = ctx.monsters(ctx.opp).into_iter().filter(|c| !c.position.attack).map(|c| if c.known() { ctx.threat(c) } else { 900 }).collect();
    let up: Vec<i32> = standing(ctx).into_iter().map(|c| ctx.threat(c)).collect();
    if up.is_empty() {
        return 0;
    }
    worths.extend(if all { up } else { vec![up.into_iter().max().unwrap_or(0)] });
    worths.into_iter().sum()
}

/// The card of theirs whose destruction is worth most.
fn most_dangerous(ctx: &Ctx) -> Option<CardRef> {
    let monsters = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.targetable(c, false)).map(|c| (ctx.threat(c), c.at));
    let others = ctx.spell_traps(ctx.opp).into_iter().map(|c| (if c.position.face_up { 1200 } else { 1000 }, c.at));
    monsters.chain(others).max_by_key(|(worth, _)| *worth).map(|(_, at)| at)
}

/// What this attack does by itself: whether it takes the monster, and the
/// damage it does.
fn clash(ctx: &Ctx, attack: i32, through: bool, target: &CardView) -> (bool, i32) {
    let stat = ctx.battle_stat(target);
    if attack <= stat {
        return (false, if target.position.attack { attack - stat } else { 0 });
    }
    (!ctx.battle_proof(target), if target.position.attack || through { attack - stat } else { 0 })
}

impl Pilot {
    fn note(&mut self, ctx: &Ctx) {
        let here: Vec<(u32, u32)> = ctx.spell_traps(ctx.me).iter().filter(|c| !c.position.face_up).map(|c| (c.at.sequence, code_of(ctx, c))).collect();
        self.lying.retain(|(seq, code, _)| here.contains(&(*seq, *code)));
        for (seq, code) in here {
            if !self.lying.iter().any(|(s, _, _)| *s == seq) {
                self.lying.push((seq, code, ctx.obs.turn));
            }
        }
    }

    fn ready(&self, ctx: &Ctx, code: u32) -> bool {
        self.lying.iter().any(|(_, c, turn)| *c == code && *turn < ctx.obs.turn)
    }

    /// The Clowns and the Rabbit, turned as often as they can be.
    fn clowns(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let theirs = ctx.monsters(ctx.opp);
        // Standing up, he sends one home.
        if !theirs.is_empty() {
            if let Some(i) = ours_with(&ctx, &[CRASS_CLOWN]).into_iter().filter(|c| !c.position.attack).find_map(|c| turnable(t, c.at)) {
                return t.pick(i);
            }
        }
        let burner = ctx.spell_traps(ctx.me).into_iter().any(|c| c.position.face_up && ctx.is(c, SPIRIT_BURNER));
        let usable = t.activate_from(SPIRIT_BURNER, Location::SpellTrapZone);
        for clown in ours_with(&ctx, &[DREAM_CLOWN, BLADE_RABBIT]) {
            let face_up = clown.position.face_up;
            if face_up && clown.position.attack {
                // The attack first, if it does something; then he lies down.
                let hits = before_battle(t) && ctx.can_attack(clown) && if theirs.is_empty() { true } else { theirs.iter().any(|c| clash(&ctx, clown.attack, false, c).0) };
                if theirs.is_empty() || hits && usable.is_some() {
                    continue;
                }
                if let Some(i) = usable {
                    return t.pick(i);
                }
                if let Some(i) = turnable(t, clown.at) {
                    return t.pick(i);
                }
                if let Some(i) = t.activate_from(SPIRIT_BURNER, Location::Hand) {
                    return t.pick_targeting(i, vec![clown.at]);
                }
            } else if let Some(i) = turnable(t, clown.at) {
                // Up he is an open target, unless he lies again this turn.
                let again = usable.is_some() || (burner && face_up) || ctx.in_hand(SPIRIT_BURNER) || self.ready(&ctx, DESERT_SUNLIGHT) || self.ready(&ctx, ZERO_GRAVITY);
                let price = ctx.opp_best_attack() - ctx.view_data(clown).attack;
                let safe = theirs.is_empty() || (price <= 900 && ctx.my_lp() > 4000 && ctx.is(clown, DREAM_CLOWN));
                if again || safe {
                    return t.pick(i);
                }
            }
        }
        // Whoever returns monsters may lie down for it once a turn, too.
        for clown in ours_with(&ctx, &[CRASS_CLOWN, EARTHQUAKE_GIANT]) {
            if clown.position.attack && clown.position.face_up && !theirs.is_empty() {
                let hits = before_battle(t) && ctx.can_attack(clown) && theirs.iter().any(|c| clash(&ctx, clown.attack, false, c).0);
                if hits {
                    continue;
                }
                if let Some(i) = usable.or_else(|| turnable(t, clown.at)) {
                    return t.pick(i);
                }
                if ctx.is(clown, CRASS_CLOWN) && ours_with(&ctx, &[DREAM_CLOWN, BLADE_RABBIT]).is_empty() && !ctx.in_hand(DREAM_CLOWN) {
                    if let Some(i) = t.activate_from(SPIRIT_BURNER, Location::Hand) {
                        return t.pick_targeting(i, vec![clown.at]);
                    }
                }
            }
        }
        None
    }

    /// The cards that belong to one moment of our turn: whether it is now,
    /// and what each aims at. They wait for the Normal Summon that belongs to
    /// the same battle.
    fn opening(&self, t: &Turn, code: u32) -> Option<Vec<CardRef>> {
        let ctx = t.ctx;
        let theirs = ctx.monsters(ctx.opp);
        let fights = before_battle(t);
        let after = ctx.obs.turn > 1 && !fights;
        let coming = !ctx.obs.summon_used && t.has(ChoiceKind::NormalSummon) && tactics::normal_summon(self, t).map_or(false, |i| t.choice(i).kind == ChoiceKind::NormalSummon);
        let tragedy = self.ready(&ctx, TRAGEDY) && !standing(&ctx).is_empty();
        let (one, all) = (tragic(&ctx, false), tragic(&ctx, true));
        let now = |go: bool| go.then(Vec::new);
        let settled = |g: i32| fights && (!coming || g >= WON / 2);
        let set = hidden(&ctx);
        let strongest = || standing(&ctx).into_iter().filter(|c| ctx.targetable(c, false)).max_by_key(|c| ctx.threat(c)).map(|c| vec![c.at]);
        match code {
            JUTTE_FIGHTER if tragedy => strongest(),
            BLOCK_ATTACK if tragedy && one >= 1700 => strongest(),
            WINDSTORM_OF_ETAQUA | ZERO_GRAVITY | CARD_ROTATOR if tragedy && all >= 1700 => Some(Vec::new()),
            JUTTE_FIGHTER | BLOCK_ATTACK => {
                let free = code == JUTTE_FIGHTER;
                let (c, g) = best_turn(&ctx, true, true)?;
                if after {
                    return if free { strongest() } else { None };
                }
                (settled(g) && g >= if free { 0 } else { 1200 }).then(|| vec![c.at])
            }
            SAMURAI_SWORD_BARON | STOP_DEFENSE => {
                let (c, g) = best_turn(&ctx, false, true)?;
                (settled(g) && g >= if code == STOP_DEFENSE { 900 } else { 100 }).then(|| vec![c.at])
            }
            SWORDS_OF_CONCEALING_LIGHT => {
                let g = gain(&ctx, Way::Hide);
                let strong = ctx.opp_best_attack() > ctx.my_best_attack() && !standing(&ctx).is_empty();
                now(settled(g) && g >= 900 || strong && !coming)
            }
            WINDSTORM_OF_ETAQUA => now(settled(0) && gain(&ctx, Way::Turn) >= 1700),
            ZERO_GRAVITY => None,
            CARD_ROTATOR => now(settled(0) && gain(&ctx, Way::Rotate) >= 2200),
            WILD_NATURES_RELEASE => {
                // For the last blow, or for what nothing else beats.
                let before = battle_worth(&ctx, blades(&ctx), Way::None);
                let best = ctx
                    .monsters(ctx.me)
                    .into_iter()
                    .filter(|c| c.position.face_up && ctx.can_attack(c) && ctx.view_data(c).race & (races::BEAST | races::BEAST_WARRIOR) != 0)
                    .map(|c| {
                        let mut ours = blades(&ctx);
                        if let Some(b) = ours.iter_mut().find(|b| b.0 == c.attack) {
                            *b = (c.attack + c.defense, b.1);
                        }
                        (c.at, battle_worth(&ctx, ours, Way::None) - before, c.attack)
                    })
                    .max_by_key(|(_, g, attack)| (*g, *attack))?;
                (settled(best.1) && best.1 >= 3300).then(|| vec![best.0])
            }
            BALLISTA => {
                let best = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).max_by_key(|c| c.attack)?;
                (settled(0) && !set.is_empty() && best.attack < 2300 && !up(&ctx, FINAL_ATTACK_ORDERS)).then(|| vec![best.at])
            }
            DARK_PIERCING_LIGHT => now(settled(0) && !set.is_empty() && (up(&ctx, FINAL_ATTACK_ORDERS) || ctx.in_hand(LIGHTNING_VORTEX) || set.len() >= 2)),
            SPELL_ABSORBING_LIFE => now(settled(0) && !set.is_empty() && (up(&ctx, FINAL_ATTACK_ORDERS) || set.len() >= 2)),
            MESMERIC_CONTROL => {
                // What lies stays there through his turn.
                let laid = theirs.iter().filter(|c| c.position.face_up && !c.position.attack && c.attack >= 1400).count();
                now(after && laid > 0)
            }
            PREVENTION_STAR => now(after && ctx.opp_best_attack() >= 1500),
            _ => None,
        }
    }
}

/// What `opening` decides.
const OPENINGS: &[u32] = &[
    JUTTE_FIGHTER, SAMURAI_SWORD_BARON, BLOCK_ATTACK, STOP_DEFENSE, SWORDS_OF_CONCEALING_LIGHT, WINDSTORM_OF_ETAQUA, ZERO_GRAVITY, CARD_ROTATOR,
    WILD_NATURES_RELEASE, BALLISTA, DARK_PIERCING_LIGHT, SPELL_ABSORBING_LIFE, MESMERIC_CONTROL, PREVENTION_STAR,
];

/// Final Attack Orders: our largest never kneel, his walls stand open.
fn orders(ctx: &Ctx) -> bool {
    let kneel = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && KNEELS.contains(&code_of(ctx, c)));
    let ours = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).map(|c| c.attack).max().unwrap_or(0);
    let theirs = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).map(|c| c.attack).max().unwrap_or(0);
    let walls = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && !c.position.attack && c.defense >= ours && c.attack < ours);
    !up(ctx, FINAL_ATTACK_ORDERS) && ours > theirs && ours >= 1800 && (kneel || walls)
}

/// Skill Drain: Barbaros is 3000, and nobody of ours has a drawback.
fn drain(ctx: &Ctx, link: bool) -> bool {
    if ctx.effects_drained() || ctx.my_lp() <= 2000 {
        return false;
    }
    let king = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, BARBAROS) && c.attack < 2500);
    let engine = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, ENRAGED_BATTLE_OX));
    let needed = !ctx.monsters(ctx.opp).is_empty();
    king && needed || link && (!engine || ctx.in_hand(BARBAROS))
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
            BARBAROS => 2600,
            GOBLIN_ATTACK_FORCE | GOBLIN_ELITE_ATTACK_FORCE | GIANT_ORC => 2100,
            DREAM_CLOWN => 1800,
            BLADE_RABBIT => if has(ctx, STUMBLING) { 1500 } else { 900 },
            CRASS_CLOWN => 1600,
            JUTTE_FIGHTER => 1300,
            GRAVITIC_ORB => 900,
            ENRAGED_BATTLE_OX => 2000,
            TRAGEDY => 1700,
            STUMBLING => 1500,
            MYSTIC_SWORDSMAN | SASUKE_SAMURAI => 700,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if choice.kind != ChoiceKind::Activate || !planning(t) {
            return false;
        }
        match code {
            STUMBLING => up(ctx, STUMBLING),
            _ if OPENINGS.contains(&code) => self.opening(t, code).is_none(),
            FINAL_ATTACK_ORDERS => !orders(ctx),
            SKILL_DRAIN => !drain(ctx, false),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        self.note(&ctx);
        if let Some(i) = t.activate_from(STUMBLING, Location::Hand) {
            // Whoever attacks this turn is Summoned first.
            let ends = battle_worth(&ctx, blades(&ctx), Way::None) == WON;
            if !ends {
                return t.pick(i);
            }
        }
        if let Some(i) = self.clowns(t) {
            return Some(i);
        }
        for code in [FINAL_ATTACK_ORDERS, SKILL_DRAIN] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        for code in OPENINGS {
            if let (Some(i), Some(at)) = (t.activate(*code), self.opening(t, *code)) {
                return if at.is_empty() { t.pick(i) } else { t.pick_targeting(i, at) };
            }
        }
        if gain(&ctx, Way::LayAll) >= 700 && before_battle(t) || self.ready(&ctx, TRAGEDY) && tragic(&ctx, true) >= 1500 {
            if let Some(i) = ours_with(&ctx, &[GRAVITIC_ORB]).into_iter().filter(|c| !c.position.face_up).find_map(|c| turnable(t, c.at)) {
                return t.pick(i);
            }
        }
        // A DARK monster out of the Graveyard for a card of theirs.
        if let Some(i) = t.activate_from(DARK_ARMED_DRAGON, Location::MonsterZone) {
            if let Some(at) = most_dangerous(&ctx) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        self.clowns(t)
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        let summons = choice.kind == ChoiceKind::NormalSummon;
        let theirs = ctx.monsters(ctx.opp);
        let open = theirs.is_empty();
        let first = ctx.obs.turn == 1;
        let falls = up(ctx, STUMBLING);
        // What an attack with this one adds to the battle.
        let adds = |attack: i32, through: bool| -> f64 {
            if first || falls || !ctx.attack_locks().is_empty() {
                return 0.0;
            }
            let mut ours = blades(ctx);
            ours.push((attack, through));
            f64::from((battle_worth(ctx, ours, Way::None) - battle_worth(ctx, blades(ctx), Way::None)).clamp(0, 6000))
        };
        let data = ctx.data(code);
        let attacker = |attack: i32, through: bool| -> Option<f64> {
            let best = ctx.opp_best_attack();
            if !summons {
                // Set it may hold where it cannot fight.
                return (data.defense >= 1500).then(|| if data.defense >= best { 2150.0 } else { 1850.0 } + f64::from(data.defense) / 20.0);
            }
            let does = adds(attack, through);
            let held = if attack >= best { 150.0 } else if does < 300.0 { -500.0 } else { 0.0 };
            Some(1900.0 + f64::from(attack) / 5.0 + does / 4.0 + held)
        };
        let lays = has(ctx, DESERT_SUNLIGHT) || has(ctx, ZERO_GRAVITY) || ctx.in_hand(SPIRIT_BURNER) || up(ctx, SPIRIT_BURNER);
        let partner = |levels: &[u32]| ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && levels.contains(&c.level) && !ctx.view_data(c).is_tuner());
        Some(match code {
            BLADE_RABBIT => if falls && !open { summons.then_some(3900.0) } else if summons { None } else { Some(400.0) },
            DREAM_CLOWN => {
                if falls && !open {
                    summons.then_some(3800.0)
                } else if summons {
                    Some(if ctx.in_hand(SPIRIT_BURNER) && !open { 3500.0 } else if lays { 2750.0 } else { 2050.0 + adds(1200, false) / 4.0 })
                } else {
                    None
                }
            }
            CRASS_CLOWN => (!summons).then_some(if open && !first { 2000.0 } else { 2480.0 }),
            JUTTE_FIGHTER => {
                let stands = !standing(ctx).is_empty();
                let tragedy = self.ready(ctx, TRAGEDY) && stands;
                let laid = best_turn(ctx, true, true).map_or(0, |(_, g)| g);
                if !summons { Some(300.0) } else if tragedy { Some(3600.0) } else if partner(&[3, 4, 5]) { Some(2900.0) } else if laid >= 1200 && !falls { Some(2700.0) } else { None }
            }
            AIRBELLUM => if partner(&[2, 3, 4]) { summons.then_some(2850.0) } else { attacker(1600, false) },
            GONOGO => (!summons).then_some(2300.0),
            GRAVITIC_ORB => (!summons).then_some(if self.ready(ctx, TRAGEDY) || has(ctx, TRAGEDY) { 2600.0 } else { 2050.0 }),
            LITTLE_WINGUARD => if summons { attacker(1400, false) } else { Some(2300.0) },
            EXARION_UNIVERSE => attacker(1800, false),
            SASUKE | DRILLROID => {
                let lies = theirs.iter().any(|c| !c.position.attack);
                attacker(data.attack, false).map(|s| if lies && !falls { s + 350.0 } else { s })
            }
            SAMURAI_SWORD_BARON => attacker(1600, false),
            MYSTIC_SWORDSMAN | SASUKE_SAMURAI => if !hidden(ctx).is_empty() && !first { summons.then_some(2900.0) } else { None },
            BARBAROS if summons => attacker(if ctx.effects_drained() { 3000 } else { 1900 }, up(ctx, ENRAGED_BATTLE_OX)).map(|s| if self.ready(ctx, SKILL_DRAIN) { s + 400.0 } else { s }),
            BARBAROS => None,
            ENRAGED_BATTLE_OX => {
                let lies = theirs.iter().any(|c| !c.position.attack) || ctx.in_hand(BLOCK_ATTACK);
                let pack = ctx.monsters(ctx.me).iter().any(|c| ctx.can_attack(c) && ctx.view_data(c).race & (races::BEAST | races::BEAST_WARRIOR) != 0);
                attacker(1700, true).map(|s| if lies && pack && !ctx.effects_drained() { s + 500.0 } else { s })
            }
            WARWOLF | BERSERK_GORILLA => attacker(2000, up(ctx, ENRAGED_BATTLE_OX)),
            SPEAR_DRAGON | LANCER_DRAGONUTE => attacker(data.attack, true),
            LANCER_ARCHFIEND => attacker(1600, true),
            GIANT_ORC | GOBLIN_ATTACK_FORCE | GOBLIN_ELITE_ATTACK_FORCE | AXE_DRAGONUTE => {
                // Kneeling it is an open door; under the Orders it never does.
                let stays = up(ctx, FINAL_ATTACK_ORDERS) || ctx.effects_drained() || theirs.len() <= 1;
                attacker(data.attack, false).map(|s| if stays { s + 100.0 } else { s - 250.0 })
            }
            ZOMBYRA => attacker(2100, false).map(|s| if open { s - 900.0 } else { s }),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = &t.ctx;
        (ctx.canonical(choice.code()?) == DARK_ARMED_DRAGON).then_some(true)
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = &t.ctx;
        // They are turned by the plan above, or never.
        !matches!(code_of(ctx, card), DREAM_CLOWN | BLADE_RABBIT | CRASS_CLOWN | GRAVITIC_ORB | GONOGO | EARTHQUAKE_GIANT) && !(ctx.is(card, BERSERK_GORILLA) && !ctx.effects_drained())
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let win = Some(Outcome::Win { trick: false });
        let armed = ctx.spell_traps(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, BALLISTA));
        match code_of(ctx, attacker) {
            DRILLROID if !target.position.attack && !ctx.effects_drained() => win,
            SASUKE if !target.position.attack && target.position.face_up && !ctx.effects_drained() => win,
            SASUKE_SAMURAI | MYSTIC_SWORDSMAN if !target.position.face_up && !ctx.effects_drained() => win,
            // He falls, and the Rabbit he brings takes the monster along.
            GIANT_RAT if up(ctx, STUMBLING) && target.position.face_up && target.position.attack && (left(ctx, BLADE_RABBIT, 1) || left(ctx, DREAM_CLOWN, 2)) => {
                let price = target.attack - attacker.attack;
                (price >= 0 && price <= 1400 && ctx.my_lp() > price + 3000).then_some(Outcome::Win { trick: false })
            }
            _ if armed && !target.position.face_up && ctx.can_attack(attacker) && attacker.attack + 1500 > 2200 && ctx.my_best_attack() == attacker.attack => win,
            _ => None,
        }
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = &t.ctx;
        let code = ctx.canonical(member.code?);
        let by = t.memory.last_activated.map_or(0, |c| ctx.canonical(c));
        let hint = t.decision.hint;
        if member.at.controller != ctx.me {
            let card = ctx.card(member.at)?;
            // What goes to the Extra Deck, or cost a Tribute, is gone for good.
            return match by {
                CRASS_CLOWN => Some(f64::from(ctx.threat(card)) + if ctx.view_data(card).is_extra() { 900.0 } else { 0.0 }),
                EARTHQUAKE_GIANT => Some(f64::from(ctx.threat(card)) + if card.position.attack { 500.0 } else { 0.0 }),
                _ => None,
            };
        }
        match (by, hint) {
            (GIANT_RAT | WARRIOR_LADY | MYSTIC_TOMATO, Hint::SpecialSummon) => Some(self.brought(ctx, code)),
            (REINFORCEMENT_OF_THE_ARMY, Hint::AddToHand) => Some(self.recruit(ctx, code)),
            // The second lock, a monster that waits for a Set one.
            (CARD_ROTATOR | LIGHTNING_VORTEX, Hint::Discard) => match code {
                STUMBLING if up(ctx, STUMBLING) => Some(5000.0),
                FINAL_ATTACK_ORDERS if up(ctx, FINAL_ATTACK_ORDERS) => Some(5000.0),
                MANTICORE => Some(3000.0),
                BLADE_RABBIT if !has(ctx, STUMBLING) => Some(2500.0),
                _ => None,
            },
            (DARK_ARMED_DRAGON, Hint::Banish) => Some(-f64::from(ctx.data(code).attack)),
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        // Barbaros without a Tribute.
        t.choices().find(|(_, c)| c.description == (BARBAROS as u64) << 20).map(|(i, _)| i)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = &t.ctx;
        self.note(ctx);
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let on = |go: bool, score: f64| if go { Response::new(score) } else { Response::no() };
        let link = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp);
        let dies = link.map_or(false, |l| l.targets.contains(&at) || staples::destroys(ctx, l, at));
        let his_end = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
        // The battle that is on, seen from our side.
        let fight = match (ctx.battle_attacker(), ctx.battle_target()) {
            (Some(a), Some(b)) if a.at.controller == ctx.me => Some((a, b, true)),
            (Some(a), Some(b)) => Some((b, a, false)),
            _ => None,
        };
        let through = |c: &CardView| pierces(ctx, c);
        Some(match code {
            SPIRIT_BURNER if at.location == Location::Graveyard => {
                // Instead of the draw, when there is somebody to wear it.
                on(ctx.monsters(ctx.me).iter().any(|c| matches!(code_of(ctx, c), DREAM_CLOWN | BLADE_RABBIT | CRASS_CLOWN)) || ctx.in_hand(DREAM_CLOWN), 60.0)
            }
            LITTLE_WINGUARD => {
                let guard = ctx.card(at)?;
                on(guard.position.attack && ctx.opp_best_attack() > 0 || guard.position.attack && ctx.obs.turn == 1, 40.0)
            }
            TRAGEDY => {
                let lie = ctx.monsters(ctx.opp).iter().filter(|c| !c.position.attack).count();
                on(lie > 0, 80.0 + 5.0 * lie as f64)
            }
            WINDSTORM_OF_ETAQUA | ZERO_GRAVITY if !ctx.my_turn() && ctx.obs.battle_attacker.is_some() && self.ready(ctx, TRAGEDY) => on(standing(ctx).len() >= 1, 88.0),
            DESERT_SUNLIGHT | ZERO_GRAVITY if ours_with(ctx, &[DREAM_CLOWN, BLADE_RABBIT]).iter().any(|c| c.position.face_up && c.position.attack) => {
                let theirs = ctx.monsters(ctx.opp);
                let attacked = !ctx.my_turn() && ctx.obs.battle_attacker.is_some();
                on(!theirs.is_empty() && (attacked || his_end || dies || ctx.my_turn() && ctx.main1() && !up(ctx, SPIRIT_BURNER)), 87.0)
            }
            SHADOW_OF_EYES => on(true, 66.0),
            DEFENDERS_INTERSECT => {
                let g = if ctx.my_turn() { gain(ctx, Way::StandAll) } else { 0 };
                on(g >= 900 && ctx.obs.battle_attacker.is_none() || g >= WON / 2, 64.0)
            }
            FINAL_ATTACK_ORDERS => on(orders(ctx) && (his_end || dies || ctx.my_turn()), 50.0),
            SKILL_DRAIN => {
                let effect = link.map_or(false, |l| l.source.location == Location::MonsterZone && ctx.data(l.code).is_monster());
                on(drain(ctx, effect), 74.0)
            }
            ACID_TRAP_HOLE => {
                let set = hidden(ctx).into_iter().filter(|c| !c.known() || ctx.view_data(c).defense <= 2000).max_by_key(|c| ctx.threat(c));
                match set {
                    Some(c) if his_end || dies || ctx.my_turn() && ctx.main1() => Response::targeting(48.0, vec![c.at]),
                    _ => Response::no(),
                }
            }
            SPELL_ABSORBING_LIFE => on((his_end || dies) && hidden(ctx).len() >= 2 || dies && !hidden(ctx).is_empty(), 30.0),
            EXARION_UNIVERSE if at.location == Location::MonsterZone => match fight {
                Some((a, b, true)) if a.at == at => on(!pierces(ctx, a) && b.position.face_up && a.attack - 400 > b.defense || !b.position.face_up && b.known() && a.attack - 400 > ctx.view_data(b).defense, 70.0),
                _ => Response::no(),
            },
            LANCER_ARCHFIEND if at.location == Location::MonsterZone => match fight {
                Some((a, b, true)) => on(!through(a) && !b.position.attack && a.attack > if b.position.face_up { b.defense } else { 0 }, 70.0),
                _ => Response::no(),
            },
            // Tricks around one battle.
            BLIND_SPOT_STRIKE => {
                let lies = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && !c.position.attack && ctx.targetable(c, false)).max_by_key(|c| c.defense)?;
                match fight {
                    Some((a, b, ours)) if a.position.attack && a.position.face_up && b.position.face_up => {
                        let (took, did) = clash(ctx, a.attack, ours && through(a), b);
                        let (takes, does) = clash(ctx, a.attack + lies.defense, ours && through(a), b);
                        let more = does - did + if takes && !took { ctx.threat(b) } else { 0 };
                        if takes && (more >= 1300 || does >= ctx.opp_lp()) { Response::targeting(72.0, vec![lies.at, a.at]) } else { Response::no() }
                    }
                    _ => {
                        let a = ctx.battle_attacker().filter(|a| a.at.controller == ctx.me);
                        match a {
                            Some(a) if ctx.battle_target().is_none() && a.attack < ctx.opp_lp() && a.attack + lies.defense >= ctx.opp_lp() => Response::targeting(72.0, vec![lies.at, a.at]),
                            _ => Response::no(),
                        }
                    }
                }
            }
            MICRO_RAY => match fight {
                Some((a, b, true)) if b.position.face_up && !b.position.attack && b.defense > 0 && ctx.targetable(b, true) => {
                    let (took, did) = clash(ctx, a.attack, through(a), b);
                    let does = if through(a) { a.attack } else { 0 };
                    let more = does - did + if took || ctx.battle_proof(b) { 0 } else { ctx.threat(b) };
                    if more >= 1200 || does >= ctx.opp_lp() { Response::targeting(71.0, vec![b.at]) } else { Response::no() }
                }
                _ => Response::no(),
            },
            EBON_ARROW => match fight {
                Some((a, b, true)) if b.position.face_up && !b.position.attack && !ctx.battle_proof(b) => {
                    let (_, did) = clash(ctx, a.attack, through(a), b);
                    let does = a.attack - 500 - b.defense;
                    let more = does - did + ctx.view_data(b).defense;
                    if does > 0 && (more >= 900 || does + ctx.view_data(b).defense >= ctx.opp_lp()) { Response::targeting(69.0, vec![a.at]) } else { Response::no() }
                }
                _ => Response::no(),
            },
            METEORAIN => {
                let ours: Vec<Blade> = blades(ctx);
                let (_, plain) = swing(ours.clone(), foes(ctx, Way::None));
                let (_, pierced) = swing(ours.iter().map(|b| (b.0, true)).collect(), foes(ctx, Way::None));
                let hit = match fight {
                    Some((a, b, true)) if !b.position.attack && !through(a) => a.attack - if b.position.face_up { b.defense } else { 1200 },
                    _ => 0,
                };
                let more = pierced - plain + hit.max(0);
                on(ctx.my_turn() && (more >= 1500 || more > 0 && pierced + hit.max(0) >= ctx.opp_lp()) && (ctx.obs.battle_attacker.is_some() || ctx.phase().map_or(false, |p| p.is_battle())), 58.0)
            }
            _ => return None,
        })
    }
}

impl Pilot {
    /// Whom Giant Rat, Warrior Lady and Mystic Tomato bring.
    fn brought(&self, ctx: &Ctx, code: u32) -> f64 {
        let theirs = ctx.monsters(ctx.opp);
        let falls = up(ctx, STUMBLING) && !theirs.is_empty();
        let coming = !ctx.my_turn() && theirs.iter().any(|c| c.position.face_up && c.position.attack && c.battles == 0 && ctx.obs.battle_attacker != Some(c.at));
        let lays = has(ctx, DESERT_SUNLIGHT) || has(ctx, ZERO_GRAVITY) || has(ctx, SPIRIT_BURNER);
        match code {
            BLADE_RABBIT if falls => 9500.0,
            DREAM_CLOWN if falls => 9400.0,
            BLADE_RABBIT => 300.0,
            GIANT_RAT | WARRIOR_LADY | MYSTIC_TOMATO if coming => 8000.0,
            JUTTE_FIGHTER if self.ready(ctx, TRAGEDY) && !theirs.is_empty() => 7800.0,
            DREAM_CLOWN => if lays { 7600.0 } else { 7000.0 },
            LANCER_DRAGONUTE => if ctx.my_turn() { 7500.0 } else { 6500.0 },
            SANGAN => 6800.0,
            GRAVITIC_ORB => 3000.0,
            GONOGO => 2500.0,
            JUTTE_FIGHTER => 4000.0,
            GIANT_RAT | WARRIOR_LADY | MYSTIC_TOMATO => 5000.0,
            _ => 1000.0,
        }
    }

    /// Whom Reinforcement of the Army finds.
    fn recruit(&self, ctx: &Ctx, code: u32) -> f64 {
        let falls = has(ctx, STUMBLING);
        let theirs = !ctx.monsters(ctx.opp).is_empty();
        let big = ctx.opp_best_attack() >= 2300;
        match code {
            JUTTE_FIGHTER if (self.ready(ctx, TRAGEDY) || has(ctx, TRAGEDY)) && !ctx.in_hand(JUTTE_FIGHTER) => 9000.0,
            DREAM_CLOWN if (falls || has(ctx, SPIRIT_BURNER) || theirs) && !ctx.in_hand(DREAM_CLOWN) => 8800.0,
            DD_WARRIOR_LADY if big => 8500.0,
            EXILED_FORCE if big => 8400.0,
            GOBLIN_ATTACK_FORCE => 8000.0,
            SASUKE => 5000.0,
            DREAM_CLOWN => 4500.0,
            _ => 1000.0,
        }
    }
}
