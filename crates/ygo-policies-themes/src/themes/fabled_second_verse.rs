//! Fabled monsters that gain from a discard, and the cards that ask for one.
//!
//! Two payments that look alike are told apart everywhere: a card DISCARDED
//! wakes Ganashia, Cerburrel, Lurrie, Krus and Catsith; a card SENT from the
//! hand (Ashenveil, Oltro, Soulkius, Grimro, Miztoji) wakes nobody. So
//! [`bonus`] says what a discard brings, [`keep`] what the hand loses, and
//! every outlet asks [`payment`] before it is used: Gallabas and Snipe Hunter
//! clear the way with it, Raven, Nozoochee, Chawa and Kushano turn it into
//! bodies, Double Attack and Rising Energy into damage. Grimro fetches the
//! half that is missing ([`fetched`]). A small Fabled that came for nothing is
//! the Tribute for Dianaira, or half a Synchro Monster: Ragin when the hand is
//! empty, Unicore while both hands are equal, Kudabbi with none.
use crate::shared::planner::{self, Body, By, Deck, Planner, Rest, State, Step, World};
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::{races, types, CardData};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Position};
use ygo_policies::{staples, tactics};
use crate::common::layers::When;

const GRIMRO: u32 = 24040093;
const KRUS: u32 = 19439119;
const CERBURREL: u32 = 82888408;
const CHAWA: u32 = 29905795;
const NOZOOCHEE: u32 = 55277252;
const GANASHIA: u32 = 18282103;
const LURRIE: u32 = 97651498;
const KUSHANO: u32 = 97439806;
const RAVEN: u32 = 47217354;
const CATSITH: u32 = 56399890;
const DIANAIRA: u32 = 53199020;
const DYF: u32 = 86840720;
const GALLABAS: u32 = 60434101;
const ASHENVEIL: u32 = 12235475;
const MIZTOJI: u32 = 8316661;
const OLTRO: u32 = 49633574;
const SOULKIUS: u32 = 72328962;
const TOPI: u32 = 46833854;
const URUSTOS: u32 = 73040500;
const KOKKATOR: u32 = 26704411;
const PEGGULSUS: u32 = 90616316;
const RUBYRUDA: u32 = 94845226;
const SNIPE_HUNTER: u32 = 84290642;

const UNICORE: u32 = 44155002;
const KUDABBI: u32 = 89194103;
const RAGIN: u32 = 47395382;
const VALKYRUS: u32 = 54048462;

const DEALINGS: u32 = 74117290;
const CARD_DESTRUCTION: u32 = 72892473;
const DOUBLE_ATTACK: u32 = 34187685;
const LIGHTNING_VORTEX: u32 = 69162969;
const RISING_ENERGY: u32 = 78211862;
const CURSE_OF_AGING: u32 = 41398771;
const KARMA_CUT: u32 = 71587526;
const RAIGEKI_BREAK: u32 = 4178474;
const WIND_BLAST: u32 = 63356631;
const DIVINE_WRATH: u32 = 49010598;
const ONE_FOR_ONE: u32 = 2295440;

const SET_FABLED: u16 = 0x35;

fn name(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn fabled(ctx: &Ctx, card: &CardView) -> bool {
    let data = ctx.view_data(card);
    data.is_monster() && data.in_set(SET_FABLED)
}

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, code))
}

fn buried(ctx: &Ctx, code: u32) -> bool {
    ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, code))
}

/// A Trap of ours that lies face-down.
fn lies(ctx: &Ctx, code: u32) -> bool {
    ctx.set_backrow(ctx.me).iter().any(|c| ctx.is(c, code))
}

/// A Trap that takes a card of theirs for a discard lies ready.
fn trap_waits(ctx: &Ctx) -> bool {
    [RAIGEKI_BREAK, WIND_BLAST, KARMA_CUT].iter().any(|c| lies(ctx, *c))
}

/// A Fabled of ours that is worth less than what its Tribute brings.
fn small(ctx: &Ctx) -> bool {
    ctx.monsters(ctx.me).iter().any(|c| fabled(ctx, c) && c.attack <= 1800)
}

/// Dianaira waits in the hand for a body.
fn queen_waits(ctx: &Ctx) -> bool {
    ctx.in_hand(DIANAIRA) && !ctx.obs.summon_used && !small(ctx)
}

/// What a discard brings, beyond being rid of the card.
fn bonus(ctx: &Ctx, code: u32) -> f64 {
    if ctx.monsters_banished() {
        return 0.0;
    }
    let room = ctx.free_monster_zones(ctx.me) > 0;
    let ours = ctx.monsters(ctx.me);
    let tuner = ours.iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner());
    let other = ours.iter().any(|c| c.position.face_up && !ctx.view_data(c).is_tuner());
    match code {
        GANASHIA if room => 2700.0 + if tuner { 500.0 } else { 0.0 },
        CERBURREL if room => 2100.0 + if other { 800.0 } else { 0.0 },
        LURRIE if room => if queen_waits(ctx) { 3400.0 } else { 900.0 },
        KRUS if room => ctx
            .graveyard(ctx.me)
            .into_iter()
            .filter(|c| fabled(ctx, c) && ctx.view_data(c).level <= 4 && !ctx.is(c, KRUS))
            .map(|c| 700.0 + ctx.view_data(c).attack as f64)
            .fold(0.0, f64::max),
        CATSITH => {
            let theirs = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| c.position.face_up && ctx.reaches(c, CATSITH, true, true)).map(|c| ctx.threat(c)).max();
            theirs.map_or(-300.0, |threat| 600.0 + threat as f64)
        }
        PEGGULSUS if room => 500.0,
        _ => 0.0,
    }
}

/// What the hand loses with the card.
fn keep(ctx: &Ctx, code: u32) -> f64 {
    let hand = ctx.hand();
    let copies = hand.iter().filter(|c| ctx.is(c, code)).count();
    let summons = hand.iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level == 4).count();
    let worth = match code {
        // They do more in the Graveyard than in the hand.
        SOULKIUS => if buried(ctx, SOULKIUS) { 200.0 } else { 0.0 },
        KUSHANO => 100.0,
        MIZTOJI => 250.0,
        PEGGULSUS | LURRIE => 300.0,
        DIANAIRA if copies >= 2 => 200.0,
        DIANAIRA => if !ctx.obs.summon_used && (small(ctx) || ctx.in_hand(LURRIE)) { 2600.0 } else { 1000.0 },
        GRIMRO => 1800.0,
        GANASHIA => 1500.0,
        CERBURREL => 1300.0,
        KRUS => 900.0,
        CATSITH | DYF => 700.0,
        TOPI => 500.0,
        OLTRO | CHAWA => 800.0,
        NOZOOCHEE | URUSTOS | ASHENVEIL => 1200.0,
        RAVEN | KOKKATOR => 1300.0,
        RUBYRUDA => 1100.0,
        GALLABAS | SNIPE_HUNTER => 1700.0,
        RISING_ENERGY => if copies >= 2 || lies(ctx, RISING_ENERGY) { 400.0 } else { 900.0 },
        CARD_DESTRUCTION => 700.0,
        DOUBLE_ATTACK | CURSE_OF_AGING => 300.0,
        ONE_FOR_ONE => 500.0,
        DEALINGS => 900.0,
        KARMA_CUT => 1500.0,
        _ => staples::value(code).unwrap_or(1200) as f64,
    };
    // One Normal Summon a turn: the third body of Level 4 waits long.
    if ctx.data(code).level == 4 && ctx.data(code).is_monster() && summons >= 3 { worth * 0.6 } else { worth }
}

/// The best card to discard, and what we gain or lose by it.
fn payment(ctx: &Ctx, except: Option<CardRef>, fits: impl Fn(u32) -> bool) -> Option<f64> {
    ctx.hand().into_iter().filter(|c| Some(c.at) != except).map(|c| name(ctx, c)).filter(|c| fits(*c)).map(|c| bonus(ctx, c) - keep(ctx, c)).max_by(f64::total_cmp)
}

fn any(_: u32) -> bool {
    true
}

/// Two hands of the same size: Unicore negates everything they activate.
fn evens(ctx: &Ctx) -> bool {
    let (ours, theirs) = (ctx.hand_size(ctx.me), ctx.hand_size(ctx.opp));
    let spare = ctx.hand().iter().filter(|c| !ctx.view_data(c).is_monster()).count() as i64;
    ours as i64 >= theirs as i64 && ours as i64 - theirs as i64 <= spare
}

/// Whom a Gallabas with this ATK destroys.
fn prey(ctx: &Ctx, attack: i32) -> Option<(CardRef, f64)> {
    ctx.monsters(ctx.opp)
        .into_iter()
        .filter(|c| c.position.face_up && c.defense <= attack && ctx.view_data(c).is_monster() && ctx.reaches(c, GALLABAS, true, true))
        .map(|c| (c.at, ctx.threat(c) as f64))
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

fn target(ctx: &Ctx, by: u32, destroys: bool) -> Option<(CardRef, f64)> {
    ctx.monsters(ctx.opp)
        .into_iter()
        .chain(if by == KARMA_CUT { Vec::new() } else { ctx.spell_traps(ctx.opp) })
        .filter(|c| (by != KARMA_CUT || c.position.face_up) && ctx.reaches(c, by, true, destroys))
        .map(|c| (c.at, ctx.threat(c) as f64))
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

/// Something of ours can discard in this Main Phase.
fn outlet(ctx: &Ctx) -> bool {
    let theirs = !ctx.monsters(ctx.opp).is_empty() || !ctx.spell_traps(ctx.opp).is_empty();
    up(ctx, RAVEN)
        || up(ctx, GALLABAS) && prey(ctx, 1500).is_some()
        || up(ctx, SNIPE_HUNTER) && theirs
        || !ctx.obs.summon_used && (ctx.in_hand(RAVEN) || ctx.in_hand(GALLABAS) && prey(ctx, 1500).is_some() || ctx.in_hand(SNIPE_HUNTER) && theirs)
        || buried(ctx, KUSHANO)
        || [NOZOOCHEE, CHAWA, DEALINGS].iter().any(|c| ctx.in_hand(*c))
}

#[derive(Clone, Default)]
pub struct Pilot {
    /// Double Attack: whose Level the discard must beat.
    twice: u32,
}

/// What the planner cannot know of this deck.
#[derive(Clone)]
struct Mine;

fn is_fabled(d: &CardData) -> bool {
    d.is_monster() && d.in_set(SET_FABLED)
}

/// What a discard brings to the table of a line. The card has left the hand.
fn thrown(w: &World, s: &mut State, code: u32) {
    if w.ctx.monsters_banished() {
        return;
    }
    match code {
        GANASHIA | CERBURREL | LURRIE if s.zones > 0 => {
            w.enter(s, code, true);
            if let Some(b) = s.field.last_mut().filter(|_| code == GANASHIA) {
                b.attack += 200;
                b.exile = true;
            }
        }
        KRUS if s.zones > 0 => {
            // The half that is missing beside who stands, else the strongest.
            let (tuner, other) = (s.field.iter().any(|b| b.tuner), s.field.iter().any(|b| !b.tuner));
            let back = planner::distinct(&s.grave).into_iter().filter(|c| *c != KRUS && is_fabled(w.ctx.data(*c)) && w.ctx.data(*c).level <= 4);
            let best = back.max_by_key(|c| (if w.ctx.data(*c).is_tuner() { other && !tuner } else { tuner }, w.ctx.data(*c).attack));
            if let Some(best) = best {
                s.take_grave(best);
                w.enter(s, best, true);
            }
            s.grave.push(KRUS);
        }
        _ if w.ctx.data(code).is_monster() => s.grave.push(code),
        _ => {}
    }
}

impl Deck for Mine {
    /// Everything that asks for a discard, and Grimro's search.
    fn steps(&self, w: &World, s: &State, out: &mut Vec<(Step, State)>) {
        let hand = planner::distinct(&s.hand);
        let fuel: Vec<u32> = hand.iter().copied().filter(|c| *c != planner::FOUND && is_fabled(w.ctx.data(*c))).collect();
        // Kushano goes from the Graveyard to the hand, to be Summoned again.
        if s.summon && s.grave.contains(&KUSHANO) {
            for code in fuel.iter().copied().filter(|c| *c != KUSHANO) {
                let mut next = s.clone();
                next.take_hand(code);
                next.take_grave(KUSHANO);
                next.hand.push(KUSHANO);
                thrown(w, &mut next, code);
                out.push((Step::new(KUSHANO, By::Grave).pays(code), next));
            }
        }
        for body in [NOZOOCHEE, CHAWA].into_iter().filter(|c| hand.contains(c) && s.zones > 0) {
            for code in fuel.iter().copied() {
                let mut next = s.clone();
                next.take_hand(body);
                if !next.take_hand(code) {
                    continue;
                }
                w.enter(&mut next, body, true);
                thrown(w, &mut next, code);
                if body == NOZOOCHEE && next.zones > 0 {
                    for along in planner::distinct(&next.hand).into_iter().filter(|c| *c != planner::FOUND && is_fabled(w.ctx.data(*c)) && w.ctx.data(*c).level <= 2) {
                        let mut both = next.clone();
                        both.take_hand(along);
                        w.enter(&mut both, along, true);
                        out.push((Step::new(body, By::Hand).pays(code).takes(along), both));
                    }
                }
                out.push((Step::new(body, By::Hand).pays(code), next));
            }
        }
        if s.stands(RAVEN) && !s.used.contains(&RAVEN) {
            for code in hand.iter().copied().filter(|c| *c != planner::FOUND) {
                let mut next = s.clone();
                next.take_hand(code);
                next.used.push(RAVEN);
                if let Some(b) = next.field.iter_mut().find(|b| b.code == RAVEN) {
                    b.level += 1;
                    b.attack += 400;
                }
                thrown(w, &mut next, code);
                out.push((Step::new(RAVEN, By::Field).pays(code), next));
            }
        }
        // The way made free by Gallabas, for a body that comes back.
        if let Some(g) = s.field.iter().find(|b| b.code == GALLABAS) {
            if s.gone == 0 && prey(&w.ctx, g.attack).is_some_and(|(_, threat)| threat >= 1000.0) {
                for code in fuel.iter().copied().filter(|c| matches!(*c, GANASHIA | CERBURREL | LURRIE | KRUS)) {
                    let mut next = s.clone();
                    next.take_hand(code);
                    next.gone += 1;
                    next.bonus += 550.0;
                    thrown(w, &mut next, code);
                    out.push((Step::new(GALLABAS, By::Field).pays(code), next));
                }
            }
        }
        if hand.contains(&GRIMRO) && !s.used.contains(&GRIMRO) && s.field.iter().any(|b| is_fabled(w.ctx.data(b.code))) {
            for code in planner::distinct(w.ctx.list).into_iter().map(|c| w.ctx.canonical(c)).filter(|c| *c != GRIMRO && is_fabled(w.ctx.data(*c)) && !w.ctx.data(*c).is_extra() && w.left(s, *c)) {
                let mut next = s.clone();
                next.take_hand(GRIMRO);
                next.grave.push(GRIMRO);
                next.used.push(GRIMRO);
                next.drawn.push(code);
                next.hand.push(code);
                out.push((Step::new(GRIMRO, By::Hand).takes(code), next));
            }
        }
    }

    fn held(&self, w: &World, s: &State, code: u32) -> Option<f64> {
        if code == planner::FOUND {
            return None;
        }
        let copies = s.hand.iter().filter(|c| **c == code).count();
        Some((150.0 + 0.35 * keep(&w.ctx, code)) * if copies > 1 { 0.8 } else { 1.0 })
    }

    fn buried(&self, _: &World, _: &State, code: u32) -> Option<f64> {
        (code == KUSHANO).then_some(350.0)
    }

    fn stands(&self, w: &World, s: &State, b: &Body) -> Option<f64> {
        let (ours, theirs) = (s.hand.len(), w.ctx.hand_size(w.ctx.opp) as usize);
        let spells = s.hand.iter().filter(|c| **c != planner::FOUND && !w.ctx.data(**c).is_monster()).count();
        match b.code {
            // He negates everything while both hands are equal: what can be
            // Set makes them so.
            UNICORE => Some(if ours >= theirs && ours - theirs <= spells { 2900.0 } else { 2150.0 }),
            KUDABBI => Some(if ours <= spells { 2700.0 } else { 1900.0 }),
            _ => None,
        }
    }

    fn made(&self, _: &World, s: &mut State, code: u32, _: &[Body]) {
        if code == RAGIN {
            s.bonus += 480.0 * 2usize.saturating_sub(s.hand.len()) as f64;
        }
    }
}

/// A list of small Tuners lives from its Synchro Monsters. In the others the
/// bodies fight, and pay.
fn tuners(ctx: &Ctx) -> bool {
    ctx.list.iter().filter(|c| ctx.data(**c).is_tuner()).count() >= 9
}

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![
        Box::new(When(Planner::new(Mine), tuners)),
        Box::<Pilot>::default(),
        Box::<ygo_policies::decks::fabled::Fabled>::default(),
        Box::new(When(Rest(Planner::new(Mine)), tuners)),
    ]))
}

impl Pilot {
    /// Topi would destroy two cards, once `spent` cards have left the hand.
    fn topi_ready(ctx: &Ctx, spent: i32) -> bool {
        ctx.hand_size(ctx.opp) as i32 >= ctx.hand_size(ctx.me) as i32 - spent + 2 && ctx.spell_traps(ctx.opp).len() >= 2 && ctx.hand().iter().filter(|c| fabled(ctx, c)).count() >= 2
    }

    /// Peggulsus and a Level 4 are Ragin, who draws the cards back.
    fn level_five(ctx: &Ctx) -> bool {
        ctx.hand_size(ctx.me) <= 3 && !ctx.effects_drained() && ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).level == 4 && !ctx.view_data(c).is_tuner() && !ctx.view_data(c).is_extra())
    }

    /// What Grimro should fetch: the half that is missing.
    fn fetched(ctx: &Ctx, code: u32) -> f64 {
        let summon = !ctx.obs.summon_used;
        let fuel = payment(ctx, None, any).map_or(false, |p| p > 300.0);
        let out = outlet(ctx);
        let has = ctx.in_hand(code);
        let ours = ctx.monsters(ctx.me);
        let tuner = ours.iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner());
        let other = ours.iter().any(|c| c.position.face_up && !ctx.view_data(c).is_tuner());
        let theirs = prey(ctx, 1500).map_or(0.0, |p| p.1);
        let score = match code {
            DIANAIRA if has => 0.0,
            DIANAIRA if summon && small(ctx) => 5000.0,
            GALLABAS if summon && theirs >= 1200.0 && fuel => 4600.0,
            CERBURREL if out && other && !has => 4300.0,
            GANASHIA if out => if tuner { 4400.0 } else { 4000.0 },
            NOZOOCHEE if fuel => 3800.0,
            RAVEN if summon && fuel => 3700.0,
            KRUS if out && bonus(ctx, KRUS) > 2000.0 => 3600.0,
            CHAWA if fuel && other => 3500.0,
            GALLABAS if summon && theirs >= 1200.0 => 3300.0,
            CERBURREL if out => 3200.0,
            GANASHIA => 2500.0,
            GALLABAS => 2400.0,
            CERBURREL => 2300.0,
            _ => 1200.0 + ctx.data(code).attack as f64 / 10.0,
        };
        score - if !has { 0.0 } else if matches!(code, GALLABAS | RAVEN) { 1800.0 } else { 700.0 }
    }

    /// Our monster in battle is short of the other by less than `more`; or it
    /// attacks directly: what the trick would bring.
    fn swing(ctx: &Ctx, more: i32) -> Option<(CardRef, f64)> {
        let (attacker, target) = (ctx.battle_attacker()?, ctx.battle_target());
        let (ours, theirs) = if attacker.at.controller == ctx.me { (attacker, target) } else { (target?, Some(attacker)) };
        if !ours.position.attack || !ours.position.face_up {
            return None;
        }
        match theirs {
            None if ours.attack + more >= ctx.opp_lp() => Some((ours.at, 9000.0)),
            None => Some((ours.at, more as f64 * 0.5)),
            Some(other) => {
                let stat = ctx.battle_stat(other);
                (ours.attack <= stat && ours.attack + more > stat).then(|| (ours.at, ctx.threat(other).max(1200) as f64 + ours.attack as f64 * 0.7))
            }
        }
    }

    /// The two cards Soulkius costs, when they are spent ones.
    fn returns(ctx: &Ctx) -> bool {
        let mut costs: Vec<f64> = ctx.hand().into_iter().map(|c| name(ctx, c)).filter(|c| *c != SOULKIUS).map(|c| keep(ctx, c)).collect();
        costs.sort_by(f64::total_cmp);
        let ours: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
        let ends = ctx.main1() && ctx.monsters(ctx.opp).is_empty() && ours + 2200 >= ctx.opp_lp();
        costs.len() >= 2 && (ends || costs[0] + costs[1] <= if ctx.my_best_attack() < 2000 { 2000.0 } else { 1300.0 })
    }

    /// Double Attack: who attacks twice, and his Level.
    fn double(ctx: &Ctx) -> Option<(CardRef, u32)> {
        if !ctx.main1() {
            return None;
        }
        let theirs = ctx.monsters(ctx.opp);
        let ours: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.attack && ctx.can_attack(c)).collect();
        let sum: i32 = ours.iter().map(|c| c.attack).sum();
        let highest = ctx.hand().into_iter().filter(|c| ctx.view_data(c).is_monster()).map(|c| ctx.view_data(c).level).max()?;
        let best = ours.iter().filter(|c| c.level < highest).max_by_key(|c| c.attack)?;
        let price = payment(ctx, None, |c| ctx.data(c).is_monster() && ctx.data(c).level > best.level)?;
        let open = theirs.is_empty();
        let beaten = theirs.iter().filter(|c| ctx.battle_stat(c) < best.attack).count();
        // The second blow: another monster, or their Life Points.
        let second = if beaten == theirs.len() && theirs.len() <= ours.len() { best.attack as f64 } else if beaten >= 2 && beaten > ours.len() - 1 { 1500.0 } else { 0.0 };
        let ends = open && sum + best.attack >= ctx.opp_lp();
        let good = second + price >= 1000.0 && best.attack >= 1000 && ctx.set_backrow(ctx.opp).len() <= 2;
        (ends || good).then_some((best.at, best.level))
    }

    fn removal(t: &Turn, code: u32, at: CardRef) -> Response {
        let ctx = &t.ctx;
        let doomed = ctx.obs.chain.last().map_or(false, |link| link.controller == ctx.opp && link.targets.contains(&at));
        let Some(price) = payment(ctx, Some(at), any) else { return Response::no() };
        match target(ctx, code, code == RAIGEKI_BREAK) {
            Some((prey, threat)) if doomed || threat >= 1000.0 && threat + price >= 1100.0 || threat >= 2300.0 => Response::targeting(65.0, vec![prey]),
            _ => Response::no(),
        }
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        let from = choice.at().map(|at| at.location);
        match (choice.kind, code) {
            (ChoiceKind::SpecialSummon, SOULKIUS) => !Self::returns(ctx),
            (ChoiceKind::Activate, DOUBLE_ATTACK) => Self::double(ctx).is_none(),
            (ChoiceKind::Activate, MIZTOJI) => {
                // A second half of a Synchro Summon where no Tuner is.
                let ours = ctx.monsters(ctx.me);
                let tuner = ours.iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner());
                let fits = ours.iter().any(|a| fabled(ctx, a) && ours.iter().any(|b| a.at != b.at && b.position.face_up && tactics::synchro_worth(self, ctx, a.level + b.level).is_some()));
                tuner || !fits
            }
            (ChoiceKind::Activate, NOZOOCHEE | CHAWA) if from == Some(Location::Hand) => payment(ctx, choice.at(), |c| ctx.data(c).in_set(SET_FABLED)).map_or(true, |p| p <= 0.0),
            (ChoiceKind::Activate, KUSHANO) => payment(ctx, None, |c| ctx.data(c).in_set(SET_FABLED) && c != KUSHANO).map_or(true, |p| p <= 0.0),
            (ChoiceKind::Activate, ONE_FOR_ONE) => !Self::topi_ready(ctx, 2) && !Self::level_five(ctx),
            (ChoiceKind::Activate, VALKYRUS) => payment(ctx, None, |c| ctx.data(c).race & races::FIEND != 0).map_or(true, |p| p < -900.0),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let hand = ctx.hand_size(ctx.me);
        let spells = ctx.hand().iter().filter(|c| !ctx.view_data(c).is_monster()).count() as u32;
        let left = (hand as u32).saturating_sub(spells);
        Some(match code {
            RAGIN if left <= 1 && !ctx.effects_drained() => 3900,
            UNICORE if evens(ctx) => 3500,
            KUDABBI if left == 0 => 3400,
            KUDABBI if left >= 3 => 900,
            RAGIN | UNICORE | KUDABBI => 2350,
            VALKYRUS => 3000,
            DIANAIRA => 2800,
            SOULKIUS => 2200,
            GALLABAS | SNIPE_HUNTER => 1900,
            URUSTOS | KOKKATOR | ASHENVEIL => 1600,
            RUBYRUDA | OLTRO | DYF => 1300,
            TOPI | PEGGULSUS | MIZTOJI => 700,
            RISING_ENERGY => 900,
            DOUBLE_ATTACK | CURSE_OF_AGING => 700,
            KARMA_CUT => 1500,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let me_fabled = |c: u32| ctx.data(c).in_set(SET_FABLED) && ctx.data(c).is_monster();
        let price = payment(&ctx, None, any);
        // Every search first: it is free and shows what the turn can be.
        if let Some(i) = t.activate_from(GRIMRO, Location::Hand) {
            return t.pick(i);
        }
        // A draw before anything is decided.
        if ctx.deck_size(ctx.me) > 3 {
            if let Some(i) = t.activate(DEALINGS) {
                if price.map_or(true, |p| p > -700.0) || ctx.monsters(ctx.me).is_empty() || up(&ctx, DYF) && ctx.in_hand(DIANAIRA) {
                    return t.pick(i);
                }
            }
        }
        // Two Set cards for a body of 500 ATK.
        if let Some(i) = t.activate(TOPI) {
            let mut backs: Vec<(i32, CardRef)> = ctx.spell_traps(ctx.opp).into_iter().filter(|c| ctx.reaches(c, TOPI, true, true)).map(|c| (ctx.threat(c), c.at)).collect();
            backs.sort_by_key(|b| -b.0);
            if backs.len() >= 2 {
                return t.pick_targeting(i, vec![backs[0].1, backs[1].1]);
            }
        }
        // The way made free, with a body in return where there is one.
        if let Some(i) = t.activate_from(GALLABAS, Location::MonsterZone) {
            let attack = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.is(c, GALLABAS) && c.position.face_up).map(|c| c.attack).max().unwrap_or(1500);
            if let (Some((at, threat)), Some(price)) = (prey(&ctx, attack), price) {
                if threat + price > 300.0 {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        if let Some(i) = t.activate_from(SNIPE_HUNTER, Location::MonsterZone) {
            if let (Some((at, threat)), Some(price)) = (target(&ctx, SNIPE_HUNTER, true), price) {
                if threat * 0.66 + price > 300.0 {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        if let Some(i) = t.activate(LIGHTNING_VORTEX) {
            let shown: Vec<i32> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, LIGHTNING_VORTEX, false, true)).map(|c| ctx.threat(c)).collect();
            let sum = shown.iter().sum::<i32>() as f64;
            if price.map_or(false, |p| sum + p >= 2200.0 && (shown.len() >= 2 || ctx.opp_best_attack() > ctx.my_best_attack())) {
                return t.pick(i);
            }
        }
        // Bodies for a card that comes back by itself.
        for code in [NOZOOCHEE, CHAWA] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                let at = t.choice(i).at();
                if payment(&ctx, at, me_fabled).map_or(false, |p| p > 300.0) {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = t.activate_from(RAVEN, Location::MonsterZone) {
            let raised = up(&ctx, DYF) && (ctx.in_hand(DIANAIRA) || ctx.in_hand(SOULKIUS));
            if price.map_or(false, |p| p > 300.0) || raised {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(VALKYRUS) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(KUSHANO, Location::Graveyard) {
            if payment(&ctx, None, |c| me_fabled(c) && c != KUSHANO).map_or(false, |p| p > 300.0) {
                return t.pick(i);
            }
        }
        // Ganashia from the hand for a spent card.
        if let Some(i) = t.activate_from(OLTRO, Location::MonsterZone) {
            let third = |c: u32| me_fabled(c) && ctx.data(c).level == 3;
            let hand: Vec<u32> = ctx.hand().into_iter().map(|c| name(&ctx, c)).collect();
            let bodies = hand.iter().filter(|c| third(**c)).count();
            let cheap = hand.iter().filter(|c| !third(**c) || bodies >= 2).map(|c| keep(&ctx, *c)).fold(f64::MAX, f64::min);
            if bodies >= 1 && cheap <= 1000.0 {
                return t.pick(i);
            }
        }
        let gains = ctx.hand().into_iter().map(|c| name(&ctx, c)).filter(|c| bonus(&ctx, *c) - keep(&ctx, *c) > 300.0).count();
        if let Some(i) = t.activate(CARD_DESTRUCTION) {
            let lost: f64 = ctx.hand().into_iter().map(|c| name(&ctx, c)).filter(|c| *c != CARD_DESTRUCTION).map(|c| keep(&ctx, c) - bonus(&ctx, c)).sum();
            let cards = ctx.hand_size(ctx.me) as f64 - 1.0;
            if cards >= 1.0 && ctx.deck_size(ctx.me) as f64 > cards + 3.0 && (gains >= 2 || lost < cards * 600.0) {
                return t.pick(i);
            }
        }
        if ctx.obs.summon_used || t.find(ChoiceKind::NormalSummon, None, None).is_none() {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(SOULKIUS), Some(Location::Graveyard)) {
                return t.pick(i);
            }
            if let Some(i) = t.activate(DOUBLE_ATTACK) {
                if let Some((at, level)) = Self::double(&ctx) {
                    self.twice = level;
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        for code in [RAIGEKI_BREAK, WIND_BLAST, KARMA_CUT] {
            if let Some(i) = t.activate(code) {
                let at = t.choice(i).at()?;
                let answer = Self::removal(t, code, at);
                if answer.score > 0.0 {
                    return t.pick_targeting(i, answer.intent);
                }
            }
        }
        // Ragin draws up to two, Kudabbi stands with none: Set first.
        let waits = t.find(ChoiceKind::SpecialSummon, Some(RAGIN), Some(Location::Extra)).is_some() && ctx.hand_size(ctx.me) >= 2 && !ctx.effects_drained();
        let count = up(&ctx, KUDABBI) || up(&ctx, URUSTOS) && ctx.hand_size(ctx.me) == 3;
        if waits || count {
            if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::SetSpellTrap && c.code().map_or(false, |k| !matches!(ctx.canonical(k), DOUBLE_ATTACK | CARD_DESTRUCTION | DEALINGS))) {
                return t.pick(i);
            }
        }
        if waits && ctx.hand_size(ctx.me) <= 1 {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(RAGIN), Some(Location::Extra)) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        let data = ctx.data(code);
        if !data.in_set(SET_FABLED) && code != SNIPE_HUNTER {
            return None;
        }
        let normal = choice.kind == ChoiceKind::NormalSummon;
        let theirs = ctx.opp_best_attack();
        let price = payment(ctx, choice.at(), any).unwrap_or(-9000.0);
        let fuel = price > 300.0;
        let attack = data.attack + if code != URUSTOS && !up(ctx, URUSTOS) || ctx.hand_size(ctx.me) > 3 { 0 } else { 400 };
        if !normal {
            // A body that would only be run over is better hidden.
            let idle = theirs > attack + 200 && !(fuel && outlet(ctx));
            return Some(match code {
                DIANAIRA | SOULKIUS => None,
                _ if idle => Some(500.0 + data.defense as f64 * 0.4 - if matches!(code, GRIMRO | GANASHIA) { 300.0 } else { 0.0 }),
                _ => None,
            });
        }
        let partner = ctx
            .monsters(ctx.me)
            .into_iter()
            .filter(|c| c.position.face_up && ctx.view_data(c).is_tuner() != data.is_tuner() && !ctx.view_data(c).is(types::SYNCHRO))
            .filter_map(|c| tactics::synchro_worth(self, ctx, c.level + data.level))
            .max();
        let body = attack as f64 - if theirs > attack { (theirs - attack) as f64 * 1.5 } else { 0.0 };
        let paired = partner.map_or(0.0, |v| 1500.0 + v as f64 * 0.4);
        let out = outlet(ctx);
        Some(match code {
            DIANAIRA => small(ctx).then_some(5200.0),
            SOULKIUS => (ctx.monsters(ctx.me).iter().any(|c| c.attack <= 1200) && theirs >= 1500 && !small(ctx)).then_some(2400.0),
            TOPI => Some(if Self::topi_ready(ctx, 1) { 3300.0 } else { paired + 100.0 }),
            GALLABAS => {
                let gain = prey(ctx, attack).map_or(0.0, |(_, threat)| (threat + price).max(0.0));
                Some(if gain > 300.0 { 1500.0 + gain } else { body } + paired * 0.7)
            }
            SNIPE_HUNTER => {
                let gain = target(ctx, SNIPE_HUNTER, true).map_or(0.0, |(_, threat)| (threat * 0.66 + price).max(0.0));
                Some(if gain > 300.0 { 1500.0 + gain } else { body })
            }
            RAVEN => Some(body.max(0.0) + if fuel { 1200.0 + price } else { 0.0 } + paired),
            OLTRO => {
                let ready = ctx.hand().iter().any(|c| ctx.is(c, GANASHIA) || ctx.is(c, KUSHANO) || ctx.is(c, DYF)) && ctx.hand().iter().filter(|c| c.at != choice.at().unwrap_or(c.at)).map(|c| keep(ctx, name(ctx, c))).fold(f64::MAX, f64::min) <= 1000.0 && ctx.hand_size(ctx.me) >= 3;
                Some(body.max(0.0) + if ready { 2400.0 } else { 0.0 } + paired)
            }
            // The other one searches as soon as this one stands.
            GRIMRO => Some(if ctx.hand().iter().filter(|c| ctx.is(c, GRIMRO)).count() >= 2 { body + 600.0 } else if ctx.hand().iter().filter(|c| fabled(ctx, c) && ctx.view_data(c).level <= 4).count() >= 2 { 200.0 } else { body } + paired * 0.5),
            // A Trap brings them in the other's turn.
            GANASHIA | CERBURREL if trap_waits(ctx) && !ctx.monsters(ctx.opp).is_empty() && paired == 0.0 => None,
            GANASHIA | CERBURREL if out && !(paired > 0.0) => Some(100.0 + body.max(0.0) * 0.2),
            CERBURREL | GANASHIA => Some(body.max(50.0) + paired),
            NOZOOCHEE | CHAWA if fuel => Some(100.0),
            KRUS if out && bonus(ctx, KRUS) > 1500.0 => Some(150.0 + paired * 0.5),
            LURRIE => Some(if queen_waits(ctx) { 700.0 } else { 50.0 }),
            KUSHANO => Some(50.0 + paired),
            // Nothing to attack with.
            MIZTOJI | PEGGULSUS => (paired > 0.0).then_some(50.0 + paired),
            _ => Some(body + paired),
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = &t.ctx;
        match ctx.canonical(choice.code()?) {
            SOULKIUS => Some(Self::returns(ctx)),
            KUDABBI if ctx.hand_size(ctx.me) >= 5 => Some(false),
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = &t.ctx;
        let hits = ctx.my_turn() && ctx.main1() && ctx.monsters(ctx.opp).is_empty();
        match ctx.canonical(code) {
            LURRIE | CHAWA | TOPI | MIZTOJI if ctx.opp_best_attack() > 0 || !hits => Some(Position::FACE_UP_DEFENSE),
            CERBURREL | KRUS | OLTRO | KUSHANO | NOZOOCHEE if !hits => Some(Position::FACE_UP_DEFENSE),
            GANASHIA if !ctx.my_turn() && ctx.opp_best_attack() > 1800 => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    /// What a card in the hand, or a Trap that lies ready, adds in battle.
    fn attack_trick(&self, ctx: &Ctx, attacker: &CardView) -> i32 {
        let ready = |code: u32| !ctx.wasted(code) && ctx.set_backrow(ctx.me).iter().any(|c| ctx.is(c, code));
        let price = payment(ctx, None, any).unwrap_or(-9000.0);
        let mut more = 0;
        if ready(RISING_ENERGY) && price > -1000.0 {
            more = 1500;
        } else if ready(CURSE_OF_AGING) && price > -600.0 {
            more = 500;
        }
        let spent = ctx.hand().into_iter().map(|c| keep(ctx, name(ctx, c))).fold(f64::MAX, f64::min);
        if ctx.is(attacker, ASHENVEIL) && spent <= 1200.0 { more.max(600) } else { more }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = &t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        Some(match code {
            DYF => {
                // Who was just thrown away comes in his place.
                let best = ctx.obs.event_cards.iter().filter(|(r, _)| r.controller == ctx.me).filter_map(|(r, c)| c.map(|c| (*r, ctx.canonical(c)))).filter(|(_, c)| !matches!(*c, GANASHIA | CERBURREL | LURRIE)).max_by_key(|(_, c)| ctx.data(*c).attack);
                match best {
                    Some((_, c)) if ctx.data(c).attack >= 1900 => Response::new(130.0),
                    _ => Response::no(),
                }
            }
            PEGGULSUS => Response::new(120.0),
            ASHENVEIL => {
                let spent = ctx.hand().into_iter().map(|c| keep(ctx, name(ctx, c))).fold(f64::MAX, f64::min);
                match Self::swing(ctx, 600) {
                    Some((mine, gain)) if mine == at && (gain >= 9000.0 || ctx.battle_attacker().is_some() && ctx.battle_target().is_some() && gain > spent) => Response::new(120.0),
                    _ => Response::no(),
                }
            }
            RISING_ENERGY | CURSE_OF_AGING => {
                let more = if code == RISING_ENERGY { 1500 } else { 500 };
                let price = payment(ctx, Some(at), any).unwrap_or(-9000.0);
                match Self::swing(ctx, more) {
                    Some((mine, gain)) if gain + price >= 1200.0 => if code == RISING_ENERGY { Response::targeting(80.0, vec![mine]) } else { Response::new(80.0) },
                    _ => Response::no(),
                }
            }
            RAIGEKI_BREAK | WIND_BLAST | KARMA_CUT => Self::removal(t, code, at),
            KOKKATOR => if payment(ctx, None, |c| ctx.data(c).in_set(SET_FABLED)).map_or(false, |p| p > -700.0) { Response::new(120.0) } else { Response::no() },
            RUBYRUDA => {
                let price = payment(ctx, None, |c| ctx.data(c).in_set(SET_FABLED)).unwrap_or(-9000.0);
                if price > -900.0 { Response::new(90.0) } else { Response::no() }
            }
            GALLABAS | OLTRO | SNIPE_HUNTER | MIZTOJI | DOUBLE_ATTACK | LIGHTNING_VORTEX => Response::no(),
            _ => return None,
        })
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        // Dianaira: for the one Fabled.
        t.choices().find(|(_, c)| c.description >> 20 == DIANAIRA as u64).map(|(i, _)| i)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = &t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = member.code.map(|c| ctx.canonical(c))?;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let hint = t.decision.hint;
        let picked = t.decision.selected.len();
        match (hint, member.at.location) {
            (Hint::Discard, Location::Hand) => {
                let mut score = bonus(ctx, code) - keep(ctx, code);
                // Dyf brings back what an effect throws away as its last act.
                if matches!(source, Some(RAVEN | DEALINGS | CHAWA)) && up(ctx, DYF) && picked == 0 && matches!(code, DIANAIRA | SOULKIUS) {
                    score += ctx.data(code).attack as f64;
                }
                if source == Some(DOUBLE_ATTACK) && ctx.data(code).level <= self.twice {
                    score -= 9000.0;
                }
                // Catsith asks for a face-up card that is still there.
                if code == CATSITH && ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| c.position.face_up && !t.memory.intent.iter().any(|(at, _)| *at == c.at)).count() == 0 {
                    score -= 5000.0;
                }
                Some(if source == Some(RAVEN) && picked > 0 { score - 200.0 } else { score })
            }
            (Hint::ToGraveyard, Location::Hand) => {
                let third = |c: u32| ctx.data(c).in_set(SET_FABLED) && ctx.data(c).level == 3;
                let only = source == Some(OLTRO) && third(code) && ctx.hand().iter().filter(|c| third(name(ctx, c))).count() == 1;
                Some(-keep(ctx, code) - if only { 9000.0 } else { 0.0 })
            }
            (_, Location::Deck) if source == Some(GRIMRO) => Some(Self::fetched(ctx, code)),
            (_, Location::Deck) if source == Some(ONE_FOR_ONE) => Some(match code { PEGGULSUS if Self::level_five(ctx) => 3000.0, TOPI => 2000.0, _ => 100.0 }),
            (Hint::SpecialSummon | Hint::Target, Location::Hand | Location::Graveyard) if ctx.data(code).in_set(SET_FABLED) => {
                let data = ctx.data(code);
                let partner = ctx
                    .monsters(ctx.me)
                    .into_iter()
                    .filter(|c| c.position.face_up && ctx.view_data(c).is_tuner() != data.is_tuner() && !ctx.view_data(c).is(types::SYNCHRO))
                    .filter_map(|c| tactics::synchro_worth(self, ctx, c.level + data.level))
                    .max();
                let paired = if ctx.my_turn() { partner.map_or(0.0, |v| 900.0 + v as f64 * 0.4) } else { 0.0 };
                let clears = code == GALLABAS && ctx.my_turn() && prey(ctx, 1500).is_some() && payment(ctx, None, any).map_or(false, |p| p > -1000.0);
                // From the hand, what a discard would bring stays there.
                let waits = member.at.location == Location::Hand && matches!(code, KRUS | GANASHIA) && partner.is_none();
                Some(200.0 + data.attack as f64 + paired + if clears { 1200.0 } else { 0.0 } - if waits { 900.0 } else { 0.0 })
            }
            (Hint::Tribute | Hint::Release, Location::MonsterZone) => {
                let view = ctx.card(member.at);
                let attack = view.map_or(ctx.data(code).attack, |c| c.attack);
                Some(-(attack as f64) - if ctx.data(code).is_extra() { 3000.0 } else { 0.0 } + if code == LURRIE { 500.0 } else { 0.0 })
            }
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = &t.ctx;
        // Unicore: the hands stay equal.
        if up(ctx, UNICORE) && ctx.hand_size(ctx.me) == ctx.hand_size(ctx.opp) {
            return Some(false);
        }
        // The last card of the hand pays for the Trap that lies there.
        let paid = [RISING_ENERGY, DIVINE_WRATH, CURSE_OF_AGING].iter().any(|c| lies(ctx, *c)) || trap_waits(ctx);
        let last = ctx.hand_size(ctx.me) == 1 && paid && !up(ctx, KUDABBI);
        match ctx.canonical(code) {
            CARD_DESTRUCTION | DEALINGS | DOUBLE_ATTACK | LIGHTNING_VORTEX | ONE_FOR_ONE => Some(up(ctx, KUDABBI)),
            code if last && keep(ctx, code) <= 1000.0 => Some(false),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        // Nobody of ours stands up only to be hit.
        !(ctx_small(&t.ctx, card) && t.ctx.opp_best_attack() > card.attack && !card.position.attack)
    }
}

fn ctx_small(ctx: &Ctx, card: &CardView) -> bool {
    matches!(name(ctx, card), LURRIE | CHAWA | TOPI | MIZTOJI | CERBURREL | KRUS | PEGGULSUS)
}
