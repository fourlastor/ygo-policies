//! The `frogs-and-slimes` theme: small WATER monsters that are worth more
//! together than alone.
//!
//! What the deck wants: Dupe Frog and Ronintoadin are called "Des Frog" on the
//! field, so three bodies with that name let Des Croaking destroy everything the
//! opponent has. Swap Frog comes for a discard and sends to the Graveyard what
//! works from there: Ronintoadin and Treeborn Frog come back, each T.A.D.P.O.L.E.
//! brings a Des Frog when one is Tribute Summoned. The other lists use the same
//! bodies as Tributes for Monarchs, make them 1200 larger with Wetlands, or stand
//! behind Revival Jam.
//!
//! How the pilot goes about it: the turn is thought through before its first card
//! is spent. `Scene` holds what lies where, `Scene::moves` the Frog steps that can
//! follow (Swap Frog, Substitoad, Ronintoadin, the Tribute Summon of Des Frog, the
//! draws, Des Croaking, Mass Driver), `Scene::worth` what the turn's end is worth,
//! and `plan` follows the best lines for a few steps and plays the first of the
//! best one; the choices a step asks for are answered from it. Two Dupe Frogs
//! forbid every attack, one takes them on 2000 DEF, so without a line the Frogs are
//! Set or raised as walls and wait. The slimes are played by rules of their own.
use std::cell::{Cell, RefCell};

use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Position};
use crate::common::choices::{asker, card_of};
use crate::common::field::faces;

const SUBSTITOAD: u32 = 20663556;
const SWAP_FROG: u32 = 9126351;
const DUPE_FROG: u32 = 46239604;
const DES_FROG: u32 = 84451804;
const RONINTOADIN: u32 = 1357146;
const TREEBORN_FROG: u32 = 12538374;
const TADPOLE: u32 = 10456559;
const POISON_DRAW_FROG: u32 = 56840658;
const UNIFROG: u32 = 56052205;
const BEELZE_FROG: u32 = 49522489;
const FLIP_FLOP_FROG: u32 = 81278754;
const SUBMARINE_FROG: u32 = 63948258;
const DES_CROAKING: u32 = 44883830;
const MASS_DRIVER: u32 = 34906152;
const MORAY_OF_GREED: u32 = 22123627;
const SALVAGE: u32 = 96947648;
const ONE_FOR_ONE: u32 = 2295440;
const FOOLISH_BURIAL: u32 = 81439173;
const FROGGY_FORCEFIELD: u32 = 34351849;
const AQUA_CHORUS: u32 = 95132338;
const SOUL_EXCHANGE: u32 = 68005187;
const BATTLE_FADER: u32 = 19665973;
const REVIVAL_JAM: u32 = 31709826;
const REFLECT_SLIME: u32 = 3918345;
const MOTHER_GRIZZLY: u32 = 57839750;
const ABYSS_SOLDIER: u32 = 18318842;
const BARRIER_STATUE: u32 = 10963799;
const SNOWMAN_EATER: u32 = 91133740;
const PENGUIN_SOLDIER: u32 = 93920745;
const AQUA_SPIRIT: u32 = 40916023;
const YOMI_SHIP: u32 = 51534754;
const UMIIRUKA: u32 = 82999629;
const SUPERVISE: u32 = 95750695;
const JAM_DEFENDER: u32 = 21558682;
const MERMAID_ARCHER: u32 = 4252828;
const WETLANDS: u32 = 2084239;
const TERRAFORMING: u32 = 73628505;
const HYDRO_PRESSURE_CANNON: u32 = 12174035;

const WATER: u32 = 0x02;
/// The names Swap Frog, Ronintoadin and Substitoad ask for.
const FROGS: [u32; 11] = [SUBSTITOAD, SWAP_FROG, DUPE_FROG, DES_FROG, RONINTOADIN, TREEBORN_FROG, POISON_DRAW_FROG, UNIFROG, BEELZE_FROG, FLIP_FLOP_FROG, SUBMARINE_FROG];
/// Called "Des Frog" on the field.
const NAMED: [u32; 3] = [DUPE_FROG, RONINTOADIN, DES_FROG];
/// Those that are there for their DEF, or for what they leave behind.
const WALLS: [u32; 6] = [DUPE_FROG, RONINTOADIN, SUBSTITOAD, TREEBORN_FROG, TADPOLE, POISON_DRAW_FROG];
/// What Swap Frog can send from the Deck.
const SMALL: [u32; 10] = [RONINTOADIN, TADPOLE, TREEBORN_FROG, POISON_DRAW_FROG, UNIFROG, FLIP_FLOP_FROG, SUBMARINE_FROG, SWAP_FROG, SUBSTITOAD, DUPE_FROG];

const LINES: usize = 26;
const STEPS: usize = 11;
const WINS: i32 = 1_000_000;

#[derive(Clone, PartialEq, Debug)]
struct Body {
    code: u32,
    /// Where it stands now; none for one the line brings.
    at: Option<CardRef>,
    attack: i32,
    ready: bool,
    up: bool,
    open: bool,
    dumb: bool,
}

#[derive(Clone, PartialEq, Debug)]
struct Wall {
    at: CardRef,
    /// Soul Exchange can take it.
    aimed: bool,
    stat: i32,
    attack: i32,
    open: bool,
    worth: i32,
}

#[derive(Clone, PartialEq, Debug)]
struct Scene {
    fight: bool,
    /// Nothing is taken out of a Graveyard.
    valley: bool,
    wet: bool,
    summon: bool,
    /// Swap Frog's further Normal Summon of a Frog.
    further: bool,
    /// Swap Frog has taken one of ours back this turn.
    spent: bool,
    driver: bool,
    /// Our Spells and Traps: Treeborn Frog returns only where there are none.
    backs: usize,
    monarchs: usize,
    bodies: Vec<Body>,
    hand: Vec<u32>,
    grave: Vec<u32>,
    deck: Vec<u32>,
    walls: Vec<Wall>,
    back: Vec<i32>,
    lp: i32,
    won: i32,
}

/// What a Swap Frog that comes sends to the Graveyard.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Send {
    Nothing,
    Deck(u32),
    /// Dupe Frog from the field, for this one.
    Dupe(u32),
    Poison,
}

#[derive(Clone, PartialEq, Debug)]
enum Step {
    Croak,
    Swap { cost: u32, send: Send },
    Summon { code: u32, gone: Option<CardRef>, send: Send },
    /// Face-down, where its DEF counts.
    Set(u32),
    /// Soul Exchange: this one of theirs is Des Frog's Tribute.
    Exchange(CardRef),
    /// Swap Frog takes this one back.
    Back(Option<CardRef>),
    Raise(u32),
    Toad { gone: Option<CardRef>, up: u32, send: Send },
    Bury(u32),
    One { cost: u32, up: u32 },
    Salvage(u32, u32),
    Moray(u32, u32),
    Driver,
    Throw,
}

#[derive(Clone, Default)]
pub struct Pilot {
    /// The step being played: the choices it asks for are answered from it.
    order: Option<Step>,
    /// The last scene thought through, its answer, and whether that line clears their field.
    thought: RefCell<Option<(Scene, Option<Step>, bool)>>,
    /// It was thought through while this decision's choices were looked at.
    found: Cell<bool>,
    /// The turn in which Swap Frog last took one of ours back.
    taken: Cell<Option<u32>>,
    /// The turn, and the monster of theirs that Soul Exchange has made our Tribute.
    lent: Cell<Option<(u32, CardRef)>>,
    /// Cards a search has shown the Deck no longer holds.
    missing: RefCell<Vec<u32>>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn idle(t: &Turn) -> bool {
    matches!(t.decision.kind, DecisionKind::Idle)
}

/// The window after a Summon of ours, which offers the same effects before the
/// plan has been thought through again.
fn window(t: &Turn) -> bool {
    matches!(t.decision.kind, DecisionKind::Chain { triggers: false, .. }) && t.ctx.my_turn() && t.ctx.obs.chain.is_empty()
}

/// The Battle Phase of this turn is still to come.
fn to_fight(ctx: &Ctx) -> bool {
    ctx.my_turn() && ctx.main1() && ctx.obs.turn > 1 && ctx.attack_locks().is_empty()
}

fn frog(code: u32) -> bool {
    FROGS.contains(&code)
}

fn count(cards: &[u32], code: u32) -> usize {
    cards.iter().filter(|k| **k == code).count()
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

fn distinct(cards: impl IntoIterator<Item = u32>) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    for k in cards {
        if !out.contains(&k) {
            out.push(k);
        }
    }
    out
}

fn watery(ctx: &Ctx, code: u32) -> bool {
    let d = ctx.data(code);
    d.is_monster() && d.attribute == WATER
}

/// What is lost with this body as a Tribute.
fn price(code: u32, attack: i32) -> i32 {
    match code {
        TADPOLE => 5,
        TREEBORN_FROG => 10,
        POISON_DRAW_FROG => 50,
        BATTLE_FADER => 60,
        RONINTOADIN => 150,
        SWAP_FROG => 200,
        UNIFROG => 300,
        FLIP_FLOP_FROG => 350,
        DUPE_FROG => 900,
        SUBSTITOAD => 3000,
        _ => 400 + attack,
    }
}

impl Scene {
    fn names(&self) -> usize {
        self.bodies.iter().filter(|b| b.up && !b.dumb && NAMED.contains(&b.code)).count()
    }

    fn room(&self) -> usize {
        5usize.saturating_sub(self.bodies.len())
    }

    fn comes(&mut self, ctx: &Ctx, code: u32) {
        let d = ctx.data(code);
        let attack = d.attack + if self.wet && d.level <= 2 { 1200 } else { 0 };
        let strikes = self.fight && attack >= 400 && !WALLS.contains(&code);
        self.bodies.push(Body { code, at: None, attack, ready: strikes, up: true, open: strikes || code == DES_FROG, dumb: false });
    }

    fn falls(&mut self, i: usize) -> Body {
        let b = self.bodies.remove(i);
        if b.code != 0 {
            self.grave.push(b.code);
        }
        b
    }

    /// Our bodies by what is lost with them, one of each name.
    fn cheapest(&self, most: usize) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.bodies.len()).collect();
        order.sort_by_key(|i| price(self.bodies[*i].code, self.bodies[*i].attack));
        let mut out: Vec<usize> = Vec::new();
        for i in order {
            if out.iter().all(|j| self.bodies[*j].code != self.bodies[i].code) {
                out.push(i);
            }
        }
        out.truncate(most);
        out
    }

    /// What these cards are worth where they lie.
    fn lying(&self, grave: &[u32]) -> i32 {
        let fuel = grave.iter().filter(|k| frog(**k)).count() as i32;
        let mut sum = 0;
        if !self.valley {
            let ronins = count(grave, RONINTOADIN) as i32;
            sum += ronins.min((fuel - 1).max(0)).min(2) * 330 + if ronins > 0 { 120 } else { 0 } + fuel.min(5) * 60;
            if grave.contains(&TREEBORN_FROG) {
                sum += if self.backs == 0 { 380 } else { 140 };
            }
        }
        if self.hand.contains(&DES_FROG) || self.deck.contains(&DES_FROG) {
            sum += count(grave, TADPOLE).min(2) as i32 * 260;
        }
        sum
    }

    /// What one more of these is worth there.
    fn lies(&self, code: u32) -> i32 {
        let mut more = self.grave.clone();
        more.push(code);
        self.lying(&more) - self.lying(&self.grave)
    }

    /// What a card is worth in the hand.
    fn keep(&self, ctx: &Ctx, code: u32) -> i32 {
        match code {
            DES_CROAKING => 600 + 200 * self.names().min(3) as i32,
            SUBSTITOAD => 800,
            SWAP_FROG => 480,
            DUPE_FROG => 450,
            DES_FROG => 250 + 220 * count(&self.grave, TADPOLE).min(2) as i32,
            RONINTOADIN => 330,
            TREEBORN_FROG => 120,
            TADPOLE => 60,
            POISON_DRAW_FROG => 130,
            UNIFROG => if self.wet { 600 } else { 280 },
            SUBMARINE_FROG => if self.wet { 800 } else { 400 },
            BEELZE_FROG => 300,
            FLIP_FLOP_FROG => 350,
            SALVAGE => 450,
            MORAY_OF_GREED | ONE_FOR_ONE => 500,
            FOOLISH_BURIAL => 420,
            MASS_DRIVER => 300,
            _ if ctx.data(code).is_monster() => if ctx.data(code).level > 4 { 900 } else { 650 },
            _ => 600,
        }
    }

    /// The attack this turn: what falls, and the damage.
    fn battles(&self) -> (i32, i32) {
        if !self.fight {
            return (0, 0);
        }
        let mut gain = 0;
        let mut damage = 0;
        let mut ours: Vec<i32> = Vec::new();
        for b in self.bodies.iter().filter(|b| b.ready && b.up && b.attack >= 400) {
            if b.code == UNIFROG && !b.dumb {
                // Straight at the player, and at a Set card where another Frog looks on.
                damage += b.attack;
                if self.bodies.iter().any(|o| o.up && o.code != UNIFROG && frog(o.code)) {
                    gain += self.back.iter().copied().max().unwrap_or(0) / 2;
                }
            } else {
                ours.push(b.attack);
            }
        }
        ours.sort_unstable();
        let mut walls: Vec<&Wall> = self.walls.iter().collect();
        walls.sort_by_key(|w| -w.worth);
        let mut left = walls.len();
        for w in walls {
            if let Some(i) = ours.iter().position(|a| *a > w.stat) {
                let a = ours.remove(i);
                gain += w.worth;
                left -= 1;
                if w.open {
                    damage += a - w.stat;
                }
            }
        }
        if left == 0 {
            damage += ours.iter().sum::<i32>();
        }
        (gain, damage)
    }

    /// How many bodies Mass Driver can throw, those Ronintoadin brings among them.
    fn throws(&self) -> i32 {
        let mut lying = self.grave.iter().filter(|k| frog(**k)).count();
        let mut raised = self.grave.contains(&RONINTOADIN);
        for b in &self.bodies {
            lying += frog(b.code) as usize;
            raised |= b.code == RONINTOADIN;
        }
        (self.bodies.len() + if raised && !self.valley { lying.saturating_sub(1) } else { 0 }) as i32
    }

    /// What the end of the turn is worth.
    fn worth(&self, ctx: &Ctx) -> i32 {
        let (gain, damage) = self.battles();
        if damage >= self.lp || self.driver && damage + 400 * self.throws() >= self.lp {
            return WINS + self.won;
        }
        let best = self.walls.iter().map(|w| w.attack).max().unwrap_or(0).max(1700);
        let mut sum = self.won + gain + damage * 6 / 10 + self.lying(&self.grave);
        let dupes = self.bodies.iter().filter(|b| b.up && !b.dumb && b.code == DUPE_FROG).count();
        // Two of them forbid every attack, one takes it.
        sum += match dupes {
            0 => 0,
            1 => 250,
            _ => 850,
        };
        let mut shield = dupes > 1;
        for b in &self.bodies {
            sum += if b.up && b.attack > best {
                shield = true;
                400 + (b.attack - 1500).max(0) * 3 / 5
            } else if b.open && dupes < 2 {
                // Small and in Attack Position, it only lets the damage through.
                100 - (best - b.attack).max(0) / 6
            } else {
                shield = true;
                if matches!(b.code, DUPE_FROG | RONINTOADIN | SUBSTITOAD) { 280 } else { 130 }
            };
        }
        if shield {
            sum += 300;
        }
        // A Monarch waits for his Tribute.
        if self.monarchs > 0 && self.summon && !self.bodies.is_empty() {
            sum += 1300;
        }
        let mut seen: Vec<u32> = Vec::new();
        for k in &self.hand {
            let worth = self.keep(ctx, *k);
            sum += if seen.contains(k) { worth * 7 / 10 } else { worth };
            seen.push(*k);
        }
        sum
    }

    /// What a line is on its way to.
    fn unfinished(&self) -> i32 {
        let mut sum = 0;
        if self.hand.contains(&DES_CROAKING) && self.walls.len() + self.back.len() > 0 {
            sum += 450 * self.names().min(3) as i32;
        }
        if self.hand.contains(&DES_FROG) {
            sum += 250 * count(&self.grave, TADPOLE).min(3) as i32;
        }
        if self.driver || self.hand.contains(&MASS_DRIVER) {
            sum += 100 * self.bodies.len() as i32;
        }
        sum
    }

    /// A Swap Frog has come: what he sends.
    fn sends(&self, most: usize) -> Vec<(Send, Scene)> {
        let mut out: Vec<(Send, Scene)> = Vec::new();
        let mut from_deck: Vec<u32> = SMALL.into_iter().filter(|k| self.deck.contains(k)).collect();
        from_deck.sort_by_key(|k| -self.lies(*k));
        for k in from_deck.into_iter().take(most) {
            let mut n = self.clone();
            drop_one(&mut n.deck, k);
            n.grave.push(k);
            out.push((Send::Deck(k), n));
        }
        if let Some(i) = self.bodies.iter().position(|b| b.up && b.code == DUPE_FROG) {
            let mut n = self.clone();
            n.falls(i);
            for get in [SWAP_FROG, DES_FROG, RONINTOADIN] {
                if n.deck.contains(&get) {
                    let mut m = n.clone();
                    drop_one(&mut m.deck, get);
                    m.hand.push(get);
                    out.push((Send::Dupe(get), m));
                }
            }
        }
        if let Some(i) = self.bodies.iter().position(|b| b.up && b.code == POISON_DRAW_FROG) {
            let mut n = self.clone();
            n.falls(i);
            n.won += 420;
            out.push((Send::Poison, n));
        }
        if out.is_empty() {
            out.push((Send::Nothing, self.clone()));
        }
        out
    }

    /// The steps that can follow.
    fn moves(&self, ctx: &Ctx) -> Vec<(Step, Scene)> {
        let mut out: Vec<(Step, Scene)> = Vec::new();
        let has = |k: u32| self.hand.contains(&k);
        if has(DES_CROAKING) && self.names() >= 3 && self.walls.len() + self.back.len() > 0 {
            let mut n = self.clone();
            drop_one(&mut n.hand, DES_CROAKING);
            n.won += n.walls.iter().map(|w| w.worth).sum::<i32>() + n.back.iter().sum::<i32>();
            n.walls.clear();
            n.back.clear();
            out.push((Step::Croak, n));
        }
        if has(SWAP_FROG) && self.room() > 0 {
            let mut left = self.hand.clone();
            drop_one(&mut left, SWAP_FROG);
            let mut costs = distinct(left.into_iter().filter(|k| watery(ctx, *k)));
            costs.sort_by_key(|k| self.keep(ctx, *k) - self.lies(*k));
            for cost in costs.into_iter().take(3) {
                let mut n = self.clone();
                drop_one(&mut n.hand, SWAP_FROG);
                drop_one(&mut n.hand, cost);
                n.grave.push(cost);
                n.comes(ctx, SWAP_FROG);
                out.extend(n.sends(3).into_iter().map(|(send, s)| (Step::Swap { cost, send }, s)));
            }
        }
        if self.summon || self.further {
            for code in distinct(self.hand.iter().copied()) {
                let free = self.further && code != SWAP_FROG;
                if !frog(code) || !self.summon && !free {
                    continue;
                }
                let mut n = self.clone();
                if free {
                    n.further = false;
                } else {
                    n.summon = false;
                }
                drop_one(&mut n.hand, code);
                if code == DES_FROG {
                    for i in self.cheapest(3) {
                        let mut m = n.clone();
                        let gone = m.falls(i).at;
                        m.comes(ctx, DES_FROG);
                        for _ in 0..count(&m.grave, TADPOLE).min(m.room()) {
                            if drop_one(&mut m.deck, DES_FROG) || drop_one(&mut m.hand, DES_FROG) {
                                m.comes(ctx, DES_FROG);
                            }
                        }
                        out.push((Step::Summon { code, gone, send: Send::Nothing }, m));
                    }
                } else if self.room() > 0 {
                    n.comes(ctx, code);
                    // Summoned by hand it stands in Attack Position.
                    if let Some(b) = n.bodies.last_mut() {
                        b.open = true;
                        b.ready = self.fight;
                    }
                    if code == SWAP_FROG {
                        out.extend(n.sends(3).into_iter().map(|(send, s)| (Step::Summon { code, gone: None, send }, s)));
                    } else {
                        out.push((Step::Summon { code, gone: None, send: Send::Nothing }, n));
                    }
                }
            }
        }
        if has(SOUL_EXCHANGE) && has(DES_FROG) && self.summon && self.room() > 0 {
            if let Some(i) = (0..self.walls.len()).filter(|i| self.walls[*i].aimed).max_by_key(|i| self.walls[*i].worth) {
                let mut n = self.clone();
                drop_one(&mut n.hand, SOUL_EXCHANGE);
                drop_one(&mut n.hand, DES_FROG);
                let taken = n.walls.remove(i);
                n.won += taken.worth;
                n.summon = false;
                // No Battle Phase in the turn it is played.
                n.fight = false;
                n.comes(ctx, DES_FROG);
                for _ in 0..count(&n.grave, TADPOLE).min(n.room()) {
                    if drop_one(&mut n.deck, DES_FROG) || drop_one(&mut n.hand, DES_FROG) {
                        n.comes(ctx, DES_FROG);
                    }
                }
                out.push((Step::Exchange(taken.at), n));
            }
        }
        if self.summon && self.room() > 0 {
            for code in distinct(self.hand.iter().copied().filter(|k| WALLS.contains(k) || *k == FLIP_FLOP_FROG)) {
                let mut n = self.clone();
                n.summon = false;
                drop_one(&mut n.hand, code);
                n.bodies.push(Body { code, at: None, attack: ctx.data(code).attack, ready: false, up: false, open: false, dumb: false });
                out.push((Step::Set(code), n));
            }
        }
        if !self.spent && self.bodies.iter().any(|b| b.up && !b.dumb && b.code == SWAP_FROG) {
            for i in self.cheapest(5) {
                if !matches!(self.bodies[i].code, SWAP_FROG | TREEBORN_FROG | FLIP_FLOP_FROG | PENGUIN_SOLDIER) {
                    continue;
                }
                let mut n = self.clone();
                let b = n.bodies.remove(i);
                n.hand.push(b.code);
                n.further = true;
                n.spent = true;
                out.push((Step::Back(b.at), n));
            }
        }
        if !self.valley && self.room() > 0 && self.grave.contains(&RONINTOADIN) {
            for cost in self.fuel().into_iter().take(2) {
                let mut n = self.clone();
                drop_one(&mut n.grave, RONINTOADIN);
                drop_one(&mut n.grave, cost);
                n.comes(ctx, RONINTOADIN);
                out.push((Step::Raise(cost), n));
            }
        }
        if let Some(toad) = self.bodies.iter().position(|b| b.up && !b.dumb && b.code == SUBSTITOAD) {
            for i in self.cheapest(3) {
                for up in [SWAP_FROG, RONINTOADIN, DUPE_FROG, DES_FROG] {
                    if i == toad || !self.deck.contains(&up) {
                        continue;
                    }
                    let mut n = self.clone();
                    let gone = n.falls(i).at;
                    drop_one(&mut n.deck, up);
                    n.comes(ctx, up);
                    if up == SWAP_FROG {
                        out.extend(n.sends(2).into_iter().map(|(send, s)| (Step::Toad { gone, up, send }, s)));
                    } else {
                        out.push((Step::Toad { gone, up, send: Send::Nothing }, n));
                    }
                }
            }
        }
        if has(FOOLISH_BURIAL) {
            for k in [RONINTOADIN, TADPOLE, TREEBORN_FROG] {
                if self.deck.contains(&k) {
                    let mut n = self.clone();
                    drop_one(&mut n.hand, FOOLISH_BURIAL);
                    drop_one(&mut n.deck, k);
                    n.grave.push(k);
                    out.push((Step::Bury(k), n));
                }
            }
        }
        if has(ONE_FOR_ONE) && self.room() > 0 {
            let mut costs = distinct(self.hand.iter().copied().filter(|k| ctx.data(*k).is_monster()));
            costs.sort_by_key(|k| self.keep(ctx, *k) - self.lies(*k));
            for cost in costs.into_iter().take(2) {
                let mut n = self.clone();
                drop_one(&mut n.hand, ONE_FOR_ONE);
                drop_one(&mut n.hand, cost);
                n.grave.push(cost);
                if drop_one(&mut n.deck, SUBSTITOAD) || drop_one(&mut n.hand, SUBSTITOAD) {
                    n.comes(ctx, SUBSTITOAD);
                    out.push((Step::One { cost, up: SUBSTITOAD }, n));
                }
            }
        }
        if has(SALVAGE) && !self.valley {
            let mut got: Vec<u32> = self.grave.iter().copied().filter(|k| watery(ctx, *k) && ctx.data(*k).attack <= 1500).collect();
            got.sort_by_key(|k| -self.keep(ctx, *k));
            // Two different ones serve the turn better.
            if let Some(other) = got.iter().skip(1).copied().find(|k| *k != got[0]).or(got.get(1).copied()) {
                let mut n = self.clone();
                drop_one(&mut n.hand, SALVAGE);
                for k in [got[0], other] {
                    drop_one(&mut n.grave, k);
                    n.hand.push(k);
                }
                out.push((Step::Salvage(got[0], other), n));
            }
        }
        if has(MORAY_OF_GREED) {
            let mut paid: Vec<u32> = self.hand.iter().copied().filter(|k| watery(ctx, *k)).collect();
            paid.sort_by_key(|k| self.keep(ctx, *k));
            if paid.len() >= 2 {
                let mut n = self.clone();
                for k in [MORAY_OF_GREED, paid[0], paid[1]] {
                    drop_one(&mut n.hand, k);
                }
                n.deck.extend([paid[0], paid[1]]);
                // Cards before decisions.
                n.won += 1450;
                out.push((Step::Moray(paid[0], paid[1]), n));
            }
        }
        if has(MASS_DRIVER) && !self.driver {
            let mut n = self.clone();
            drop_one(&mut n.hand, MASS_DRIVER);
            n.driver = true;
            n.backs += 1;
            out.push((Step::Driver, n));
        }
        out
    }

    /// The Frogs that can be banished for Ronintoadin, the least first.
    fn fuel(&self) -> Vec<u32> {
        let mut left = self.grave.clone();
        drop_one(&mut left, RONINTOADIN);
        let mut fuel = distinct(left.into_iter().filter(|k| frog(*k)));
        fuel.sort_by_key(|k| match *k {
            POISON_DRAW_FROG | UNIFROG | FLIP_FLOP_FROG => 0,
            SWAP_FROG | SUBMARINE_FROG | BEELZE_FROG => 1,
            DUPE_FROG | DES_FROG => 2,
            RONINTOADIN | SUBSTITOAD => 3,
            _ => 4,
        });
        fuel
    }
}

/// The first step of the best line, and whether the line clears their field.
fn plan(ctx: &Ctx, start: &Scene, playable: impl Fn(&Step) -> bool) -> Option<(Step, bool)> {
    let now = start.worth(ctx);
    let mut firsts: Vec<Step> = Vec::new();
    let mut lines: Vec<(i32, usize, Scene)> = Vec::new();
    for (step, scene) in start.moves(ctx) {
        if playable(&step) {
            firsts.push(step);
            lines.push((scene.worth(ctx), firsts.len() - 1, scene));
        }
    }
    let mut best: Option<(i32, usize, bool)> = None;
    for _ in 0..STEPS {
        for (worth, first, s) in &lines {
            if *worth > now + 60 && best.map_or(true, |b| *worth > b.0) {
                best = Some((*worth, *first, s.walls.is_empty()));
            }
        }
        if lines.is_empty() || best.is_some_and(|b| b.0 >= WINS) {
            break;
        }
        lines.sort_by_key(|(worth, _, s)| -(worth + s.unfinished()));
        lines.dedup_by(|a, b| a.0 == b.0 && a.2 == b.2);
        lines.truncate(LINES);
        lines = lines.iter().flat_map(|(_, first, s)| s.moves(ctx).into_iter().map(|(_, n)| (n.worth(ctx), *first, n)).collect::<Vec<_>>()).collect();
    }
    best.map(|(_, first, open)| (firsts[first].clone(), open))
}

impl Pilot {
    fn scene(&self, t: &Turn) -> Scene {
        let ctx = t.ctx;
        let fight = ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.attack_locks().is_empty();
        let of = |cards: Vec<&CardView>| -> Vec<u32> { cards.into_iter().filter_map(|c| c.code).map(|k| ctx.canonical(k)).collect() };
        let missing = self.missing.borrow();
        let seen = |code: u32| {
            [Location::Hand, Location::MonsterZone, Location::Graveyard, Location::Banished].iter().map(|at| ctx.count_in(ctx.me, *at, code)).sum::<usize>()
        };
        // The Deck is not shown: what we have not seen all of is taken to be there.
        let mut deck: Vec<u32> = Vec::new();
        for (k, n) in [(SUBSTITOAD, 3), (SWAP_FROG, 3), (DUPE_FROG, 3), (DES_FROG, 3), (RONINTOADIN, 2), (TREEBORN_FROG, 2), (TADPOLE, 2), (POISON_DRAW_FROG, 1), (UNIFROG, 2), (FLIP_FLOP_FROG, 1), (SUBMARINE_FROG, 2)] {
            if !missing.contains(&k) {
                deck.extend(std::iter::repeat(k).take(usize::saturating_sub(n, seen(k))));
            }
        }
        let spent = self.taken.get() == Some(ctx.obs.turn as u32);
        let hand = of(ctx.hand());
        Scene {
            fight,
            valley: ctx.valley(),
            wet: ctx.face_up_on_field(ctx.me, WETLANDS),
            summon: !ctx.obs.summon_used,
            further: spent && (!ctx.obs.summon_used || t.has(ChoiceKind::NormalSummon)),
            spent,
            driver: t.activate_from(MASS_DRIVER, Location::SpellTrapZone).is_some(),
            backs: ctx.spell_traps(ctx.me).len(),
            monarchs: hand.iter().filter(|k| ctx.data(**k).is_monster() && ctx.data(**k).tributes() == 1 && !frog(**k)).count(),
            bodies: ctx
                .monsters(ctx.me)
                .into_iter()
                .map(|c| Body { code: c.code.map_or(0, |k| ctx.canonical(k)), at: Some(c.at), attack: c.attack, ready: fight && c.position.face_up && c.position.attack && ctx.can_attack(c), up: c.position.face_up, open: c.position.attack, dumb: c.negated })
                .collect(),
            hand,
            grave: of(ctx.graveyard(ctx.me)).into_iter().filter(|k| ctx.data(*k).is_monster()).collect(),
            deck,
            walls: ctx
                .monsters(ctx.opp)
                .into_iter()
                .map(|c| {
                    let met = ctx.attack_meets(None, c);
                    let known = c.position.face_up || c.known();
                    Wall { at: c.at, aimed: ctx.reaches(c, SOUL_EXCHANGE, true, false), stat: if met.survives { 9999 } else if known { met.stat } else { 1300 }, attack: if known { c.attack } else { 1400 }, open: known && !met.defending, worth: ctx.threat(c).min(3500) }
                })
                .collect(),
            back: ctx.spell_traps(ctx.opp).into_iter().map(|c| ctx.threat(c).min(1600)).collect(),
            lp: ctx.opp_lp(),
            won: 0,
        }
    }

    /// The answer that plays this step, where it is offered.
    fn index(&self, t: &Turn, step: &Step) -> Option<usize> {
        let fresh = |i: &usize| t.fresh(*i);
        match step {
            Step::Croak => t.activate(DES_CROAKING).filter(fresh),
            Step::Swap { .. } => t.find(ChoiceKind::SpecialSummon, Some(SWAP_FROG), Some(Location::Hand)),
            Step::Summon { code, .. } => t.find(ChoiceKind::NormalSummon, Some(*code), Some(Location::Hand)),
            Step::Set(code) => t.find(ChoiceKind::SetMonster, Some(*code), Some(Location::Hand)),
            Step::Exchange(_) => t.activate(SOUL_EXCHANGE).filter(fresh),
            Step::Back(_) => t.activate_from(SWAP_FROG, Location::MonsterZone).filter(fresh),
            // Each of these uses up a card, so none can go on for ever.
            Step::Raise(_) => t.activate_from(RONINTOADIN, Location::Graveyard),
            Step::Toad { .. } => t.activate_from(SUBSTITOAD, Location::MonsterZone),
            Step::Throw => t.activate_from(MASS_DRIVER, Location::SpellTrapZone),
            Step::Bury(_) => t.activate(FOOLISH_BURIAL).filter(fresh),
            Step::One { .. } => t.activate(ONE_FOR_ONE).filter(fresh),
            Step::Salvage(..) => t.activate(SALVAGE).filter(fresh),
            Step::Moray(..) => t.activate(MORAY_OF_GREED).filter(fresh),
            Step::Driver => t.activate_from(MASS_DRIVER, Location::Hand).filter(fresh),
        }
    }

    /// The step to play now, thought through once for each position.
    fn next(&self, t: &Turn) -> Option<Step> {
        let ctx = t.ctx;
        let scene = self.scene(t);
        if let Some((known, step, _)) = self.thought.borrow().as_ref() {
            if *known == scene {
                return step.clone().filter(|s| self.index(t, s).is_some());
            }
        }
        let found = if scene.driver && 400 * scene.throws() >= scene.lp {
            // Mass Driver wins now: throw who stands there, raise whom that brings.
            let step = if scene.bodies.is_empty() { scene.fuel().first().map(|k| Step::Raise(*k)) } else { Some(Step::Throw) };
            step.map(|s| (s, true))
        } else {
            plan(&ctx, &scene, |s| self.index(t, s).is_some())
        };
        let open = found.as_ref().is_some_and(|f| f.1);
        let step = found.map(|f| f.0);
        *self.thought.borrow_mut() = Some((scene, step.clone(), open));
        step
    }

    fn play(&mut self, t: &mut Turn, step: Step) -> Option<usize> {
        let i = self.index(t, &step)?;
        match step {
            Step::Back(_) => self.taken.set(Some(t.ctx.obs.turn as u32)),
            Step::Moray(..) => self.missing.borrow_mut().clear(),
            Step::Exchange(at) => {
                self.lent.set(Some((t.ctx.obs.turn as u32, at)));
                self.order = Some(step);
                return t.pick_targeting(i, vec![at]);
            }
            _ => {}
        }
        self.order = Some(step);
        t.pick(i)
    }

    /// Some Frog of ours has been seen: this is a deck that plans with them.
    fn marsh(&self, ctx: &Ctx) -> bool {
        [Location::Hand, Location::MonsterZone, Location::Graveyard].iter().any(|at| FROGS.iter().any(|k| ctx.count_in(ctx.me, *at, *k) > 0))
    }

    /// A Swap Frog or Foolish Burial without a plan sends what works from there.
    fn sent(&self, ctx: &Ctx, code: u32) -> f64 {
        let lie = ctx.count_in(ctx.me, Location::Graveyard, code);
        match code {
            RONINTOADIN if lie == 0 => 3000.0,
            TADPOLE if lie < 2 => 2800.0,
            TREEBORN_FROG if lie == 0 && !ctx.face_up_on_field(ctx.me, TREEBORN_FROG) => 2600.0,
            POISON_DRAW_FROG | UNIFROG | FLIP_FLOP_FROG => 1000.0,
            SWAP_FROG | SUBMARINE_FROG => 700.0,
            _ => 300.0,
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
        let Some(code) = card_of(t, c) else { return false };
        let ours = match c.kind {
            ChoiceKind::SpecialSummon => code == SWAP_FROG && c.at().is_some_and(|a| a.location == Location::Hand),
            ChoiceKind::Activate => match code {
                SWAP_FROG | SUBSTITOAD | RONINTOADIN | DES_CROAKING | ONE_FOR_ONE | MORAY_OF_GREED | MASS_DRIVER => true,
                SALVAGE | FOOLISH_BURIAL => self.marsh(&t.ctx),
                _ => false,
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
        let twice = ctx.count_in(ctx.me, Location::Hand, code) >= 2;
        Some(match code {
            TADPOLE => 100,
            TREEBORN_FROG => 200,
            POISON_DRAW_FROG => 400,
            RONINTOADIN => 500,
            REFLECT_SLIME => 600,
            REVIVAL_JAM => if twice { 600 } else { 1000 },
            DES_FROG => if twice { 700 } else { 1200 },
            BEELZE_FROG => 900,
            UNIFROG | FLIP_FLOP_FROG => 1000,
            DUPE_FROG => 1300,
            SWAP_FROG => 1600,
            SUBMARINE_FROG => 1700,
            SUBSTITOAD => 2200,
            DES_CROAKING => 2500,
            MORAY_OF_GREED => 1800,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !idle(t) {
            return None;
        }
        self.order = None;
        if let Some((_, at)) = self.lent.take().filter(|x| x.0 == ctx.obs.turn as u32) {
            if let Some(i) = t.find(ChoiceKind::NormalSummon, Some(DES_FROG), Some(Location::Hand)) {
                self.order = Some(Step::Summon { code: DES_FROG, gone: Some(at), send: Send::Nothing });
                return t.pick(i);
            }
        }
        // The Field Spell first: all that follows is counted with it.
        for field in [UMIIRUKA, WETLANDS] {
            if !ctx.face_up_on_field(ctx.me, field) {
                if let Some(i) = t.activate_from(field, Location::Hand) {
                    return t.pick(i);
                }
            }
        }
        if !ctx.in_hand(WETLANDS) && !ctx.face_up_on_field(ctx.me, WETLANDS) {
            if let Some(i) = t.activate(TERRAFORMING) {
                return t.pick(i);
            }
        }
        // Turned by hand, they send home or destroy before the attack.
        let theirs = ctx.monsters(ctx.opp).len();
        for (code, wanted) in [(PENGUIN_SOLDIER, theirs), (FLIP_FLOP_FROG, theirs), (SNOWMAN_EATER, faces(&ctx, ctx.opp).len())] {
            let down = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && card_of(t, c) == Some(code) && t.view(c).is_some_and(|v| !v.position.face_up));
            if let (Some(i), true) = (down, wanted > 0) {
                return t.pick(i);
            }
        }
        let step = if self.found.take() { self.thought.borrow().as_ref().and_then(|x| x.1.clone()) } else { self.next(t) };
        if let Some(step) = step {
            if let Some(i) = self.play(t, step) {
                return Some(i);
            }
        }
        if let (Some(i), Some(c)) = (t.activate(SUPERVISE), faces(&ctx, ctx.me).into_iter().find(|c| ctx.is(c, REFLECT_SLIME))) {
            return t.pick_targeting(i, vec![c.at]);
        }
        if to_fight(&ctx) && theirs > 0 {
            let least = ctx.monsters(ctx.opp).into_iter().map(|c| ctx.battle_stat(c)).min().unwrap_or(0);
            if let Some(i) = t.activate_from(MERMAID_ARCHER, Location::MonsterZone) {
                let used = faces(&ctx, ctx.me).into_iter().filter(|c| !ctx.is(c, MERMAID_ARCHER) && ctx.view_data(c).level <= 3 && (!c.position.attack || c.attack <= least)).min_by_key(|c| c.attack);
                if let Some(c) = used {
                    return t.pick_targeting(i, vec![c.at]);
                }
            }
            if let Some(i) = t.activate(HYDRO_PRESSURE_CANNON) {
                let bearer = faces(&ctx, ctx.me).into_iter().filter(|c| ctx.can_attack(c) && c.position.attack && c.attack > least && c.level <= 3 && !ctx.is(c, UNIFROG)).max_by_key(|c| c.attack);
                if let Some(c) = bearer {
                    return t.pick_targeting(i, vec![c.at]);
                }
            }
        }
        None
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match card_of(t, c)? {
            // Never for the Jam that is about to return.
            AQUA_SPIRIT => Some(ctx.graveyard(ctx.me).iter().any(|c| c.code.is_some_and(|k| watery(&ctx, k) && ctx.canonical(k) != REVIVAL_JAM))),
            _ => None,
        }
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let up = c.kind == ChoiceKind::NormalSummon;
        let theirs = ctx.monsters(ctx.opp);
        let shown = faces(&ctx, ctx.opp).len();
        let empty = ctx.monsters(ctx.me).is_empty();
        let more = if ctx.face_up_on_field(ctx.me, UMIIRUKA) { 500 } else { 0 };
        let beats = |a: i32| theirs.iter().any(|c| ctx.battle_stat(c) < a);
        Some(match code {
            // The plan says when a Frog is Summoned; without one they are Set.
            _ if frog(code) && up && code != BEELZE_FROG || code == DES_FROG => None,
            DUPE_FROG => Some(if empty { 1900.0 } else { 1300.0 }),
            SUBSTITOAD => Some(if empty { 1800.0 } else { 1000.0 }),
            RONINTOADIN => empty.then_some(1700.0),
            FLIP_FLOP_FROG => Some(if theirs.is_empty() { 1200.0 } else { 1850.0 }),
            TREEBORN_FROG | POISON_DRAW_FROG => empty.then_some(900.0),
            TADPOLE if !up => empty.then_some(1000.0),
            TADPOLE | SWAP_FROG | UNIFROG | SUBMARINE_FROG => None,
            ABYSS_SOLDIER if up => Some(2300.0),
            // She holds only where they cannot walk over her.
            BARRIER_STATUE => up.then_some(if ctx.opp_best_attack() < 1000 + more { 2100.0 } else { 900.0 }),
            REVIVAL_JAM if up => Some(if theirs.is_empty() || beats(1500 + more) { 1900.0 } else { 1000.0 }),
            REVIVAL_JAM => Some(if empty { 1500.0 } else { 1100.0 }),
            REFLECT_SLIME if up => Some(if ctx.in_hand(SUPERVISE) { 2000.0 } else { 600.0 }),
            SNOWMAN_EATER | PENGUIN_SOLDIER | YOMI_SHIP if up => None,
            SNOWMAN_EATER => Some(if shown > 0 { 2250.0 } else { 1750.0 }),
            PENGUIN_SOLDIER => Some(if theirs.is_empty() { 1700.0 } else { 2200.0 }),
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        if !frog(code) {
            return None;
        }
        let up = |attack: bool| Some(Position { face_up: true, attack });
        let theirs = ctx.monsters(ctx.opp);
        let fight = to_fight(&ctx);
        if code == DES_FROG {
            return up(fight || ctx.opp_best_attack() < 1900);
        }
        if WALLS.contains(&code) {
            return up(false);
        }
        let open = theirs.is_empty() || self.order.is_some() && self.thought.borrow().as_ref().is_some_and(|x| x.2);
        let attack = ctx.data(code).attack + if ctx.face_up_on_field(ctx.me, WETLANDS) && ctx.data(code).level <= 2 { 1200 } else { 0 };
        up(fight && (open || code == UNIFROG || theirs.iter().any(|c| ctx.battle_stat(c) < attack)))
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let code = card.code.map(|k| t.ctx.canonical(k)).unwrap_or(0);
        card.position.attack || !WALLS.contains(&code)
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Unifrog goes past their monsters.
        if ctx.monsters(ctx.opp).is_empty() {
            return None;
        }
        let past = t.find_where(|c| c.kind == ChoiceKind::Attack && c.card.is_some_and(|m| m.value == 1) && card_of(t, c) == Some(UNIFROG))?;
        t.pick_targeting(past, Vec::new())
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // The opponent takes the difference, and Supervise raises him again.
        let slime = ctx.is(attacker, REFLECT_SLIME) && ctx.face_up_on_field(ctx.me, SUPERVISE) && !attacker.negated;
        (slime && target.position.face_up && target.position.attack && target.attack > attacker.attack).then_some(Outcome::Trade)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(index);
        let lost = ctx.incoming_attack().and_then(|(a, b)| b.map(|b| (a, b))).filter(|(a, b)| {
            let stat = if b.position.attack { b.attack } else { b.defense };
            a.attack > stat || a.attack == stat && b.position.attack
        });
        Some(match card_of(t, c)? {
            FROGGY_FORCEFIELD => Response::new(78.0),
            JAM_DEFENDER => {
                let jam = faces(&ctx, ctx.me).into_iter().find(|c| ctx.is(c, REVIVAL_JAM));
                match (jam, lost) {
                    (Some(jam), Some((_, b))) if b.at != jam.at => Response::targeting(60.0, vec![jam.at]),
                    (Some(_), _) if !ctx.my_turn() && c.at().and_then(|a| ctx.card(a)).is_some_and(|v| !v.position.face_up) => Response::new(20.0),
                    _ => Response::no(),
                }
            }
            REVIVAL_JAM => if ctx.my_lp() > 2000 { Response::new(30.0) } else { Response::no() },
            AQUA_CHORUS => {
                let same = faces(&ctx, ctx.me).iter().filter(|c| c.code.is_some_and(|k| NAMED.contains(&ctx.canonical(k)))).count();
                if same >= 2 && ctx.incoming_attack().is_some() { Response::new(40.0) } else { Response::no() }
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
        if mine && from == Location::Deck {
            let fits: &[u32] = match asker(t) {
                Some(SWAP_FROG) => &SMALL,
                Some(SUBSTITOAD) => &FROGS,
                _ => &[],
            };
            let shown: Vec<u32> = t.decision.choices.iter().filter_map(|c| card_of(t, c)).collect();
            let mut missing = self.missing.borrow_mut();
            for k in fits {
                if !shown.contains(k) && !missing.contains(k) {
                    missing.push(*k);
                }
            }
        }
        let yes = |hit: bool, rest: f64| Some(if hit { 9000.0 } else { rest });
        let cheap = || -(code.and_then(|k| self.value(&ctx, k)).unwrap_or(1500) as f64);
        if !mine {
            return matches!(hint, Hint::Release | Hint::Tribute).then_some(8000.0);
        }
        match (&self.order, hint) {
            (Some(Step::Swap { cost, .. }), Hint::Discard) if from == Location::Hand => yes(code == Some(*cost), cheap()),
            (order, Hint::ToGraveyard) if asker(t) == Some(SWAP_FROG) => {
                let send = match order {
                    Some(Step::Swap { send, .. } | Step::Summon { send, .. } | Step::Toad { send, .. }) => *send,
                    _ => Send::Nothing,
                };
                Some(match (send, from) {
                    (Send::Deck(k), Location::Deck) if code == Some(k) => 9000.0,
                    (Send::Dupe(_), Location::MonsterZone) if code == Some(DUPE_FROG) => 9000.0,
                    (Send::Poison, Location::MonsterZone) if code == Some(POISON_DRAW_FROG) => 9000.0,
                    (_, Location::Deck) => self.sent(&ctx, code?),
                    _ => -5000.0,
                })
            }
            (Some(Step::Bury(k)), Hint::ToGraveyard) if from == Location::Deck => yes(code == Some(*k), self.sent(&ctx, code?)),
            (Some(Step::One { cost, .. }), Hint::ToGraveyard | Hint::Discard) if from == Location::Hand => yes(code == Some(*cost), cheap()),
            (Some(Step::One { up, .. } | Step::Toad { up, .. }), Hint::SpecialSummon) => yes(code == Some(*up), ctx.data(code?).attack as f64),
            (Some(Step::Summon { gone: Some(at), .. } | Step::Toad { gone: Some(at), .. }), Hint::Release | Hint::Tribute) => yes(m.at == *at, -(price(code?, view?.attack) as f64)),
            (_, Hint::Release | Hint::Tribute) => Some(-(price(code?, view?.attack) as f64)),
            (Some(Step::Back(at)), Hint::ReturnToHand) => yes(Some(m.at) == *at, if code == Some(SWAP_FROG) { 1.0 } else { -(view?.attack as f64) }),
            (Some(Step::Raise(cost)), Hint::Banish) => yes(code == Some(*cost) && from == Location::Graveyard, if from == Location::Graveyard { cheap() } else { -20000.0 }),
            (Some(Step::Salvage(a, b)), Hint::AddToHand | Hint::Target) if from == Location::Graveyard => yes(code == Some(*a) || code == Some(*b), 0.0),
            (Some(Step::Moray(a, b)), Hint::ToDeck) if from == Location::Hand => yes(code == Some(*a) || code == Some(*b), cheap()),
            (order, Hint::AddToHand) if asker(t) == Some(DUPE_FROG) => {
                if let Some(Step::Swap { send: Send::Dupe(get), .. } | Step::Summon { send: Send::Dupe(get), .. } | Step::Toad { send: Send::Dupe(get), .. }) = order {
                    if code == Some(*get) {
                        return Some(9000.0);
                    }
                }
                let wet = ctx.face_up_on_field(ctx.me, WETLANDS);
                let worth = match code? {
                    SUBSTITOAD => 2500.0,
                    SUBMARINE_FROG => if wet { 2600.0 } else { 1500.0 },
                    DES_FROG if ctx.count_in(ctx.me, Location::Graveyard, TADPOLE) > 0 => 2200.0,
                    SWAP_FROG => 2000.0,
                    UNIFROG => if wet { 1700.0 } else { 800.0 },
                    _ => 500.0,
                };
                Some(worth - if ctx.in_hand(code?) { 900.0 } else { 0.0 } + if from == Location::Deck { 10.0 } else { 0.0 })
            }
            (_, Hint::SpecialSummon) if asker(t) == Some(DES_FROG) => Some(if from == Location::Deck { 100.0 } else { 50.0 }),
            (_, Hint::SpecialSummon) if asker(t) == Some(MOTHER_GRIZZLY) => Some(match code? {
                SUBMARINE_FROG if ctx.face_up_on_field(ctx.me, WETLANDS) => 3000.0,
                SWAP_FROG => 2000.0,
                REVIVAL_JAM => 1800.0,
                UNIFROG => 1700.0,
                BARRIER_STATUE => 1500.0,
                _ => 500.0,
            }),
            (_, Hint::Banish) if from == Location::Graveyard => Some(if code == Some(REVIVAL_JAM) { -3000.0 } else { cheap() }),
            _ => None,
        }
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        asker(t) == Some(DES_FROG)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        // Treeborn Frog comes back only to an empty back row.
        let waits = [Location::Graveyard, Location::MonsterZone].iter().any(|at| ctx.count_in(ctx.me, *at, TREEBORN_FROG) > 0);
        if waits {
            return Some(code == FROGGY_FORCEFIELD && ctx.face_up_on_field(ctx.me, DUPE_FROG));
        }
        ctx.data(code).is_trap().then_some(true)
    }
}
