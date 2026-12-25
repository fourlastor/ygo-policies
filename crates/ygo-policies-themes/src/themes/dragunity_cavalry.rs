//! The `dragunity-cavalry` theme: small Dragons carried as Equip Cards, the
//! riders that take them up, and the Knights they become together.
//!
//! What the deck wants: Phalanx in the Graveyard and Dux from the hand. He
//! takes the Dragon up, the Dragon steps down again, the two are Vajrayana, who
//! takes the same Dragon up once more, and a Level 8 stands after one Normal
//! Summon. Everything else is a shorter or a longer way of the same kind.
//!
//! How the pilot goes about it: the cards of a turn hang together, so it plays
//! them through first. `Scene` is the little of the duel that these lines need,
//! `moves` the steps the deck has, and `plan` follows the most promising lines
//! some steps deep. A line is worth what its attacks bring, what its effects
//! destroy, what stands at its end, and what is left in the hand and in the
//! Graveyard (`worth`). The first step of the best line is played and the rest
//! counted again from what then lies there; every card chosen on the way (which
//! Dragon, which material, which discard) is the one the line had in mind, and
//! no step of these is taken outside a line (`leaves`). Dragon Ravine is such a
//! step, and the first one, because its cost and what it brings decide the rest.
//!
//! Icarus Attack and Miyabi take a rider that is about to fall.
use std::cell::{Cell, RefCell};

use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Position};
use ygo_policies::{staples, tactics};
use crate::common::battle::before_battle;
use crate::common::choices::{asker, card_of};
use crate::common::field::faces;

const DUX: u32 = 28183605;
const PHALANX: u32 = 59755122;
const LEGIONNAIRE: u32 = 54578613;
const MILITUM: u32 = 81661951;
const AKLYS: u32 = 36870345;
const PILUM: u32 = 52977572;
const PRIMUS_PILUS: u32 = 18060565;
const ANGUSTICLAVII: u32 = 88361177;
const CORSESCA: u32 = 99594764;
const BRANDISTOCK: u32 = 54455664;
const JAVELIN: u32 = 80549379;
const MYSTLETAINN: u32 = 876330;
const LEYVATEN: u32 = 63487632;
const TROPOSPHERE: u32 = 72144675;
const UNIBIRD: u32 = 21296383;
const DRAGON_RAVINE: u32 = 62265044;
const TERRAFORMING: u32 = 73628505;
const CARDS_OF_CONSONANCE: u32 = 39701395;
const STARDUST_SHIMMER: u32 = 89181369;
const SYNCH_REALM: u32 = 61032879;
const SYNCHRO_CHANGE: u32 = 36737092;
const VARIETY_COMES_OUT: u32 = 65196094;
const DRAGON_MASTERY: u32 = 99659159;
const SWALLOWS_NEST: u32 = 94145683;
const ICARUS_ATTACK: u32 = 53567095;
const MIYABI: u32 = 79333300;
const GRAVITY_COLLAPSE: u32 = 7811875;
const SYNCHRO_BARRIER: u32 = 21879581;
const VAJRAYANA: u32 = 21249921;
const TRIDENT: u32 = 80159717;
const BARCHA: u32 = 25682811;
const GAE_DEARG: u32 = 34116027;
const GAE_BULG: u32 = 900787;
const STARDUST_DRAGON: u32 = 44508094;
const SCRAP_DRAGON: u32 = 76774528;
const RED_DRAGON_ARCHFIEND: u32 = 70902743;
const BLACK_ROSE_DRAGON: u32 = 73580471;
const BRIONAC: u32 = 50321796;
const CATASTOR: u32 = 26593852;

const DRAGUNITY: u16 = 0x29;
/// What winning the duel this turn is worth beside anything else.
const WINS: i32 = 50_000;
/// Lines followed at a time, and how many steps deep.
const LINES: usize = 22;
const STEPS: usize = 8;

/// One of our face-up monsters.
#[derive(Clone, PartialEq, Debug)]
struct Body {
    code: u32,
    /// Where it stands now; none for one the line brings.
    at: Option<CardRef>,
    level: u32,
    /// Its ATK without what the cards of the deck add to it.
    base: i32,
    carries: Vec<u32>,
    ready: bool,
    used: bool,
    doubled: bool,
}

/// One of their monsters as an attack meets it.
#[derive(Clone, PartialEq, Debug)]
struct Wall {
    at: CardRef,
    stat: i32,
    attack: i32,
    open: bool,
    shown: bool,
    falls: bool,
    worth: i32,
}

#[derive(Clone, PartialEq, Debug)]
struct Scene {
    fight: bool,
    /// Nothing is taken out of a Graveyard.
    valley: bool,
    summon: bool,
    ravine: bool,
    dearg: bool,
    hidden: usize,
    slots: usize,
    bodies: Vec<Body>,
    hand: Vec<u32>,
    grave: Vec<u32>,
    extra: Vec<u32>,
    deck: Vec<u32>,
    /// Spells and Traps that can be activated now.
    tools: Vec<u32>,
    mastery: i32,
    hands: usize,
    realm: i32,
    walls: Vec<Wall>,
    back: Vec<i32>,
    lp: i32,
    /// What effects have brought so far, and the damage they did.
    won: i32,
    burn: i32,
}

#[derive(Clone, PartialEq, Debug)]
enum Step {
    /// A Normal Summon: the Dragon taken up or the one brought, and the Tribute.
    Summon { code: u32, with: u32, gone: Option<CardRef> },
    Down,
    Muster(u32),
    Strike { with: u32, at: CardRef },
    Double(u32),
    Give(u32),
    Tune { made: u32, set: Vec<Option<CardRef>>, with: u32 },
    Ravine { cost: u32, get: u32, send: bool },
    Dearg { get: u32, cost: u32 },
    Arma { gone: Option<CardRef>, with: u32 },
    Leyvaten { gone: Option<CardRef>, with: u32 },
    Mastery { with: u32, on: Option<CardRef> },
    Wing { gone: Option<CardRef>, up: u32 },
    Shimmer { up: u32, gone: Vec<u32> },
    Change { gone: Option<CardRef>, up: u32 },
    Nest { gone: Option<CardRef>, up: u32, with: u32 },
    Icarus { gone: Option<CardRef> },
    Miyabi { gone: Option<CardRef> },
}

#[derive(Clone, Default)]
pub struct Pilot {
    /// The step being played: the choices it asks for are answered from it.
    order: Option<Step>,
    /// The last scene thought through, and its answer.
    thought: RefCell<Option<(Scene, Option<Step>)>>,
    /// It was thought through while this decision's choices were looked at,
    /// before some of them were hidden.
    found: Cell<bool>,
    /// Which Dragon was given to which rider.
    given: RefCell<Vec<(u32, u32)>>,
    /// Cards a search has shown the Deck no longer holds.
    missing: RefCell<Vec<u32>>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default()]))
}

/// A command of a Main Phase is asked for, not an answer in a chain.
fn idle(t: &Turn) -> bool {
    matches!(t.decision.kind, DecisionKind::Idle)
}

/// Our own window after a Summon, where Ignition Effects are offered too: they
/// can wait for the command that follows, where the whole plan is weighed.
fn window(t: &Turn) -> bool {
    matches!(t.decision.kind, DecisionKind::Chain { triggers: false, .. }) && t.ctx.my_turn() && t.ctx.obs.chain.is_empty()
}

fn distinct(cards: impl IntoIterator<Item = u32>) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    for k in cards {
        if !out.contains(&k) {
            out.push(k);
        }
    }
    out
}

fn drop_one(cards: &mut Vec<u32>, code: u32) -> bool {
    match cards.iter().position(|k| *k == code) {
        Some(i) => {
            cards.remove(i);
            true
        }
        None => false,
    }
}

fn beast(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).race & races::WINGED_BEAST != 0
}

fn dragon(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).race & races::DRAGON != 0
}

fn knightly(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).in_set(DRAGUNITY)
}

/// A Dragon the riders take up.
fn small(ctx: &Ctx, code: u32) -> bool {
    let d = ctx.data(code);
    d.is_monster() && !d.is_extra() && d.level <= 3 && d.in_set(DRAGUNITY) && d.race & races::DRAGON != 0
}

impl Body {
    fn new(ctx: &Ctx, code: u32, ready: bool) -> Self {
        let d = ctx.data(code);
        Body { code, at: None, level: d.level, base: d.attack, carries: Vec::new(), ready, used: false, doubled: false }
    }
}

impl Scene {
    /// Our "Dragunity" cards on the field, for Dux.
    fn banners(&self, ctx: &Ctx) -> i32 {
        self.bodies.iter().map(|b| b.carries.len() as i32 + knightly(ctx, b.code) as i32).sum()
    }

    fn strength(&self, ctx: &Ctx, b: &Body) -> i32 {
        let mut a = b.base;
        if b.code == DUX {
            a += 200 * self.banners(ctx);
        }
        if b.code == BARCHA {
            a += 300 * b.carries.len() as i32;
        }
        if !b.carries.is_empty() {
            a += 500 * self.mastery;
        }
        if b.doubled { a * 2 } else { a }
    }

    fn room(&self) -> usize {
        5usize.saturating_sub(self.bodies.len() + self.hidden)
    }

    /// One of ours leaves for the Graveyard, with what it carries.
    fn fall(&mut self, ctx: &Ctx, i: usize) {
        let b = self.bodies.remove(i);
        self.slots += b.carries.len();
        self.grave.extend(b.carries);
        if !ctx.data(b.code).is(types::TOKEN) {
            self.grave.push(b.code);
        }
    }

    /// It is banished: only what it carries lies in the Graveyard.
    fn banish(&mut self, i: usize) -> Body {
        let b = self.bodies.remove(i);
        self.slots += b.carries.len();
        self.grave.extend(b.carries.iter());
        b
    }

    /// Their best card is destroyed, face-up ones only if so asked.
    fn blast(&mut self, faced: bool) -> bool {
        let wall = self.walls.iter().enumerate().filter(|(_, w)| w.shown || !faced).max_by_key(|(_, w)| w.worth).map(|(i, w)| (i, w.worth));
        let back = if faced { None } else { self.back.iter().enumerate().max_by_key(|(_, w)| **w).map(|(i, w)| (i, *w)) };
        match (wall, back) {
            (Some((i, a)), b) if b.map_or(true, |b| a >= b.1) => {
                self.won += a;
                self.walls.remove(i);
                true
            }
            (_, Some((i, a))) => {
                self.won += a;
                self.back.remove(i);
                true
            }
            _ => false,
        }
    }

    /// What the attacks of this turn bring, and the strongest of theirs afterwards.
    fn battles(&self, ctx: &Ctx) -> (i32, i32) {
        let left = |walls: &[Wall]| walls.iter().map(|w| w.attack).max().unwrap_or(0);
        if !self.fight {
            return (0, left(&self.walls));
        }
        let mut blades: Vec<(i32, bool, bool)> = Vec::new();
        for b in self.bodies.iter().filter(|b| b.ready) {
            let blade = (self.strength(ctx, b), b.carries.contains(&PILUM), b.code == ANGUSTICLAVII && !b.carries.is_empty());
            blades.push(blade);
            if b.carries.contains(&BRANDISTOCK) {
                blades.push(blade);
            }
        }
        blades.sort_unstable_by_key(|b| b.0);
        let mut theirs = self.walls.clone();
        theirs.sort_by_key(|w| -w.stat);
        let (mut worth, mut damage, mut stay) = (0, 0, Vec::new());
        for w in theirs {
            match blades.iter().position(|b| b.0 > w.stat).filter(|_| w.falls) {
                Some(k) => {
                    let (a, _, pierce) = blades.remove(k);
                    worth += w.worth;
                    damage += if w.open || pierce { a - w.stat } else { 0 };
                }
                None => stay.push(w),
            }
        }
        damage += if stay.is_empty() { blades.iter().map(|b| b.0).sum::<i32>() } else { blades.iter().filter(|b| b.1).map(|b| b.0 / 2).sum() };
        let best = left(&stay);
        if damage + self.burn >= self.lp { (WINS, best) } else { (worth + damage * 7 / 10, best) }
    }

    /// What a card is worth in the hand.
    fn keep(&self, ctx: &Ctx, code: u32) -> i32 {
        let lies = |k: u32| self.grave.contains(&k);
        let has = |k: u32| self.hand.contains(&k);
        let field = self.ravine || ctx.face_up_on_field(ctx.me, DRAGON_RAVINE);
        match code {
            DUX => if self.grave.iter().any(|k| small(ctx, *k)) || has(PHALANX) { 640 } else { 560 },
            MILITUM => if has(AKLYS) || has(PILUM) { 520 } else { 400 },
            LEGIONNAIRE => 380,
            MYSTLETAINN => 380,
            AKLYS => 330,
            PILUM => 330,
            UNIBIRD => if self.grave.iter().any(|k| ctx.data(*k).is(types::SYNCHRO)) { 420 } else { 160 },
            PRIMUS_PILUS => 230,
            ANGUSTICLAVII => 200,
            TROPOSPHERE => 200,
            PHALANX => if lies(PHALANX) { 130 } else { 190 },
            LEYVATEN => 170,
            CORSESCA | BRANDISTOCK => if self.mastery > 0 { 220 } else { 90 },
            JAVELIN => 80,
            DRAGON_RAVINE => if field { 70 } else { 800 },
            TERRAFORMING => if field || has(DRAGON_RAVINE) { 50 } else { 750 },
            CARDS_OF_CONSONANCE => 450,
            DRAGON_MASTERY => 330,
            STARDUST_SHIMMER => if self.grave.iter().any(|k| ctx.data(*k).is(types::SYNCHRO)) { 380 } else { 180 },
            SYNCH_REALM => 120,
            SYNCHRO_CHANGE => 150,
            VARIETY_COMES_OUT => 50,
            SYNCHRO_BARRIER => 130,
            GRAVITY_COLLAPSE => 300,
            SWALLOWS_NEST => 300,
            ICARUS_ATTACK => 560,
            MIYABI => 430,
            staples::MIRROR_FORCE | staples::SOLEMN_JUDGMENT => 700,
            staples::TORRENTIAL_TRIBUTE | staples::BOTTOMLESS_TRAP_HOLE => 580,
            _ => 420,
        }
    }

    /// What a Dragon is worth on the rider that carries it.
    fn carried(&self, code: u32, on: u32) -> i32 {
        match code {
            PHALANX => 280,
            AKLYS => if matches!(on, LEGIONNAIRE | VAJRAYANA | TRIDENT) { 300 } else { 190 },
            PILUM | BRANDISTOCK | CORSESCA => 150,
            _ => 60,
        }
    }

    fn worth(&self, ctx: &Ctx) -> i32 {
        let (gain, best) = self.battles(ctx);
        if gain >= WINS || self.burn >= self.lp {
            return WINS + self.won;
        }
        let best = best.max(1700);
        let mut sum = self.won + gain + self.burn * 7 / 10;
        // A body keeps their attacks from us.
        sum += if self.bodies.is_empty() && self.hidden == 0 { 0 } else { 300 };
        for b in &self.bodies {
            let a = self.strength(ctx, &Body { doubled: false, ..b.clone() });
            sum += if a <= best { 120 } else { 400 + ((a - 1500).max(0) * 4 / 5).min(1300) };
            sum += match b.code {
                STARDUST_DRAGON => 200,
                GAE_DEARG if self.dearg => 260,
                SCRAP_DRAGON => 250,
                // He destroys those of ours that did not attack.
                RED_DRAGON_ARCHFIEND => if self.bodies.len() > 1 { -300 } else { 100 },
                CATASTOR | GAE_BULG => 150,
                VAJRAYANA if !b.used => 100,
                _ => 0,
            };
            sum += b.carries.iter().map(|k| self.carried(*k, b.code)).sum::<i32>();
        }
        let mut seen: Vec<u32> = Vec::new();
        for k in &self.hand {
            let worth = self.keep(ctx, *k);
            sum += if seen.contains(k) && *k != DRAGON_MASTERY { worth * 6 / 10 } else { worth };
            seen.push(*k);
        }
        // What lies in the Graveyard is the next rider's Dragon.
        let raised = self.hand.contains(&STARDUST_SHIMMER) || self.hand.contains(&UNIBIRD);
        for k in distinct(self.grave.iter().copied()) {
            sum += match k {
                PHALANX => 300,
                LEYVATEN => 270,
                AKLYS => 110,
                BRANDISTOCK | CORSESCA => 80,
                PILUM => 60,
                _ if ctx.data(k).is(types::SYNCHRO) && raised => 260,
                _ => 20,
            };
        }
        sum
    }

    /// The cheapest cards to give up, and those that work from the Graveyard.
    fn costs(&self, ctx: &Ctx, fits: impl Fn(u32) -> bool) -> Vec<u32> {
        let mut hand = distinct(self.hand.iter().copied().filter(|k| fits(*k)));
        hand.sort_by_key(|k| self.keep(ctx, *k));
        let tail: Vec<u32> = hand.iter().skip(3).copied().filter(|k| matches!(*k, PHALANX | LEYVATEN | AKLYS)).collect();
        hand.truncate(3);
        hand.extend(tail);
        hand
    }

    /// The indexes of our cheapest bodies.
    fn cheapest(&self, ctx: &Ctx, fits: impl Fn(&Body) -> bool, count: usize) -> Vec<usize> {
        let mut at: Vec<usize> = (0..self.bodies.len()).filter(|i| fits(&self.bodies[*i])).collect();
        at.sort_by_key(|i| {
            let b = &self.bodies[*i];
            self.strength(ctx, b) + if b.ready { 300 } else { 0 } + b.carries.iter().map(|k| self.carried(*k, b.code)).sum::<i32>()
        });
        at.truncate(count);
        at
    }

    /// Every way to take one of these up, or none.
    fn takes(&self, from: Vec<u32>, i: usize, mut done: impl FnMut(&mut Scene, u32), mut push: impl FnMut(u32, Scene)) {
        if from.is_empty() || self.slots == 0 {
            push(0, self.clone());
            return;
        }
        for k in from {
            let mut n = self.clone();
            done(&mut n, k);
            n.bodies[i].carries.push(k);
            n.slots -= 1;
            push(k, n);
        }
    }

    /// The bodies whose Levels make this Synchro Monster, the cheapest set.
    fn set_for(&self, ctx: &Ctx, made: u32) -> Option<Vec<usize>> {
        let d = ctx.data(made);
        let knight = d.in_set(DRAGUNITY);
        (1u32..1 << self.bodies.len().min(6))
            .filter_map(|mask| {
                let set: Vec<usize> = (0..self.bodies.len()).filter(|i| mask >> i & 1 == 1).collect();
                let mut tuners = set.iter().filter(|i| ctx.data(self.bodies[**i].code).is_tuner());
                let tuner = *tuners.next()?;
                if tuners.next().is_some() || set.len() < 2 || set.iter().map(|i| self.bodies[*i].level).sum::<u32>() != d.level {
                    return None;
                }
                if knight && !(dragon(ctx, self.bodies[tuner].code) && set.iter().all(|i| *i == tuner || beast(ctx, self.bodies[*i].code))) {
                    return None;
                }
                let price: i32 = set.iter().map(|i| self.strength(ctx, &self.bodies[*i]) + self.bodies[*i].carries.iter().map(|k| self.carried(*k, 0)).sum::<i32>()).sum();
                Some((price, set))
            })
            .min_by_key(|x| x.0)
            .map(|x| x.1)
    }

    /// The steps that can follow.
    fn moves(&self, ctx: &Ctx) -> Vec<(Step, Scene)> {
        let mut out: Vec<(Step, Scene)> = Vec::new();
        let room = self.room();
        let smalls = |s: &Scene| if s.valley { Vec::new() } else { distinct(s.grave.iter().copied().filter(|k| small(ctx, *k))) };
        if self.ravine {
            for cost in self.costs(ctx, |_| true) {
                let mut paid = self.clone();
                paid.ravine = false;
                drop_one(&mut paid.hand, cost);
                if ctx.data(cost).is_monster() {
                    paid.grave.push(cost);
                }
                for get in self.deck.iter().copied() {
                    let d = ctx.data(get);
                    if d.level <= 4 && d.in_set(DRAGUNITY) {
                        let mut n = paid.clone();
                        n.hand.push(get);
                        drop_one(&mut n.deck, get);
                        out.push((Step::Ravine { cost, get, send: false }, n));
                    }
                    if dragon(ctx, get) {
                        let mut n = paid.clone();
                        n.grave.push(get);
                        drop_one(&mut n.deck, get);
                        out.push((Step::Ravine { cost, get, send: true }, n));
                    }
                }
            }
            return out;
        }
        if self.dearg && self.bodies.iter().any(|b| b.code == GAE_DEARG && b.at.is_some()) {
            for get in self.deck.iter().copied().filter(|k| ctx.data(*k).level <= 4) {
                let mut found = self.clone();
                found.dearg = false;
                found.hand.push(get);
                drop_one(&mut found.deck, get);
                for cost in found.costs(ctx, |k| ctx.data(k).is_monster() && (beast(ctx, k) || dragon(ctx, k))) {
                    let mut n = found.clone();
                    drop_one(&mut n.hand, cost);
                    n.grave.push(cost);
                    out.push((Step::Dearg { get, cost }, n));
                }
            }
            return out;
        }
        if self.summon {
            for code in distinct(self.hand.iter().copied().filter(|k| ctx.data(*k).is_monster())) {
                let need = ctx.data(code).tributes();
                if need > 1 || need == 0 && room == 0 || code == LEYVATEN {
                    continue;
                }
                let mut n = self.clone();
                n.summon = false;
                drop_one(&mut n.hand, code);
                let mut gone = None;
                if need == 1 {
                    let Some(&i) = self.cheapest(ctx, |b| code != TROPOSPHERE || beast(ctx, b.code), 1).first() else { continue };
                    gone = self.bodies[i].at;
                    n.fall(ctx, i);
                }
                n.bodies.push(Body::new(ctx, code, self.fight));
                let me = n.bodies.len() - 1;
                match code {
                    DUX | LEGIONNAIRE => n.takes(smalls(&n), me, |s, k| { drop_one(&mut s.grave, k); }, |with, s| out.push((Step::Summon { code, with, gone }, s))),
                    PRIMUS_PILUS => {
                        let from: Vec<u32> = [PHALANX, AKLYS, BRANDISTOCK].into_iter().filter(|k| n.deck.contains(k)).collect();
                        n.takes(from, me, |s, k| { drop_one(&mut s.deck, k); }, |with, s| out.push((Step::Summon { code, with, gone }, s)));
                    }
                    AKLYS | PILUM => {
                        if n.slots > 0 && room > 1 {
                            for with in distinct(n.hand.iter().copied().filter(|k| ctx.data(*k).is_monster() && knightly(ctx, *k) && *k != LEYVATEN && (code == AKLYS || beast(ctx, *k)))) {
                                let mut s = n.clone();
                                drop_one(&mut s.hand, with);
                                s.bodies[me] = Body::new(ctx, with, self.fight);
                                s.bodies[me].carries.push(code);
                                s.slots -= 1;
                                out.push((Step::Summon { code, with, gone }, s));
                            }
                        }
                        out.push((Step::Summon { code, with: 0, gone }, n));
                    }
                    _ => out.push((Step::Summon { code, with: 0, gone }, n)),
                }
            }
        }
        if room > 0 {
            if let Some(i) = self.bodies.iter().position(|b| b.carries.contains(&PHALANX)) {
                let mut n = self.clone();
                drop_one(&mut n.bodies[i].carries, PHALANX);
                n.slots += 1;
                n.bodies.push(Body::new(ctx, PHALANX, self.fight));
                out.push((Step::Down, n));
            }
            if let Some(m) = self.bodies.iter().position(|b| b.code == MILITUM && !b.used) {
                for k in distinct(self.bodies.iter().flat_map(|b| b.carries.iter().copied()).filter(|k| *k != PHALANX)) {
                    let mut n = self.clone();
                    n.bodies[m].used = true;
                    if let Some(b) = n.bodies.iter_mut().find(|b| b.carries.contains(&k)) {
                        drop_one(&mut b.carries, k);
                    }
                    n.slots += 1;
                    n.bodies.push(Body::new(ctx, k, self.fight));
                    out.push((Step::Muster(k), n));
                }
            }
            for k in self.tools.iter().filter(|k| **k == STARDUST_SHIMMER && !self.valley).take(1) {
                for up in distinct(self.grave.iter().copied().filter(|k| ctx.data(*k).is(types::SYNCHRO) && dragon(ctx, *k))) {
                    if let Some(gone) = self.stars(ctx, up) {
                        let mut n = self.clone();
                        drop_one(&mut n.tools, *k);
                        drop_one(&mut n.hand, *k);
                        for g in &gone {
                            drop_one(&mut n.grave, *g);
                        }
                        drop_one(&mut n.grave, up);
                        n.bodies.push(Body::new(ctx, up, self.fight));
                        out.push((Step::Shimmer { up, gone }, n));
                    }
                }
            }
        }
        if self.bodies.iter().any(|b| b.code == LEGIONNAIRE) && self.walls.iter().any(|w| w.shown) {
            for with in distinct(self.bodies.iter().flat_map(|b| b.carries.iter().copied())) {
                let mut n = self.clone();
                let at = n.walls.iter().filter(|w| w.shown).max_by_key(|w| w.worth).map(|w| w.at);
                let Some(at) = at else { break };
                if let Some(b) = n.bodies.iter_mut().find(|b| b.carries.contains(&with)) {
                    drop_one(&mut b.carries, with);
                }
                n.slots += 1;
                n.grave.push(with);
                n.blast(true);
                if with == AKLYS && !n.blast(false) {
                    n.won -= 600;
                }
                out.push((Step::Strike { with, at }, n));
            }
        }
        if let Some(i) = self.bodies.iter().position(|b| b.code == VAJRAYANA && !b.used && !b.carries.is_empty()) {
            for with in distinct(self.bodies[i].carries.iter().copied()) {
                if !(self.fight && self.bodies[i].ready || with == AKLYS && !(self.walls.is_empty() && self.back.is_empty())) {
                    continue;
                }
                let mut n = self.clone();
                drop_one(&mut n.bodies[i].carries, with);
                n.bodies[i].used = true;
                n.bodies[i].doubled = true;
                n.slots += 1;
                n.grave.push(with);
                if with == AKLYS && !n.blast(false) {
                    n.won -= 600;
                }
                out.push((Step::Double(with), n));
            }
        }
        if self.bodies.iter().any(|b| b.code == TRIDENT && !b.used) && !(self.walls.is_empty() && self.back.is_empty()) {
            if let Some(i) = self.bodies.iter().position(|b| b.carries.contains(&AKLYS)) {
                let mut n = self.clone();
                drop_one(&mut n.bodies[i].carries, AKLYS);
                for b in n.bodies.iter_mut().filter(|b| b.code == TRIDENT) {
                    b.used = true;
                }
                n.slots += 1;
                n.grave.push(AKLYS);
                n.blast(false);
                out.push((Step::Give(AKLYS), n));
            }
        }
        for made in distinct(self.extra.iter().copied().filter(|k| ctx.data(*k).is(types::SYNCHRO))) {
            let Some(set) = self.set_for(ctx, made) else { continue };
            let at: Vec<Option<CardRef>> = set.iter().map(|i| self.bodies[*i].at).collect();
            let mut n = self.clone();
            for i in set.iter().rev() {
                n.fall(ctx, *i);
            }
            drop_one(&mut n.extra, made);
            n.bodies.push(Body::new(ctx, made, self.fight));
            n.burn += 500 * n.realm;
            let me = n.bodies.len() - 1;
            match made {
                VAJRAYANA => n.takes(smalls(&n), me, |s, k| { drop_one(&mut s.grave, k); }, |with, s| out.push((Step::Tune { made, set: at.clone(), with }, s))),
                BARCHA => {
                    let all: Vec<u32> = n.grave.iter().copied().filter(|k| small(ctx, *k)).take(n.slots).collect();
                    for k in all {
                        drop_one(&mut n.grave, k);
                        n.bodies[me].carries.push(k);
                        n.slots -= 1;
                    }
                    out.push((Step::Tune { made, set: at, with: 0 }, n));
                }
                BLACK_ROSE_DRAGON => {
                    let mut s = n.clone();
                    s.won += s.walls.iter().map(|w| w.worth).sum::<i32>() + s.back.iter().sum::<i32>() - 450 * ctx.spell_traps(ctx.me).len() as i32;
                    s.walls.clear();
                    s.back.clear();
                    s.hidden = 0;
                    while !s.bodies.is_empty() {
                        s.fall(ctx, 0);
                    }
                    out.push((Step::Tune { made, set: at.clone(), with: 1 }, s));
                    out.push((Step::Tune { made, set: at, with: 0 }, n));
                }
                SCRAP_DRAGON => {
                    // He destroys one of ours with one of theirs: a card that has done its work.
                    let spare = n.bodies.iter().any(|b| !b.carries.is_empty()) || !ctx.spell_traps(ctx.me).is_empty();
                    if spare && n.blast(false) {
                        n.won -= 250;
                    }
                    out.push((Step::Tune { made, set: at, with: 0 }, n));
                }
                GAE_DEARG => {
                    n.dearg = true;
                    out.push((Step::Tune { made, set: at, with: 0 }, n));
                }
                BRIONAC => {
                    // Cards of the hand that do nothing go for some of theirs.
                    let spare: Vec<u32> = n.hand.iter().copied().filter(|k| n.keep(ctx, *k) <= 190).collect();
                    for k in spare {
                        let before = n.won;
                        if n.blast(false) {
                            n.won = before + (n.won - before) * 6 / 10;
                            drop_one(&mut n.hand, k);
                        }
                    }
                    out.push((Step::Tune { made, set: at, with: 0 }, n));
                }
                _ => out.push((Step::Tune { made, set: at, with: 0 }, n)),
            }
        }
        if self.hand.contains(&MYSTLETAINN) {
            for i in self.cheapest(ctx, |b| knightly(ctx, b.code), 2) {
                let mut n = self.clone();
                drop_one(&mut n.hand, MYSTLETAINN);
                n.fall(ctx, i);
                n.bodies.push(Body::new(ctx, MYSTLETAINN, self.fight));
                let me = n.bodies.len() - 1;
                let gone = self.bodies[i].at;
                n.takes(smalls(&n), me, |s, k| { drop_one(&mut s.grave, k); }, |with, s| out.push((Step::Arma { gone, with }, s)));
            }
        }
        if self.hand.contains(&LEYVATEN) || self.grave.contains(&LEYVATEN) && !self.valley {
            for i in self.cheapest(ctx, |b| !b.carries.is_empty(), 1) {
                let mut n = self.clone();
                if !drop_one(&mut n.hand, LEYVATEN) {
                    drop_one(&mut n.grave, LEYVATEN);
                }
                n.banish(i);
                n.bodies.push(Body::new(ctx, LEYVATEN, self.fight));
                let me = n.bodies.len() - 1;
                let gone = self.bodies[i].at;
                n.takes(smalls(&n), me, |s, k| { drop_one(&mut s.grave, k); }, |with, s| out.push((Step::Leyvaten { gone, with }, s)));
            }
        }
        if self.hands > 0 && self.slots > 0 {
            for with in distinct(self.hand.iter().copied().filter(|k| small(ctx, *k))) {
                for i in 0..self.bodies.len() {
                    let mut n = self.clone();
                    n.hands -= 1;
                    drop_one(&mut n.hand, with);
                    n.bodies[i].carries.push(with);
                    n.slots -= 1;
                    out.push((Step::Mastery { with, on: self.bodies[i].at }, n));
                }
            }
        }
        if let Some(u) = self.bodies.iter().position(|b| b.code == UNIBIRD && !self.valley) {
            for up in distinct(self.grave.iter().copied().filter(|k| ctx.data(*k).is(types::SYNCHRO))) {
                let level = ctx.data(up).level;
                for i in self.cheapest(ctx, |b| b.code != UNIBIRD && b.level + 2 >= level, 1) {
                    let gone = self.bodies[i].at;
                    let mut n = self.clone();
                    n.banish(i.max(u));
                    n.banish(i.min(u));
                    drop_one(&mut n.grave, up);
                    n.bodies.push(Body::new(ctx, up, self.fight));
                    out.push((Step::Wing { gone, up }, n));
                }
            }
        }
        if self.tools.contains(&SYNCHRO_CHANGE) || self.hand.contains(&SYNCHRO_CHANGE) {
            for i in self.cheapest(ctx, |b| ctx.data(b.code).is(types::SYNCHRO), 1) {
                let b = &self.bodies[i];
                let up = self.extra.iter().copied().filter(|k| ctx.data(*k).is(types::SYNCHRO) && ctx.data(*k).level == b.level && ctx.data(*k).attack > b.base).max_by_key(|k| ctx.data(*k).attack);
                if let Some(up) = up {
                    let mut n = self.clone();
                    drop_one(&mut n.tools, SYNCHRO_CHANGE);
                    drop_one(&mut n.hand, SYNCHRO_CHANGE);
                    n.banish(i);
                    drop_one(&mut n.extra, up);
                    n.bodies.push(Body { used: true, ..Body::new(ctx, up, self.fight) });
                    out.push((Step::Change { gone: b.at, up }, n));
                }
            }
        }
        if self.tools.contains(&SWALLOWS_NEST) || self.hand.contains(&SWALLOWS_NEST) {
            for i in self.cheapest(ctx, |b| beast(ctx, b.code) && b.level == 5, 1) {
                if !self.deck.contains(&PRIMUS_PILUS) {
                    break;
                }
                let mut n = self.clone();
                drop_one(&mut n.tools, SWALLOWS_NEST);
                drop_one(&mut n.hand, SWALLOWS_NEST);
                drop_one(&mut n.deck, PRIMUS_PILUS);
                n.fall(ctx, i);
                n.bodies.push(Body::new(ctx, PRIMUS_PILUS, self.fight));
                let me = n.bodies.len() - 1;
                let gone = self.bodies[i].at;
                let from: Vec<u32> = [PHALANX, AKLYS].into_iter().filter(|k| n.deck.contains(k)).collect();
                n.takes(from, me, |s, k| { drop_one(&mut s.deck, k); }, |with, s| out.push((Step::Nest { gone, up: PRIMUS_PILUS, with }, s)));
            }
        }
        if self.tools.contains(&ICARUS_ATTACK) && self.walls.len() + self.back.len() >= 2 {
            for i in self.cheapest(ctx, |b| beast(ctx, b.code), 2) {
                let mut n = self.clone();
                drop_one(&mut n.tools, ICARUS_ATTACK);
                n.fall(ctx, i);
                n.blast(false);
                n.blast(false);
                n.won -= self.keep(ctx, ICARUS_ATTACK) + 200;
                out.push((Step::Icarus { gone: self.bodies[i].at }, n));
            }
        }
        if self.tools.contains(&MIYABI) && self.walls.len() + self.back.len() >= 1 {
            for i in self.cheapest(ctx, |b| ctx.data(b.code).attribute & 0x08 != 0, 2) {
                let mut n = self.clone();
                drop_one(&mut n.tools, MIYABI);
                n.fall(ctx, i);
                n.blast(false);
                n.won -= self.keep(ctx, MIYABI) + 200;
                out.push((Step::Miyabi { gone: self.bodies[i].at }, n));
            }
        }
        out
    }

    /// The cheapest monsters of our Graveyard whose Levels add up to this Synchro Monster's.
    fn stars(&self, ctx: &Ctx, up: u32) -> Option<Vec<u32>> {
        let mut lying = self.grave.clone();
        drop_one(&mut lying, up);
        let twice = lying.iter().filter(|x| **x == PHALANX).count() > 1;
        let price = |k: u32| match k {
            PHALANX => if twice { 60 } else { 400 },
            LEYVATEN => 300,
            AKLYS | BRANDISTOCK | CORSESCA | PILUM => 100,
            _ if ctx.data(k).is(types::SYNCHRO) && ctx.data(k).attack >= 2400 => 200,
            _ => 30,
        };
        lying.retain(|k| ctx.data(*k).level > 0);
        lying.sort_by_key(|k| price(*k));
        lying.truncate(12);
        let level = ctx.data(up).level;
        (1u32..1 << lying.len())
            .filter(|mask| (0..lying.len()).filter(|i| mask >> i & 1 == 1).map(|i| ctx.data(lying[i]).level).sum::<u32>() == level)
            .map(|mask| {
                let set: Vec<u32> = (0..lying.len()).filter(|i| mask >> i & 1 == 1).map(|i| lying[i]).collect();
                (set.iter().map(|k| price(*k)).sum::<i32>(), set)
            })
            .min_by_key(|x| x.0)
            .map(|x| x.1)
    }

    /// A Tuner and another stand there: the line is not at its end.
    fn unfinished(&self, ctx: &Ctx) -> i32 {
        let tuner = self.bodies.iter().any(|b| ctx.data(b.code).is_tuner());
        if tuner && self.bodies.len() > 1 { 250 } else { 0 }
    }
}

/// The best line's first step, if any line brings something.
fn plan(ctx: &Ctx, start: &Scene, playable: impl Fn(&Step) -> bool) -> Option<(i32, Step)> {
    let now = start.worth(ctx);
    let mut firsts: Vec<Step> = Vec::new();
    let mut lines: Vec<(i32, usize, Scene)> = Vec::new();
    for (step, scene) in start.moves(ctx) {
        if playable(&step) {
            firsts.push(step);
            lines.push((scene.worth(ctx), firsts.len() - 1, scene));
        }
    }
    let mut best: Option<(i32, usize)> = None;
    for _ in 0..STEPS {
        for (worth, first, _) in &lines {
            if *worth > now + 60 && best.map_or(true, |b| *worth > b.0) {
                best = Some((*worth, *first));
            }
        }
        if lines.is_empty() || best.is_some_and(|b| b.0 >= WINS) {
            break;
        }
        lines.sort_by_key(|(worth, _, s)| -(worth + s.unfinished(ctx)));
        lines.dedup_by(|a, b| a.0 == b.0 && a.2 == b.2);
        lines.truncate(LINES);
        lines = lines.iter().flat_map(|(_, first, s)| s.moves(ctx).into_iter().map(|(_, n)| (n.worth(ctx), *first, n)).collect::<Vec<_>>()).collect();
    }
    best.map(|(worth, first)| (worth, firsts[first].clone()))
}

impl Pilot {
    fn scene(&self, t: &Turn) -> Scene {
        let ctx = t.ctx;
        let fight = before_battle(t);
        let mut bodies: Vec<Body> = faces(&ctx, ctx.me)
            .into_iter()
            .filter_map(|c| Some(Body { code: ctx.canonical(c.code?), at: Some(c.at), level: c.level, base: c.attack, carries: Vec::new(), ready: fight && ctx.can_attack(c), used: c.negated, doubled: false }))
            .collect();
        // Who carries what: as it was given, else the likeliest rider.
        let mut given = self.given.borrow().clone();
        let equips: Vec<u32> = ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up).filter_map(|c| c.code).map(|k| ctx.canonical(k)).filter(|k| ctx.data(*k).is_monster()).collect();
        for k in &equips {
            let known = given.iter().position(|(d, b)| d == k && bodies.iter().any(|x| x.code == *b));
            let bearer = known.map(|i| given.remove(i).1);
            let at = bearer.and_then(|b| bodies.iter().position(|x| x.code == b)).or_else(|| {
                [VAJRAYANA, DUX, LEGIONNAIRE, PRIMUS_PILUS, BARCHA, MYSTLETAINN, LEYVATEN].iter().find_map(|b| bodies.iter().position(|x| x.code == *b)).or(if bodies.is_empty() { None } else { Some(0) })
            });
            if let Some(i) = at {
                bodies[i].carries.push(*k);
            }
        }
        for b in &mut bodies {
            let offered = t.activate_from(b.code, Location::MonsterZone).is_some();
            match b.code {
                VAJRAYANA => b.used |= !b.carries.is_empty() && !offered,
                MILITUM => b.used |= !equips.is_empty() && !offered,
                TRIDENT => b.used |= !offered,
                _ => {}
            }
        }
        let count = |code: u32| ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, code)).count();
        let of = |cards: Vec<&CardView>| -> Vec<u32> { cards.into_iter().filter_map(|c| c.code).map(|k| ctx.canonical(k)).collect() };
        let hand = of(ctx.hand());
        let grave: Vec<u32> = of(ctx.graveyard(ctx.me)).into_iter().filter(|k| ctx.data(*k).is_monster()).collect();
        // The Deck is not shown: what we have not seen all of is taken to be there.
        let missing = self.missing.borrow();
        let seen = |code: u32| {
            [Location::Hand, Location::MonsterZone, Location::SpellTrapZone, Location::Graveyard, Location::Banished].iter().map(|at| ctx.count_in(ctx.me, *at, code)).sum::<usize>()
        };
        let deck: Vec<u32> = [(DUX, 3), (PHALANX, 3), (MILITUM, 2), (LEGIONNAIRE, 2), (AKLYS, 2), (PILUM, 2), (PRIMUS_PILUS, 1), (BRANDISTOCK, 1), (CORSESCA, 1), (LEYVATEN, 1), (UNIBIRD, 2)].into_iter().filter(|(k, n)| !missing.contains(k) && seen(*k) < *n).map(|(k, _)| k).collect();
        let walls = ctx
            .monsters(ctx.opp)
            .into_iter()
            .map(|c| {
                let met = ctx.attack_meets(None, c);
                let known = c.position.face_up || c.known();
                Wall { at: c.at, stat: if known { met.stat } else { 1300 }, attack: if known { c.attack } else { 1400 }, open: known && !met.defending, shown: c.position.face_up && ctx.reaches(c, LEGIONNAIRE, true, true), falls: !met.survives, worth: ctx.threat(c).min(3500) }
            })
            .collect();
        let mut s = Scene {
            fight: fight && ctx.attack_locks().is_empty(),
            valley: ctx.valley(),
            summon: !ctx.obs.summon_used,
            ravine: t.activate_from(DRAGON_RAVINE, Location::SpellTrapZone).is_some(),
            dearg: t.activate_from(GAE_DEARG, Location::MonsterZone).is_some(),
            hidden: ctx.monsters(ctx.me).len() - faces(&ctx, ctx.me).len(),
            slots: 5usize.saturating_sub(ctx.spell_traps(ctx.me).into_iter().filter(|c| c.at.sequence < 5).count()),
            bodies,
            hand,
            grave,
            extra: of(ctx.pile(ctx.me, Location::Extra)),
            deck,
            tools: [STARDUST_SHIMMER, SYNCHRO_CHANGE, SWALLOWS_NEST, ICARUS_ATTACK, MIYABI].into_iter().filter(|k| t.activate(*k).is_some()).collect(),
            mastery: count(DRAGON_MASTERY) as i32,
            hands: t.choices().filter(|(_, c)| c.kind == ChoiceKind::Activate && card_of(t, c) == Some(DRAGON_MASTERY) && c.at().is_some_and(|a| a.location == Location::SpellTrapZone)).count(),
            realm: count(SYNCH_REALM) as i32,
            walls,
            back: ctx.spell_traps(ctx.opp).into_iter().map(|c| ctx.threat(c).min(1600)).collect(),
            lp: ctx.opp_lp(),
            won: 0,
            burn: 0,
        };
        // What the engine shows already holds what the cards add.
        for i in 0..s.bodies.len() {
            let shown = s.bodies[i].base;
            let added = s.strength(&ctx, &s.bodies[i]) - shown;
            s.bodies[i].base = shown - added;
        }
        s
    }

    /// The answer that plays this step, where it is offered.
    fn index(&self, t: &Turn, step: &Step) -> Option<usize> {
        let field = Location::MonsterZone;
        match step {
            Step::Summon { code, .. } => t.find(ChoiceKind::NormalSummon, Some(*code), Some(Location::Hand)),
            Step::Down => t.activate_from(PHALANX, Location::SpellTrapZone),
            Step::Muster(_) => t.activate_from(MILITUM, field),
            Step::Strike { .. } => t.activate_from(LEGIONNAIRE, field),
            Step::Double(_) => t.activate_from(VAJRAYANA, field),
            Step::Give(_) => t.activate_from(TRIDENT, field),
            Step::Tune { made, .. } => t.find(ChoiceKind::SpecialSummon, Some(*made), Some(Location::Extra)),
            Step::Ravine { .. } => t.activate_from(DRAGON_RAVINE, Location::SpellTrapZone),
            Step::Dearg { .. } => t.activate_from(GAE_DEARG, field),
            Step::Arma { .. } => t.find(ChoiceKind::SpecialSummon, Some(MYSTLETAINN), Some(Location::Hand)),
            Step::Leyvaten { .. } => t.find(ChoiceKind::SpecialSummon, Some(LEYVATEN), None),
            Step::Mastery { .. } => t.activate_from(DRAGON_MASTERY, Location::SpellTrapZone),
            Step::Wing { .. } => t.activate_from(UNIBIRD, field),
            Step::Shimmer { .. } => t.activate(STARDUST_SHIMMER),
            Step::Change { .. } => t.activate(SYNCHRO_CHANGE),
            Step::Nest { .. } => t.activate(SWALLOWS_NEST),
            Step::Icarus { .. } => t.activate(ICARUS_ATTACK),
            Step::Miyabi { .. } => t.activate(MIYABI),
        }
        .filter(|i| t.fresh(*i))
    }

    /// The step to play now, thought through once for each position.
    fn next(&self, t: &Turn) -> Option<Step> {
        let ctx = t.ctx;
        let scene = self.scene(t);
        if let Some((known, step)) = self.thought.borrow().as_ref() {
            if *known == scene {
                return step.clone().filter(|s| self.index(t, s).is_some());
            }
        }
        let playable = |s: &Step| self.index(t, s).is_some();
        let mut best = plan(&ctx, &scene, playable);
        if scene.ravine || scene.dearg {
            // Without the discard, the rest of the turn may still be worth more.
            let still = Scene { ravine: false, dearg: false, ..scene.clone() };
            if let Some(other) = plan(&ctx, &still, playable) {
                if best.as_ref().map_or(true, |b| other.0 > b.0) {
                    best = Some(other);
                }
            }
        }
        let step = best.map(|b| b.1);
        *self.thought.borrow_mut() = Some((scene, step.clone()));
        step
    }

    fn play(&mut self, t: &mut Turn, step: Step) -> Option<usize> {
        let i = self.index(t, &step)?;
        let mut given = self.given.borrow_mut();
        match &step {
            Step::Summon { code, with, .. } if *with != 0 => given.push(if matches!(*code, AKLYS | PILUM) { (*code, *with) } else { (*with, *code) }),
            Step::Tune { made, with, .. } if *with > 1 => given.push((*with, *made)),
            Step::Arma { with, .. } if *with != 0 => given.push((*with, MYSTLETAINN)),
            Step::Leyvaten { with, .. } if *with != 0 => given.push((*with, LEYVATEN)),
            Step::Nest { with, up, .. } if *with != 0 => given.push((*with, *up)),
            Step::Mastery { with, on } => {
                if let Some(b) = on.and_then(|at| t.ctx.card(at)).and_then(|c| c.code) {
                    given.push((*with, t.ctx.canonical(b)));
                }
            }
            _ => {}
        }
        if given.len() > 12 {
            given.remove(0);
        }
        drop(given);
        let aim = match &step {
            Step::Strike { at, .. } => vec![*at],
            _ => Vec::new(),
        };
        self.order = Some(step);
        if aim.is_empty() { t.pick(i) } else { t.pick_targeting(i, aim) }
    }

    /// Our rider that is lost whatever we do: an attack or an effect takes it.
    fn falling(&self, t: &Turn, fits: impl Fn(&CardView) -> bool) -> Option<CardRef> {
        let ctx = t.ctx;
        if let Some((a, Some(b))) = ctx.incoming_attack() {
            let stat = if b.position.attack { b.attack } else { b.defense };
            if b.position.face_up && a.attack >= stat && fits(b) && (a.attack > stat || b.position.attack) {
                return Some(b.at);
            }
        }
        let link = ctx.obs.chain.last()?;
        ctx.monsters(ctx.me).into_iter().filter(|c| fits(c) && staples::doomed(&ctx, link, c.at)).max_by_key(|c| c.attack).map(|c| c.at)
    }

    fn price(&self, ctx: &Ctx, c: &CardView) -> i32 {
        let code = c.code.map_or(0, |k| ctx.canonical(k));
        c.attack + match code {
            DUX if ctx.my_turn() => 300,
            _ if ctx.view_data(c).is(types::SYNCHRO) => 500,
            _ => 0,
        }
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        if idle(t) && t.decision.choices.iter().find(|x| x.kind.is_a_play()).is_some_and(|x| std::ptr::eq(x, c)) {
            self.found.set(false);
        }
        if !idle(t) && !window(t) {
            return false;
        }
        let from = c.at().map(|a| a.location);
        let Some(code) = card_of(t, c) else { return false };
        let ours = match c.kind {
            ChoiceKind::SpecialSummon => from == Some(Location::Extra) || matches!(code, MYSTLETAINN | LEYVATEN),
            ChoiceKind::Activate => match from {
                Some(Location::MonsterZone) => matches!(code, MILITUM | LEGIONNAIRE | VAJRAYANA | TRIDENT | GAE_DEARG | UNIBIRD),
                _ => matches!(code, STARDUST_SHIMMER | SYNCHRO_CHANGE | SWALLOWS_NEST | ICARUS_ATTACK | MIYABI | VARIETY_COMES_OUT | SYNCHRO_BARRIER) || from == Some(Location::SpellTrapZone) && matches!(code, PHALANX | DRAGON_RAVINE | DRAGON_MASTERY),
            },
            _ => false,
        };
        if !ours || !idle(t) {
            return ours;
        }
        self.found.set(true);
        !self.next(t).and_then(|s| self.index(t, &s)).is_some_and(|i| t.choice(i) == c)
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            DUX => 1900,
            MILITUM => 1700,
            LEGIONNAIRE => 1500,
            AKLYS | PILUM => 1300,
            PHALANX => if ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, PHALANX)) { 700 } else { 900 },
            PRIMUS_PILUS | ANGUSTICLAVII => 1200,
            MYSTLETAINN => 1600,
            LEYVATEN => 900,
            CORSESCA | BRANDISTOCK | JAVELIN => 500,
            UNIBIRD => 800,
            DRAGON_RAVINE => 2300,
            TERRAFORMING => 1700,
            CARDS_OF_CONSONANCE => 1400,
            VAJRAYANA => 2100,
            SYNCHRO_BARRIER | VARIETY_COMES_OUT | SYNCH_REALM => 500,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !idle(t) {
            return None;
        }
        if !ctx.face_up_on_field(ctx.me, DRAGON_RAVINE) {
            if let Some(i) = t.activate_from(DRAGON_RAVINE, Location::Hand).or_else(|| if ctx.in_hand(DRAGON_RAVINE) { None } else { t.activate(TERRAFORMING) }) {
                return t.pick(i);
            }
        }
        // Cards before decisions: a Dragon that would only lie in the hand.
        if let Some(i) = t.activate(CARDS_OF_CONSONANCE) {
            let brings = ctx.in_hand(MILITUM) && !ctx.obs.summon_used;
            if [PHALANX, BRANDISTOCK, CORSESCA].iter().any(|k| ctx.in_hand(*k)) || ctx.in_hand(AKLYS) && !brings {
                return t.pick(i);
            }
        }
        let bodies = faces(&ctx, ctx.me).len();
        let free = 5usize.saturating_sub(ctx.spell_traps(ctx.me).into_iter().filter(|c| c.at.sequence < 5).count());
        if free >= 2 && (bodies > 0 || !ctx.obs.summon_used) {
            if let Some(i) = t.activate_from(DRAGON_MASTERY, Location::Hand) {
                return t.pick(i);
            }
        }
        let step = if self.found.take() { self.thought.borrow().as_ref().and_then(|x| x.1.clone()) } else { self.next(t) };
        if free >= 3 && matches!(step, Some(Step::Down | Step::Tune { .. })) {
            if let Some(i) = t.activate_from(SYNCH_REALM, Location::Hand) {
                return t.pick(i);
            }
        }
        let step = step?;
        self.play(t, step)
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        if !knightly(&ctx, code) && !matches!(code, UNIBIRD | TROPOSPHERE) {
            return None;
        }
        // What comes face-up comes by the plan. Set, one stops an attack, and a
        // small Dragon lies in the Graveyard afterwards, where he is wanted.
        if c.kind == ChoiceKind::NormalSummon || !ctx.monsters(ctx.me).is_empty() || ctx.monsters(ctx.opp).is_empty() && ctx.obs.turn > 1 {
            return Some(None);
        }
        Some(match code {
            PHALANX => Some(900.0),
            LEGIONNAIRE => Some(420.0),
            PILUM => Some(500.0),
            AKLYS => Some(600.0),
            JAVELIN | CORSESCA | BRANDISTOCK => Some(700.0),
            MILITUM => Some(400.0),
            UNIBIRD => Some(300.0),
            DUX if ctx.my_lp() - ctx.opp_attack_potential() < 2500 => Some(200.0),
            _ => None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let up = |attack: bool| Some(Position { face_up: true, attack });
        if small(&ctx, code) || code == UNIBIRD {
            return up(before_battle_now(t) && ctx.monsters(ctx.opp).is_empty());
        }
        // One that is Summoned to attack, Vajrayana with twice her ATK.
        if before_battle_now(t) && ctx.data(code).is(types::SYNCHRO) || matches!(code, MYSTLETAINN | LEYVATEN | PRIMUS_PILUS | ANGUSTICLAVII) && before_battle_now(t) {
            let lifted = code == VAJRAYANA && ctx.graveyard(ctx.me).iter().any(|c| c.code.is_some_and(|k| small(&ctx, ctx.canonical(k))));
            let attack = ctx.data(code).attack * if lifted { 2 } else { 1 };
            let least = ctx.monsters(ctx.opp).into_iter().map(|c| if c.position.face_up || c.known() { ctx.battle_stat(c) } else { 1300 }).min().unwrap_or(0);
            if attack > least {
                return up(true);
            }
        }
        None
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if ctx.monsters(ctx.opp).is_empty() {
            return None;
        }
        // Who carries Pilum goes past their monsters where he cannot beat one of them.
        let past = t.find_where(|c| c.kind == ChoiceKind::Attack && c.card.is_some_and(|m| m.value == 1))?;
        let at = t.choice(past).at()?;
        let own = ctx.card(at)?;
        let beats = ctx.monsters(ctx.opp).into_iter().any(|c| {
            let met = ctx.attack_meets(Some(own), c);
            (c.position.face_up || c.known()) && own.attack > met.stat && !met.survives && (ctx.threat(c) >= 1500 || own.attack - met.stat > own.attack / 2)
        });
        if beats && own.attack / 2 < ctx.opp_lp() {
            return None;
        }
        if tactics::plan_attack(self, t).is_some_and(|(i, _)| t.choice(i).at() != Some(at)) {
            return None;
        }
        t.pick_targeting(past, Vec::new())
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let code = card_of(t, t.choice(index))?;
        let mut theirs: Vec<(i32, CardRef)> = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).map(|c| (ctx.threat(c), c.at)).collect();
        theirs.sort_unstable_by(|a, b| b.0.cmp(&a.0));
        let late = !ctx.my_turn() && ctx.phase() == Some(ygo_policies::model::Phase::End);
        Some(match code {
            ICARUS_ATTACK | MIYABI if !ctx.my_turn() || ctx.obs.chain.last().is_some_and(|l| l.controller == ctx.opp) => {
                let fits = |c: &CardView| if code == MIYABI { ctx.view_data(c).attribute & 0x08 != 0 } else { ctx.view_data(c).race & races::WINGED_BEAST != 0 };
                let need = if code == MIYABI { 1 } else { 2 };
                if theirs.len() < need {
                    return Some(Response::no());
                }
                let gain: i32 = theirs.iter().take(need).map(|x| x.0).sum();
                let attacker = ctx.incoming_attack().map(|(a, _)| a.at);
                if let Some(at) = self.falling(t, fits) {
                    self.order = Some(if code == MIYABI { Step::Miyabi { gone: Some(at) } } else { Step::Icarus { gone: Some(at) } });
                    return Some(if gain >= 1200 { Response::new(72.0) } else { Response::no() });
                }
                let cheap = faces(&ctx, ctx.me).into_iter().filter(|c| fits(c)).min_by_key(|c| self.price(&ctx, c));
                let Some(cheap) = cheap else { return Some(Response::no()) };
                let price = self.price(&ctx, cheap);
                // The attack that would hurt us, or the last moment of their turn.
                let danger = attacker.is_some() && ctx.incoming_attack().is_some_and(|(a, target)| ctx.attack_hurts(a, target));
                let enough = gain - price >= if danger { 500 } else { 1500 };
                self.order = Some(if code == MIYABI { Step::Miyabi { gone: Some(cheap.at) } } else { Step::Icarus { gone: Some(cheap.at) } });
                if enough && (danger || late) { Response::new(66.0) } else { Response::no() }
            }
            ICARUS_ATTACK | MIYABI => Response::no(),
            SWALLOWS_NEST if !ctx.my_turn() => match self.falling(t, |c| ctx.view_data(c).race & races::WINGED_BEAST != 0) {
                Some(at) => {
                    self.order = Some(Step::Nest { gone: Some(at), up: if ctx.card(at).is_some_and(|c| c.level == 5) { PRIMUS_PILUS } else { DUX }, with: PHALANX });
                    Response::new(64.0)
                }
                None => Response::no(),
            },
            GRAVITY_COLLAPSE => {
                let summoned = ctx.obs.event_cards.iter().filter_map(|(at, code)| Some((ctx.card(*at)?.attack.max(0), *code))).map(|x| x.0).max().unwrap_or(0);
                let cheapest = faces(&ctx, ctx.me).into_iter().filter(|c| ctx.view_data(c).is(types::SYNCHRO)).map(|c| c.attack).min().unwrap_or(9000);
                if summoned > cheapest.max(1800) { Response::new(68.0) } else { Response::no() }
            }
            SYNCHRO_BARRIER => {
                let total = ctx.opp_attack_potential();
                let hit = ctx.incoming_attack().is_some();
                let doomed = self.falling(t, |c| ctx.view_data(c).is(types::SYNCHRO));
                if !ctx.my_turn() && (hit && total >= ctx.my_lp() || doomed.is_some() && total >= 1500) {
                    self.order = Some(Step::Change { gone: doomed, up: 0 });
                    Response::new(60.0)
                } else {
                    Response::no()
                }
            }
            GAE_BULG => {
                let lent = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).race & races::WINGED_BEAST != 0).map(|c| ctx.view_data(c).attack).max().unwrap_or(0);
                let (Some(a), target) = (ctx.battle_attacker(), ctx.battle_target()) else { return Some(Response::no()) };
                let (own, other) = if a.at.controller == ctx.me { (Some(a), target) } else { (target, Some(a)) };
                let Some(own) = own else { return Some(Response::no()) };
                let stat = other.map_or(0, |c| ctx.battle_stat(c));
                let turns = other.is_some() && own.attack <= stat && own.attack + lent > stat;
                let ends = own.attack - stat < ctx.opp_lp() && own.attack + lent - stat >= ctx.opp_lp() && other.map_or(true, |c| c.position.attack);
                if turns || ends { Response::new(60.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let hint = t.decision.hint;
        let mine = m.at.controller == ctx.me;
        let from = m.at.location;
        let code = m.code.map(|c| ctx.canonical(c));
        let view = ctx.card(m.at);
        // What a search shows is what the Deck holds.
        if mine && from == Location::Deck && asker(t) == Some(DRAGON_RAVINE) {
            let shown: Vec<u32> = t.decision.choices.iter().filter_map(|c| card_of(t, c)).collect();
            let mut missing = self.missing.borrow_mut();
            for k in [DUX, PHALANX, MILITUM, LEGIONNAIRE, AKLYS, PILUM, BRANDISTOCK, CORSESCA] {
                let fits = hint == Hint::AddToHand || small(&ctx, k);
                if fits && !shown.contains(&k) && !missing.contains(&k) {
                    missing.push(k);
                }
            }
        }
        let on = |at: &Option<CardRef>| if *at == Some(m.at) { 5000.0 } else { -1000.0 };
        let is = |k: u32| if code == Some(k) { 5000.0 } else { -1000.0 };
        // A forced effect of Aklys takes a card of theirs.
        if hint == Hint::Destroy && asker(t) != Some(LEGIONNAIRE) {
            let c = view?;
            return Some(if mine { -(ctx.threat(c) as f64) - 5000.0 } else { ctx.threat(c) as f64 });
        }
        if let Some(step) = &self.order {
            let answer = match (step, hint) {
                (Step::Summon { gone, .. }, Hint::Release | Hint::Tribute) if gone.is_some() => Some(on(gone)),
                (Step::Summon { code: AKLYS | PILUM, with, .. }, Hint::SpecialSummon) if from == Location::Hand => Some(is(*with)),
                (Step::Summon { with, .. } | Step::Arma { with, .. } | Step::Leyvaten { with, .. } | Step::Nest { with, .. }, Hint::Equip) if matches!(from, Location::Graveyard | Location::Deck) => Some(is(*with)),
                (Step::Tune { with, .. }, Hint::Equip) if from == Location::Graveyard && *with > 1 => Some(is(*with)),
                (Step::Tune { set, .. }, Hint::SynchroMaterial) => Some(if set.contains(&Some(m.at)) { 100.0 } else { -1000.0 }),
                (Step::Ravine { cost, .. } | Step::Dearg { cost, .. }, Hint::Discard) => Some(is(*cost)),
                (Step::Ravine { get, .. } | Step::Dearg { get, .. }, Hint::AddToHand | Hint::ToGraveyard) if from == Location::Deck => Some(is(*get)),
                (Step::Muster(k), _) if from == Location::SpellTrapZone => Some(is(*k)),
                (Step::Strike { with, .. } | Step::Double(with) | Step::Give(with), Hint::ToGraveyard) => Some(if from == Location::SpellTrapZone { is(*with) } else { -9000.0 }),
                (Step::Arma { gone, .. }, Hint::ToGraveyard) if from == Location::MonsterZone => Some(on(gone)),
                (Step::Leyvaten { gone, .. } | Step::Wing { gone, .. } | Step::Change { gone, .. }, Hint::Banish | Hint::Release | Hint::Tribute) if from == Location::MonsterZone => Some(on(gone)),
                (Step::Mastery { on: at, .. }, Hint::FaceUp | Hint::Target) if from == Location::MonsterZone => Some(on(at)),
                (Step::Mastery { with, .. }, Hint::Equip) => Some(is(*with)),
                (Step::Wing { up, .. } | Step::Shimmer { up, .. } | Step::Change { up, .. } | Step::Nest { up, .. }, Hint::SpecialSummon) => Some(is(*up)),
                (Step::Shimmer { gone, .. }, Hint::Banish) => Some(if code.is_some_and(|k| gone.contains(&k)) { 100.0 } else { -1000.0 }),
                (Step::Nest { gone, .. } | Step::Icarus { gone } | Step::Miyabi { gone }, Hint::Release | Hint::Tribute) => Some(on(gone)),
                _ => None,
            };
            if answer.is_some() {
                return answer;
            }
        }
        let wanted = |k: u32| match k {
            PHALANX => 1900.0,
            AKLYS => 1600.0,
            BRANDISTOCK => 1500.0,
            CORSESCA => 1300.0,
            PILUM => 1200.0,
            JAVELIN => 900.0,
            _ => 300.0,
        };
        match (asker(t), hint) {
            (Some(CARDS_OF_CONSONANCE), Hint::Discard) if mine => {
                let lies = ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, PHALANX));
                Some(match code? {
                    PHALANX if !lies => 1000.0,
                    CORSESCA | BRANDISTOCK => 900.0,
                    PHALANX => 800.0,
                    _ => 100.0,
                })
            }
            (Some(PRIMUS_PILUS), Hint::Target | Hint::FaceUp) if mine && from == Location::MonsterZone => Some(if code == Some(PRIMUS_PILUS) { 1000.0 } else { 100.0 }),
            (_, Hint::Equip) if mine => Some(wanted(code?)),
            (_, Hint::ToGraveyard) if mine && from == Location::Deck => {
                let lies = ctx.graveyard(ctx.me).iter().any(|c| c.code.map(|k| ctx.canonical(k)) == code);
                Some(match code? {
                    LEYVATEN => 1700.0,
                    k => wanted(k) - if lies { 700.0 } else { 0.0 },
                })
            }
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        match t.decision.subject.map(|c| ctx.canonical(c)) {
            Some(BLACK_ROSE_DRAGON) => {
                if let Some(Step::Tune { made: BLACK_ROSE_DRAGON, with, .. }) = &self.order {
                    return Some(*with == 1);
                }
                None
            }
            _ => None,
        }
    }

    /// Dragon Ravine asks which of its two effects.
    fn option(&self, t: &Turn) -> Option<usize> {
        let Some(Step::Ravine { send, .. }) = &self.order else { return None };
        let wanted = if *send { 2 } else { 1 };
        t.choices().find(|(_, c)| c.description >> 20 == DRAGON_RAVINE as u64 && c.description & 0xf == wanted).map(|(i, _)| i)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let data = t.ctx.data(code);
        (data.is_trap() || code == SWALLOWS_NEST).then_some(true)
    }
}

/// The Battle Phase of this turn is still to come.
fn before_battle_now(t: &Turn) -> bool {
    t.ctx.my_turn() && t.ctx.main1() && t.ctx.obs.turn > 1
}
