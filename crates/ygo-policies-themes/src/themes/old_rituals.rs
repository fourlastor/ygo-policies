//! The `old-rituals` theme: forgotten Ritual Monsters, each paid for with what
//! has done its work.
//!
//! One count says which Ritual Summon can be made, and for how much
//! (`payment`, exact Levels where the Spell asks for them): the searchers fetch
//! the half that is missing, a spent searcher or a Djinn of the Graveyard is
//! the Tribute, and a Ritual Spell waits while the price is too high.
//!
//! dark-pacts: Dark Grepher and Armageddon Knight put the Djinns where they
//! pay, and Contract with the Abyss wants exactly the Levels.
//! four-winds: Elemental Mistress Doriado is worth what Fuh-Rin-Ka-Zan does
//! beside her, so she comes when one is Set or in the hand.
//! two-legends: 3000 ATK by Ritual or by Ancient Rules; Trade-In takes the
//! Level 8 that waits for nothing we hold.
//! wild-man: Normal Monsters first; once in the Graveyard they are the ATK of
//! Cu Chulainn the Awakened, and Genex Controller makes Arcanite Magician of
//! Gemini Elf.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{staples, tactics};

const GARMA: u32 = 90844184;
const CHAKRA: u32 = 65393205;
const GARLANDOLF: u32 = 30646525;
const MIRROR: u32 = 31890399;
const BURGER: u32 = 30243636;
const DORIADO: u32 = 99414168;
const SOLDIER: u32 = 5405694;
const CHAOS: u32 = 30208479;
const CU: u32 = 10789972;
const LYCAN: u32 = 84385264;

const CONTRACT: u32 = 69035382;
const OATH: u32 = 78577570;
const RESURRECTION: u32 = 39399168;
const BLESSING: u32 = 23965037;
const CHANT: u32 = 59820352;
const LUSTER_RITUAL: u32 = 55761792;
const MAGIC_RITUAL: u32 = 76792184;
const ADVANCED: u32 = 46052429;
const EMBLEM: u32 = 9845733;
const SYNTHESIS: u32 = 72446038;

const MANJU: u32 = 95492061;
const SENJU: u32 = 23401839;
const SONIC_BIRD: u32 = 57617178;
const PREPARATION: u32 = 96729612;
const KNIGHT: u32 = 28985331;
const GREPHER: u32 = 14536035;
const RELEASER: u32 = 8903700;
const PRESIDER: u32 = 34358408;
const RAVEN: u32 = 34334692;
const FOOLISH: u32 = 81439173;

const VALKYRIA: u32 = 80304126;
const GEMINI: u32 = 69140098;
const KYCOO: u32 = 88240808;
const FUH_RIN: u32 = 1781310;
const CIRCLE: u32 = 50755;
const DIMENSION: u32 = 28553439;

const BLUE_EYES: u32 = 89631139;
const COSMO: u32 = 38999506;
const TRADE_IN: u32 = 38120068;
const ANCIENT_RULES: u32 = 10667321;
const SUMMONERS_ART: u32 = 79816536;
const LIGHTEN: u32 = 37231841;
const BIRTHRIGHT: u32 = 35539880;
const REBORN: u32 = 83764718;

const VORSE: u32 = 14898066;
const LUSTER: u32 = 11091375;
const CONTROLLER: u32 = 68505803;
const SWING: u32 = 96765646;
const AMULET: u32 = 5183693;
const SOUL: u32 = 92924317;
const ARCANITE: u32 = 31924889;

#[derive(Clone, Default)]
pub struct Pilot {
    /// Who carries Amulet of Ambition, by zone and name.
    ambitious: Option<(CardRef, u32)>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |code| ctx.canonical(code))
}

fn hand_has(ctx: &Ctx, pred: impl Fn(u32) -> bool) -> bool {
    ctx.hand().iter().any(|c| pred(code_of(ctx, c)))
}

fn hand_count(ctx: &Ctx, pred: impl Fn(u32) -> bool) -> usize {
    ctx.hand().iter().filter(|c| pred(code_of(ctx, c))).count()
}

fn up<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me)).find(|c| c.position.face_up && ctx.is(c, code))
}

/// Copies still in the Deck, of so many in the list: a pilot is not shown its
/// Deck, so those it has seen are taken off.
fn left(ctx: &Ctx, code: u32, copies: usize) -> usize {
    let places = [ctx.hand(), ctx.monsters(ctx.me), ctx.spell_traps(ctx.me), ctx.graveyard(ctx.me), ctx.banished(ctx.me)];
    copies.saturating_sub(places.iter().flatten().filter(|c| ctx.is(c, code)).count())
}

fn djinn(code: u32) -> bool {
    matches!(code, RELEASER | PRESIDER)
}

fn searcher(code: u32) -> bool {
    matches!(code, MANJU | SENJU | SONIC_BIRD)
}

fn ritual_monster(ctx: &Ctx, code: u32) -> bool {
    let data = ctx.data(code);
    code != 0 && data.is(types::RITUAL) && data.is_monster()
}

fn ritual_spell(ctx: &Ctx, code: u32) -> bool {
    let data = ctx.data(code);
    code != 0 && data.is(types::RITUAL) && data.is_spell()
}

fn normal(ctx: &Ctx, code: u32) -> bool {
    code != 0 && ctx.data(code).is(types::NORMAL) && ctx.data(code).is_monster()
}

/// Does this Ritual Spell bring this Ritual Monster?
fn pair(ctx: &Ctx, spell: u32, monster: u32) -> bool {
    match spell {
        ADVANCED => true,
        CONTRACT => ctx.data(monster).attribute & attributes::DARK != 0,
        CHANT => ctx.data(monster).attribute & attributes::EARTH != 0,
        OATH => monster == GARMA,
        RESURRECTION => monster == CHAKRA,
        BLESSING => monster == DORIADO,
        LUSTER_RITUAL => monster == SOLDIER,
        MAGIC_RITUAL => monster == CHAOS,
        EMBLEM => monster == CU,
        SYNTHESIS => monster == LYCAN,
        _ => false,
    }
}

/// Has the Deck the Normal Monsters Advanced Ritual Art sends for this Level?
fn deck_pays(ctx: &Ctx, level: u32) -> bool {
    match level {
        8 => left(ctx, BLUE_EYES, 2) + left(ctx, COSMO, 1) >= 1 || left(ctx, GEMINI, 3) >= 2,
        6 => left(ctx, CONTROLLER, 2) >= 2,
        4 => left(ctx, GEMINI, 3) + left(ctx, VORSE, 3) + left(ctx, LUSTER, 2) >= 1,
        _ => false,
    }
}

fn attack_to_come(t: &Turn) -> bool {
    t.ctx.main1() && t.ctx.obs.turn > 1 && t.ctx.my_turn() && t.ctx.attack_locks().is_empty()
}

/// The best Normal Monster of our Graveyard.
fn fallen<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.graveyard(ctx.me).into_iter().filter(|c| normal(ctx, code_of(ctx, c))).max_by_key(|c| ctx.view_data(c).attack)
}

fn fallen_attack(ctx: &Ctx) -> i32 {
    fallen(ctx).map_or(0, |c| ctx.view_data(c).attack)
}

/// Fuh-Rin-Ka-Zan on our field or in our hand.
fn winds_held(ctx: &Ctx) -> usize {
    ctx.spell_traps(ctx.me).into_iter().chain(ctx.hand()).filter(|c| ctx.is(c, FUH_RIN)).count()
}

/// The four effects of Fuh-Rin-Ka-Zan, by what each does now.
fn winds(ctx: &Ctx) -> [(u64, i32); 4] {
    let theirs = ctx.monsters(ctx.opp);
    let bodies: i32 = theirs.iter().map(|c| ctx.threat(c).max(1000)).sum();
    let back = ctx.spell_traps(ctx.opp).len() as i32;
    let mut all = [
        (0, bodies + if ctx.opp_best_attack() >= ctx.my_best_attack() && !theirs.is_empty() { 800 } else { 0 }),
        (1, if back >= 2 { 1200 * back } else { 900 * back }),
        (2, if ctx.hand_size(ctx.opp) >= 2 { 2000 } else { 0 }),
        (3, 1950),
    ];
    all.sort_by_key(|(_, worth)| -worth);
    all
}

/// What we lose with this card as a Tribute for this Ritual Monster.
fn price(t: &Turn, card: &CardView, ritual: u32) -> f64 {
    let ctx = t.ctx;
    let code = code_of(&ctx, card);
    // Without a Normal Monster in the Graveyard he has 500 ATK.
    let hungry = ritual == CU && fallen(&ctx).is_none();
    match card.at.location {
        Location::Graveyard => if code == RELEASER { -50.0 } else { 160.0 },
        // Tributed, a Djinn lies where it pays a second time.
        Location::Hand => match code {
            RELEASER => -80.0,
            PRESIDER => 250.0,
            RAVEN => 350.0,
            CONTROLLER => 450.0,
            BLUE_EYES | COSMO => 600.0,
            _ if normal(&ctx, code) => if hungry { 300.0 } else { 1100.0 },
            _ if ritual_monster(&ctx, code) => if hand_has(&ctx, |s| ritual_spell(&ctx, s) && pair(&ctx, s, code)) { 900.0 } else { 600.0 },
            GREPHER => 900.0,
            _ if searcher(code) => 1100.0,
            KNIGHT => 1000.0,
            VALKYRIA => 1500.0,
            _ => 1000.0,
        },
        _ => {
            let fights = attack_to_come(t) && ctx.can_attack(card) && card.attack > 0;
            if ctx.view_data(card).is(types::TOKEN) {
                return 0.0;
            }
            if code == DORIADO {
                return if winds_held(&ctx) > 0 { 4000.0 } else { 500.0 };
            }
            if ritual_monster(&ctx, code) || matches!(code, BLUE_EYES | COSMO) {
                return 3500.0;
            }
            if code == VALKYRIA {
                return 2200.0;
            }
            // He destroys them himself as he comes.
            if ritual == GARLANDOLF && !fights {
                return 0.0;
            }
            if normal(&ctx, code) {
                return if hungry { 500.0 } else { 1500.0 };
            }
            let body = card.attack.max(0) as f64 * if fights { 0.6 } else { 0.4 };
            let empty = if hungry { 1200.0 } else { 0.0 };
            body + empty - if djinn(code) { 300.0 } else { 0.0 }
        }
    }
}

struct Source {
    at: Option<CardRef>,
    levels: u32,
    price: f64,
}

/// The cheapest Tributes for this Ritual Monster, with one Djinn more in the
/// Graveyard if asked for.
fn payment(t: &Turn, spell: u32, ritual: u32, more: Option<u32>) -> Option<(f64, Vec<CardRef>)> {
    let ctx = t.ctx;
    let level = ctx.data(ritual).level;
    if spell == ADVANCED {
        return deck_pays(&ctx, level).then(|| (0.0, Vec::new()));
    }
    let mut itself = false;
    let mut sources = Vec::new();
    for card in ctx.hand().into_iter().chain(ctx.monsters(ctx.me)).chain(ctx.graveyard(ctx.me)) {
        let code = code_of(&ctx, card);
        if code == 0 || !ctx.view_data(card).is_monster() || card.at.location == Location::Graveyard && !djinn(code) {
            continue;
        }
        if card.at.location == Location::Hand && code == ritual && !itself {
            itself = true;
            continue;
        }
        // The Raven is the whole requirement of a DARK one.
        let whole = code == RAVEN && card.at.location != Location::Graveyard && ctx.data(ritual).attribute & attributes::DARK != 0;
        let printed = ctx.view_data(card).level;
        let levels = if whole { level } else { printed };
        if levels > 0 {
            sources.push(Source { at: Some(card.at), levels, price: price(t, card, ritual) });
        }
    }
    if let Some(code) = more {
        sources.push(Source { at: None, levels: ctx.data(code).level, price: 100.0 });
    }
    let mut best = None;
    search(&sources, level, matches!(spell, CONTRACT | CHANT), 0, &mut Vec::new(), &mut best);
    best.map(|(cost, chosen)| (cost, chosen.into_iter().filter_map(|i| sources[i].at).collect()))
}

/// No Tribute may be one too many.
fn search(sources: &[Source], level: u32, exact: bool, from: usize, chosen: &mut Vec<usize>, best: &mut Option<(f64, Vec<usize>)>) {
    let sum: u32 = chosen.iter().map(|i| sources[*i].levels).sum();
    if sum >= level {
        let needed = chosen.iter().all(|i| sum - sources[*i].levels < level);
        let cost: f64 = chosen.iter().map(|i| sources[*i].price).sum();
        if needed && (sum == level || !exact) && best.as_ref().map_or(true, |(least, _)| cost < *least) {
            *best = Some((cost, chosen.clone()));
        }
        return;
    }
    if chosen.len() >= 4 {
        return;
    }
    for i in from..sources.len() {
        chosen.push(i);
        search(sources, level, exact, i + 1, chosen, best);
        chosen.pop();
    }
}

/// What this Ritual Monster is worth to us now, brought by this Spell.
fn worth(t: &Turn, spell: u32, code: u32) -> f64 {
    let ctx = t.ctx;
    match code {
        GARLANDOLF => {
            let falls = |c: &&CardView| c.position.face_up && c.defense <= 2500;
            let destroyed: i32 = ctx.monsters(ctx.opp).iter().filter(|c| falls(c)).map(|c| ctx.threat(c).min(2500)).sum();
            let ours: i32 = ctx.monsters(ctx.me).iter().filter(|c| falls(c)).map(|c| c.attack.max(0)).sum();
            2500.0 + f64::from(destroyed) - 0.5 * f64::from(ours)
        }
        DORIADO => match winds_held(&ctx) {
            0 => 0.0,
            held => 1200.0 + f64::from(winds(&ctx)[0].1.min(4000)) + if held > 1 { 900.0 } else { 0.0 },
        },
        CU => {
            let body = |c: &&CardView| normal(&ctx, code_of(&ctx, c)) && ctx.view_data(c).level >= 4;
            let brought = spell == ADVANCED || ctx.hand().iter().any(|c| body(c)) || ctx.monsters(ctx.me).iter().any(|c| body(c));
            500.0 + f64::from(fallen_attack(&ctx).max(if brought { 1900 } else { 0 }))
        }
        LYCAN => 2400.0 + 80.0 * ctx.graveyard(ctx.me).iter().filter(|c| normal(&ctx, code_of(&ctx, c))).count() as f64,
        _ => f64::from(ctx.data(code).attack.max(0)),
    }
}

/// The Ritual Summon this Spell is for: the monster, what it brings, and its
/// Tributes.
fn best_ritual(t: &Turn, spell: u32) -> Option<(u32, f64, Vec<CardRef>)> {
    let ctx = t.ctx;
    ctx.hand()
        .iter()
        .map(|c| code_of(&ctx, c))
        .filter(|c| ritual_monster(&ctx, *c) && pair(&ctx, spell, *c))
        .filter_map(|c| payment(t, spell, c, None).map(|(cost, at)| (c, worth(t, spell, c) - cost, at)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

/// Both halves of a Ritual Summon in the hand, and the price if we have it.
fn halves(t: &Turn) -> Option<(u32, u32, Option<f64>)> {
    let ctx = t.ctx;
    let hand: Vec<u32> = ctx.hand().iter().map(|c| code_of(&ctx, c)).collect();
    let mut found = Vec::new();
    for spell in hand.iter().filter(|s| ritual_spell(&ctx, **s)) {
        for monster in hand.iter().filter(|m| ritual_monster(&ctx, **m) && pair(&ctx, *spell, **m)) {
            found.push((*spell, *monster, payment(t, *spell, *monster, None).map(|p| p.0)));
        }
    }
    let rank = |(spell, monster, cost): &(u32, u32, Option<f64>)| worth(t, *spell, *monster) - cost.unwrap_or(5000.0);
    found.into_iter().max_by(|a, b| rank(a).total_cmp(&rank(b)))
}

/// Level 8 monsters of our hand that wait for nothing we hold.
fn idle_eights(ctx: &Ctx) -> Vec<u32> {
    let mut idle = Vec::new();
    let mut rules = hand_count(ctx, |c| c == ANCIENT_RULES);
    let finds = hand_has(ctx, |c| matches!(c, MANJU | SONIC_BIRD));
    let mut kept: Vec<u32> = Vec::new();
    for code in [BLUE_EYES, COSMO, SOLDIER, CHAOS] {
        for _ in 0..hand_count(ctx, |c| c == code) {
            let comes = if normal(ctx, code) {
                rules > 0
            } else {
                let spell = hand_has(ctx, |s| ritual_spell(ctx, s) && pair(ctx, s, code));
                !kept.contains(&code) && (spell || finds && kept.is_empty())
            };
            if !comes {
                idle.push(code);
            } else if normal(ctx, code) {
                rules -= 1;
            } else {
                kept.push(code);
            }
        }
    }
    idle
}

impl Pilot {
    /// The half of a Ritual Summon that our hand lacks.
    fn wanted(&self, t: &Turn, code: u32) -> Option<f64> {
        let ctx = t.ctx;
        let monster = ritual_monster(&ctx, code);
        if !monster && !ritual_spell(&ctx, code) {
            return None;
        }
        let hand: Vec<u32> = ctx.hand().iter().map(|c| code_of(&ctx, c)).collect();
        let complete = halves(t).is_some();
        let mut score = match code {
            _ if monster => worth(t, 0, code) / 10.0,
            ADVANCED => 270.0,
            CONTRACT | CHANT => 250.0,
            _ => 200.0,
        };
        if ctx.in_hand(code) {
            return Some(score - 900.0);
        }
        let price = |other: u32| if monster { payment(t, other, code, None) } else { payment(t, code, other, None) };
        let fits = |other: u32| if monster { ritual_spell(&ctx, other) && pair(&ctx, other, code) } else { ritual_monster(&ctx, other) && pair(&ctx, code, other) };
        let others: Vec<u32> = hand.iter().copied().filter(|c| fits(*c)).collect();
        if !others.is_empty() {
            score += if complete { 250.0 } else { 3000.0 };
            if others.iter().any(|c| price(*c).is_some()) {
                score += 600.0;
            }
        }
        // The next searcher in the hand finds the other half.
        let finds_monster = hand.iter().any(|c| matches!(*c, SENJU | PREPARATION));
        let finds_spell = hand.contains(&SONIC_BIRD);
        if monster && finds_spell || !monster && finds_monster {
            score += 400.0;
        }
        Some(score)
    }

    /// The Djinn whose Levels are missing in the Graveyard.
    fn burial(&self, t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        if !djinn(code) {
            return if code == RAVEN { 60.0 } else { 10.0 };
        }
        let (spell, ritual) = halves(t).map(|(s, m, _)| (s, m)).unwrap_or_else(|| {
            let held = ctx.hand().iter().map(|c| code_of(&ctx, c)).find(|c| ritual_monster(&ctx, *c));
            (CONTRACT, held.unwrap_or(GARMA))
        });
        let now = payment(t, spell, ritual, None).map_or(4000.0, |p| p.0);
        let then = payment(t, spell, ritual, Some(code)).map_or(4000.0, |p| p.0);
        let first = ctx.count_in(ctx.me, Location::Graveyard, code) == 0;
        (now - then).max(0.0) + if first { 500.0 } else { 0.0 } + if code == RELEASER { 300.0 } else { 200.0 }
    }

    /// A card of the hand that Dark Grepher can throw away for a Djinn.
    fn thrown(t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        match code {
            RELEASER => 900.0,
            PRESIDER => 800.0,
            RAVEN => 300.0,
            _ if ritual_monster(&ctx, code) => {
                let last = hand_count(&ctx, |c| ritual_monster(&ctx, c)) < 2;
                let chosen = halves(t).is_some_and(|(_, monster, _)| monster == code) && hand_count(&ctx, |c| c == code) < 2;
                if last || chosen { -500.0 } else { 700.0 - f64::from(ctx.data(code).attack) / 10.0 }
            }
            _ => -100.0,
        }
    }

    /// Magical Dimension: who is Tributed, where the trade is worth a card.
    fn swapped(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        let best = ctx.hand().into_iter().filter(|c| ctx.view_data(c).race & races::SPELLCASTER != 0 && !ritual_monster(&ctx, code_of(&ctx, c))).map(|c| ctx.view_data(c).attack).max()?;
        let threat = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, DIMENSION, false, true)).map(|c| ctx.threat(c)).max()?;
        let (cost, payer) = ctx.monsters(ctx.me).into_iter().map(|c| (price(t, c, 0), c)).min_by(|a, b| a.0.total_cmp(&b.0))?;
        (best >= 1600 && f64::from(best + threat) - cost >= 2000.0).then_some(payer.at)
    }

    /// Amulet of Ambition: who beats with it what he could not.
    fn climber(ctx: &Ctx) -> Option<CardRef> {
        let bearer = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && normal(ctx, code_of(ctx, c)) && ctx.can_attack(c)).max_by_key(|c| c.attack)?;
        let beaten = |c: &&CardView| {
            let gain = 500 * (c.level as i32 - bearer.level as i32).max(0);
            c.position.face_up && ctx.battle_stat(c) >= bearer.attack && ctx.battle_stat(c) < bearer.attack + gain
        };
        ctx.monsters(ctx.opp).iter().any(|c| beaten(&c)).then_some(bearer.at)
    }

    /// Genex Controller and Gemini Elf: Arcanite Magician shoots twice.
    fn arcanite(ctx: &Ctx) -> bool {
        let targets = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
        targets > 0 && ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, ARCANITE))
    }

    fn turns_with_swing(t: &Turn) -> bool {
        let ctx = t.ctx;
        let theirs = ctx.monsters(ctx.opp);
        let ours: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
        let ends = theirs.is_empty() && attack_to_come(t) && ours < ctx.opp_lp() && ours + fallen_attack(&ctx) >= ctx.opp_lp();
        let tuner = ctx.in_hand(CONTROLLER) && !ctx.obs.summon_used || up(&ctx, CONTROLLER).is_some();
        let elf = ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, GEMINI)) && up(&ctx, GEMINI).is_none();
        ends || tuner && elf && Self::arcanite(&ctx)
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let spare = |most: i32| if hand_count(ctx, |c| c == code) > 1 { 900 } else { most };
        Some(match code {
            GARMA | GARLANDOLF => 2600,
            CHAKRA => 2450,
            MIRROR | BURGER => 2050,
            DORIADO => if winds_held(ctx) > 0 { 2600 } else { 1200 },
            SOLDIER => 3000,
            CHAOS => 2800,
            CU => 2100,
            LYCAN => 2400,
            BLUE_EYES | COSMO => if ctx.in_hand(code) { 900 } else { 2950 },
            CONTRACT | OATH | RESURRECTION | BLESSING | CHANT | LUSTER_RITUAL | MAGIC_RITUAL | ADVANCED | EMBLEM | SYNTHESIS => spare(2100),
            MANJU => 1900,
            SENJU | SONIC_BIRD => 1700,
            KNIGHT => 1900,
            GREPHER => 1700,
            PREPARATION => 2000,
            PRESIDER => 1400,
            RELEASER => 900,
            RAVEN => 1100,
            VALKYRIA => 1800,
            FUH_RIN => if ctx.in_hand(DORIADO) || up(ctx, DORIADO).is_some() { 2500 } else { 1300 },
            CIRCLE => 1600,
            DIMENSION => 1700,
            TRADE_IN => 1500,
            ANCIENT_RULES => if hand_has(ctx, |c| matches!(c, BLUE_EYES | COSMO | SUMMONERS_ART)) { 2600 } else { 1000 },
            SUMMONERS_ART => 1500,
            LIGHTEN => 900,
            BIRTHRIGHT => if fallen_attack(ctx) >= 1900 { 1900 } else { 1100 },
            SOUL => if fallen_attack(ctx) >= 1900 { 1200 } else { 700 },
            SWING => 1100,
            AMULET => 800,
            CONTROLLER => 1300,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        // A second Ritual Monster is what Dark Grepher comes for.
        if choice.kind == ChoiceKind::SpecialSummon && code == GREPHER {
            return hand_count(&ctx, |c| ritual_monster(&ctx, c)) < 2;
        }
        if choice.kind != ChoiceKind::Activate || choice.at().is_some_and(|at| at.controller != ctx.me) {
            return false;
        }
        if ritual_spell(&ctx, code) {
            let Some((ritual, gain, _)) = best_ritual(t, code) else { return ctx.my_turn() };
            let cost = worth(t, code, ritual) - gain;
            let summon = !ctx.obs.summon_used && ctx.free_monster_zones(ctx.me) > 1;
            // Someone in the hand buries a Djinn first, or is a cheap Tribute
            // once his search is done.
            let burier = summon && (ctx.in_hand(KNIGHT) || ctx.in_hand(GREPHER) && hand_has(&ctx, djinn)) || ctx.in_hand(FOOLISH);
            let worker = summon && hand_has(&ctx, searcher);
            let beaten = ctx.opp_best_attack() > 0 && ctx.opp_best_attack() >= ctx.my_best_attack();
            return gain < if beaten { 700.0 } else { 1200.0 } || cost > 500.0 && burier || cost > 900.0 && worker;
        }
        match code {
            // With a Ritual Spell in the Graveyard it is both halves.
            PREPARATION => {
                let back = ctx.graveyard(ctx.me).iter().any(|c| ritual_spell(&ctx, code_of(&ctx, c)));
                let held = hand_count(&ctx, |c| ritual_monster(&ctx, c));
                held > 0 && !back && !(held == 1 && ctx.in_hand(GREPHER))
            }
            GREPHER => !ctx.hand().iter().any(|c| Self::thrown(t, code_of(&ctx, c)) > 0.0),
            TRADE_IN => idle_eights(&ctx).is_empty(),
            LIGHTEN => up(&ctx, LIGHTEN).is_none() && hand_count(&ctx, |c| c == LIGHTEN) == 0 || idle_eights(&ctx).is_empty(),
            CU => fallen(&ctx).is_none(),
            SWING => !Self::turns_with_swing(t),
            AMULET => !attack_to_come(t) || Self::climber(&ctx).is_none(),
            DIMENSION if ctx.my_turn() && ctx.obs.chain.is_empty() => self.swapped(t).is_none(),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [SUMMONERS_ART, PREPARATION, FOOLISH, TRADE_IN, LIGHTEN, ANCIENT_RULES, FUH_RIN] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(GREPHER, Location::MonsterZone) {
            return t.pick(i);
        }
        let rituals: Vec<(usize, f64)> = t
            .choices()
            .filter(|(_, c)| c.kind == ChoiceKind::Activate && c.at().is_some_and(|at| at.location != Location::Graveyard))
            .filter_map(|(i, c)| c.code().map(|code| (i, ctx.canonical(code))))
            .filter(|(_, code)| ritual_spell(&ctx, *code))
            .filter_map(|(i, code)| best_ritual(t, code).map(|(_, gain, _)| (i, gain)))
            .collect();
        for (i, _) in {
            let mut sorted = rituals;
            sorted.sort_by(|a, b| b.1.total_cmp(&a.1));
            sorted
        } {
            if !self.leaves(t, t.choice(i)) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(CU, Location::MonsterZone) {
            if let Some(best) = fallen(&ctx) {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) {
            if let Some(i) = t.activate(BIRTHRIGHT) {
                if let Some(best) = fallen(&ctx).filter(|c| ctx.view_data(c).attack > ctx.opp_best_attack() && ctx.view_data(c).attack >= 1900) {
                    return t.pick_targeting(i, vec![best.at]);
                }
            }
            if let Some(i) = t.activate(AMULET) {
                if let Some(at) = Self::climber(&ctx) {
                    self.ambitious = ctx.card(at).map(|c| (at, code_of(&ctx, c)));
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        if let Some(i) = t.activate(SWING) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(DIMENSION) {
            if let Some(at) = self.swapped(t) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        None
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        (ctx.canonical(c.code()?) == GREPHER).then(|| hand_count(&ctx, |c| ritual_monster(&ctx, c)) >= 2)
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up_ = choice.kind == ChoiceKind::NormalSummon;
        let both = halves(t);
        let paid = both.is_some_and(|(_, _, cost)| cost.is_some_and(|c| c <= 600.0));
        let lacks_monster = !hand_has(&ctx, |c| ritual_monster(&ctx, c));
        let lacks_spell = !hand_has(&ctx, |c| ritual_spell(&ctx, c));
        let ours = ctx.monsters(ctx.me);
        Some(match code {
            MANJU if up_ => Some(if both.is_none() { 3700.0 } else if paid { 2300.0 } else { 3000.0 }),
            SENJU if up_ => Some(if both.is_none() && lacks_monster { 3650.0 } else if !paid && both.is_some() { 2900.0 } else { 1800.0 }),
            SONIC_BIRD if up_ => Some(if both.is_none() && lacks_spell { 3650.0 } else if !paid && both.is_some() { 2900.0 } else { 1800.0 }),
            KNIGHT if up_ => Some(if both.is_some() && !paid { 3900.0 } else if paid { 2600.0 } else { 3300.0 }),
            GREPHER if up_ => {
                let feeds = ctx.hand().iter().any(|c| Self::thrown(t, code_of(&ctx, c)) > 0.0);
                Some(if feeds { if both.is_some() && !paid { 3850.0 } else { 3200.0 } } else { 2200.0 })
            }
            MANJU | SENJU | SONIC_BIRD | KNIGHT | GREPHER => None,
            // They pay from the hand; a wall only where there is no other.
            RELEASER | RAVEN if up_ || !ours.is_empty() || ctx.opp_attack_potential() < ctx.my_lp() / 2 => None,
            PRESIDER if up_ && ctx.in_hand(GREPHER) => Some(900.0),
            BLUE_EYES | COSMO => None,
            VALKYRIA if up_ => Some(if up(&ctx, VALKYRIA).is_some() { 2700.0 } else if ours.iter().any(|c| c.position.face_up && ctx.view_data(c).race & races::SPELLCASTER != 0) { 2150.0 } else { 1900.0 }),
            CONTROLLER => {
                let elf = ours.iter().any(|c| c.position.face_up && ctx.is(c, GEMINI));
                Some(if up_ && elf && Self::arcanite(&ctx) { 3400.0 } else { 1000.0 })
            }
            _ => return None,
        })
    }

    fn extra_summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        // Two shots, and what is left of his ATK.
        (ctx.canonical(c.code()?) == ARCANITE).then(|| {
            let mut worth: Vec<i32> = ctx.monsters(ctx.opp).iter().map(|c| ctx.threat(c)).chain(ctx.spell_traps(ctx.opp).iter().map(|c| if c.position.face_up { ctx.threat(c) } else { 1600 })).collect();
            worth.sort_unstable_by(|a, b| b.cmp(a));
            Some(2000.0 + f64::from(worth.iter().take(2).sum::<i32>()) * 0.6)
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        // His ATK comes after him.
        (ctx.canonical(code) == CU && ctx.my_turn() && fallen_attack(&ctx) + 500 > ctx.opp_best_attack()).then_some(Position::FACE_UP_ATTACK)
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        // 2000 DEF, and 1200 ATK.
        let wall = t.ctx.is(card, RELEASER) && card.position.face_up && !card.position.attack;
        !(wall && t.ctx.opp_best_attack() >= 1200)
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let (at, code) = self.ambitious?;
        if attacker.at != at || !ctx.is(attacker, code) || up(ctx, AMULET).is_none() || !target.position.face_up {
            return None;
        }
        let gain = 500 * (target.level as i32 - attacker.level as i32).max(0);
        (gain > 0).then(|| tactics::default_outcome(ctx, attacker, target, gain))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let code = ctx.canonical(t.choice(index).code()?);
        let his_end = !ctx.my_turn() && ctx.phase() == Some(Phase::End) && ctx.obs.chain.is_empty();
        let doomed = |at: CardRef| t.hostile_top().matches(|link| staples::doomed(&ctx, link, at));
        Some(match code {
            MANJU | SENJU | SONIC_BIRD | KNIGHT | GARLANDOLF => Response::new(115.0),
            FUH_RIN => {
                let lost = up(&ctx, DORIADO).is_some_and(|c| doomed(c.at) || ctx.incoming_attack().is_some_and(|(_, target)| target.is_some_and(|b| b.at == c.at)));
                if lost || his_end || winds(&ctx)[0].1 >= 2600 { Response::new(92.0) } else { Response::no() }
            }
            CIRCLE => {
                let room = ctx.free_monster_zones(ctx.me) > 0;
                if room { Response::new(72.0) } else { Response::no() }
            }
            DIMENSION => {
                let hand = ctx.hand().into_iter().any(|c| ctx.view_data(c).race & races::SPELLCASTER != 0 && !ritual_monster(&ctx, code_of(&ctx, c)));
                let struck = ctx.incoming_attack().and_then(|(a, b)| b.filter(|_| ctx.attack_hurts(a, b)).map(|b| b.at));
                let lost = ctx.monsters(ctx.me).into_iter().map(|c| c.at).find(|at| doomed(*at)).or(struck);
                match lost {
                    Some(at) if hand && !ctx.monsters(ctx.opp).is_empty() => Response::targeting(74.0, vec![at]),
                    _ => Response::no(),
                }
            }
            // In our turn they fight at once.
            BIRTHRIGHT if his_end => match fallen(&ctx) {
                Some(best) if ctx.view_data(best).attack >= 1900 => Response::targeting(45.0, vec![best.at]),
                _ => Response::no(),
            },
            SOUL => {
                let direct = ctx.incoming_attack().is_some_and(|(_, target)| target.is_none());
                match fallen(&ctx) {
                    Some(best) if direct || his_end => Response::targeting(44.0, vec![best.at]),
                    _ => Response::no(),
                }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let hint = t.decision.hint;
        let source = t.memory.last_activated.map_or(0, |c| ctx.canonical(c));
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let attack = f64::from(ctx.data(code).attack.max(0));
        let ritual = ritual_spell(&ctx, source);
        match (hint, member.at.location) {
            (Hint::SpecialSummon, Location::Hand) if ritual => {
                let best = best_ritual(t, source).map(|(monster, ..)| monster);
                Some(if best == Some(code) { 9000.0 } else { worth(t, source, code) })
            }
            // A giant in the Graveyard can come back; in the Deck he waits.
            (_, Location::Deck) if source == ADVANCED => Some(if code == CONTROLLER { 2000.0 } else { attack }),
            (Hint::Release | Hint::Tribute, _) if ritual => {
                let (monster, _, tributes) = best_ritual(t, source)?;
                let cost = price(t, ctx.card(member.at)?, monster);
                Some(if tributes.contains(&member.at) { 9000.0 - cost } else { -cost })
            }
            (Hint::AddToHand, _) if source == SUMMONERS_ART => Some(attack),
            (Hint::AddToHand, Location::Deck | Location::Graveyard) => self.wanted(t, code),
            (Hint::ToGraveyard, Location::Deck) => Some(self.burial(t, code)),
            (Hint::Discard | Hint::ToGraveyard | Hint::ToDeck, Location::Hand) if matches!(source, TRADE_IN | LIGHTEN) => {
                let returns = normal(&ctx, code) && source == TRADE_IN && (hand_has(&ctx, |c| matches!(c, BIRTHRIGHT | REBORN)) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, BIRTHRIGHT)));
                Some(if idle_eights(&ctx).contains(&code) { 2000.0 } else { 0.0 } + if returns { 500.0 } else { -attack / 100.0 })
            }
            (Hint::Discard | Hint::ToGraveyard, Location::Hand) if source == GREPHER || djinn(code) || ritual_monster(&ctx, code) => {
                Some(Self::thrown(t, code)).filter(|score| source == GREPHER || *score > 0.0)
            }
            (Hint::Banish, Location::Graveyard) if source == CU => Some(attack),
            (Hint::SpecialSummon, Location::Deck) if source == CIRCLE => Some(match code {
                VALKYRIA if up(&ctx, VALKYRIA).is_some() => 3000.0,
                GEMINI => 2500.0,
                KYCOO => 2400.0,
                _ => attack,
            }),
            (Hint::SpecialSummon, Location::Hand) if source == DIMENSION => Some(attack),
            (Hint::SpecialSummon | Hint::Target, Location::Graveyard) if source == SWING => Some(attack + if code == GEMINI { 200.0 } else { 0.0 }),
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        match t.decision.subject.map(|c| t.ctx.canonical(c))? {
            DIMENSION => Some(!t.ctx.monsters(t.ctx.opp).is_empty()),
            MANJU | SENJU | SONIC_BIRD | KNIGHT | PREPARATION => Some(true),
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        if t.memory.last_activated.map(|c| ctx.canonical(c)) != Some(FUH_RIN) {
            return None;
        }
        winds(&ctx).iter().find_map(|(effect, _)| t.choices().find(|(_, c)| c.description & 0xf == *effect).map(|(i, _)| i))
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let code = t.ctx.canonical(code);
        let kept = ritual_spell(&t.ctx, code) || matches!(code, PREPARATION | FOOLISH | TRADE_IN | ANCIENT_RULES | SUMMONERS_ART | LIGHTEN | SWING | AMULET);
        kept.then_some(false)
    }
}
