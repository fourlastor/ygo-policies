//! The `chain-fire` theme: burning, a chain at a time.
//!
//! The life points of the opponent are the clock: every free Trap waits, two
//! or more of them go off together in his End Phase, on his attack or when he
//! would destroy them, the drawing ones first and Chain Strike last, because
//! it counts the links; two of one name are never in a chain that is paid by
//! its length. Behind one lock at a time the FIRE monsters burn each turn
//! (Solar Flare Dragon, Volcanic Slicer, Blast Asmodian, Stealth Bird), Dark
//! Room of Nightmare adds to each, and the Volcanics pay for everything from
//! the hand. Defending ends the moment all that is ready adds up to his Life
//! Points: then it goes at once, whoever's turn it is.
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::volcanic::Volcanic;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;

const ACCUMULATED_FORTUNE: u32 = 98444741;
const BLAST_ASMODIAN: u32 = 11685347;
const BLAZE_ACCELERATOR: u32 = 69537999;
const CARD_DESTRUCTION: u32 = 72892473;
const CEMETARY_BOMB: u32 = 51394546;
const CHAIN_DETONATION: u32 = 51449743;
const CHAIN_HEALING: u32 = 25050038;
const CHAIN_STRIKE: u32 = 91623717;
const CHAIN_SUMMONING: u32 = 9952083;
const DARK_ROOM_OF_NIGHTMARE: u32 = 85562745;
const FIREWALL: u32 = 94804055;
const FLAMVELL_FIEND: u32 = 91711547;
const GRAVITY_BIND: u32 = 85742772;
const HAND_DESTRUCTION: u32 = 74519184;
const JAR_OF_GREED: u32 = 83968380;
const JUST_DESSERTS: u32 = 24068492;
const LAVA_GOLEM: u32 = 102380;
const LEGACY_OF_YATA_GARASU: u32 = 30461781;
const LEVEL_LIMIT_AREA_B: u32 = 3136426;
const MARSHMALLON: u32 = 31305911;
const MESSENGER_OF_PEACE: u32 = 44656491;
const METEOR_FLARE: u32 = 56856951;
const MIRACULOUS_REBIRTH: u32 = 37011715;
const MIRAGE_TUBE: u32 = 48017809;
const MORPHING_JAR: u32 = 33508719;
const MYSTICAL_WIND_TYPHOON: u32 = 63516460;
const NECROVALLEY: u32 = 47355498;
const OJAMA_TRIO: u32 = 29843091;
const POISON_OF_THE_OLD_MAN: u32 = 8842266;
const RAIGEKI_BREAK: u32 = 4178474;
const RECKLESS_GREED: u32 = 37576645;
const SECRET_BARREL: u32 = 27053506;
const SOLAR_FLARE_DRAGON: u32 = 45985838;
const SOUL_OF_FIRE: u32 = 95026693;
const KURENAI: u32 = 42945701;
const STEALTH_BIRD: u32 = 3510565;
const SWIFT_SCARECROW: u32 = 18964575;
const SWORDS_OF_REVEALING_LIGHT: u32 = 72302403;
const THE_THING_IN_THE_CRATER: u32 = 78243409;
const TRAP_RECLAMATION: u32 = 2122975;
const TRAP_OF_DARKNESS: u32 = 79766336;
const TRI_BLAZE_ACCELERATOR: u32 = 21420702;
const TYPE_ZERO_MAGIC_CRUSHER: u32 = 21237481;
const UFO_TURTLE: u32 = 60806437;
const VOLCANIC_DOOMFIRE: u32 = 32543380;
const VOLCANIC_HAMMERER: u32 = 54514594;
const VOLCANIC_RECHARGE: u32 = 33725271;
const VOLCANIC_ROCKET: u32 = 76459806;
const VOLCANIC_SCATTERSHOT: u32 = 69750546;
const VOLCANIC_SHELL: u32 = 33365932;
const VOLCANIC_SLICER: u32 = 17415895;
const WAVE_MOTION_CANNON: u32 = 38992735;
const VOLCANIC: u16 = 0x32;
/// They burn when they are activated.
const BURNS: &[u32] = &[
    METEOR_FLARE, CHAIN_DETONATION, POISON_OF_THE_OLD_MAN, JUST_DESSERTS, SECRET_BARREL, CEMETARY_BOMB, TYPE_ZERO_MAGIC_CRUSHER, KURENAI, SOUL_OF_FIRE, CHAIN_STRIKE,
];
/// The links that may stand anywhere in a chain, the first ones first.
const LINKS: &[u32] = &[JAR_OF_GREED, LEGACY_OF_YATA_GARASU, RECKLESS_GREED, SECRET_BARREL, JUST_DESSERTS, POISON_OF_THE_OLD_MAN, CHAIN_DETONATION, CHAIN_HEALING];
/// Paid by the length of the chain, and stopped by two of one name in it.
const PAID: &[u32] = &[CHAIN_STRIKE, ACCUMULATED_FORTUNE, MYSTICAL_WIND_TYPHOON, MIRACULOUS_REBIRTH, CHAIN_SUMMONING];
const LOCKS: &[u32] = &[LEVEL_LIMIT_AREA_B, MESSENGER_OF_PEACE, SWORDS_OF_REVEALING_LIGHT];

#[derive(Clone, Default)]
pub struct Pilot {
    /// The zone of each Wave-Motion Cannon and the turn it came.
    cannons: Vec<(u32, u32)>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Volcanic>::default()]))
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

/// Nothing leaves the Graveyard under Necrovalley.
fn buried_deep(ctx: &Ctx) -> bool {
    [ctx.me, ctx.opp].iter().any(|p| ctx.face_up_on_field(*p, NECROVALLEY))
}

fn rooms(ctx: &Ctx) -> i32 {
    300 * ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, DARK_ROOM_OF_NIGHTMARE)).count() as i32
}

fn zones_free(ctx: &Ctx) -> usize {
    5usize.saturating_sub(ctx.spell_traps(ctx.me).iter().filter(|c| c.at.sequence < 5).count())
}

fn pyros_buried(ctx: &Ctx) -> usize {
    ctx.graveyard(ctx.me).iter().filter(|c| c.known() && ctx.view_data(c).race == races::PYRO).count()
}

fn volcanics_buried(ctx: &Ctx) -> i32 {
    ctx.graveyard(ctx.me).iter().filter(|c| c.known() && ctx.view_data(c).in_set(VOLCANIC) && ctx.view_data(c).is_monster()).count() as i32
}

/// What this card of the hand is worth when it is thrown: the more the
/// sooner. Scattershot burns, one Shell in the Graveyard brings the others.
fn thrown(ctx: &Ctx, code: u32) -> f64 {
    match code {
        VOLCANIC_SCATTERSHOT => 6000.0,
        VOLCANIC_SHELL => if buried(ctx, VOLCANIC_SHELL) == 0 { 6500.0 } else { 4000.0 },
        METEOR_FLARE => 3000.0,
        BLAZE_ACCELERATOR if up(ctx, BLAZE_ACCELERATOR) || ctx.count_in(ctx.me, Location::Hand, code) >= 2 => 2500.0,
        LEVEL_LIMIT_AREA_B | MESSENGER_OF_PEACE | GRAVITY_BIND if safe(ctx) => 1500.0,
        VOLCANIC_DOOMFIRE if !up(ctx, TRI_BLAZE_ACCELERATOR) => 1200.0,
        HAND_DESTRUCTION if !digs(ctx) => 1100.0,
        TRAP_RECLAMATION | CEMETARY_BOMB if ctx.hand().len() >= 2 => 900.0,
        _ if ctx.count_in(ctx.me, Location::Hand, code) >= 3 => 800.0,
        _ => -f64::from(ctx.data(code).attack.max(600)),
    }
}

/// Meteor Flare is worth its two cards: the Accelerators need them more.
fn flares(ctx: &Ctx) -> bool {
    let scatter = ctx.count_in(ctx.me, Location::Hand, VOLCANIC_SCATTERSHOT);
    ctx.opp_lp() > 3000 && small_change(ctx) >= if fighters(ctx) && scatter < 2 { 4 } else { 2 }
}

/// The Golem takes his two best and burns him 1000 a turn: worth it whenever
/// there are two, unless all they have is small.
fn golem(ctx: &Ctx) -> bool {
    let mut worths: Vec<i32> = ctx.monsters(ctx.opp).into_iter().filter(|c| !ctx.is(c, LAVA_GOLEM)).map(|c| if c.known() { ctx.threat(c) } else { 900 }).collect();
    worths.sort_unstable_by(|a, b| b.cmp(a));
    worths.len() >= 2 && worths.iter().take(2).sum::<i32>() >= if safe(ctx) { 3000 } else { 1800 }
}

/// Two that like the Graveyard, or two that nobody needs.
fn digs(ctx: &Ctx) -> bool {
    ctx.hand().iter().filter(|c| { let code = code_of(ctx, c); code != HAND_DESTRUCTION && thrown(ctx, code) >= 800.0 }).count() >= 2
}

/// Cards of the hand that pay for something without a loss.
fn small_change(ctx: &Ctx) -> usize {
    ctx.hand().iter().filter(|c| thrown(ctx, code_of(ctx, c)) >= 800.0).count()
}

fn held(ctx: &Ctx, card: &CardView) -> bool {
    let level = card.level >= 4 && (up(ctx, GRAVITY_BIND) || up(ctx, LEVEL_LIMIT_AREA_B));
    level || (card.attack >= 1500 && up(ctx, MESSENGER_OF_PEACE)) || up(ctx, SWORDS_OF_REVEALING_LIGHT)
}

fn loose<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.attack >= 1000 && !held(ctx, c)).collect()
}

fn safe(ctx: &Ctx) -> bool {
    [GRAVITY_BIND, LEVEL_LIMIT_AREA_B, MESSENGER_OF_PEACE, SWORDS_OF_REVEALING_LIGHT].iter().any(|c| up(ctx, *c)) && loose(ctx).is_empty()
}

/// A lock is laid when it stops somebody whom nothing else stops.
fn stops(ctx: &Ctx, code: u32) -> bool {
    loose(ctx).iter().any(|c| match code {
        GRAVITY_BIND | LEVEL_LIMIT_AREA_B => c.level >= 4,
        MESSENGER_OF_PEACE => c.attack >= 1500 && ctx.my_lp() > 1000,
        _ => true,
    })
}

/// Our own monsters fight: the hand-made Volcanics, not the burners.
fn fighters(ctx: &Ctx) -> bool {
    let cards = [VOLCANIC_ROCKET, BLAZE_ACCELERATOR, VOLCANIC_HAMMERER, RAIGEKI_BREAK];
    cards.iter().any(|c| ctx.in_hand(*c) || up(ctx, *c) || buried(ctx, *c) > 0)
}

/// The damage of this card as the given link.
fn burn(ctx: &Ctx, code: u32, link: usize) -> i32 {
    let theirs = ctx.monsters(ctx.opp).len() as i32;
    let plain = match code {
        METEOR_FLARE => if ctx.opp_lp() > 3000 && ctx.hand().len() >= 2 { 2000 } else { 0 },
        CHAIN_DETONATION => 500,
        POISON_OF_THE_OLD_MAN => 800,
        JUST_DESSERTS => 500 * theirs,
        SECRET_BARREL => 200 * (theirs + ctx.hand_size(ctx.opp) as i32 + ctx.spell_traps(ctx.opp).len() as i32),
        CEMETARY_BOMB => 100 * ctx.graveyard(ctx.opp).len() as i32,
        TYPE_ZERO_MAGIC_CRUSHER => if ctx.hand().iter().any(|c| ctx.view_data(c).is_spell()) { 500 } else { 0 },
        KURENAI => ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).attribute == attributes::FIRE).map(|c| ctx.view_data(c).attack).max().unwrap_or(0),
        SOUL_OF_FIRE => if fighters(ctx) { if buried(ctx, VOLCANIC_DOOMFIRE) + ctx.count_in(ctx.me, Location::Hand, VOLCANIC_DOOMFIRE) == 0 { 1500 } else { 950 } } else { 0 },
        CHAIN_STRIKE => 400 * link as i32,
        MIRAGE_TUBE => 1000,
        _ => 0,
    };
    if plain > 0 { plain + rooms(ctx) } else { 0 }
}

/// All that can be set off now, one after the other.
fn volley(t: &Turn) -> i32 {
    let ctx = &t.ctx;
    let mut link = ctx.obs.chain.len();
    let mut total = 0;
    let mut strikes = 0;
    for (_, c) in t.choices().filter(|(_, c)| c.kind == ChoiceKind::Activate) {
        let Some(code) = c.code().map(|c| ctx.canonical(c)) else { continue };
        if !BURNS.contains(&code) {
            continue;
        }
        if code == CHAIN_STRIKE {
            strikes += 1;
        } else {
            link += 1;
            total += burn(ctx, code, link);
        }
    }
    if strikes > 0 && link >= 1 {
        total += burn(ctx, CHAIN_STRIKE, link + 1);
    }
    let scatter = ctx.count_in(ctx.me, Location::Hand, VOLCANIC_SCATTERSHOT).min(2) as i32;
    let pays = t.choices().any(|(_, c)| c.kind == ChoiceKind::Activate && c.code().map(|c| ctx.canonical(c)) == Some(METEOR_FLARE)) && ctx.opp_lp() > 3000;
    total + if pays { scatter * (500 + rooms(ctx)) } else { 0 }
}

fn turn_up(t: &Turn, code: u32) -> Option<usize> {
    let ctx = &t.ctx;
    t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at().and_then(|a| ctx.card(a)).map_or(false, |v| !v.position.face_up && ctx.is(v, code)))
}

fn before_battle(t: &Turn) -> bool {
    t.ctx.main1() && t.has(ChoiceKind::EnterBattle) && t.ctx.attack_locks().is_empty()
}

/// What an attack of this strength does now.
fn blow(ctx: &Ctx, attack: i32) -> i32 {
    let theirs = ctx.monsters(ctx.opp);
    if !ctx.attack_locks().is_empty() || ctx.obs.turn == 1 {
        return 0;
    }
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

/// The burn of a monster that cannot attack in the same turn: it is taken
/// when its attack does less, or when it has none.
fn burns_now(t: &Turn, card: &CardView, damage: i32) -> bool {
    let ctx = &t.ctx;
    damage > 0 && (damage >= ctx.opp_lp() || !before_battle(t) || !ctx.can_attack(card) || blow(ctx, card.attack) < damage + 300)
}

impl Pilot {
    fn note(&mut self, ctx: &Ctx) {
        let here: Vec<u32> = ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, WAVE_MOTION_CANNON)).map(|c| c.at.sequence).collect();
        self.cannons.retain(|(seq, _)| here.contains(seq));
        for seq in here {
            if !self.cannons.iter().any(|(s, _)| *s == seq) {
                self.cannons.push((seq, ctx.obs.turn));
            }
        }
    }

    fn cannon(&self, ctx: &Ctx) -> i32 {
        self.cannons.iter().map(|(_, since)| ((ctx.obs.turn.saturating_sub(*since) + 1) / 2) as i32).filter(|n| *n > 0).map(|n| 1000 * n + rooms(ctx)).sum()
    }

    /// Whether a play of our Main Phase is left alone for now.
    fn waits(&self, t: &Turn, choice: &Choice, code: u32) -> bool {
        let ctx = &t.ctx;
        let hand = choice.at().map(|a| a.location) == Some(Location::Hand);
        let ends = volley(t) >= ctx.opp_lp();
        match code {
            WAVE_MOTION_CANNON if !hand => self.cannon(ctx) + volley(t) < ctx.opp_lp() && self.cannon(ctx) < 5000,
            _ if LOCKS.contains(&code) && hand => up(ctx, code) || !stops(ctx, code) || fighters(ctx) && ctx.opp_best_attack() <= ctx.my_best_attack(),
            // They go off together, not alone in our own turn.
            SOUL_OF_FIRE | CHAIN_DETONATION | CHAIN_HEALING | CHAIN_STRIKE | KURENAI => !ends,
            POISON_OF_THE_OLD_MAN | JUST_DESSERTS | SECRET_BARREL | CEMETARY_BOMB => !ends,
            JAR_OF_GREED | LEGACY_OF_YATA_GARASU | RECKLESS_GREED => true,
            TYPE_ZERO_MAGIC_CRUSHER => !hand && !ends && !ctx.hand().iter().any(|c| spare_spell(ctx, code_of(ctx, c))),
            METEOR_FLARE => !ends && !flares(ctx),
            HAND_DESTRUCTION => !digs(ctx),
            CARD_DESTRUCTION => ctx.hand().iter().filter(|c| ctx.is(c, VOLCANIC_SCATTERSHOT)).count() < 2 && ctx.hand().len() > 3,
            VOLCANIC_SHELL => ctx.my_lp() <= 1200,
            VOLCANIC_SLICER | VOLCANIC_HAMMERER => {
                let damage = if code == VOLCANIC_SLICER { 500 } else { 200 * volcanics_buried(ctx) } + rooms(ctx);
                choice.at().and_then(|a| ctx.card(a)).map_or(true, |c| !burns_now(t, c, damage))
            }
            OJAMA_TRIO => ctx.monsters(ctx.opp).len() > 2 || !(ctx.in_hand(JUST_DESSERTS) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, JUST_DESSERTS) || ctx.is(c, SECRET_BARREL))),
            STEALTH_BIRD => false,
            _ => false,
        }
    }
}

/// A Spell of the hand that is worth more as 500 damage.
fn spare_spell(ctx: &Ctx, code: u32) -> bool {
    match code {
        LEVEL_LIMIT_AREA_B | MESSENGER_OF_PEACE => safe(ctx),
        DARK_ROOM_OF_NIGHTMARE => ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, code)).count() >= 2,
        CARD_DESTRUCTION | HAND_DESTRUCTION => ctx.hand().len() <= 2,
        _ => false,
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
            CHAIN_STRIKE => 2300,
            ACCUMULATED_FORTUNE => 2200,
            WAVE_MOTION_CANNON => 2400,
            DARK_ROOM_OF_NIGHTMARE => 1700,
            METEOR_FLARE => 2000,
            JUST_DESSERTS | SECRET_BARREL => 1900,
            SOLAR_FLARE_DRAGON => 2000,
            STEALTH_BIRD => 2200,
            BLAST_ASMODIAN => 1700,
            LAVA_GOLEM => 1800,
            VOLCANIC_HAMMERER => 2300,
            SWIFT_SCARECROW => 1500,
            JAR_OF_GREED | LEGACY_OF_YATA_GARASU | CHAIN_DETONATION => 1300,
            CHAIN_HEALING => 900,
            _ if LOCKS.contains(&code) || code == GRAVITY_BIND => if safe(ctx) { 900 } else { 2100 },
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if !planning(t) {
            return false;
        }
        choice.kind == ChoiceKind::Activate && self.waits(t, choice, code) || choice.kind == ChoiceKind::SpecialSummon && code == LAVA_GOLEM && !golem(ctx)
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        self.note(&ctx);
        if let Some(i) = t.activate_from(WAVE_MOTION_CANNON, Location::SpellTrapZone) {
            return t.pick(i);
        }
        if volley(t) >= ctx.opp_lp() {
            for code in BURNS.iter().filter(|c| **c != CHAIN_STRIKE) {
                if let Some(i) = t.activate(*code) {
                    return t.pick(i);
                }
            }
        }
        for code in [DARK_ROOM_OF_NIGHTMARE, WAVE_MOTION_CANNON] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                if zones_free(&ctx) >= 2 || code == WAVE_MOTION_CANNON {
                    return t.pick(i);
                }
            }
        }
        // Up it burns, and then it lies down again by itself.
        for code in [STEALTH_BIRD] {
            if let Some(i) = turn_up(t, code) {
                return t.pick(i);
            }
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(VOLCANIC_SHELL, Location::Graveyard) {
            return t.pick(i);
        }
        for code in LOCKS {
            if let Some(i) = t.activate_from(*code, Location::Hand) {
                return t.pick(i);
            }
        }
        // His two best for one that burns him; not without something that
        // stops it.
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(LAVA_GOLEM), Some(Location::Hand)) {
            if golem(&ctx) {
                return t.pick(i);
            }
        }
        for code in [METEOR_FLARE, HAND_DESTRUCTION, TYPE_ZERO_MAGIC_CRUSHER, VOLCANIC_HAMMERER, VOLCANIC_SLICER, CARD_DESTRUCTION] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        let summons = choice.kind == ChoiceKind::NormalSummon;
        let first = ctx.obs.turn == 1;
        let open = ctx.monsters(ctx.opp).is_empty();
        let best = loose(ctx).iter().map(|c| c.attack).max().unwrap_or(0);
        let guarded = safe(ctx);
        let pyro = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).race == races::PYRO);
        // It burns each turn it lives.
        let burner = |attack: i32, base: f64| -> Option<f64> {
            let lives = guarded || open && !first || attack >= best || best == 0;
            summons.then(|| base + f64::from(blow(ctx, attack)) / 6.0 + if lives { 300.0 } else { -900.0 })
        };
        Some(match code {
            STEALTH_BIRD => (!summons).then_some(3200.0),
            MARSHMALLON => (!summons).then_some(2700.0),
            SOLAR_FLARE_DRAGON => burner(1500, if pyro { 2800.0 } else { 2600.0 }),
            VOLCANIC_SLICER => burner(1800, 2600.0),
            BLAST_ASMODIAN => burner(1000, 2350.0),
            UFO_TURTLE => if summons { (open && !first).then_some(2550.0) } else { Some(2500.0) },
            MORPHING_JAR => (!summons && ctx.hand().len() <= 3).then_some(2600.0),
            THE_THING_IN_THE_CRATER => (!summons).then_some(if ctx.in_hand(VOLCANIC_HAMMERER) || ctx.in_hand(VOLCANIC_ROCKET) { 2500.0 } else { 1900.0 }),
            VOLCANIC_HAMMERER | FLAMVELL_FIEND => {
                let attack = ctx.data(code).attack;
                let price = ctx.monsters(ctx.me).into_iter().map(|c| if ctx.is(c, VOLCANIC_ROCKET) { 1500 } else { c.attack.max(700) }).min().unwrap_or(9999);
                let burns = if code == VOLCANIC_HAMMERER { 200 * volcanics_buried(ctx) + rooms(ctx) } else if open { 200 * pyros_buried(ctx) as i32 } else { 0 };
                let worth = attack + blow(ctx, attack).max(burns) / 2 + burns;
                (summons && worth >= price + 1300).then(|| 2200.0 + f64::from(worth - price) / 3.0)
            }
            // A wall that burns, and one that brings the next: each of them
            // takes an attack upon itself.
            VOLCANIC_SHELL | VOLCANIC_SCATTERSHOT => {
                let needed = !guarded && !first && ctx.monsters(ctx.me).is_empty() && best > 0;
                (!summons && needed).then_some(if fighters(ctx) { 300.0 } else if code == VOLCANIC_SHELL { 1500.0 } else { 1600.0 })
            }
            SWIFT_SCARECROW => None,
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        // The plan above decides on him.
        (t.ctx.canonical(choice.code()?) == LAVA_GOLEM).then_some(false)
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        !matches!(code_of(&t.ctx, card), STEALTH_BIRD | MORPHING_JAR | MARSHMALLON)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        match t.ctx.canonical(code) {
            STEALTH_BIRD | MARSHMALLON => Some(Position::FACE_DOWN_DEFENSE),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = &t.ctx;
        match ctx.canonical(code) {
            // They are a link of the chain only when they lie Set.
            POISON_OF_THE_OLD_MAN | CHAIN_STRIKE | MYSTICAL_WIND_TYPHOON | MIRACULOUS_REBIRTH | MIRAGE_TUBE => Some(zones_free(ctx) >= 1),
            CHAIN_SUMMONING => Some(false),
            HAND_DESTRUCTION => Some(digs(ctx) && zones_free(ctx) >= 2),
            _ => None,
        }
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = &t.ctx;
        let by = t.memory.last_activated.map_or(0, |c| ctx.canonical(c));
        let hint = t.decision.hint;
        let code = ctx.canonical(member.code?);
        if member.at.controller != ctx.me {
            return (code == LAVA_GOLEM && hint.is_cost()).then_some(-5000.0);
        }
        if member.at.location == Location::Hand && (hint.is_cost() || matches!(by, HAND_DESTRUCTION)) {
            if by == TYPE_ZERO_MAGIC_CRUSHER {
                return Some(if spare_spell(ctx, code) { 5000.0 } else if LOCKS.contains(&code) { -2000.0 } else { 0.0 });
            }
            if !matches!(by, BLAZE_ACCELERATOR | TRI_BLAZE_ACCELERATOR) {
                return Some(thrown(ctx, code));
            }
        }
        match (by, hint) {
            (UFO_TURTLE, Hint::SpecialSummon) => {
                let theirs = ctx.monsters(ctx.opp);
                let coming = !ctx.my_turn() && theirs.iter().any(|c| c.position.face_up && c.position.attack && c.battles == 0 && !held(ctx, c) && ctx.obs.battle_attacker != Some(c.at));
                let flares = ctx.monsters(ctx.me).iter().filter(|c| ctx.is(c, SOLAR_FLARE_DRAGON)).count();
                Some(match code {
                    SOLAR_FLARE_DRAGON if flares > 0 => 9500.0,
                    UFO_TURTLE if coming => 9000.0,
                    SOLAR_FLARE_DRAGON => 8500.0,
                    BLAST_ASMODIAN => 7500.0,
                    UFO_TURTLE => 5000.0,
                    _ => 1000.0,
                })
            }
            (THE_THING_IN_THE_CRATER, Hint::SpecialSummon) => Some(match code {
                VOLCANIC_HAMMERER => 9000.0,
                VOLCANIC_ROCKET => 8000.0,
                _ => f64::from(ctx.data(code).attack),
            }),
            (KURENAI, _) => Some(f64::from(ctx.data(code).attack)),
            (SOUL_OF_FIRE, _) => Some(f64::from(ctx.data(code).attack)),
            (VOLCANIC_RECHARGE, _) => Some(if code == VOLCANIC_SHELL { 5000.0 } else if code == VOLCANIC_ROCKET { 2000.0 } else { 100.0 }),
            (TRAP_OF_DARKNESS, _) if member.at.location == Location::Graveyard => Some(f64::from(burn(ctx, code, 1).max(if code == METEOR_FLARE { 2000 } else { 0 }))),
            (MIRACULOUS_REBIRTH, _) => Some(f64::from(ctx.data(code).attack)),
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = &t.ctx;
        let code = ctx.canonical(t.memory.last_activated?);
        let wanted = match code {
            // The life points when we would fall, the damage otherwise.
            POISON_OF_THE_OLD_MAN => ((code as u64) << 20) + u64::from(!(ctx.my_lp() <= 1200 && ctx.opp_lp() > 800 + rooms(ctx))),
            LEGACY_OF_YATA_GARASU => (code as u64) << 20,
            _ => return None,
        };
        t.choices().find(|(_, c)| c.description == wanted).map(|(i, _)| i)
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        // Meteor Flare back in the place of the draw, when there is something
        // to pay it with.
        let about = t.decision.subject.map(|c| t.ctx.canonical(c));
        (about == Some(METEOR_FLARE)).then(|| flares(&t.ctx) && !buried_deep(&t.ctx))
    }

    fn allow_repeated_chain(&self, t: &Turn, index: usize) -> bool {
        t.choice(index).code().map_or(false, |c| {
            let code = t.ctx.canonical(c);
            LINKS.contains(&code) || PAID.contains(&code) || BURNS.contains(&code) || matches!(code, BLAST_ASMODIAN | VOLCANIC_SCATTERSHOT)
        })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = &t.ctx;
        self.note(ctx);
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let on = |go: bool, score: f64| if go { Response::new(score) } else { Response::no() };
        let link = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp);
        let gone = |c: &CardView| link.map_or(false, |l| l.targets.contains(&c.at) || staples::destroys(ctx, l, c.at));
        let dies = ctx.card(at).map_or(false, |c| at.location == Location::SpellTrapZone && gone(c));
        let his_end = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
        let length = ctx.obs.chain.len();
        let ours = ctx.obs.chain.iter().any(|l| l.controller == ctx.me);
        let ends = volley(t) >= ctx.opp_lp();
        let named = |k: u32| ctx.obs.chain.iter().filter(|l| ctx.canonical(l.code) == k).count();
        let doubled = ctx.obs.chain.iter().any(|l| named(ctx.canonical(l.code)) >= 2);
        // The cards of ours that could follow this one, one of a name.
        let mut others: Vec<u32> = t.choices().filter(|(_, c)| c.kind == ChoiceKind::Activate).filter_map(|(_, c)| c.code().map(|k| ctx.canonical(k))).filter(|k| *k != code && LINKS.contains(k) && named(*k) == 0).collect();
        others.sort_unstable();
        others.dedup();
        let paid = t.choices().any(|(_, c)| c.kind == ChoiceKind::Activate && c.code().map_or(false, |k| PAID.contains(&ctx.canonical(k)))) || ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up && (ctx.is(c, CHAIN_STRIKE) || ctx.is(c, ACCUMULATED_FORTUNE)));
        let asmodian = up(ctx, BLAST_ASMODIAN) && !ctx.effects_drained();
        let crowded = zones_free(ctx) <= 1;
        // The moment: his End Phase, his attack, his own card on the chain, or
        // the last one before they are destroyed.
        let attacked = ctx.obs.battle_attacker.map_or(false, |a| a.controller == ctx.opp);
        let begun = ours && length > 0;
        let any_dies = ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up && gone(c));
        let enough = length + others.len() + 1;
        let moment = ends || dies || any_dies || begun || his_end && (enough >= 2 || crowded || !paid) || !ctx.my_turn() && (attacked || link.is_some()) && enough >= if paid || asmodian { 3 } else { 4 };
        let again = named(code) > 0 && paid && !ends && !dies;
        let place = length + 1;
        if (LINKS.contains(&code) || PAID.contains(&code)) && matches!(ctx.phase(), Some(Phase::Draw | Phase::Standby)) && !ends && !dies {
            return Some(Response::no());
        }
        Some(match code {
            JAR_OF_GREED | LEGACY_OF_YATA_GARASU => on(moment && !again && ctx.deck_size(ctx.me) > 1, if length < 3 { 150.0 } else { 122.0 }),
            RECKLESS_GREED => on(moment && !again && ctx.deck_size(ctx.me) > 2, if length < 3 { 146.0 } else { 121.0 }),
            CHAIN_DETONATION | CHAIN_HEALING => {
                // As a fourth link it comes back to the hand, as a second or a
                // third to the Deck, as a first it is spent.
                let later = place < 4 && length + others.len() >= 3;
                let life = if code == CHAIN_HEALING { -2.0 } else { 0.0 };
                on(moment && !again && (place >= 2 || ends || dies) && !(later && others.iter().any(|k| !matches!(*k, CHAIN_DETONATION | CHAIN_HEALING))), 126.0 + life)
            }
            SECRET_BARREL | JUST_DESSERTS | CEMETARY_BOMB => {
                let damage = burn(ctx, code, place);
                let least = match code { SECRET_BARREL => 1300, JUST_DESSERTS => 1400, _ => 900 };
                on(damage > 0 && !again && (ends || dies || moment && (damage >= least || begun && damage >= if paid { 1000 } else { 800 })), 136.0)
            }
            POISON_OF_THE_OLD_MAN => {
                let hand = at.location == Location::Hand;
                let falls = ctx.incoming_attack().map_or(false, |(a, b)| b.is_none() && a.attack >= ctx.my_lp() && a.attack < ctx.my_lp() + 1200);
                on(falls || !again && (ends || dies || !hand && moment && (begun || length > 0 || !paid)), 131.0)
            }
            ACCUMULATED_FORTUNE => on(!doubled && place >= 4, 128.0),
            MYSTICAL_WIND_TYPHOON => {
                let best = ctx.spell_traps(ctx.opp).into_iter().max_by_key(|c| (c.position.face_up, c.at.sequence));
                match best {
                    Some(c) if !doubled => Response::targeting(118.0, vec![c.at]),
                    _ => Response::no(),
                }
            }
            MIRACULOUS_REBIRTH => on(!doubled, 117.0),
            CHAIN_SUMMONING => on(!doubled && ctx.my_turn() && ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster()).count() >= 2, 116.0),
            // The last link: it counts all the others.
            CHAIN_STRIKE => on(!doubled && (others.is_empty() || !moment) && (place >= 3 || dies || ends), 110.0),
            METEOR_FLARE if at.location == Location::Graveyard => on(flares(ctx) && !buried_deep(ctx), 60.0),
            METEOR_FLARE => on(ends || flares(ctx) && (his_end || dies || ctx.my_turn()), 134.0),
            HAND_DESTRUCTION => on(digs(ctx) && (his_end || dies || begun), 123.0),
            TRAP_RECLAMATION => {
                let last = ctx.obs.chain.last().filter(|l| l.controller == ctx.me).map_or(0, |l| ctx.canonical(l.code));
                on([METEOR_FLARE, SECRET_BARREL, JUST_DESSERTS, CEMETARY_BOMB].contains(&last) && small_change(ctx) >= 1, 140.0)
            }
            TRAP_OF_DARKNESS => on(ctx.my_lp() > 1000 && buried(ctx, METEOR_FLARE) + buried(ctx, SECRET_BARREL) + buried(ctx, JUST_DESSERTS) > 0 && (his_end || dies || ends || attacked || ctx.my_turn()), 112.0),
            TYPE_ZERO_MAGIC_CRUSHER if at.location == Location::SpellTrapZone => {
                let up_now = ctx.card(at).map_or(false, |c| c.position.face_up);
                let spare = ctx.hand().iter().any(|c| spare_spell(ctx, code_of(ctx, c)));
                on(ends || (!up_now && his_end) || (up_now && (dies || spare)), 108.0)
            }
            KURENAI => {
                let burning = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).attribute == attributes::FIRE).max_by_key(|c| ctx.view_data(c).attack)?;
                let falls = ctx.incoming_attack().map_or(false, |(a, b)| b.map(|x| x.at) == Some(burning.at) && ctx.attack_hurts(a, b)) || link.map_or(false, |l| l.targets.contains(&burning.at) || staples::doomed(ctx, l, burning.at));
                on(ends || falls && ctx.view_data(burning).attack >= 1000, 111.0)
            }
            MIRAGE_TUBE => on(true, 90.0),
            BLAST_ASMODIAN | SOLAR_FLARE_DRAGON => Response::new(190.0),
            VOLCANIC_RECHARGE => {
                let shells = ctx.count_in(ctx.me, Location::Hand, VOLCANIC_SHELL) + buried(ctx, VOLCANIC_SHELL) + ctx.count_in(ctx.me, Location::Banished, VOLCANIC_SHELL);
                on(shells >= 3 && buried(ctx, VOLCANIC_SHELL) >= 2 && (his_end || dies) || dies, 50.0)
            }
            FIREWALL => on(ctx.monsters(ctx.me).is_empty() && pyros_buried(ctx) >= 1 || dies, 72.0),
            GRAVITY_BIND => on(!up(ctx, GRAVITY_BIND) && stops(ctx, GRAVITY_BIND) && (attacked || dies || his_end && !fighters(ctx)), 75.0),
            OJAMA_TRIO => on(his_end || dies, 151.0),
            SWIFT_SCARECROW => {
                let coming: i32 = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up && c.position.attack && (c.battles == 0 || ctx.obs.battle_attacker == Some(c.at))).map(|c| c.attack).sum();
                on(coming >= ctx.my_lp() || coming >= 2500, 64.0)
            }
            _ => return None,
        })
    }
}
