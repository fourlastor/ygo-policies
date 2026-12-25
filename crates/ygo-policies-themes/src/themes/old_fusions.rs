//! Old fusions: monsters that fight alone, and the one Fusion two of them
//! become when that is not enough.
//!
//! Every way to fuse is weighed before its first card is spent
//! ([`Pilot::best`]): a Hex-Sealed Fusion face-up beside one real Material,
//! Polymerization, Dragon's Mirror. What each Fusion Monster does on this
//! field ([`result`]) less what its Materials are worth where they lie
//! decides which one is made and whether at all; the same count says which
//! monster is Normal Summoned, Set or turned up for it, what Marauding
//! Captain brings and what a search fetches. The Last Warrior comes to a
//! field they can no longer answer, Cyber Blader to one or two monsters, Dark
//! Flare Knight attacks what is bigger than he is so that Mirage Knight
//! follows. Dark Magician and Athena are put out by the cards made for them.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{staples, tactics};
use crate::common::battle::{before_battle, wall, wearer};
use crate::common::copies::count;
use crate::common::magical_dimension::{dimension, dimension_answers};
use crate::common::naturia::denies;
use crate::common::synchro::{best_synchro, bodies, body_cost, synchro_value, Body, Synchro};

pub const EARTH_HEX: u32 = 88696724;
pub const DARK_HEX: u32 = 52101615;
pub const LIGHT_HEX: u32 = 15717011;
const KING_OF_THE_SWAMP: u32 = 79109599;
const VERSAGO: u32 = 50259460;
const THIRD_EYE: u32 = 53493204;
const ZOMBYRA: u32 = 88472456;
const DES_KANGAROO: u32 = 78613627;
const CANNON_SOLDIER: u32 = 11384280;
const DARK_BLADE: u32 = 11321183;
const ETOILE: u32 = 11460577;
const BLADE_SKATER: u32 = 97023549;
const GAIA: u32 = 6368038;
const CURSE: u32 = 28279543;
const RED_EYES: u32 = 74677422;
const DARK_MAGICIAN: u32 = 46986414;
const MAIDEN: u32 = 84080938;
const MARIE: u32 = 57579381;
const MIRAGE_KNIGHT: u32 = 49217579;
const SKILLED: u32 = 73752131;
const ATHENA: u32 = 48964966;
const HECATRICE: u32 = 74968065;
const HYSTERIC: u32 = 21297224;
const GELLENDUO: u32 = 11662742;
const MARSHMALLON: u32 = 31305911;
const CAPTAIN: u32 = 2460565;
const TUNE_WARRIOR: u32 = 74093656;
const GOBLINS: u32 = 78658564;
const ASSAILANT: u32 = 70074904;
const EXILED_FORCE: u32 = 74131780;
const LAST_WARRIOR: u32 = 86099788;
const MASTER_OF_OZ: u32 = 27134689;
const LABYRINTH_TANK: u32 = 99551425;
const DRAGON_KNIGHT: u32 = 86805855;
const CYBER_BLADER: u32 = 10248389;
const CHAMPION: u32 = 66889139;
const FLARE_KNIGHT: u32 = 13722870;
const DARK_PALADIN: u32 = 98502113;
const ST_JOAN: u32 = 21175632;
const POLYMERIZATION: u32 = 24094653;
const DRAGONS_MIRROR: u32 = 71490127;
const FUTURE_FUSION: u32 = 77565204;
const SUMMONERS_ART: u32 = 79816536;
const ANCIENT_RULES: u32 = 10667321;
const SPIRAL_SPEAR: u32 = 49328340;
const DOUBLE_SUMMON: u32 = 43422537;
const LIMIT_REVERSE: u32 = 27551;
const PARADOX_FUSION: u32 = 57355219;
const DRAGONIC_ATTACK: u32 = 32437102;
const FUSION_WEAPON: u32 = 27967615;
const GAIA_POWER: u32 = 56594520;
const GOZEN_MATCH: u32 = 53334471;
const DARK_MAGIC_ATTACK: u32 = 2314238;
const WAVE_MOTION: u32 = 87880531;
const MAGICAL_DIMENSION: u32 = 28553439;
const BRANCH: u32 = 30548775;
const VALHALLA: u32 = 1353770;
const REINFORCEMENT: u32 = 32807846;
const WARRIOR_RETURNING: u32 = 95281259;
const BIRTHRIGHT: u32 = 35539880;
const GIANT_RAT: u32 = 97017120;
const TOMATO: u32 = 83011277;
const ANGEL: u32 = 95956346;

/// The Spell or the monster that fuses.
#[derive(Clone, Copy, PartialEq, Debug)]
enum By {
    /// A Hex-Sealed Fusion on the field, one of its two Tributes.
    Seal,
    Poly,
    Mirror,
}

/// A card that may be a Material: where it lies (nowhere, if it is still to
/// come), and what we lose with it.
#[derive(Clone, Copy, Debug)]
struct Part {
    at: Option<CardRef>,
    code: u32,
    cost: f64,
}

#[derive(Clone, Debug)]
struct Plan {
    code: u32,
    by: By,
    materials: Vec<Part>,
    worth: f64,
}

fn recipe(code: u32) -> Option<[u32; 2]> {
    // A Material no deck holds is its stand-in's.
    const NOBODY: u32 = 0;
    Some(match code {
        LAST_WARRIOR => [ZOMBYRA, NOBODY],
        MASTER_OF_OZ => [DES_KANGAROO, NOBODY],
        LABYRINTH_TANK => [CANNON_SOLDIER, NOBODY],
        DRAGON_KNIGHT => [DARK_BLADE, NOBODY],
        CYBER_BLADER => [ETOILE, BLADE_SKATER],
        CHAMPION => [GAIA, CURSE],
        FLARE_KNIGHT | DARK_PALADIN => [DARK_MAGICIAN, NOBODY],
        ST_JOAN => [MAIDEN, MARIE],
        _ => return None,
    })
}

fn hex(code: u32) -> Option<u32> {
    match code {
        EARTH_HEX => Some(attributes::EARTH),
        DARK_HEX => Some(attributes::DARK),
        LIGHT_HEX => Some(attributes::LIGHT),
        _ => None,
    }
}

fn stands_in(code: u32) -> bool {
    hex(code).is_some() || matches!(code, KING_OF_THE_SWAMP | VERSAGO | THIRD_EYE)
}

/// Is this one a Material some Fusion Monster of ours names?
fn material(ctx: &Ctx, code: u32) -> bool {
    ctx.pile(ctx.me, Location::Extra).iter().filter_map(|c| c.code).any(|c| recipe(ctx.canonical(c)).map_or(false, |parts| parts.contains(&code)))
}

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

/// Mirage Knight still in the Deck or the hand.
fn mirage_waits(ctx: &Ctx) -> bool {
    [Location::MonsterZone, Location::Graveyard, Location::Banished].iter().all(|l| count(ctx, *l, MIRAGE_KNIGHT) == 0)
}

fn part_cost(ctx: &Ctx, card: &CardView) -> f64 {
    let code = card.code.map_or(0, |c| ctx.canonical(c));
    let data = ctx.data(code);
    match card.at.location {
        Location::Graveyard => if data.is(types::NORMAL) && ctx.in_hand(BIRTHRIGHT) { 300.0 } else { 80.0 },
        Location::Hand => match code {
            DARK_MAGICIAN | GAIA | RED_EYES | CURSE => if ctx.in_hand(ANCIENT_RULES) { 900.0 } else { 250.0 },
            _ if stands_in(code) => 200.0,
            _ => 250.0 + 0.2 * data.attack.max(0) as f64,
        },
        _ if stands_in(code) => 100.0,
        _ => body_cost(ctx, card),
    }
}

/// What a Fusion Monster would do on this field, in ATK.
fn result(ctx: &Ctx, code: u32, used: &[Part], by: By) -> f64 {
    let gone = |c: &CardView| used.iter().any(|p| p.at == Some(c.at));
    let theirs = ctx.monsters(ctx.opp);
    let n = theirs.len() as i32;
    let best = wall(ctx);
    let strongest = theirs.iter().filter(|c| c.position.face_up && c.position.attack).map(|c| c.attack).max().unwrap_or(0);
    let attack = ctx.data(code).attack;
    let first = ctx.main1() && ctx.obs.turn > 1;
    let beats = if attack > best { 500.0 } else { -500.0 };
    let base = attack as f64;
    match code {
        LAST_WARRIOR => {
            // He destroys our own as he comes, and then nobody Summons.
            let lost: f64 = ctx.monsters(ctx.me).into_iter().filter(|c| !gone(c)).map(|c| 200.0 + body_cost(ctx, c)).sum();
            let lock = match n {
                0 => 1500.0,
                1 if best < attack => 900.0,
                2 if best < attack && first => 200.0,
                _ if best < attack => -300.0,
                _ => -2000.0,
            };
            base + lock - lost
        }
        CYBER_BLADER => match n {
            1 => base + if best < attack { 700.0 } else { 300.0 },
            2 => 4200.0 + if best < 4200 { 400.0 } else { -500.0 },
            3 => base + 500.0 + beats,
            _ => base + beats,
        },
        FLARE_KNIGHT => {
            if mirage_waits(ctx) && first && strongest >= attack {
                // He falls, Mirage Knight takes it with the ATK of both.
                base + 1800.0 + 0.4 * strongest as f64
            } else {
                base + beats - if n == 0 { 300.0 } else { 0.0 }
            }
        }
        DARK_PALADIN => base + 500.0 + beats,
        ST_JOAN => base + beats + if by == By::Poly { 200.0 } else { 0.0 },
        _ => base + beats,
    }
}

#[derive(Clone, Default)]
pub struct Pilot {
    plan: Option<Plan>,
    synchro: Option<Synchro>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

impl Pilot {
    /// The best Fusion these cards make: `ask` says which pairs count.
    fn best_of(ctx: &Ctx, by: By, pool: &[Part], ask: &dyn Fn(&[Part]) -> bool) -> Option<Plan> {
        let mut extra: Vec<u32> = ctx.pile(ctx.me, Location::Extra).iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).collect();
        extra.sort_unstable();
        extra.dedup();
        let price = match by {
            By::Seal => 0.0,
            By::Poly => 500.0,
            By::Mirror => 300.0,
        };
        let mut best: Option<Plan> = None;
        for code in extra {
            let Some(parts) = recipe(code) else { continue };
            let data = ctx.data(code);
            if by == By::Mirror && data.race & races::DRAGON == 0 {
                continue;
            }
            for (i, a) in pool.iter().enumerate() {
                for (j, b) in pool.iter().enumerate() {
                    if i == j || !parts.contains(&a.code) || !ask(&[*a, *b]) {
                        continue;
                    }
                    let other = if parts[0] == a.code { parts[1] } else { parts[0] };
                    let fits = match by {
                        By::Seal => hex(b.code).map_or(false, |attribute| data.attribute & attribute != 0),
                        _ => b.code == other || stands_in(b.code) && code != CYBER_BLADER,
                    };
                    if !fits {
                        continue;
                    }
                    let used = [*a, *b];
                    let worth = result(ctx, code, &used, by) - a.cost - b.cost - price;
                    if best.as_ref().map_or(true, |p| worth > p.worth) {
                        best = Some(Plan { code, by, materials: used.to_vec(), worth });
                    }
                }
            }
        }
        best
    }

    /// The Fusion to be had now by one way, with cards that are still to
    /// come among its Materials.
    fn best(ctx: &Ctx, by: By, more: &[u32]) -> Option<Plan> {
        let mut pool: Vec<Part> = Vec::new();
        let of = |c: &CardView| c.code.map(|code| Part { at: Some(c.at), code: ctx.canonical(code), cost: part_cost(ctx, c) });
        match by {
            By::Seal => {}
            By::Poly => pool.extend(ctx.hand().into_iter().filter_map(of)),
            By::Mirror => pool.extend(ctx.graveyard(ctx.me).into_iter().filter_map(of)),
        }
        pool.extend(ctx.monsters(ctx.me).into_iter().filter_map(of));
        pool.extend(more.iter().map(|&code| Part { at: None, code, cost: 250.0 }));
        let ask = |used: &[Part]| more.is_empty() || used.iter().filter(|p| p.at.is_none()).count() == more.len();
        Self::best_of(ctx, by, &pool, &ask).filter(|plan| Self::wanted(ctx, plan))
    }

    /// Better than what stands there already? With a field that wins its
    /// battles a Fusion has to be much better.
    fn wanted(ctx: &Ctx, plan: &Plan) -> bool {
        let rules = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.position.attack && c.attack > wall(ctx)) && ctx.monsters(ctx.opp).len() <= 1;
        let least = match plan.code {
            LAST_WARRIOR => 900.0,
            _ if rules => 1300.0,
            _ => 700.0,
        };
        plan.worth > least
    }

    fn synchro(&self, ctx: &Ctx, more: &[u32]) -> Option<Synchro> {
        let mut pool = bodies(ctx);
        pool.extend(more.iter().map(|&code| Body::new(ctx, code, 250.0 + 0.2 * ctx.data(code).attack as f64)));
        let ask = |chosen: &[Body]| chosen.iter().filter(|b| b.at.is_none()).count() == more.len();
        best_synchro(ctx, &pool, &ask, &|code, used| Some(synchro_value(ctx, code, used))).filter(|plan| plan.worth > 800.0)
    }

    /// The best of what this monster would make as it comes.
    fn makes(&self, ctx: &Ctx, more: &[u32]) -> f64 {
        let fusion = Self::best(ctx, By::Seal, more).map_or(0.0, |plan| plan.worth);
        let synchro = self.synchro(ctx, more).map_or(0.0, |plan| plan.worth);
        fusion.max(synchro)
    }

    /// King of the Swamp goes for the Polymerization he fetches.
    fn swamp(ctx: &Ctx) -> bool {
        if ctx.in_hand(POLYMERIZATION) || count(ctx, Location::Graveyard, POLYMERIZATION) >= 2 {
            return false;
        }
        let pool: Vec<Part> = ctx.hand().into_iter().chain(ctx.monsters(ctx.me)).filter_map(|c| c.code.map(|code| Part { at: Some(c.at), code: ctx.canonical(code), cost: part_cost(ctx, c) })).collect();
        let kings = pool.iter().filter(|p| p.code == KING_OF_THE_SWAMP).count();
        let ask = |used: &[Part]| kings >= 2 || !used.iter().any(|p| p.code == KING_OF_THE_SWAMP);
        Self::best_of(ctx, By::Poly, &pool, &ask).map_or(false, |plan| Self::wanted(ctx, &plan))
            // In the Graveyard he is half of a Dragon's Mirror.
            || ctx.in_hand(DRAGONS_MIRROR) && [GAIA, CURSE].iter().any(|c| count(ctx, Location::Graveyard, *c) > 0) && Self::best(ctx, By::Mirror, &[]).is_none()
    }

    /// How much we want this card in the hand now.
    fn fetch(&self, ctx: &Ctx, code: u32) -> f64 {
        let held = count(ctx, Location::Hand, code) as f64;
        let rules = ctx.in_hand(ANCIENT_RULES);
        let score = match code {
            GAIA if rules || ctx.in_hand(CURSE) || count(ctx, Location::Graveyard, CURSE) > 0 => 3000.0,
            RED_EYES => if rules { 2700.0 } else { 900.0 },
            CURSE => 2600.0,
            GAIA => 2400.0,
            DARK_MAGICIAN => 3000.0,
            ZOMBYRA => 2600.0 + if ctx.in_hand(EARTH_HEX) || count(ctx, Location::MonsterZone, EARTH_HEX) > 0 { 800.0 } else { 0.0 },
            CAPTAIN => 2000.0 + if ctx.in_hand(TUNE_WARRIOR) { 1500.0 } else { 0.0 } + if ctx.in_hand(EARTH_HEX) && (ctx.in_hand(ETOILE) || ctx.in_hand(BLADE_SKATER)) { 900.0 } else { 0.0 },
            ETOILE | BLADE_SKATER => 1300.0 + if ctx.in_hand(EARTH_HEX) || count(ctx, Location::MonsterZone, EARTH_HEX) > 0 { 1900.0 } else { 0.0 },
            GOBLINS => 2500.0,
            DARK_BLADE => 2100.0,
            ASSAILANT => 2200.0,
            TUNE_WARRIOR => 1700.0 + if ctx.in_hand(CAPTAIN) { 1600.0 } else { 0.0 },
            EXILED_FORCE => if ctx.opp_best_attack() >= 2300 && ctx.my_best_attack() < ctx.opp_best_attack() { 4000.0 } else { 900.0 },
            _ => ctx.data(code).attack as f64,
        };
        score - 900.0 * held
    }

    /// Athena: the Fairy that goes, and the one that comes back.
    fn change(ctx: &Ctx) -> Option<Vec<CardRef>> {
        let fairy = |c: &&CardView| ctx.view_data(c).race & races::FAIRY != 0 && !ctx.is(c, ATHENA);
        let goes = ctx.monsters(ctx.me).into_iter().filter(fairy).filter(|c| c.position.face_up).min_by_key(|c| (c.attack, ctx.view_data(c).attack))?;
        let worth = |c: &CardView| ctx.view_data(c).attack + if ctx.is(c, MARSHMALLON) { 700 } else { 0 };
        // The one that goes lies there too by then.
        let comes = ctx.graveyard(ctx.me).into_iter().filter(fairy).max_by_key(|c| worth(c))?;
        (ctx.view_data(comes).attack + 600 >= goes.attack).then(|| vec![goes.at, comes.at])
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
        match code {
            _ if hex(code).is_some() && from == Some(Location::MonsterZone) => Self::best(ctx, By::Seal, &[]).is_none(),
            POLYMERIZATION => Self::best(ctx, By::Poly, &[]).is_none(),
            DRAGONS_MIRROR => Self::best(ctx, By::Mirror, &[]).is_none(),
            KING_OF_THE_SWAMP => !Self::swamp(ctx),
            // Our own monsters thrown for 500: only to end the duel.
            CANNON_SOLDIER => ctx.opp_lp() > 500 * ctx.monsters(ctx.me).len() as i32,
            HYSTERIC => true,
            MAIDEN if from == Some(Location::MonsterZone) => true,
            MAGICAL_DIMENSION => dimension(ctx).is_none(),
            ATHENA => Self::change(ctx).is_none(),
            HECATRICE => up(ctx, VALHALLA) || ctx.in_hand(VALHALLA) || !ctx.hand().iter().any(|c| ctx.view_data(c).race & races::FAIRY != 0 && !ctx.is(c, HECATRICE)) && ctx.monsters(ctx.me).is_empty(),
            VALHALLA if from == Some(Location::Hand) => up(ctx, VALHALLA),
            FUTURE_FUSION if from == Some(Location::Hand) => up(ctx, FUTURE_FUSION),
            GAIA_POWER if from == Some(Location::Hand) => up(ctx, GAIA_POWER),
            DARK_MAGIC_ATTACK => ctx.spell_traps(ctx.opp).is_empty(),
            WAVE_MOTION => {
                let theirs = ctx.monsters(ctx.opp);
                !before_battle(t) || theirs.len() < 2 || ctx.my_lp() <= 2000 || !theirs.iter().all(|c| ctx.battle_stat(c) < 2500)
            }
            DRAGONIC_ATTACK => wearer(t, 500, &|c| ctx.view_data(c).race & races::WARRIOR != 0).is_none(),
            FUSION_WEAPON => wearer(t, 1500, &|c| ctx.view_data(c).is(types::FUSION) && c.level <= 6).is_none(),
            SPIRAL_SPEAR => !(up(ctx, GAIA) || up(ctx, CHAMPION)) || up(ctx, SPIRAL_SPEAR),
            DOUBLE_SUMMON => !(ctx.obs.summon_used && ctx.hand().iter().any(|c| c.code.map_or(false, |k| self.makes(ctx, &[ctx.canonical(k)]) > 0.0 || ctx.data(k).attack >= 1700 && ctx.data(k).tributes() == 0))),
            PARADOX_FUSION | BRANCH => true,
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let parents = |code: u32| count(ctx, Location::Hand, code) + count(ctx, Location::MonsterZone, code);
        Some(match code {
            FUTURE_FUSION | DRAGONS_MIRROR => 2300,
            POLYMERIZATION => 1500,
            ANCIENT_RULES | SUMMONERS_ART => 1600,
            // They pay well: the Mirror and Birthright find them there.
            GAIA | CURSE | RED_EYES => if ctx.in_hand(ANCIENT_RULES) && parents(code) == 1 { 1500 } else { 350 },
            DARK_MAGICIAN => if ctx.in_hand(ANCIENT_RULES) { 2000 } else { 600 },
            MIRAGE_KNIGHT => 1800,
            KING_OF_THE_SWAMP | VERSAGO | THIRD_EYE => 700,
            EARTH_HEX | DARK_HEX | LIGHT_HEX => 1300,
            ATHENA => if up(ctx, VALHALLA) || ctx.in_hand(VALHALLA) || ctx.in_hand(HECATRICE) || up(ctx, GELLENDUO) { 2600 } else { 1200 },
            VALHALLA => if up(ctx, VALHALLA) { 200 } else { 2200 },
            HECATRICE => 1500,
            GELLENDUO => 1900,
            MAIDEN => 900,
            MARIE => 500,
            LAST_WARRIOR => 3400,
            DARK_PALADIN => 3400,
            CYBER_BLADER => 3000,
            SPIRAL_SPEAR => 500,
            DRAGONIC_ATTACK | FUSION_WEAPON | WAVE_MOTION => 700,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate_from(FUTURE_FUSION, Location::Hand) {
            return t.pick(i);
        }
        // Skilled Dark Magician counts the Spells that follow him.
        let spells = ctx.hand().iter().filter(|c| ctx.view_data(c).is_spell()).count();
        if spells > 0 && ctx.opp_best_attack() <= 1900 {
            if let Some(i) = t.find(ChoiceKind::NormalSummon, Some(SKILLED), Some(Location::Hand)) {
                return t.pick(i);
            }
        }
        for code in [SUMMONERS_ART, REINFORCEMENT] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        // Valhalla before any Summon.
        if let Some(i) = t.activate_from(VALHALLA, Location::SpellTrapZone) {
            if ctx.hand().iter().any(|c| c.code.map_or(false, |k| matches!(ctx.canonical(k), ATHENA | MAIDEN | HYSTERIC | GELLENDUO | MARIE | HECATRICE | MARSHMALLON | ANGEL))) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(HECATRICE, Location::Hand) {
            return t.pick(i);
        }
        // Turned up he is both Tributes.
        if ctx.in_hand(ATHENA) && !ctx.obs.summon_used {
            if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at().and_then(|at| ctx.card(at)).map_or(false, |c| ctx.is(c, GELLENDUO) && !c.position.face_up)) {
                return t.pick(i);
            }
        }
        if ctx.monsters(ctx.me).is_empty() || ctx.in_hand(ATHENA) {
            if let Some(i) = t.activate_from(VALHALLA, Location::Hand) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(ANCIENT_RULES, Location::Hand) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(DARK_MAGIC_ATTACK, Location::Hand) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(SKILLED, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(KING_OF_THE_SWAMP, Location::Hand) {
            return t.pick(i);
        }
        // What stands there, or the Hex-Sealed one turned up for it.
        for (code, by) in [(EARTH_HEX, By::Seal), (DARK_HEX, By::Seal), (LIGHT_HEX, By::Seal), (DRAGONS_MIRROR, By::Mirror), (POLYMERIZATION, By::Poly)] {
            let from = if by == By::Seal { Some(Location::MonsterZone) } else { None };
            if let Some(i) = t.find(ChoiceKind::Activate, Some(code), from) {
                if let Some(plan) = Self::best(&ctx, by, &[]) {
                    self.plan = Some(plan);
                    return t.pick(i);
                }
            }
        }
        if let Some(plan) = Self::best(&ctx, By::Seal, &[]) {
            let turned = plan.materials.iter().filter(|p| hex(p.code).is_some()).filter_map(|p| p.at).find(|at| ctx.card(*at).map_or(false, |c| !c.position.face_up));
            if let Some(at) = turned {
                if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at() == Some(at)) {
                    return t.pick(i);
                }
            }
        }
        // The stand-in comes back, and the Summon is left for its Material.
        if let Some(i) = t.activate_from(LIMIT_REVERSE, Location::SpellTrapZone) {
            let back = ctx.graveyard(ctx.me).into_iter().filter_map(|c| c.code.map(|k| (ctx.canonical(k), c.at))).filter(|(code, _)| hex(*code).is_some()).find(|(code, _)| Self::best(&ctx, By::Seal, &[*code]).is_some());
            if let Some((_, at)) = back {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate(MAGICAL_DIMENSION) {
            if let Some(at) = dimension(&ctx) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate_from(ATHENA, Location::MonsterZone) {
            if let Some(cards) = Self::change(&ctx) {
                return t.pick_targeting(i, cards);
            }
        }
        if let Some(i) = t.activate(DOUBLE_SUMMON) {
            return t.pick(i);
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(plan) = self.synchro(&ctx, &[]) {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(plan.code), Some(Location::Extra)) {
                self.synchro = Some(plan);
                return t.pick(i);
            }
        }
        for code in [SPIRAL_SPEAR, VALHALLA, WAVE_MOTION] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(DRAGONIC_ATTACK, Location::Hand) {
            if let Some(at) = wearer(t, 500, &|c| ctx.view_data(c).race & races::WARRIOR != 0) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate_from(FUSION_WEAPON, Location::Hand) {
            if let Some(at) = wearer(t, 1500, &|c| ctx.view_data(c).is(types::FUSION) && c.level <= 6) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let normal = choice.kind == ChoiceKind::NormalSummon;
        let data = ctx.data(code);
        let ours = ctx.monsters(ctx.me);
        let open = ctx.monsters(ctx.opp).is_empty();
        let threat = ctx.opp_best_attack();
        if data.tributes() == 0 && normal {
            let made = self.makes(&ctx, &[code]);
            if made > 0.0 {
                return Some(Some(3500.0 + made));
            }
        }
        // A second Summon follows: the Captain's, or Double Summon's.
        let second = |first: u32| {
            ctx.hand().iter().filter(|c| Some(c.at) != choice.at()).filter_map(|c| c.code).map(|k| ctx.canonical(k)).filter(|k| ctx.data(*k).is_monster() && ctx.data(*k).level <= 4).map(|k| self.makes(&ctx, &[first, k])).fold(0.0, f64::max)
        };
        if normal && data.tributes() == 0 && (ctx.in_hand(DOUBLE_SUMMON) || code == CAPTAIN) {
            let made = second(code);
            if made > 0.0 {
                return Some(Some(3000.0 + made));
            }
        }
        Some(match code {
            CAPTAIN if normal => {
                let best = ctx.hand().iter().filter(|c| Some(c.at) != choice.at()).filter_map(|c| c.code).map(|k| ctx.canonical(k)).filter(|k| ctx.data(*k).is_monster() && ctx.data(*k).level <= 4).map(|k| self.brought(&ctx, k)).fold(0.0, f64::max);
                if best >= 1200.0 { Some(1600.0 + best / 2.0) } else { return None }
            }
            _ if hex(code).is_some() => (!normal && (ours.is_empty() || ours.iter().any(|c| c.code.map_or(false, |k| material(&ctx, ctx.canonical(k)))))).then_some(700.0),
            KING_OF_THE_SWAMP | VERSAGO | THIRD_EYE => (!normal && ours.is_empty() && !open).then_some(100.0),
            // He clears the way and cannot walk it.
            ZOMBYRA if normal => (open || threat < 2100 || ours.is_empty()).then_some(if open && ours.is_empty() { 1850.0 } else { 2300.0 }),
            ATHENA if normal => {
                let twice = up(&ctx, GELLENDUO);
                let least: i32 = {
                    let mut worth: Vec<i32> = ours.iter().map(|c| c.attack.max(500)).collect();
                    worth.sort_unstable();
                    worth.iter().take(2).sum()
                };
                (twice || ours.len() >= 2 && least <= 2600).then_some(4500.0)
            }
            GELLENDUO => {
                // Set he outlasts every attack; he falls with our first damage.
                let strikes = before_battle(t) && (open || threat < 1700);
                if normal { (strikes || ctx.in_hand(ATHENA) && ctx.in_hand(DOUBLE_SUMMON)).then_some(1700.0) } else { (!strikes).then_some(2000.0) }
            }
            HECATRICE if normal => (open || threat < 1500).then_some(1500.0),
            MAIDEN => (!normal && ours.is_empty()).then_some(1500.0),
            HYSTERIC if normal => (open || threat <= 1800).then_some(1900.0),
            MARIE => None,
            CURSE if normal => (ours.iter().any(|c| c.attack <= 1500 || c.attack < threat) && threat < 2000 && !ctx.in_hand(ANCIENT_RULES)).then_some(2000.0),
            _ => return None,
        })
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        if !ctx.data(code).is(types::SYNCHRO) {
            return None;
        }
        Some(self.synchro(&ctx, &[]).filter(|plan| plan.code == code).map(|plan| plan.worth))
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        let attack = ctx.my_turn() && ctx.main1();
        match code {
            FLARE_KNIGHT if attack && mirage_waits(&ctx) => Some(Position::FACE_UP_ATTACK),
            MIRAGE_KNIGHT => Some(Position::FACE_UP_ATTACK),
            CYBER_BLADER if ctx.monsters(ctx.opp).len() <= 2 => Some(Position::FACE_UP_ATTACK),
            MAIDEN => Some(Position::FACE_UP_DEFENSE),
            _ if hex(code).is_some() => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = t.ctx;
        // Turned up only for the Fusion it makes.
        !(card.code.map_or(false, |c| hex(ctx.canonical(c)).is_some()) && !card.position.face_up)
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let code = attacker.code.map(|c| ctx.canonical(c))?;
        if attacker.at.controller != ctx.me || ctx.effects_drained() {
            return None;
        }
        if !target.position.face_up {
            return (code == GELLENDUO && !target.known()).then_some(Outcome::Lose);
        }
        let won = Some(Outcome::Win { trick: false });
        match code {
            // It costs no damage, and Mirage Knight finishes it.
            FLARE_KNIGHT if target.position.attack && target.attack >= attacker.attack && mirage_waits(ctx) => won,
            MIRAGE_KNIGHT if !ctx.battle_proof(target) => {
                let attack = attacker.attack + ctx.view_data(target).attack.max(0);
                let grown = CardView { attack, ..attacker.clone() };
                Some(tactics::default_outcome(ctx, &grown, target, 0))
            }
            // Any damage of ours destroys him.
            GELLENDUO if target.attack.max(0) > attacker.attack && target.position.attack || !target.position.attack && target.defense > attacker.attack => Some(Outcome::Lose),
            // Against one monster no battle destroys her; with two she has
            // twice the ATK, but only as long as both stand.
            CYBER_BLADER if ctx.monsters(ctx.opp).len() == 1 && target.position.attack && target.attack >= attacker.attack => Some(Outcome::Bounce),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        if let Some(response) = denies(t, code) {
            return Some(response);
        }
        let hostile = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp);
        let closing = !ctx.my_turn() && ctx.phase() == Some(Phase::End) && ctx.obs.chain.is_empty();
        Some(match code {
            CAPTAIN | FLARE_KNIGHT | MIRAGE_KNIGHT | CHAMPION | ATHENA => Response::new(120.0),
            BRANCH => Response::new(95.0),
            PARADOX_FUSION => {
                let fusion = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).is(types::FUSION)).min_by_key(|c| c.attack);
                let Some(fusion) = fusion else { return Some(Response::no()) };
                match hostile {
                    // Our Fusion would go: it leaves by itself and returns.
                    Some(link) => {
                        let lost = link.targets.iter().any(|at| at.controller == ctx.me && at.location == Location::MonsterZone) || staples::doomed(&ctx, link, fusion.at);
                        let big = matches!(ctx.canonical(link.code), staples::MONSTER_REBORN | staples::DARK_HOLE | staples::RAIGEKI | staples::HEAVY_STORM | staples::BRAIN_CONTROL);
                        Response::new(if lost || big { 96.0 } else { 0.0 })
                    }
                    None if ctx.obs.chain.is_empty() => {
                        let comes = ctx.obs.event_cards.iter().filter(|(at, _)| at.controller == ctx.opp).filter_map(|(_, code)| *code).map(|c| ctx.data(c).attack).max().unwrap_or(0);
                        Response::new(if comes >= fusion.attack && comes >= 2300 { 93.0 } else { 0.0 })
                    }
                    None => Response::no(),
                }
            }
            GOZEN_MATCH => {
                let mut kinds: Vec<u32> = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).map(|c| ctx.view_data(c).attribute).collect();
                kinds.sort_unstable();
                kinds.dedup();
                let ours = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).any(|c| ctx.view_data(c).attribute != attributes::EARTH);
                Response::new(if up(&ctx, GOZEN_MATCH) || ours { 0.0 } else if kinds.len() >= 2 { 85.0 } else if closing { 24.0 } else { 0.0 })
            }
            MAGICAL_DIMENSION => dimension_answers(t),
            LIMIT_REVERSE if ctx.my_turn() => Response::no(),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let mine = member.at.controller == ctx.me;
        let code = ctx.canonical(member.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let hint = t.decision.hint;
        let data = ctx.data(code);
        let fuses = source.map_or(false, |c| hex(c).is_some() || matches!(c, POLYMERIZATION | DRAGONS_MIRROR));
        if !mine {
            return None;
        }
        if hint == Hint::SynchroMaterial {
            let plan = self.synchro.as_ref()?;
            return Some(if plan.uses(member.at) { 20_000.0 } else { -(data.attack as f64) - 500.0 });
        }
        if fuses && (member.at.location == Location::Extra || hint == Hint::FusionMaterial) {
            let plan = self.plan.as_ref()?;
            if member.at.location == Location::Extra {
                return Some(if plan.code == code { 20_000.0 } else { data.attack as f64 });
            }
            let named = plan.materials.iter().any(|p| p.at == Some(member.at)) || plan.by != By::Seal && plan.materials.iter().any(|p| p.at.is_none() && p.code == code);
            return Some(if named { 20_000.0 } else { ctx.card(member.at).map_or(0.0, |c| -part_cost(&ctx, c)) });
        }
        match hint {
            Hint::AddToHand | Hint::Target if matches!(source, Some(SUMMONERS_ART | REINFORCEMENT | WARRIOR_RETURNING)) => Some(self.fetch(&ctx, code)),
            Hint::SpecialSummon if source == Some(CAPTAIN) => Some(self.brought(&ctx, code)),
            Hint::SpecialSummon if source == Some(VALHALLA) => Some(match code {
                ATHENA => 9000.0,
                MAIDEN if ctx.in_hand(LIGHT_HEX) && !ctx.obs.summon_used => 5000.0,
                HYSTERIC => 2400.0,
                GELLENDUO => 2300.0,
                _ => data.attack.max(data.defense) as f64,
            }),
            Hint::SpecialSummon if source == Some(GIANT_RAT) => match code {
                ETOILE | BLADE_SKATER if ctx.in_hand(EARTH_HEX) || count(&ctx, Location::MonsterZone, EARTH_HEX) > 0 => Some(3500.0),
                EARTH_HEX if up(&ctx, ETOILE) || up(&ctx, BLADE_SKATER) || up(&ctx, ZOMBYRA) => Some(3600.0),
                _ => None,
            },
            Hint::SpecialSummon if source == Some(TOMATO) => match code {
                DARK_HEX if up(&ctx, DARK_BLADE) || up(&ctx, CANNON_SOLDIER) => Some(3600.0),
                CANNON_SOLDIER if count(&ctx, Location::MonsterZone, DARK_HEX) > 0 => Some(3500.0),
                _ => None,
            },
            Hint::Target | Hint::SpecialSummon if member.at.location == Location::Graveyard && source == Some(ATHENA) => Some(data.attack as f64),
            // Magical Dimension: the strongest comes.
            Hint::SpecialSummon if source == Some(MAGICAL_DIMENSION) => Some(data.attack as f64),
            // The Tribute for Athena: Gellenduo is both.
            Hint::Tribute | Hint::Release if member.at.location == Location::MonsterZone && ctx.in_hand(ATHENA) => {
                Some(if code == GELLENDUO { 5000.0 } else { -(ctx.card(member.at)?.attack as f64) })
            }
            _ => None,
        }
    }
}

impl Pilot {
    /// What Marauding Captain puts beside himself.
    fn brought(&self, ctx: &Ctx, code: u32) -> f64 {
        let made = self.makes(ctx, &[code]).max(if up(ctx, CAPTAIN) { 0.0 } else { self.makes(ctx, &[CAPTAIN, code]) });
        if made > 0.0 {
            return 3000.0 + made;
        }
        let data = ctx.data(code);
        match code {
            EXILED_FORCE => 1000.0,
            ETOILE | BLADE_SKATER if ctx.in_hand(EARTH_HEX) => 1900.0,
            _ if hex(code).is_some() => if ctx.in_hand(ETOILE) || ctx.in_hand(BLADE_SKATER) { 1900.0 } else { 600.0 },
            _ => data.attack.max(data.defense / 2) as f64,
        }
    }
}
