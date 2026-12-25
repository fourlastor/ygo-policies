//! Djinn Rituals: Ritual Monsters paid for from the Graveyard.
//!
//! A Djinn in the Graveyard is banished in place of a Tribute, so Armageddon
//! Knight, Dark Grepher and Foolish Burial pay for a Ritual Summon, and what
//! they send is the Level that is missing.  A Djinn Tributed from the hand
//! goes there and pays again: those are spent first, and Releaser of Rituals
//! whenever the Levels allow it, for the lock.  The searchers fetch the half
//! that is missing, and the Ritual Summon does not wait for a better one.

use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::{attributes, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Position};

const RELEASER: u32 = 8903700;
const DISSERERE: u32 = 30492798;
const PRESIDER: u32 = 34358408;
const CURSENCHANTER: u32 = 77153811;
const PROGNOSTICATOR: u32 = 4141820;

const GARLANDOLF: u32 = 30646525;
const NORTHWEMKO: u32 = 61757117;
const PALADIN: u32 = 73398797;
const MASKED_BEAST: u32 = 49064413;
const ZERA: u32 = 69123138;
const ZORC: u32 = 97642679;
const BLACK_CHAOS: u32 = 30208479;
const SHINATO: u32 = 86327225;
const RESHEF: u32 = 62420419;

const DESTRUCTION: u32 = 52913738;
const GRACE: u32 = 60234913;
const WHITE_DRAGON: u32 = 9786492;
const CURSE: u32 = 94377247;
const DARK_MASTER: u32 = 96420087;
const ARK: u32 = 60365591;
const ANCIENTS: u32 = 60369732;
const ABYSS: u32 = 69035382;
const ADVANCED: u32 = 46052429;

const MANJU: u32 = 95492061;
const SENJU: u32 = 23401839;
const SONIC_BIRD: u32 = 57617178;
const PREPARATION: u32 = 96729612;
const KNIGHT: u32 = 28985331;
const GREPHER: u32 = 14536035;
const SOLDIER: u32 = 49881766;
const RAVEN: u32 = 34334692;
const HONEST: u32 = 37742478;
const SANGAN: u32 = 26202165;
const BLUE_EYES: u32 = 89631139;

const FOOLISH: u32 = 81439173;
const HAND_DESTRUCTION: u32 = 74519184;
const FULFILLMENT: u32 = 48206762;
const CONCEALING: u32 = 12923641;
const BURST_STREAM: u32 = 17655904;
const RITUAL_BUSTER: u32 = 54094821;
const RITUAL_CAGE: u32 = 25796442;
const ONE_FOR_ONE: u32 = 2295440;

#[derive(Clone, Default)]
pub struct Pilot;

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

fn djinn(code: u32) -> bool {
    matches!(code, RELEASER | DISSERERE | PRESIDER | CURSENCHANTER | PROGNOSTICATOR)
}

fn ritual_monster(ctx: &Ctx, code: u32) -> bool {
    let data = ctx.data(code);
    code != 0 && data.is(types::RITUAL) && data.is_monster()
}

fn ritual_spell(ctx: &Ctx, code: u32) -> bool {
    let data = ctx.data(code);
    code != 0 && data.is(types::RITUAL) && data.is_spell()
}

/// Does this Ritual Spell bring this Ritual Monster?
fn pair(ctx: &Ctx, spell: u32, monster: u32) -> bool {
    match spell {
        ADVANCED => true,
        ABYSS => ctx.data(monster).attribute & attributes::DARK != 0,
        DESTRUCTION => monster == GARLANDOLF,
        GRACE => monster == NORTHWEMKO,
        WHITE_DRAGON => monster == PALADIN,
        CURSE => monster == MASKED_BEAST,
        DARK_MASTER => monster == ZORC,
        ARK => monster == SHINATO,
        ANCIENTS => monster == RESHEF,
        _ => false,
    }
}

fn attack_to_come(t: &Turn) -> bool {
    t.ctx.main1() && t.ctx.obs.turn > 1 && t.ctx.my_turn() && t.ctx.attack_locks().is_empty()
}

/// Reshef's prey: on our field, and of none of our lists.
fn taken(ctx: &Ctx, card: &CardView) -> bool {
    let code = code_of(ctx, card);
    let known = djinn(code) || ritual_monster(ctx, code) || ctx.view_data(card).is(types::TOKEN);
    let own = matches!(code, 0 | MANJU | SENJU | SONIC_BIRD | KNIGHT | GREPHER | SOLDIER | RAVEN | HONEST | SANGAN | BLUE_EYES);
    !known && !own
}

/// What we lose with this card as a Tribute for this Ritual Monster.
fn price(t: &Turn, card: &CardView, ritual: u32) -> f64 {
    let ctx = t.ctx;
    let code = code_of(&ctx, card);
    match card.at.location {
        Location::Graveyard => match code {
            RELEASER => -50.0,
            PROGNOSTICATOR => 50.0,
            DISSERERE => 100.0,
            PRESIDER => 160.0,
            _ => 180.0,
        },
        // Tributed, a Djinn lies where it pays a second time.
        Location::Hand => match code {
            RELEASER => -80.0,
            DISSERERE | PROGNOSTICATOR => 20.0,
            PRESIDER | CURSENCHANTER => 110.0,
            RAVEN => 400.0,
            SOLDIER | SANGAN => 600.0,
            _ if ritual_monster(&ctx, code) => 700.0,
            BLUE_EYES | GREPHER => 900.0,
            MANJU | SENJU | SONIC_BIRD | KNIGHT => 1100.0,
            _ => 1200.0,
        },
        _ => {
            let fights = attack_to_come(t) && ctx.can_attack(card) && card.attack > 0;
            if taken(&ctx, card) {
                return if fights { 3000.0 } else { -1500.0 };
            }
            if ctx.view_data(card).is(types::TOKEN) {
                return 0.0;
            }
            if ritual_monster(&ctx, code) || code == BLUE_EYES {
                return 3500.0;
            }
            // He destroys them himself as he comes.
            if ritual == GARLANDOLF && !fights {
                return 0.0;
            }
            let body = card.attack.max(0) as f64 * if fights { 0.7 } else { 0.4 };
            if djinn(code) { body - 300.0 } else { body }
        }
    }
}

/// The cheapest Tributes for this Ritual Monster, one Djinn more in the
/// Graveyard if asked for.
fn payment(t: &Turn, spell: u32, ritual: u32, more: Option<u32>) -> Option<(f64, Vec<CardRef>)> {
    let ctx = t.ctx;
    let level = ctx.data(ritual).level;
    if spell == ADVANCED {
        let soldiers = ctx.count_in(ctx.me, Location::Deck, SOLDIER);
        return (soldiers >= 2 && level == 8).then(|| (300.0, Vec::new()));
    }
    let mut itself = false;
    let mut sources: Vec<(Option<CardRef>, u32, f64)> = Vec::new();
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
        let whole = code == RAVEN && ctx.data(ritual).attribute & attributes::DARK != 0;
        let levels = if whole { level } else { ctx.view_data(card).level };
        if levels > 0 && card.at.location != Location::MonsterZone || card.level > 0 || whole {
            sources.push((Some(card.at), levels, price(t, card, ritual)));
        }
    }
    if let Some(code) = more {
        sources.push((None, ctx.data(code).level, 150.0));
    }
    sources.sort_by(|a, b| a.2.total_cmp(&b.2));
    let mut best: Option<(f64, Vec<CardRef>)> = None;
    let exact = spell == ABYSS;
    search(&sources, level, exact, 0, 0, 0.0, &mut Vec::new(), &mut best);
    best
}

#[allow(clippy::too_many_arguments)]
fn search(
    sources: &[(Option<CardRef>, u32, f64)],
    level: u32,
    exact: bool,
    from: usize,
    sum: u32,
    cost: f64,
    chosen: &mut Vec<CardRef>,
    best: &mut Option<(f64, Vec<CardRef>)>,
) {
    if sum == level || sum > level && !exact {
        if best.as_ref().map_or(true, |(least, _)| cost < *least) {
            *best = Some((cost, chosen.clone()));
        }
        return;
    }
    if sum > level || chosen.len() >= 4 {
        return;
    }
    for (i, (at, levels, price)) in sources.iter().enumerate().skip(from) {
        chosen.extend(*at);
        search(sources, level, exact, i + 1, sum + levels, cost + price, chosen, best);
        if at.is_some() {
            chosen.pop();
        }
    }
}

/// What this Ritual Monster is worth to us now.
fn worth(t: &Turn, code: u32) -> f64 {
    let ctx = t.ctx;
    let theirs = ctx.monsters(ctx.opp);
    match code {
        GARLANDOLF => {
            let destroyed: i32 = theirs.iter().filter(|c| c.position.face_up && c.defense <= 2500).map(|c| ctx.threat(c).min(2500)).sum();
            let ours: i32 = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && c.defense <= 2500).map(|c| c.attack.max(0)).sum();
            2500.0 + destroyed as f64 - 0.5 * ours as f64
        }
        PALADIN => {
            let eyes = ctx.in_hand(BLUE_EYES) || ctx.count_in(ctx.me, Location::Deck, BLUE_EYES) > 0;
            if eyes { 3000.0 } else { 2000.0 }
        }
        RESHEF => 2500.0 + if hand_count(&ctx, |c| ctx.data(c).is_spell()) > 1 && !theirs.is_empty() { 1500.0 } else { 0.0 },
        ZORC => 2700.0 + if theirs.is_empty() { 0.0 } else { 600.0 },
        _ => ctx.data(code).attack.max(0) as f64,
    }
}

/// The Ritual Summon this spell is for: the monster, what it brings, and
/// its Tributes.
fn best_ritual(t: &Turn, spell: u32) -> Option<(u32, f64, Vec<CardRef>)> {
    let ctx = t.ctx;
    ctx.hand()
        .iter()
        .map(|c| code_of(&ctx, c))
        .filter(|c| ritual_monster(&ctx, *c) && pair(&ctx, spell, *c))
        .filter_map(|c| payment(t, spell, c, None).map(|(cost, at)| (c, worth(t, c) - cost, at)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

/// A Ritual Monster and its spell are both in the hand.
fn both_halves(ctx: &Ctx) -> Option<(u32, u32)> {
    let hand: Vec<u32> = ctx.hand().iter().map(|c| code_of(ctx, c)).collect();
    hand.iter()
        .filter(|s| ritual_spell(ctx, **s))
        .flat_map(|s| hand.iter().filter(move |m| ritual_monster(ctx, **m) && pair(ctx, *s, **m)).map(move |m| (*s, *m)))
        .max_by_key(|(_, m)| ctx.data(*m).attack)
}

impl Pilot {
    /// The half of a Ritual Summon that our hand lacks.
    fn wanted(&self, ctx: &Ctx, code: u32) -> Option<f64> {
        let monster = ritual_monster(ctx, code);
        if !monster && !ritual_spell(ctx, code) {
            return None;
        }
        let answered = if monster { hand_has(ctx, |s| ritual_spell(ctx, s) && pair(ctx, s, code)) } else { hand_has(ctx, |m| ritual_monster(ctx, m) && pair(ctx, code, m)) };
        let complete = both_halves(ctx).is_some();
        let body = if monster { ctx.data(code).attack.max(0) as f64 / 10.0 + if code == PALADIN { 60.0 } else { 0.0 } } else { 200.0 };
        let mut score = body;
        if ctx.in_hand(code) {
            score -= 900.0;
        } else if answered && !complete {
            score += 3000.0;
        }
        // The next searcher in the hand finds the other half.
        let finds_monster = hand_has(ctx, |c| matches!(c, SENJU | PREPARATION));
        let finds_spell = hand_has(ctx, |c| c == SONIC_BIRD);
        if monster && finds_spell || !monster && finds_monster {
            score += 400.0;
        }
        if monster && complete {
            score += 300.0;
        }
        Some(score)
    }

    /// The Djinn whose Levels are missing in the Graveyard.
    fn burial(&self, t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        if !djinn(code) {
            return if code == RAVEN { 60.0 } else { 10.0 };
        }
        let (spell, ritual) = both_halves(&ctx).or_else(|| {
            let held = ctx.hand().iter().map(|c| code_of(&ctx, c)).find(|c| ritual_monster(&ctx, *c));
            held.or_else(|| [PALADIN, GARLANDOLF, MASKED_BEAST, SHINATO, ZORC].into_iter().find(|c| ctx.count_in(ctx.me, Location::Deck, *c) > 0)).map(|m| (0, m))
        }).unwrap_or((0, MASKED_BEAST));
        let now = payment(t, spell, ritual, None).map_or(4000.0, |p| p.0);
        let then = payment(t, spell, ritual, Some(code)).map_or(4000.0, |p| p.0);
        let level = ctx.data(ritual).level;
        let synchros = ctx.monsters(ctx.opp).iter().any(|c| ctx.view_data(c).is(types::SYNCHRO));
        let first = ctx.count_in(ctx.me, Location::Graveyard, code) == 0;
        let likes = match code {
            RELEASER if first && level != 4 => 900.0,
            CURSENCHANTER => if synchros { 700.0 } else { 520.0 },
            PRESIDER => 540.0,
            DISSERERE if first && level == 8 => 400.0,
            _ => 200.0,
        };
        (now - then).max(0.0) + likes
    }

    fn reshef_prey<'a>(&self, ctx: &Ctx<'a>) -> Option<&'a CardView> {
        ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, RESHEF, true, false)).max_by_key(|c| ctx.threat(c)).filter(|c| ctx.threat(c) >= 1300)
    }

    /// The Paladin destroys what is face-down, and beats what is smaller.
    fn paladin_fights(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let theirs = ctx.monsters(ctx.opp);
        attack_to_come(t) && (theirs.is_empty() || theirs.iter().any(|c| !c.position.face_up || ctx.battle_stat(c) < 1900))
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            SHINATO => 3300,
            MASKED_BEAST => 3200,
            GARLANDOLF | NORTHWEMKO | RESHEF | ZORC | ZERA | BLACK_CHAOS => 2800,
            PALADIN => 2300,
            BLUE_EYES => if ctx.in_hand(BLUE_EYES) { 900 } else { 3000 },
            DESTRUCTION | GRACE | WHITE_DRAGON | CURSE | DARK_MASTER | ARK | ANCIENTS | ABYSS | ADVANCED => if ctx.hand().iter().filter(|c| ctx.is(c, code)).count() > 1 { 900 } else { 2200 },
            MANJU | SENJU | SONIC_BIRD => 1800,
            KNIGHT => 1900,
            GREPHER => 1700,
            PREPARATION => 2100,
            PRESIDER => 1500,
            CURSENCHANTER => 1450,
            RELEASER => 1200,
            RAVEN => 1300,
            DISSERERE | PROGNOSTICATOR => 500,
            RITUAL_BUSTER => 1200,
            RITUAL_CAGE => 1300,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        if ritual_spell(&ctx, code) {
            let Some((ritual, gain, _)) = best_ritual(t, code) else { return ctx.my_turn() && code != ADVANCED };
            let cost = worth(t, ritual) - gain;
            // Someone in the hand buries a Djinn first.
            let burier = !ctx.obs.summon_used && hand_has(&ctx, |c| c == KNIGHT) || ctx.in_hand(FOOLISH);
            return gain < 1300.0 || cost > 500.0 && burier;
        }
        match code {
            PALADIN => self.paladin_fights(t) && ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, PALADIN) && ctx.can_attack(c)),
            RESHEF => !attack_to_come(t) || self.reshef_prey(&ctx).is_none(),
            // One face of the die destroys our own.
            ZORC => ctx.monsters(ctx.opp).is_empty(),
            HAND_DESTRUCTION => hand_count(&ctx, |c| djinn(c)) + hand_count(&ctx, |c| ritual_monster(&ctx, c)).saturating_sub(1) < 2,
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [FOOLISH, PREPARATION] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(RESHEF, Location::MonsterZone) {
            if let Some(prey) = self.reshef_prey(&ctx) {
                return t.pick_targeting(i, vec![prey.at]);
            }
        }
        if let Some(i) = t.activate_from(ZORC, Location::MonsterZone) {
            return t.pick(i);
        }
        // Face-down, everything falls to the Paladin.
        let paladin = ctx.monsters(ctx.me).into_iter().any(|c| ctx.is(c, PALADIN) && ctx.can_attack(c));
        let wall = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.battle_stat(c) >= 1700);
        if paladin && attack_to_come(t) && wall {
            if let Some(i) = t.activate(CONCEALING) {
                return t.pick(i);
            }
        }
        if hand_has(&ctx, djinn) {
            if let Some(i) = t.activate_from(GREPHER, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(HAND_DESTRUCTION) {
            return t.pick(i);
        }
        let rituals = t.find_where(|c| c.kind == ChoiceKind::Activate && c.code().is_some_and(|s| ritual_spell(&ctx, ctx.canonical(s))) && c.at().is_some_and(|at| at.location != Location::Graveyard));
        if let Some(i) = rituals {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(PALADIN, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(FULFILLMENT) {
            let back = ctx.graveyard(ctx.me).into_iter().any(|c| ritual_monster(&ctx, code_of(&ctx, c)) && c.attack >= 1900);
            if back && ctx.my_lp() > 1600 {
                return t.pick(i);
            }
        }
        let eyes = ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, BLUE_EYES));
        if eyes.is_some_and(|c| !ctx.can_attack(c) || ctx.opp_best_attack() >= 3000 || ctx.monsters(ctx.opp).len() >= 3) && !ctx.monsters(ctx.opp).is_empty() {
            if let Some(i) = t.activate(BURST_STREAM) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let halves = both_halves(&ctx);
        let paid = halves.is_some_and(|(s, m)| payment(t, s, m, None).is_some_and(|p| p.0 <= 500.0));
        Some(match code {
            MANJU | SENJU | SONIC_BIRD if up => Some(if halves.is_none() { 3700.0 } else { 2500.0 }),
            KNIGHT if up => Some(if halves.is_some() && !paid { 3900.0 } else if paid { 2600.0 } else { 3300.0 }),
            GREPHER if up => Some(if hand_has(&ctx, djinn) { if halves.is_some() && !paid { 3800.0 } else { 3100.0 } } else { 2200.0 }),
            MANJU | SENJU | SONIC_BIRD | KNIGHT | GREPHER => None,
            // They pay from the hand; alone they hold nothing.
            DISSERERE | PROGNOSTICATOR | RAVEN if !ctx.monsters(ctx.me).is_empty() || ctx.opp_attack_potential() < ctx.my_lp() / 2 => None,
            HONEST | BLUE_EYES => None,
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        ritual_monster(&t.ctx, t.ctx.canonical(code)).then_some(Position::FACE_UP_ATTACK)
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        // 2000 DEF, and 1200 ATK.
        let wall = t.ctx.is(card, RELEASER) && card.position.face_up && !card.position.attack;
        !(wall && t.ctx.opp_best_attack() >= 1200)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        Some(match ctx.canonical(t.choice(index).code()?) {
            RITUAL_BUSTER => if ctx.my_turn() { Response::new(125.0) } else { Response::no() },
            MANJU | SENJU | SONIC_BIRD | GARLANDOLF | NORTHWEMKO => Response::new(115.0),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let hint = t.decision.hint;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let spell = source.filter(|c| ritual_spell(&ctx, *c));
        match (hint, member.at.location) {
            (Hint::SpecialSummon, Location::Hand) if spell.is_some() => {
                let best = best_ritual(t, spell?).map(|(monster, ..)| monster);
                Some(if best == Some(code) { 9000.0 } else { ctx.data(code).attack.max(0) as f64 })
            }
            (Hint::Release | Hint::Tribute, _) if spell.is_some() => {
                let (ritual, _, tributes) = best_ritual(t, spell?)?;
                let cost = price(t, ctx.card(member.at)?, ritual);
                Some(if tributes.contains(&member.at) { 9000.0 - cost } else { -cost })
            }
            (Hint::AddToHand, Location::Deck | Location::Graveyard) => self.wanted(&ctx, code),
            (Hint::ToGraveyard, Location::Deck) => Some(self.burial(t, code)),
            // A Djinn thrown away is a Djinn that pays.
            (Hint::Discard | Hint::ToGraveyard, Location::Hand) => match code {
                RELEASER => Some(900.0),
                DISSERERE => Some(800.0),
                PROGNOSTICATOR => Some(780.0),
                PRESIDER | CURSENCHANTER => Some(650.0),
                _ if ritual_monster(&ctx, code) && hand_count(&ctx, |c| c == code) > 1 => Some(300.0),
                _ => None,
            },
            (Hint::SpecialSummon | Hint::Target, Location::Graveyard) if source == Some(FULFILLMENT) => Some(ctx.data(code).attack.max(0) as f64),
            (Hint::SpecialSummon, _) if source == Some(ONE_FOR_ONE) => Some(if code == RAVEN { 2000.0 } else { 1000.0 }),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let code = t.ctx.canonical(code);
        (ritual_spell(&t.ctx, code) || matches!(code, FULFILLMENT | HAND_DESTRUCTION | BURST_STREAM)).then_some(false)
    }
}
