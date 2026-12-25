//! The pilot of Elemental HEROes that fuse: they attack, die, and are banished
//! from the Graveyard for a Fusion.
//!
//! The deck wants Stratos first (he fetches the next HERO), then two HEROes
//! of the right Attributes in the Graveyard and Miracle Fusion in the hand.
//! Every Fusion Spell is weighed before it is played ([`best_fusion`]): what
//! each monster of the Extra Deck would do on this field, less what its
//! materials are worth where they lie (next to nothing in the Graveyard,
//! much on the field when they can still attack), and the same plan then
//! names the monster and its materials. Searches fetch what the Fusion Spell
//! in the hand still lacks; costs are paid with what wants to be in the
//! Graveyard anyway (Necroshade, a high Level without him). Mask Change and
//! Skyscraper are played in the Battle Phase, where they are worth an attack.
//! A field that rules already is left alone by Polymerization ([`wants_fusion`]).
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use super::battle::wall;

pub const STRATOS: u32 = 40044918;
pub const ALIUS: u32 = 69884162;
pub const NEOS: u32 = 89943723;
pub const PRISMA: u32 = 89312388;
pub const OCEAN: u32 = 37195861;
const ICE_EDGE: u32 = 41077745;
const BUBBLEMAN: u32 = 79979666;
const HEAT: u32 = 98266377;
const LADY_HEAT: u32 = 95362816;
const WILDHEART: u32 = 86188410;
const SPARKMAN: u32 = 20721928;
const AVIAN: u32 = 21844576;
const BURSTINATRIX: u32 = 58932615;
const CLAYMAN: u32 = 84327329;
const NECROSHADE: u32 = 89252153;
const BLADEDGE: u32 = 59793705;
const CAPTAIN_GOLD: u32 = 80908502;
const KING_OF_THE_SWAMP: u32 = 79109599;
const ARMAGEDDON_KNIGHT: u32 = 28985331;
const DARK_GREPHER: u32 = 14536035;
const EXILED_FORCE: u32 = 74131780;
pub const EMERGENCY_CALL: u32 = 213326;
pub const REINFORCEMENT: u32 = 32807846;
pub const WARRIOR_RETURNING: u32 = 95281259;
pub const MIRACLE_FUSION: u32 = 45906428;
pub const POLYMERIZATION: u32 = 24094653;
const POLYMERIZATION_ART: u32 = 27847700;
const SUPER_POLYMERIZATION: u32 = 48130397;
pub const FUTURE_FUSION: u32 = 77565204;
const FUSION_RECOVERY: u32 = 18511384;
const MASK_CHANGE: u32 = 21143940;
const TRANSPORTER: u32 = 36261276;
const RIGHTEOUS_JUSTICE: u32 = 37318031;
const JUSTI_BREAK: u32 = 62271284;
const HEROS_BOND: u32 = 76442616;
pub const OVERSOUL: u32 = 63703130;
const SKYSCRAPER: u32 = 63035430;
const TERRAFORMING: u32 = 73628505;
pub const HERO_SIGNAL: u32 = 22020907;
const HERO_BARRIER: u32 = 44676200;
const MIRROR_GATE: u32 = 43452193;
const PIXIE_RING: u32 = 46502013;
const Z_ONE: u32 = 62499965;
const GUSTAPH: u32 = 47829960;
const BURST_RETURN: u32 = 27191436;
const FEATHER_SHOT: u32 = 19394153;
const DARK_HOLE: u32 = 53129443;
const LIGHTNING_VORTEX: u32 = 69162969;
const DARK_FACTORY: u32 = 90928333;
const FIFTH_HOPE: u32 = 55428811;

const ABSOLUTE_ZERO: u32 = 40854197;
const GREAT_TORNADO: u32 = 3642509;
const GAIA: u32 = 16304628;
const NOVA_MASTER: u32 = 1945387;
const THE_SHINING: u32 = 22061412;
const ADORATION: u32 = 45170821;
const TRINITY: u32 = 46759931;
pub const NEOS_KNIGHT: u32 = 72926163;
const FLAME_WINGMAN: u32 = 35809262;
const PHOENIX_ENFORCER: u32 = 41436536;
const SHINING_FLARE: u32 = 25366484;
const SHINING_PHOENIX: u32 = 88820235;
const THUNDER_GIANT: u32 = 61204971;
const MUDBALLMAN: u32 = 52031567;
const TEMPEST: u32 = 83121692;
const ELECTRUM: u32 = 29343734;
const RAMPART_BLASTER: u32 = 47737087;
const STEAM_HEALER: u32 = 81197327;
const MARINER: u32 = 14225239;
const WILD_WINGMAN: u32 = 55615891;
const WILDEDGE: u32 = 10526791;
const PLASMA_VICE: u32 = 60493189;
const NECROID_SHAMAN: u32 = 81003500;
const DARKBRIGHT: u32 = 41517968;
const INFERNO: u32 = 68745629;
const VAPOR: u32 = 10920352;
const GOKA: u32 = 58147549;

const SET_HERO: u16 = 0x8;
const SET_ELEMENTAL_HERO: u16 = 0x3008;

/// What a Fusion Monster asks for.
#[derive(Clone, Copy)]
enum Part {
    Is(u32),
    Hero,
    Elemental,
    Of(u32),
    Warrior,
}
use Part::*;

/// What each Fusion Monster of the HEROes is made of.
fn recipe(code: u32) -> &'static [Part] {
    match code {
        ABSOLUTE_ZERO => &[Of(attributes::WATER), Hero],
        GREAT_TORNADO => &[Of(attributes::WIND), Elemental],
        GAIA => &[Of(attributes::EARTH), Elemental],
        NOVA_MASTER => &[Of(attributes::FIRE), Elemental],
        THE_SHINING => &[Of(attributes::LIGHT), Elemental],
        ADORATION => &[Hero, Hero],
        TRINITY => &[Hero, Hero, Hero],
        NEOS_KNIGHT => &[Is(NEOS), Warrior],
        FLAME_WINGMAN | PHOENIX_ENFORCER => &[Is(AVIAN), Is(BURSTINATRIX)],
        SHINING_FLARE => &[Is(FLAME_WINGMAN), Is(SPARKMAN)],
        SHINING_PHOENIX => &[Is(PHOENIX_ENFORCER), Is(SPARKMAN)],
        THUNDER_GIANT => &[Is(SPARKMAN), Is(CLAYMAN)],
        MUDBALLMAN => &[Is(BUBBLEMAN), Is(CLAYMAN)],
        TEMPEST => &[Is(AVIAN), Is(SPARKMAN), Is(BUBBLEMAN)],
        ELECTRUM => &[Is(AVIAN), Is(BURSTINATRIX), Is(CLAYMAN), Is(BUBBLEMAN)],
        RAMPART_BLASTER => &[Is(CLAYMAN), Is(BURSTINATRIX)],
        STEAM_HEALER => &[Is(BURSTINATRIX), Is(BUBBLEMAN)],
        MARINER => &[Is(BUBBLEMAN), Is(AVIAN)],
        WILD_WINGMAN => &[Is(WILDHEART), Is(AVIAN)],
        WILDEDGE => &[Is(WILDHEART), Is(BLADEDGE)],
        PLASMA_VICE => &[Is(SPARKMAN), Is(BLADEDGE)],
        NECROID_SHAMAN => &[Is(WILDHEART), Is(NECROSHADE)],
        DARKBRIGHT => &[Is(SPARKMAN), Is(NECROSHADE)],
        INFERNO => &[Is(HEAT), Is(LADY_HEAT)],
        _ => &[],
    }
}

/// The Spell that fuses, which says where the materials may lie.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum By {
    Miracle,
    Poly,
    Super,
}

/// The way of fusing that a card is, if it is one.
pub fn fusion_spell(ctx: &Ctx, code: u32) -> Option<By> {
    match ctx.canonical(code) {
        MIRACLE_FUSION => Some(By::Miracle),
        POLYMERIZATION | POLYMERIZATION_ART => Some(By::Poly),
        SUPER_POLYMERIZATION => Some(By::Super),
        _ => None,
    }
}

/// A Fusion we could make now: the monster, its materials, and what the
/// whole exchange is worth, in ATK.
#[derive(Clone, Debug)]
pub struct Plan {
    pub code: u32,
    pub materials: Vec<CardRef>,
    pub worth: f64,
}

/// A HERO of any kind.
pub fn hero(ctx: &Ctx, code: u32) -> bool {
    let data = ctx.data(code);
    data.is_monster() && data.in_set(SET_HERO)
}

/// An Elemental HERO.
pub fn elemental(ctx: &Ctx, code: u32) -> bool {
    let data = ctx.data(code);
    data.is_monster() && data.in_set(SET_ELEMENTAL_HERO)
}

/// An Elemental HERO that is a Normal Monster on the field and in the
/// Graveyard: a Gemini Monster too.
pub fn normal_hero(ctx: &Ctx, code: u32) -> bool {
    elemental(ctx, code) && (ctx.data(code).is(types::NORMAL) || ctx.data(code).is(types::GEMINI))
}

/// May this card be that material?
fn fits(ctx: &Ctx, card: &CardView, part: Part) -> bool {
    let Some(code) = card.code.map(|c| ctx.canonical(c)) else { return false };
    let data = ctx.data(code);
    match part {
        Is(name) => code == name,
        Hero => hero(ctx, code),
        Elemental => elemental(ctx, code),
        Of(attribute) => data.attribute & attribute != 0,
        Warrior => data.race & races::WARRIOR != 0,
    }
}

/// Cards of a player's pile that are of one kind.
pub fn count(ctx: &Ctx, player: u8, location: Location, f: impl Fn(&Ctx, u32) -> bool) -> usize {
    ctx.pile(player, location).iter().filter(|c| c.code.map_or(false, |k| f(ctx, ctx.canonical(k)))).count()
}

/// What a material is worth where it lies.
fn material_cost(ctx: &Ctx, card: &CardView, by: By) -> f64 {
    let code = card.code.map_or(0, |c| ctx.canonical(c));
    let data = ctx.data(code);
    if card.at.controller != ctx.me {
        return -(ctx.threat(card) as f64);
    }
    match card.at.location {
        Location::Graveyard => {
            // Necroshade still brings a high Level out for nothing.
            let calls = code == NECROSHADE && ctx.hand_codes().iter().any(|&c| elemental(ctx, c) && ctx.data(c).level >= 5);
            60.0 + match code {
                NECROSHADE if calls => 900.0,
                STRATOS => 120.0,
                KING_OF_THE_SWAMP => 40.0,
                _ if normal_hero(ctx, code) && ctx.in_hand(OVERSOUL) => 200.0,
                _ => 0.0,
            }
        }
        Location::Hand => match code {
            STRATOS => 1700.0,
            ALIUS => 1000.0,
            KING_OF_THE_SWAMP => 350.0,
            _ if data.level >= 5 => 250.0,
            _ => 250.0 + 0.35 * data.attack as f64,
        },
        _ => {
            let attack = card.attack.max(0) as f64;
            if data.is_extra() {
                return 700.0 + attack;
            }
            if !card.position.face_up || !card.position.attack {
                return 250.0;
            }
            let theirs = ctx.opp_best_attack();
            let strikes = ctx.main1() && ctx.can_attack(card) && by != By::Super;
            if ctx.monsters(ctx.opp).is_empty() && strikes {
                attack
            } else if card.attack > theirs {
                if strikes { 0.9 * attack } else { 0.65 * attack }
            } else {
                0.3 * attack
            }
        }
    }
}

/// What a Fusion Monster would do on this field, in ATK.
fn result(ctx: &Ctx, code: u32, materials: &[&CardView], by: By) -> f64 {
    let gone = |c: &CardView| materials.iter().any(|m| m.at == c.at);
    let theirs: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| !gone(c)).collect();
    let up: Vec<&&CardView> = theirs.iter().filter(|c| c.position.face_up).collect();
    let n = theirs.len() as f64;
    let best = theirs.iter().map(|c| ctx.battle_stat(c)).max().unwrap_or(0) as f64;
    let strongest = up.iter().map(|c| c.attack).max().unwrap_or(0) as f64;
    let first = ctx.main1() && ctx.obs.turn > 1;
    let elementals = materials.iter().filter(|m| m.code.map_or(false, |c| elemental(ctx, c))).count() as f64;
    let hand = ctx.hand_size(ctx.me) as f64 - 1.0 - materials.iter().filter(|m| m.at.location == Location::Hand).count() as f64;
    let printed = ctx.data(code).attack as f64;
    let mask = ctx.in_hand(MASK_CHANGE) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, MASK_CHANGE) || ctx.is(c, TRANSPORTER));
    let water = [ctx.me, ctx.opp].into_iter().flat_map(|p| ctx.monsters(p)).filter(|c| !gone(c) && c.position.face_up && ctx.view_data(c).attribute & attributes::WATER != 0).count() as f64;
    let banished = count(ctx, ctx.me, Location::Banished, elemental) as f64 + if by == By::Miracle { elementals } else { 0.0 };
    let buried = count(ctx, ctx.me, Location::Graveyard, elemental) as f64;
    let (attack, extra) = match code {
        // Whoever takes him off the field loses all his monsters.
        ABSOLUTE_ZERO => (printed + 500.0 * water, 900.0 + 200.0 * n + if mask && n > 0.0 { 900.0 } else { 0.0 }),
        GREAT_TORNADO => {
            let half = up.iter().map(|c| c.attack.max(0) as f64).sum::<f64>() / 2.0;
            // Halved, what they have falls to everything we have.
            let stands = theirs.iter().map(|c| if c.position.face_up { ctx.battle_stat(c) as f64 / 2.0 } else { 1500.0 }).fold(0.0, f64::max);
            return printed + 0.5 * half + if printed > stands { 600.0 } else { -400.0 };
        }
        GAIA => (printed + if first { strongest / 2.0 } else { 0.0 }, -0.25 * strongest),
        NOVA_MASTER => (printed, if n > 0.0 { 450.0 } else { 150.0 }),
        // Gone, he gives two of the banished back.
        THE_SHINING => (printed + 300.0 * banished, 300.0 + 150.0 * banished.min(2.0)),
        ADORATION => (printed, 0.0),
        TRINITY => (if first && n > 0.0 { 5000.0 } else { printed }, if n > 0.0 { 300.0 * n } else { -1500.0 }),
        NEOS_KNIGHT => {
            let other = materials.iter().filter(|m| !fits(ctx, m, Is(NEOS))).filter_map(|m| m.code).map(|c| ctx.data(c).attack).max().unwrap_or(0) as f64;
            (printed + other / 2.0, if n >= 2.0 { 700.0 } else if n == 0.0 { -1500.0 } else { 0.0 })
        }
        SHINING_FLARE => (printed + 300.0 * (buried + if by == By::Poly { elementals } else { -elementals }), 700.0),
        SHINING_PHOENIX => (printed + 300.0 * (buried + if by == By::Poly { elementals } else { -elementals }), 300.0),
        FLAME_WINGMAN => (printed, 350.0),
        PHOENIX_ENFORCER => (printed, 250.0),
        ELECTRUM => (printed, 100.0),
        MARINER => (printed, if best > 1400.0 && !ctx.set_backrow(ctx.me).is_empty() { 900.0 } else { 0.0 }),
        WILD_WINGMAN => (printed, if hand >= 1.0 { 300.0 * ctx.spell_traps(ctx.opp).len() as f64 } else { 0.0 }),
        WILDEDGE => (printed, 400.0 * (n - 1.0).max(0.0)),
        PLASMA_VICE => (printed, if hand >= 1.0 && up.iter().any(|c| c.position.attack) { 800.0 } else { 0.0 }),
        THUNDER_GIANT => (printed, if hand >= 1.0 && up.iter().any(|c| ctx.view_data(c).attack < 2400) { 800.0 } else { 0.0 }),
        NECROID_SHAMAN => {
            let back = ctx.graveyard(ctx.opp).iter().filter(|c| ctx.view_data(c).is_monster()).map(|c| ctx.view_data(c).attack).min().unwrap_or(0) as f64;
            (printed, if n > 0.0 { 0.9 * best - 0.4 * back } else { -300.0 })
        }
        DARKBRIGHT => (printed, 200.0),
        _ => (printed, 0.0),
    };
    let removes = matches!(code, NECROID_SHAMAN) || (matches!(code, PLASMA_VICE | THUNDER_GIANT) && hand >= 1.0);
    attack + extra + if attack > best || removes { 600.0 } else { -400.0 }
}

/// The best Fusion this Spell can make now with what lies about.
pub fn best_fusion(ctx: &Ctx, by: By, more: &[u32]) -> Option<Plan> {
    let mut pool: Vec<&CardView> = Vec::new();
    match by {
        By::Miracle => pool.extend(ctx.graveyard(ctx.me)),
        By::Poly => pool.extend(ctx.hand()),
        By::Super => pool.extend(ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up)),
    }
    pool.extend(ctx.monsters(ctx.me));
    pool.retain(|c| ctx.view_data(c).is_monster());
    let mut extra: Vec<u32> = ctx.pile(ctx.me, Location::Extra).iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).chain(more.iter().copied()).collect();
    extra.sort_unstable();
    extra.dedup();
    let price = match by {
        By::Miracle => 500.0,
        By::Poly => 800.0,
        By::Super => 1100.0,
    };
    let mut best: Option<Plan> = None;
    for code in extra {
        let parts = recipe(code);
        if parts.is_empty() || (by == By::Miracle && !elemental(ctx, code)) {
            continue;
        }
        let mut chosen: Vec<&CardView> = Vec::new();
        combine(ctx, parts, &pool, false, &mut chosen, &mut |materials| {
            let theirs = materials.iter().filter(|m| m.at.controller == ctx.opp).count();
            if by == By::Super && theirs == 0 {
                return;
            }
            let cost: f64 = materials.iter().map(|m| material_cost(ctx, m, by)).sum();
            let worth = result(ctx, code, materials, by) - cost - price;
            if best.as_ref().map_or(true, |b| worth > b.worth) {
                best = Some(Plan { code, materials: materials.iter().map(|m| m.at).collect(), worth });
            }
        });
    }
    best
}

/// Every choice of cards that fills the parts of a recipe.
fn combine<'a>(ctx: &Ctx, parts: &[Part], pool: &[&'a CardView], swamp: bool, chosen: &mut Vec<&'a CardView>, found: &mut dyn FnMut(&[&'a CardView])) {
    let Some((&part, rest)) = parts.split_first() else {
        found(chosen);
        return;
    };
    for &card in pool {
        if chosen.iter().any(|c| c.at == card.at) {
            continue;
        }
        let stands_in = !swamp && matches!(part, Is(_)) && ctx.is(card, KING_OF_THE_SWAMP);
        if !stands_in && !fits(ctx, card, part) {
            continue;
        }
        chosen.push(card);
        combine(ctx, rest, pool, swamp || stands_in, chosen, found);
        chosen.pop();
    }
}

/// Is a Fusion worth its Spell now? With a field that already wins its
/// battles a Fusion has to be better than that to be made.
pub fn wants_fusion(ctx: &Ctx, plan: &Plan, by: By) -> bool {
    let rules = ctx.my_best_attack() > wall(ctx) && ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && c.position.attack).count() >= 1;
    let least = match (by, rules) {
        (By::Miracle, _) => 0.0,
        (By::Poly, true) => 2200.0,
        (By::Poly, false) => 100.0,
        (By::Super, _) => 1200.0,
    };
    plan.worth > least
}

/// Which HERO a search should bring: what the Fusion Spells in the hand still
/// lack, Stratos before all (he is a search himself), else the best attacker.
pub fn search_score(ctx: &Ctx, code: u32) -> f64 {
    let held = ctx.hand_codes().iter().filter(|c| ctx.canonical(**c) == code).count() as f64;
    let mut score = match code {
        STRATOS => 6000.0,
        ALIUS => 1950.0,
        PRISMA => 1900.0,
        HEAT => 1800.0,
        OCEAN | WILDHEART => 1500.0,
        ICE_EDGE => 1400.0,
        _ => ctx.data(code).attack as f64 * 0.7 + 300.0,
    };
    if ctx.data(code).level >= 5 {
        score = 600.0;
    }
    // One HERO in the Graveyard or on the field and Miracle Fusion in the
    // hand: the one that comes is the other material.
    if ctx.in_hand(MIRACLE_FUSION) || ctx.in_hand(POLYMERIZATION) || ctx.in_hand(POLYMERIZATION_ART) {
        let theirs = wall(ctx) as f64;
        let data = ctx.data(code);
        let brings = [
            (attributes::WATER, ABSOLUTE_ZERO, 2900.0),
            (attributes::WIND, GREAT_TORNADO, 2800.0 + theirs / 2.0),
            (attributes::LIGHT, THE_SHINING, 3000.0),
            (attributes::FIRE, NOVA_MASTER, 2800.0),
            (attributes::EARTH, GAIA, 2300.0 + theirs / 3.0),
        ];
        let extra = ctx.pile(ctx.me, Location::Extra);
        let best = brings.iter().filter(|(a, f, _)| data.attribute & a != 0 && extra.iter().any(|c| ctx.is(c, *f))).map(|(_, _, w)| *w).fold(0.0, f64::max);
        score += 0.35 * best;
    }
    score - 700.0 * held
}

/// The least we would miss, for a discard or another cost from the hand.
pub fn discard_score(ctx: &Ctx, code: u32) -> Option<f64> {
    let fuses = ctx.in_hand(MIRACLE_FUSION);
    let buried = ctx.count_in(ctx.me, Location::Graveyard, NECROSHADE) > 0;
    Some(match code {
        NECROSHADE => 900.0,
        BLADEDGE | NEOS if !buried => -300.0,
        KING_OF_THE_SWAMP => -250.0,
        AVIAN | BURSTINATRIX | CLAYMAN | BUBBLEMAN | SPARKMAN | LADY_HEAT => if fuses { 200.0 } else { -350.0 },
        ICE_EDGE | OCEAN | WILDHEART => if fuses { 0.0 } else { -700.0 },
        FUSION_RECOVERY | HEROS_BOND => -600.0,
        STRATOS => -2300.0,
        MIRACLE_FUSION => -2400.0,
        EMERGENCY_CALL => -2000.0,
        _ => return None,
    })
}

/// The ATK this Fusion Monster attacks with this turn, and the share of
/// theirs that is left when it does.
fn strikes_with(ctx: &Ctx, code: u32) -> Option<(i32, i32)> {
    let up: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).collect();
    let strongest = up.iter().map(|c| c.attack).max().unwrap_or(0);
    let printed = ctx.data(code).attack;
    let buried = count(ctx, ctx.me, Location::Graveyard, elemental) as i32;
    Some(match code {
        GAIA => (printed + strongest / 2, 1),
        GREAT_TORNADO => (printed, 2),
        THE_SHINING => (printed + 300 * count(ctx, ctx.me, Location::Banished, elemental) as i32, 1),
        SHINING_FLARE | SHINING_PHOENIX => (printed + 300 * buried, 1),
        ABSOLUTE_ZERO => (printed + 500 * [ctx.me, ctx.opp].iter().flat_map(|p| ctx.monsters(*p)).filter(|c| c.position.face_up && !ctx.is(c, ABSOLUTE_ZERO) && ctx.view_data(c).attribute & attributes::WATER != 0).count() as i32, 1),
        _ => return None,
    })
}

/// Has this monster of ours done its attack, so that another in its place is
/// one more?
pub fn spent(ctx: &Ctx, card: &CardView) -> bool {
    card.battles > 0 || !ctx.can_attack(card)
}

/// The strategy, with what it remembers of the duel.
#[derive(Clone, Default)]
pub struct Pilot {
    plan: Option<Plan>,
}

impl Pilot {
    /// King of the Swamp is discarded when the Polymerization he fetches, or
    /// Miracle Fusion with him in the Graveyard, makes something now.
    fn swamp(ctx: &Ctx) -> bool {
        let holds = ctx.in_hand(POLYMERIZATION) || ctx.in_hand(POLYMERIZATION_ART);
        if !holds {
            // As if the Spell were there and he gone.
            if let Some(plan) = best_fusion(ctx, By::Poly, &[]) {
                let uses_him = plan.materials.iter().any(|at| ctx.card(*at).map_or(false, |c| ctx.is(c, KING_OF_THE_SWAMP)));
                if !uses_him && wants_fusion(ctx, &plan, By::Poly) {
                    return true;
                }
            }
        }
        let others = count(ctx, ctx.me, Location::Graveyard, hero) + count(ctx, ctx.me, Location::MonsterZone, hero);
        ctx.in_hand(MIRACLE_FUSION) && others >= 1 && best_fusion(ctx, By::Miracle, &[]).is_none()
    }

    /// As many Spells and Traps go as we have HEROes: theirs must be enough.
    fn justice(ctx: &Ctx) -> bool {
        let n = count(ctx, ctx.me, Location::MonsterZone, elemental);
        let theirs = ctx.spell_traps(ctx.opp).len();
        n >= 1 && theirs >= n && (n >= 2 || theirs >= 1)
    }

    /// Mask Change: a HERO that has attacked becomes another that has not;
    /// Absolute Zero takes their field with it besides.
    fn mask_target(ctx: &Ctx, saving: Option<CardRef>) -> Option<(CardRef, f64)> {
        let theirs = ctx.monsters(ctx.opp).len() as f64;
        let has = |code: u32| ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, code));
        ctx.monsters(ctx.me)
            .into_iter()
            .filter(|c| c.code.map_or(false, |k| hero(ctx, k)) && !ctx.is(c, VAPOR) && !ctx.is(c, GOKA))
            .filter_map(|c| {
                let attribute = ctx.view_data(c).attribute;
                let body = if attribute & attributes::WATER != 0 && has(VAPOR) {
                    2400.0
                } else if attribute & attributes::FIRE != 0 && has(GOKA) {
                    2200.0 + 100.0 * (count(ctx, ctx.me, Location::Graveyard, hero) as f64 + 1.0)
                } else {
                    return None;
                };
                let zero = if ctx.is(c, ABSOLUTE_ZERO) { 1000.0 * theirs } else { 0.0 };
                let lost = if saving == Some(c.at) { 0.0 } else { c.attack.max(0) as f64 };
                Some((c.at, body + zero - lost))
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        match code {
            // Two bodies more are for an attack.
            HEROS_BOND => ctx.obs.turn == 1 && !ctx.monsters(ctx.me).is_empty(),
            // Not a card and a discard for what an attack takes.
            LIGHTNING_VORTEX if t.planning() => {
                let up: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).collect();
                let ours = ctx.hand().iter().filter(|c| !ctx.obs.summon_used && ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0).map(|c| ctx.view_data(c).attack).max().unwrap_or(0).max(ctx.my_best_attack());
                ctx.main1() && ctx.obs.turn > 1 && up.len() == 1 && ours > ctx.battle_stat(up[0])
            }
            _ if fusion_spell(ctx, code).is_some() && ctx.my_turn() => {
                let by = fusion_spell(ctx, code).unwrap_or(By::Poly);
                !best_fusion(ctx, by, &[]).map_or(false, |plan| wants_fusion(ctx, &plan, by))
            }
            KING_OF_THE_SWAMP => !Self::swamp(ctx),
            RIGHTEOUS_JUSTICE => !Self::justice(ctx),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            MIRACLE_FUSION => 2500,
            STRATOS => 2200,
            EMERGENCY_CALL => 1900,
            SUPER_POLYMERIZATION => 1700,
            POLYMERIZATION | POLYMERIZATION_ART => 1300,
            FUTURE_FUSION => 1800,
            MASK_CHANGE => 1700,
            HERO_SIGNAL => 1400,
            KING_OF_THE_SWAMP => 900,
            NECROSHADE => 700,
            BLADEDGE => 1500,
            ALIUS => 1900,
            ABSOLUTE_ZERO => 3200,
            THE_SHINING => 2600 + 300 * count(ctx, ctx.me, Location::Banished, elemental) as i32,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [FUTURE_FUSION, EMERGENCY_CALL, REINFORCEMENT] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        // Back to the hand with whoever searches or attacks best.
        if let Some(i) = t.activate(WARRIOR_RETURNING) {
            if ctx.count_in(ctx.me, Location::Graveyard, STRATOS) > 0 || !ctx.hand().iter().any(|c| ctx.view_data(c).is_monster()) {
                return t.pick(i);
            }
        }
        let skyscraper = ctx.face_up_on_field(ctx.me, SKYSCRAPER);
        if !skyscraper {
            for code in [SKYSCRAPER, TERRAFORMING] {
                if let Some(i) = t.activate_from(code, Location::Hand) {
                    return t.pick(i);
                }
            }
            if !ctx.in_hand(SKYSCRAPER) {
                if let Some(i) = t.activate_from(CAPTAIN_GOLD, Location::Hand) {
                    return t.pick(i);
                }
            }
        }
        for code in [DARK_FACTORY, FIFTH_HOPE, KING_OF_THE_SWAMP, FUSION_RECOVERY] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        // Grepher puts Necroshade where he belongs.
        if ctx.count_in(ctx.me, Location::Graveyard, NECROSHADE) == 0 {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(DARK_GREPHER), Some(Location::Hand)).filter(|_| ctx.in_hand(NECROSHADE)) {
                return t.pick(i);
            }
            if let Some(i) = t.activate_from(DARK_GREPHER, Location::MonsterZone).filter(|_| ctx.in_hand(NECROSHADE)) {
                return t.pick(i);
            }
        }
        // Stratos sees the field before anything is fused away.
        if let Some(i) = t.find(ChoiceKind::NormalSummon, Some(STRATOS), Some(Location::Hand)) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(RIGHTEOUS_JUSTICE, Location::Hand) {
            return t.pick(i);
        }
        // Their field goes before ours is built.
        if let Some(i) = t.activate_from(DARK_HOLE, Location::Hand) {
            if ctx.swept_strength(DARK_HOLE) >= ctx.field_strength(ctx.me) + 1500 && ctx.opp_best_attack() >= 1800 {
                return t.pick(i);
            }
        }
        for (code, by) in [(SUPER_POLYMERIZATION, By::Super), (MIRACLE_FUSION, By::Miracle), (POLYMERIZATION, By::Poly), (POLYMERIZATION_ART, By::Poly)] {
            if let Some(i) = t.activate(code) {
                if let Some(plan) = best_fusion(&ctx, by, &[]).filter(|plan| wants_fusion(&ctx, plan, by)) {
                    self.plan = Some(plan);
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = t.activate(HEROS_BOND) {
            return t.pick(i);
        }
        None
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate(MASK_CHANGE) {
            let rest = ctx.monsters(ctx.me).iter().any(|c| ctx.can_attack(c) && (ctx.monsters(ctx.opp).is_empty() || c.attack > wall(&ctx)));
            if let Some((at, _)) = Self::mask_target(&ctx, None) {
                let card = ctx.card(at)?;
                let zero = ctx.is(card, ABSOLUTE_ZERO) && !ctx.monsters(ctx.opp).is_empty();
                if spent(&ctx, card) && !rest || zero && spent(&ctx, card) {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let normal = choice.kind == ChoiceKind::NormalSummon;
        let bodies = ctx.monsters(ctx.me).len();
        let called = ctx.count_in(ctx.me, Location::Graveyard, NECROSHADE) > 0;
        Some(match code {
            STRATOS if normal => Some(6000.0),
            STRATOS => None,
            // Without a Tribute, by Necroshade.
            BLADEDGE | NEOS if normal && called && (bodies < 2 || ctx.data(code).level < 7) => Some(4500.0),
            BLADEDGE | NEOS if normal && called => Some(4500.0),
            NECROSHADE if normal && called => Some(1000.0),
            NECROSHADE => None,
            ARMAGEDDON_KNIGHT if normal && !called => Some(3000.0),
            DARK_GREPHER if normal && !called => Some(2600.0),
            CAPTAIN_GOLD if normal && ctx.face_up_on_field(ctx.me, SKYSCRAPER) => Some(2100.0),
            CAPTAIN_GOLD => None,
            EXILED_FORCE => return None,
            // 800 ATK: he is Set, or the last card of the hand.
            BUBBLEMAN if normal => (ctx.hand_size(ctx.me) == 1 && bodies == 0).then_some(1500.0),
            GUSTAPH if normal && ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).is_spell()).count() >= 2 => Some(1990.0),
            _ if normal && ctx.face_up_on_field(ctx.me, SKYSCRAPER) && elemental(&ctx, code) && ctx.data(code).tributes() == 0
                && ctx.data(code).attack + 1000 > ctx.opp_best_attack() => Some(ctx.data(code).attack as f64 + 200.0),
            _ => return None,
        })
    }

    /// Summoned to attack what is bigger than its printed ATK.
    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let (attack, share) = strikes_with(&ctx, ctx.canonical(code))?;
        let ahead = ctx.my_turn() && ctx.main1() && ctx.obs.turn > 1;
        let beats = ctx.monsters(ctx.opp).iter().any(|c| attack > if c.position.face_up { ctx.battle_stat(c) / share } else { ctx.battle_stat(c) });
        (ahead && beats).then_some(Position::FACE_UP_ATTACK)
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let code = attacker.code.map(|c| ctx.canonical(c))?;
        if attacker.at.controller != ctx.me || !target.position.face_up {
            return None;
        }
        // Skyscraper lifts whoever attacks something bigger.
        let lifted = elemental(ctx, code) && target.attack > attacker.attack && [ctx.me, ctx.opp].iter().any(|p| ctx.face_up_on_field(*p, SKYSCRAPER));
        let stat = ctx.battle_stat(target);
        if lifted && !ctx.battle_proof(target) {
            let attack = attacker.attack + 1000;
            return Some(if attack > stat {
                Outcome::Win { trick: false }
            } else if attack == stat && target.position.attack {
                Outcome::Trade
            } else if target.position.attack {
                Outcome::Lose
            } else {
                Outcome::Bounce
            });
        }
        // If Absolute Zero falls, every monster they have goes with him.
        if code == ABSOLUTE_ZERO && target.position.attack && target.attack >= attacker.attack && ctx.monsters(ctx.opp).len() >= 2 && target.attack - attacker.attack < ctx.my_lp() / 3 {
            return Some(Outcome::Win { trick: false });
        }
        None
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        Some(match code {
            HERO_SIGNAL => Response::new(95.0),
            // It guards the weakest of two in Attack Position, once it is up.
            PIXIE_RING => {
                let ours = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && c.position.attack).count();
                let before = !ctx.my_turn() && !matches!(ctx.phase(), Some(Phase::Main2 | Phase::End));
                if ours >= 2 && before && !ctx.monsters(ctx.opp).is_empty() { Response::new(70.0) } else { Response::no() }
            }
            // It spares the Normal Monsters, a Gemini Monster among them.
            JUSTI_BREAK => {
                let falls = |p: u8| ctx.monsters(p).into_iter().filter(|c| c.position.face_up && c.position.attack && !ctx.view_data(c).is(types::NORMAL) && !ctx.view_data(c).is(types::GEMINI)).map(|c| ctx.threat(c)).sum::<i32>();
                if falls(ctx.opp) > falls(ctx.me) { Response::new(130.0) } else { Response::no() }
            }
            STRATOS | ARMAGEDDON_KNIGHT | THE_SHINING | GREAT_TORNADO | GAIA | ABSOLUTE_ZERO | NOVA_MASTER | NECROID_SHAMAN | DARKBRIGHT => Response::new(120.0),
            HERO_BARRIER => match ctx.incoming_attack() {
                Some((attacker, target)) if ctx.attack_hurts(attacker, target) => Response::new(85.0),
                _ => Response::no(),
            },
            // The attacker is ours for the battle, and our weaker one theirs.
            MIRROR_GATE => match ctx.incoming_attack() {
                Some((attacker, Some(target))) if attacker.attack > target.attack => Response::new(92.0),
                _ => Response::no(),
            },
            SUPER_POLYMERIZATION if !ctx.my_turn() => {
                let struck = ctx.incoming_attack().map_or(false, |(a, b)| ctx.attack_hurts(a, b));
                match best_fusion(&ctx, By::Super, &[]).filter(|plan| struck && wants_fusion(&ctx, plan, By::Super)) {
                    Some(plan) => {
                        self.plan = Some(plan);
                        Response::new(90.0)
                    }
                    None => Response::no(),
                }
            }
            MASK_CHANGE => {
                // What is about to die leaves as something else.
                let doomed = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp).and_then(|l| l.targets.iter().find(|at| at.controller == ctx.me && at.location == Location::MonsterZone).copied());
                let struck = ctx.incoming_attack().and_then(|(a, b)| b.filter(|b| a.attack >= ctx.battle_stat(b)).map(|b| b.at));
                match doomed.or(struck) {
                    Some(at) => match Self::mask_target(&ctx, Some(at)) {
                        Some((target, gain)) if target == at && gain > 0.0 => Response::targeting(88.0, vec![at]),
                        _ => Response::no(),
                    },
                    None => Response::no(),
                }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let mine = member.at.controller == ctx.me;
        let code = ctx.canonical(member.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let hint = t.decision.hint;
        let by = source.and_then(|c| fusion_spell(&ctx, c));
        if member.at.location == Location::Extra && mine {
            if source == Some(FUTURE_FUSION) {
                // The materials go to the Graveyard, where Miracle Fusion wants them.
                return Some(ctx.data(code).attack as f64 + 900.0 * recipe(code).len() as f64);
            }
            if by.is_some() {
                if let Some(plan) = &self.plan {
                    return Some(if plan.code == code { 20_000.0 } else { ctx.data(code).attack as f64 });
                }
            }
            return None;
        }
        if hint == Hint::FusionMaterial {
            if let (Some(plan), Some(by)) = (&self.plan, by) {
                if plan.materials.contains(&member.at) {
                    return Some(20_000.0);
                }
                return ctx.card(member.at).map(|c| -material_cost(&ctx, c, by));
            }
            // Future Fusion: names we want to see in the Graveyard.
            return (member.at.location == Location::Deck).then(|| match code {
                NECROSHADE => 900.0,
                STRATOS => 100.0,
                ALIUS => 300.0,
                _ => 600.0,
            });
        }
        if !mine {
            return None;
        }
        match hint {
            Hint::AddToHand | Hint::Target | Hint::ReturnToHand if matches!(source, Some(EMERGENCY_CALL | REINFORCEMENT | WARRIOR_RETURNING | STRATOS)) || (source == Some(OCEAN) && member.at.location == Location::Graveyard) => {
                // Not a Fusion Monster, who only goes back to the Extra Deck.
                Some(if ctx.data(code).is_extra() { -1000.0 } else { search_score(&ctx, code) })
            }
            Hint::ReturnToHand if source == Some(OCEAN) => Some(if code == STRATOS { 5000.0 } else { -2000.0 }),
            Hint::SpecialSummon if source == Some(HERO_SIGNAL) => Some(match code {
                STRATOS => 6000.0,
                _ => ctx.data(code).attack.max(ctx.data(code).defense) as f64 + if member.at.location == Location::Deck { 300.0 } else { 0.0 },
            }),
            Hint::ToGraveyard if member.at.location == Location::Deck => Some(match code {
                NECROSHADE if ctx.count_in(ctx.me, Location::Graveyard, NECROSHADE) == 0 => 5000.0,
                NECROSHADE => 2000.0,
                _ => 500.0,
            }),
            Hint::Discard | Hint::ToGraveyard if member.at.location == Location::Hand => discard_score(&ctx, code),
            // King of the Swamp, or whoever else is Tributed for a cost.
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        if t.decision.subject.or(t.memory.last_activated).map(|c| ctx.canonical(c)) != Some(STRATOS) {
            return None;
        }
        // Stratos: destroy as many Spells and Traps as there are other
        // HEROes, or fetch one.
        let others = count(&ctx, ctx.me, Location::MonsterZone, hero).saturating_sub(1);
        let hits = others.min(ctx.spell_traps(ctx.opp).len());
        let held = count(&ctx, ctx.me, Location::Hand, |ctx, c| ctx.data(c).is_monster());
        let wanted = if hits >= 2 || (hits >= 1 && held >= 2) { 1 } else { 2 };
        t.choices().find(|(_, c)| c.description & 0xf == wanted).map(|(i, _)| i)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        match t.ctx.canonical(code) {
            // Kept in the hand for the Battle Phase of our turn; Set, it can
            // still save what they aim at.
            MASK_CHANGE => Some(!t.ctx.main1() && !t.ctx.monsters(t.ctx.me).is_empty()),
            SUPER_POLYMERIZATION => Some(!t.ctx.main1() || t.ctx.obs.turn == 1),
            // Nothing else is ever done with them.
            Z_ONE | BURST_RETURN | FEATHER_SHOT => Some(true),
            _ => None,
        }
    }
}
