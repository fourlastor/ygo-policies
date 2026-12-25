//! The Synchro pilot of small DARK and LIGHT monsters: one big Synchro Monster
//! on the second or third turn, helped along in the battle.
//!
//! Before a card is spent, [`Pilot::plan`] counts what the turn can bring
//! together: what stands there or lies Set, the Normal Summon and what it
//! calls (Junk Synchron), what comes for nothing (Cyber Dragon, D.D. Sprite,
//! D.D. Unicorn Knight, Plaguespreader Zombie), a revival, a monster of
//! theirs taken for a turn. Each Synchro Monster is weighed by what it does
//! on this field ([`worth`]) less what goes into it, and the first step of
//! the best line is played; every decision counts anew. Tuners without such a
//! line stay in the hand, and what replaces itself (Peten, Giant Germ,
//! Dandylion) lies Set. Chaos Goddess calls a DARK monster back for each
//! LIGHT one of the hand, Thunder Dragon first, and the cards that strengthen
//! a Synchro Monster ([`boosts`]) wait for the battle that they decide.
use ygo_policies::agent::{Outcome, Response, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::tactics::default_outcome;
use ygo_policies::{staples, Strategy};
use super::battle::before_battle;
use super::copies::{count, left, met};

const ANCIENT_FAIRY_DRAGON: u32 = 25862681;
const ARMORY_ARM: u32 = 29071332;
const AVENGING_KNIGHT: u32 = 69514125;
const BARRIER_WAVE: u32 = 96700602;
const BATTLE_TUNED: u32 = 5052212;
const BATTLE_WALTZ: u32 = 15629801;
const BLACK_ROSE: u32 = 73580471;
const BLACK_POTAN: u32 = 76218643;
const CARD_TROOPER: u32 = 85087012;
const CATASTOR: u32 = 26593852;
const CHAOS_GODDESS: u32 = 31385077;
const CHAOS_SORCERER: u32 = 9596126;
const COLOSSAL_FIGHTER: u32 = 23693634;
const COUNSELOR_LILY: u32 = 5519829;
const CREATURE_SWAP: u32 = 31036355;
const CYBER_DRAGON: u32 = 70095154;
const CYBORG_DOCTOR: u32 = 51020079;
const DANDYLION: u32 = 15341821;
const DARK_END_DRAGON: u32 = 88643579;
const DD_SPRITE: u32 = 16638212;
const DD_UNICORN_KNIGHT: u32 = 95291684;
const DECISIVE_ARMOR: u32 = 9888196;
const DETONATE: u32 = 89086566;
const DOPPELWARRIOR: u32 = 53855409;
const ECCENTRIC_BOY: u32 = 16825874;
const EMERGENCY_TELEPORT: u32 = 67723438;
const ESCAPE_FROM_DD: u32 = 31550470;
const FIELD_MARSHAL: u32 = 69461394;
const FLUTE: u32 = 20065322;
const GIANT_GERM: u32 = 95178994;
const HYPER_SYNCHRON: u32 = 40348946;
const JUNK_SYNCHRON: u32 = 63977008;
const KARMA_CUT: u32 = 71587526;
const KREBONS: u32 = 59575539;
const KURIBOH: u32 = 40640057;
const LIGHTNING_WARRIOR: u32 = 87259077;
const LIGHTWAVE_TUNING: u32 = 78845026;
const LIGHT_END_DRAGON: u32 = 25132288;
const LIGHT_GAZER: u32 = 19204398;
const LIMIT_REVERSE: u32 = 27551;
const MARSHMALLON: u32 = 31305911;
const MIND_CONTROL: u32 = 37520316;
const MIST_WURM: u32 = 27315304;
const MULTIPLY: u32 = 40703222;
const MYSTIC_TOMATO: u32 = 83011277;
const NECRO_GARDNA: u32 = 4906301;
const NOVA_SUMMONER: u32 = 48783998;
const PETEN: u32 = 52624755;
const PLAGUESPREADER: u32 = 33420078;
const RAIGEKI_BREAK: u32 = 4178474;
const RAI_OH: u32 = 71564252;
const REANIMATION_WAVE: u32 = 60312997;
const RED_DRAGON_ARCHFIEND: u32 = 70902743;
const SACRED_CRANE: u32 = 30914564;
const SHINING_ANGEL: u32 = 95956346;
const SPHERE_OF_CHAOS: u32 = 82693042;
const SPIRIT_REAPER: u32 = 23205979;
const STARDUST_PHANTOM: u32 = 80244114;
const STARDUST: u32 = 44508094;
const SYNCHRO_BOOST: u32 = 98143165;
const SYNCHRO_STRIKE: u32 = 30123142;
const THOUGHT_RULER: u32 = 70780151;
const THUNDER_DRAGON: u32 = 31786629;
const TOP_RUNNER: u32 = 53623827;
const TRISHULA: u32 = 52687916;
const VYLON_CUBE: u32 = 41431329;
const VYLON_EPSILON: u32 = 75779210;
const VYLON_PRISM: u32 = 74064212;
const VYLON_SIGMA: u32 = 48370501;

const WINGED_KURIBOH: u32 = 57116033;
const WYVERN: u32 = 25958491;

/// The highest number an attack of ours has to get past.
fn wall(ctx: &Ctx, but: &[Body]) -> i32 {
    ctx.monsters(ctx.opp).iter().filter(|c| !but.iter().any(|b| b.at == Some(c.at))).map(|c| ctx.battle_stat(c)).max().unwrap_or(0)
}

/// The cards of a player's pile that we know.
fn codes(ctx: &Ctx, player: u8, location: Location) -> Vec<u32> {
    ctx.pile(player, location).into_iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).collect()
}

/// Each code once.
fn distinct(mut codes: Vec<u32>) -> Vec<u32> {
    codes.sort_unstable();
    codes.dedup();
    codes
}

/// A monster that may be Synchro Material: where it lies (nowhere, if it is
/// still to come) and what we lose with it.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub at: Option<CardRef>,
    pub code: u32,
    pub level: u32,
    pub tuner: bool,
    pub cost: f64,
    /// Face-up, or still to come so.
    pub up: bool,
}

/// What brings a monster to the field this turn.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    /// Turns up one of ours that lies Set.
    Flip(CardRef),
    /// Special Summons itself from the hand to an empty field.
    Cyber,
    /// Mind Control on this monster of theirs.
    Borrow(CardRef),
    /// This card brings back that monster.
    Raise(u32, CardRef),
    Teleport,
    Plague,
    Summon(u32),
    /// Junk Synchron, and whom he calls.
    Junk(Option<u32>),
    /// The Flute of Summoning Kuriboh, and which of the two it calls.
    Flute(u32),
    /// Multiply: Kuriboh goes, and his Tokens fill the zones.
    Multiply,
    /// D.D. Sprite, for this monster of ours.
    Sprite(u32, Option<CardRef>),
    /// Lightwave Tuning on this one.
    Wave(u32, Option<CardRef>),
    /// D.D. Unicorn Knight, and whom he brings back.
    Knight(Option<u32>),
}

/// A Synchro Summon of this turn: the steps to it, the monster, its
/// materials, and what we gain, in ATK.
#[derive(Clone, Debug)]
pub struct Plan {
    pub steps: Vec<Step>,
    pub code: u32,
    pub of: Vec<Body>,
    pub gain: f64,
}

/// A turn as far as it is thought through: who stands there by then, the steps
/// taken, what they cost, and what is left in the hand and banished.
#[derive(Clone)]
struct Line {
    bodies: Vec<Body>,
    steps: Vec<Step>,
    price: f64,
    summoned: bool,
    hand: Vec<u32>,
    banished: Vec<u32>,
}

impl Line {
    /// Takes a card out of the hand, if it is there.
    fn spend(&mut self, code: u32) -> bool {
        let held = self.hand.iter().position(|c| *c == code);
        held.map(|i| self.hand.remove(i)).is_some()
    }

    /// A monster comes to the field, face-up.
    fn come(&mut self, ctx: &Ctx, code: u32, cost: f64) {
        let data = ctx.data(code);
        self.bodies.push(Body { at: None, code, level: data.level, tuner: data.is_tuner(), cost: cost - falls(ctx, code), up: true });
    }

    /// Doppelwarrior follows whatever comes out of our Graveyard.
    fn follow(&mut self, ctx: &Ctx) {
        if self.spend(DOPPELWARRIOR) {
            self.come(ctx, DOPPELWARRIOR, 150.0);
        }
    }
}

/// What a monster brings when it falls as material.
fn falls(ctx: &Ctx, code: u32) -> f64 {
    match code {
        DOPPELWARRIOR | DANDYLION => 350.0,
        PETEN if left(ctx, PETEN, 3) + count(ctx, Location::Hand, PETEN) > 0 => 350.0,
        VYLON_PRISM if ctx.my_lp() > 1000 => 500.0,
        NECRO_GARDNA | PLAGUESPREADER => 200.0,
        _ => 0.0,
    }
}

/// What a monster of ours is worth where it stands, in ATK: much while it can
/// still attack something, little once what stands opposite is bigger.
pub fn stays(ctx: &Ctx, card: &CardView, ahead: bool) -> f64 {
    let data = ctx.view_data(card);
    let attack = card.attack.max(0) as f64;
    let small = card.attack <= ctx.opp_best_attack();
    if data.is(types::TOKEN) {
        return if attack >= 2000.0 { attack * 0.7 } else { 100.0 };
    }
    if data.is_extra() {
        return if small { 600.0 + 0.5 * attack } else { 1200.0 + attack };
    }
    let code = card.code.map_or(0, |c| ctx.canonical(c));
    let stands = if !card.position.face_up || !card.position.attack {
        200.0 + 0.1 * data.attack.max(0) as f64
    } else if ctx.monsters(ctx.opp).is_empty() && ahead && ctx.can_attack(card) {
        0.8 * attack
    } else if !small {
        0.6 * attack
    } else {
        0.3 * attack
    };
    stands - falls(ctx, code)
}

/// Do these monsters, a Tuner among them, make that Synchro Monster?
fn fits(ctx: &Ctx, code: u32, of: &[Body]) -> bool {
    let is = |b: &Body, a: u32| ctx.data(b.code).attribute & a != 0 || b.code == SPHERE_OF_CHAOS && a == attributes::LIGHT;
    let others = of.len() - 1;
    let all = |a: u32| of.iter().filter(|b| !b.tuner).all(|b| is(b, a));
    let light = of.iter().any(|b| b.tuner && is(b, attributes::LIGHT));
    match code {
        CHAOS_GODDESS => light && others >= 2 && all(attributes::DARK),
        LIGHT_END_DRAGON | AVENGING_KNIGHT => all(attributes::LIGHT),
        DARK_END_DRAGON => all(attributes::DARK),
        VYLON_EPSILON | WYVERN => light,
        VYLON_SIGMA => light && all(attributes::LIGHT),
        TRISHULA | MIST_WURM | FIELD_MARSHAL | DECISIVE_ARMOR => others >= 2,
        _ => true,
    }
}

/// The DARK monsters of Level 5 or more that Chaos Goddess may call.
fn called(ctx: &Ctx, code: u32) -> bool {
    let data = ctx.data(code);
    data.is_monster() && data.level >= 5 && data.attribute & attributes::DARK != 0
}

/// What a Synchro Monster made of these does on the field, in ATK. `hand`:
/// what we still hold then; `bare`: its effects are negated.
pub fn worth(ctx: &Ctx, code: u32, of: &[Body], hand: &[u32], ahead: bool, bare: bool) -> f64 {
    let gone = |c: &CardView| of.iter().any(|b| b.at == Some(c.at));
    let theirs: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| !gone(c)).collect();
    let kept: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| !gone(c)).collect();
    let used = |code: u32| of.iter().any(|b| b.code == code);
    let backrow = ctx.spell_traps(ctx.opp).len() as f64;
    let cards = theirs.len() as f64 + backrow;
    let best = wall(ctx, of) as f64;
    let threat = theirs.iter().map(|c| ctx.threat(c)).max().unwrap_or(0) as f64;
    let runners = kept.iter().filter(|c| c.position.face_up && ctx.is(c, TOP_RUNNER)).count() as f64;
    let mut attack = ctx.data(code).attack as f64 + 600.0 * runners;
    if code == WYVERN {
        attack = (attack + (ctx.my_lp() - ctx.opp_lp()) as f64).max(0.0);
    }
    // Counselor Lily strengthens it for this turn.
    let now = attack + if used(COUNSELOR_LILY) && ahead && ctx.my_lp() > 1500 { 1000.0 } else { 0.0 };
    let mut removes = false;
    let mut reach = now;
    let mut extra = 0.0;
    if !bare {
        extra = match code {
            // On another that attacks: 1000 more, and the damage of what it destroys.
            ARMORY_ARM => if kept.iter().any(|c| c.position.face_up && c.attack >= 1400) { 300.0 } else { -900.0 },
            CATASTOR => {
                let safe = |c: &&&CardView| c.position.face_up && ctx.view_data(c).attribute & attributes::DARK == 0;
                removes = theirs.iter().filter(safe).any(|c| ctx.battle_stat(c) as f64 >= best) && !theirs.iter().any(|c| !safe(&c) && c.attack as f64 > attack);
                if removes { 500.0 } else { 100.0 }
            }
            staples::BRIONAC => {
                let spare = (hand.len() as f64).min(cards);
                removes = spare >= 1.0 && !theirs.is_empty();
                250.0 * spare
            }
            BLACK_ROSE => {
                let ours = kept.iter().map(|c| 300.0 + c.attack.max(0) as f64).sum::<f64>() + 500.0 * ctx.spell_traps(ctx.me).len() as f64;
                let all = theirs.iter().map(|c| ctx.sweep_worth(c) as f64).sum::<f64>() + 600.0 * backrow;
                return (attack + if attack > best { 400.0 } else { -500.0 }).max(0.9 * all - ours);
            }
            LIGHTNING_WARRIOR => 60.0 * ctx.hand_size(ctx.opp) as f64,
            ANCIENT_FAIRY_DRAGON => 200.0,
            VYLON_SIGMA => if kept.is_empty() { 500.0 } else { 100.0 },
            staples::SCRAP_DRAGON => {
                let spare = kept.iter().any(|c| c.attack < 1500) || !ctx.spell_traps(ctx.me).is_empty();
                removes = spare && !theirs.is_empty();
                if spare && cards > 0.0 { 700.0 } else { 100.0 }
            }
            STARDUST => 400.0,
            RED_DRAGON_ARCHFIEND => -250.0 * kept.iter().filter(|c| !(ahead && ctx.can_attack(c))).count() as f64,
            COLOSSAL_FIGHTER => {
                let warriors = [ctx.me, ctx.opp].iter().flat_map(|p| ctx.graveyard(*p)).filter(|c| ctx.view_data(c).race & races::WARRIOR != 0).count()
                    + of.iter().filter(|b| ctx.data(b.code).race & races::WARRIOR != 0).count();
                reach += 100.0 * warriors as f64;
                200.0 + 100.0 * warriors as f64
            }
            // It takes 500 from itself and 1500 from what it fights.
            LIGHT_END_DRAGON => {
                reach += 1000.0;
                250.0
            }
            DARK_END_DRAGON => {
                removes = !theirs.is_empty();
                if removes { 600.0 } else { 200.0 }
            }
            THOUGHT_RULER => 250.0,
            AVENGING_KNIGHT => 250.0,
            VYLON_EPSILON => {
                let armed = hand.contains(&SYNCHRO_BOOST) || used(VYLON_PRISM) || used(VYLON_CUBE) && left(ctx, SYNCHRO_BOOST, 1) > 0;
                removes = armed && !theirs.is_empty();
                if armed { 700.0 } else { 100.0 }
            }
            CHAOS_GODDESS => {
                let light = hand.iter().any(|c| ctx.data(*c).is_monster() && ctx.data(*c).attribute & attributes::LIGHT != 0);
                let dark = codes(ctx, ctx.me, Location::Graveyard).into_iter().chain(of.iter().map(|b| b.code)).filter(|c| called(ctx, *c)).map(|c| ctx.data(c).attack).max();
                300.0 + dark.filter(|_| light).unwrap_or(0) as f64 * 0.6
            }
            LIGHT_GAZER => 200.0 * ctx.graveyard(ctx.opp).iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).attribute & attributes::LIGHT != 0).count() as f64,
            TRISHULA => {
                removes = !theirs.is_empty();
                (if ctx.hand_size(ctx.opp) > 0 { 700.0 } else { 0.0 }) + if cards > 0.0 { 700.0 } else { 0.0 }
            }
            MIST_WURM => {
                removes = !theirs.is_empty();
                600.0 * cards.min(3.0)
            }
            _ => 0.0,
        };
    }
    // 800 ATK for a Dragon, which is gone by the evening.
    if used(HYPER_SYNCHRON) && ctx.data(code).race & races::DRAGON != 0 {
        extra -= if ahead && theirs.is_empty() { 700.0 } else { 1500.0 };
    }
    // Its Equip Spell for a LIGHT monster.
    if used(VYLON_CUBE) && ctx.data(code).attribute & attributes::LIGHT != 0 && left(ctx, SYNCHRO_BOOST, 1) > 0 {
        extra += 450.0;
    }
    let meets = if theirs.is_empty() {
        200.0
    } else if reach > best || removes {
        500.0 + 0.1 * threat
    } else {
        -800.0
    };
    attack + extra + meets + if attack > ctx.opp_best_attack() as f64 { 200.0 } else { 0.0 }
}

/// The line once this step is taken; `None`: it cannot be.
fn apply(ctx: &Ctx, line: &Line, step: Step, back: &[(CardRef, u32)]) -> Option<Line> {
    let mut next = line.clone();
    match step {
        Step::Flip(at) => next.bodies.iter_mut().find(|b| b.at == Some(at) && !b.up)?.up = true,
        Step::Cyber => {
            if !ctx.monsters(ctx.me).is_empty() || !next.spend(CYBER_DRAGON) {
                return None;
            }
            next.come(ctx, CYBER_DRAGON, 700.0);
        }
        Step::Borrow(at) => {
            let card = ctx.card(at)?;
            let code = ctx.canonical(card.code?);
            let data = ctx.data(code);
            next.bodies.push(Body { at: Some(at), code, level: if card.level > 0 { card.level } else { data.level }, tuner: data.is_tuner(), cost: 600.0 - 0.6 * ctx.threat(card) as f64, up: true });
        }
        Step::Raise(by, at) => {
            let code = back.iter().find(|(place, _)| *place == at)?.1;
            next.come(ctx, code, if by == staples::MONSTER_REBORN { 1000.0 } else if by == LIMIT_REVERSE { 400.0 } else { 700.0 });
            if at.location == Location::Graveyard {
                next.follow(ctx);
            }
        }
        Step::Teleport => {
            next.spend(EMERGENCY_TELEPORT);
            next.come(ctx, KREBONS, 400.0);
        }
        Step::Plague => {
            if next.hand.is_empty() {
                return None;
            }
            next.come(ctx, PLAGUESPREADER, 600.0);
            next.follow(ctx);
        }
        Step::Summon(code) => {
            if line.summoned || !next.spend(code) {
                return None;
            }
            next.summoned = true;
            next.come(ctx, code, 250.0 + 0.2 * ctx.data(code).attack as f64);
        }
        Step::Junk(back) => {
            if line.summoned || !next.spend(JUNK_SYNCHRON) {
                return None;
            }
            next.summoned = true;
            next.come(ctx, JUNK_SYNCHRON, 450.0);
            if let Some(code) = back {
                next.come(ctx, code, 0.0);
                next.follow(ctx);
            }
        }
        Step::Flute(code) => {
            next.spend(FLUTE);
            next.come(ctx, code, 450.0);
        }
        Step::Multiply => {
            let i = line.bodies.iter().position(|b| b.code == KURIBOH && b.up)?;
            next.spend(MULTIPLY);
            let gone = next.bodies.remove(i);
            let there = ctx.monsters(ctx.me).len() - usize::from(gone.at.is_some()) + next.bodies.iter().filter(|b| b.at.is_none()).count();
            if there + 2 > 5 {
                return None;
            }
            next.price += 450.0 + gone.cost;
            for _ in there..5 {
                next.come(ctx, KURIBOH, 30.0);
            }
        }
        Step::Sprite(code, at) => {
            let i = line.bodies.iter().position(|b| b.code == code && b.at == at && b.up)?;
            if !next.spend(DD_SPRITE) {
                return None;
            }
            let gone = next.bodies.remove(i);
            // It comes back in the next Standby Phase.
            next.come(ctx, DD_SPRITE, 350.0 + 0.3 * gone.cost.max(0.0));
            next.banished.push(code);
        }
        Step::Wave(code, at) => {
            let i = line.bodies.iter().position(|b| b.code == code && b.at == at && b.up && !b.tuner && b.level == 4)?;
            if !next.spend(LIGHTWAVE_TUNING) {
                return None;
            }
            next.bodies[i].tuner = true;
            next.price += 350.0;
        }
        Step::Knight(back) => {
            if line.summoned || ctx.monsters(ctx.opp).is_empty() || !line.bodies.iter().any(|b| b.tuner && b.up) || !next.spend(DD_UNICORN_KNIGHT) {
                return None;
            }
            next.summoned = true;
            next.come(ctx, DD_UNICORN_KNIGHT, 500.0);
            if let Some(code) = back {
                let i = next.banished.iter().position(|c| *c == code)?;
                next.banished.remove(i);
                next.come(ctx, code, 0.0);
            }
        }
    }
    if next.bodies.iter().filter(|b| b.at.map_or(true, |at| at.controller == ctx.me)).count() > 5 {
        return None;
    }
    next.price += 60.0;
    next.steps.push(step);
    Some(next)
}

/// The best Synchro Monster out of what a line has brought together.
fn finish(ctx: &Ctx, line: &Line, extras: &[u32], ahead: bool, offered: &dyn Fn(u32) -> bool) -> Option<Plan> {
    let mut best: Option<Plan> = None;
    let mut take = |code: u32, of: Vec<Body>, gain: f64| {
        if best.as_ref().map_or(true, |b| gain > b.gain) {
            best = Some(Plan { steps: line.steps.clone(), code, of, gain });
        }
    };
    let ready = line.steps.is_empty();
    let pool = &line.bodies[..line.bodies.len().min(9)];
    for mask in 1u32..1 << pool.len() {
        if mask.count_ones() < 2 || pool.iter().enumerate().filter(|(i, b)| mask >> i & 1 == 1 && b.tuner).count() != 1 {
            continue;
        }
        let of: Vec<Body> = pool.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1).map(|(_, b)| *b).collect();
        // He tunes with the hand only.
        if of.iter().any(|b| b.code == ECCENTRIC_BOY) {
            continue;
        }
        let level: u32 = of.iter().map(|b| b.level).sum();
        let open = of.iter().all(|b| b.up);
        for &code in extras.iter().filter(|c| ctx.data(**c).level == level) {
            if fits(ctx, code, &of) && (!ready || !open || offered(code)) {
                let gain = worth(ctx, code, &of, &line.hand, ahead, false) - of.iter().map(|b| b.cost).sum::<f64>() - line.price;
                take(code, of.clone(), gain);
            }
        }
    }
    if let Some(boy) = pool.iter().find(|b| b.code == ECCENTRIC_BOY) {
        for &held in line.hand.iter().filter(|c| ctx.data(**c).is_monster() && !ctx.data(**c).is_tuner()) {
            let mut other = *boy;
            let data = ctx.data(held);
            other = Body { at: None, code: held, level: data.level, tuner: false, cost: 300.0 + 0.2 * data.attack as f64 - falls(ctx, held), ..other };
            let of = vec![*boy, other];
            for &code in extras.iter().filter(|c| ctx.data(**c).level == boy.level + data.level) {
                if fits(ctx, code, &of) && (!ready || !boy.up || offered(code)) {
                    let gain = worth(ctx, code, &of, &line.hand, ahead, true) - boy.cost - of[1].cost - line.price;
                    take(code, of.clone(), gain);
                }
            }
        }
    }
    best
}

/// The best plan out of at most three of these steps, taken in their order,
/// goes into `best`.
fn explore(ctx: &Ctx, line: &Line, options: &[Step], from: usize, back: &[(CardRef, u32)], extras: &[u32], ahead: bool, offered: &dyn Fn(u32) -> bool, legal: &dyn Fn(Step) -> bool, best: &mut Option<Plan>) {
    if let Some(plan) = finish(ctx, line, extras, ahead, offered) {
        if best.as_ref().map_or(true, |b| plan.gain > b.gain) {
            *best = Some(plan);
        }
    }
    if line.steps.len() >= 3 {
        return;
    }
    for i in from..options.len() {
        if line.steps.is_empty() && !legal(options[i]) {
            continue;
        }
        if let Some(next) = apply(ctx, line, options[i], back) {
            explore(ctx, &next, options, i + 1, back, extras, ahead, offered, legal, best);
        }
    }
}

/// A card of the hand for a card of theirs, by Raigeki Break or Karma Cut:
/// for the attacker that hurts, in our turn for the one that stops our attack,
/// and for the best there is once the Trap is lost anyway.
pub fn removal(t: &Turn, code: u32, at: Option<CardRef>) -> Option<(f64, CardRef)> {
    let ctx = t.ctx;
    let destroys = code == RAIGEKI_BREAK;
    let on_chain = |c: &CardView| ctx.obs.chain.iter().any(|l| l.source == c.at);
    let may = |c: &&CardView| ctx.reaches(c, code, true, destroys) && (destroys || c.position.face_up) && !on_chain(c);
    let best = ctx.monsters(ctx.opp).into_iter().filter(may).max_by_key(|c| ctx.threat(c));
    if at.map_or(false, |at| staples::before_it_goes(&ctx, code, at).is_some()) {
        let other = || ctx.spell_traps(ctx.opp).into_iter().filter(|c| destroys && may(c)).max_by_key(|c| ctx.threat(c));
        return best.or_else(other).map(|c| (92.0, c.at));
    }
    if let Some((attacker, target)) = ctx.incoming_attack() {
        // What replaces itself may fall; a bigger one of theirs is the better target.
        let floats = target.map_or(false, |c| c.code.map_or(false, |k| matches!(ctx.canonical(k), PETEN | GIANT_GERM | MYSTIC_TOMATO | SHINING_ANGEL | NOVA_SUMMONER | DANDYLION | WINGED_KURIBOH | KURIBOH)));
        let stake = staples::at_stake(&ctx, Some(attacker));
        let bad = ctx.attack_hurts(attacker, target) && !floats && ctx.threat(attacker) >= 1400 || stake;
        let bigger = best.filter(|c| !stake && c.at != attacker.at && ctx.threat(c) >= ctx.threat(attacker) + 500);
        return bad.then_some(()).and_then(|_| bigger.or(Some(attacker).filter(may))).map(|c| (84.0, c.at));
    }
    let key = staples::key_spell_traps(&ctx).into_iter().find(|c| destroys && may(c) && ctx.view_data(c).is(types::CONTINUOUS | types::FIELD));
    let best = best?;
    let unbeaten = ctx.battle_stat(best) >= ctx.my_best_attack() || ctx.battle_proof(best);
    if ctx.my_turn() {
        let strikes = before_battle(t) && ctx.monsters(ctx.me).into_iter().any(|c| ctx.can_attack(c) && c.attack >= 1500);
        return (strikes && unbeaten && ctx.threat(best) >= 1700).then_some((80.0, best.at));
    }
    let closing = ctx.phase() == Some(Phase::End) && ctx.obs.chain.is_empty();
    if closing && unbeaten && ctx.threat(best) >= 2000 {
        return Some((70.0, best.at));
    }
    key.filter(|c| ctx.threat(c) >= 1700).map(|c| (75.0, c.at))
}

/// Whom Chaos Sorcerer banishes instead of attacking: one he cannot beat, or
/// the last that stands before the others; after the battle, whoever is there.
pub fn sorcery(t: &Turn, sorcerer: &CardView) -> Option<CardRef> {
    let ctx = t.ctx;
    let theirs: Vec<&CardView> = ctx.monsters(ctx.opp);
    let target = theirs.iter().filter(|c| c.position.face_up && ctx.reaches(c, CHAOS_SORCERER, true, false)).max_by_key(|c| ctx.threat(c))?;
    let fights = before_battle(t) && ctx.can_attack(sorcerer) && sorcerer.position.attack;
    let others: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| c.at != sorcerer.at && ctx.can_attack(c) && c.position.attack && c.position.face_up).map(|c| c.attack).sum();
    let bigger = ctx.battle_stat(target) >= sorcerer.attack || ctx.battle_proof(target);
    let opens = theirs.len() == 1 && others >= 1500;
    (!fights || bigger || opens || ctx.threat(target) >= 2600).then_some(target.at)
}

/// ATK that the cards we have ready add to this monster in a battle.
fn boosts(ctx: &Ctx, card: &CardView) -> Vec<(u32, i32)> {
    let ready = |code: u32| {
        ctx.my_turn() && ctx.data(code).is_spell() && ctx.in_hand(code) || ctx.spell_traps(ctx.me).into_iter().any(|c| !c.position.face_up && ctx.is(c, code))
    };
    let mut found = Vec::new();
    let tuner = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).is_tuner()).map(|c| ctx.view_data(c).attack).max();
    if let Some(attack) = tuner.filter(|a| *a > 0 && ready(BATTLE_TUNED)) {
        found.push((BATTLE_TUNED, attack));
    }
    if ready(SYNCHRO_STRIKE) && ctx.view_data(card).is(types::SYNCHRO) {
        found.push((SYNCHRO_STRIKE, 1000));
    }
    found
}

/// The strategy, with what it remembers of the duel.
#[derive(Clone, Default)]
pub struct Pilot {
    plan: Option<Plan>,
    /// The monster that Lightwave Tuning made a Tuner.
    tuned: Option<(CardRef, u32)>,
    /// The monster that wears Vylon Prism.
    wearer: Option<(CardRef, u32)>,
}

impl Pilot {
    /// Our monsters as bodies: those face-up, and those that can be turned up now.
    fn standing(&self, t: &Turn, ahead: bool) -> Vec<Body> {
        let ctx = t.ctx;
        ctx.monsters(ctx.me)
            .into_iter()
            .filter_map(|c| {
                let code = ctx.canonical(c.code?);
                let data = ctx.data(code);
                let up = c.position.face_up;
                if !up && t.find_where(|x| x.kind == ChoiceKind::ChangePosition && x.at() == Some(c.at)).is_none() {
                    return None;
                }
                let level = if c.level > 0 { c.level } else { data.level };
                let tuner = data.is_tuner() || self.tuned == Some((c.at, code));
                (level > 0).then_some(Body { at: Some(c.at), code, level, tuner, up, cost: stays(&ctx, c, ahead) + if up { 0.0 } else { 40.0 } })
            })
            .collect()
    }

    /// The best Synchro Summon of this turn and the steps to it.
    pub fn plan(&self, t: &Turn) -> Option<Plan> {
        let ctx = t.ctx;
        let ahead = before_battle(t);
        let extras: Vec<u32> = distinct(codes(&ctx, ctx.me, Location::Extra)).into_iter().filter(|c| ctx.data(*c).is(types::SYNCHRO)).collect();
        if extras.is_empty() {
            return None;
        }
        let hand = codes(&ctx, ctx.me, Location::Hand);
        let grave = codes(&ctx, ctx.me, Location::Graveyard);
        let standing = self.standing(t, ahead);
        // A Tuner that lies Set calls the Knight once it is up; the others turn up as material.
        let mut options: Vec<Step> = Vec::new();
        if hand.contains(&DD_UNICORN_KNIGHT) {
            options.extend(standing.iter().filter(|b| !b.up && b.tuner).filter_map(|b| b.at.map(Step::Flip)));
        }
        if t.find(ChoiceKind::SpecialSummon, Some(CYBER_DRAGON), Some(Location::Hand)).is_some() && ctx.monsters(ctx.me).is_empty() {
            options.push(Step::Cyber);
        }
        if t.activate(MIND_CONTROL).is_some() {
            options.extend(ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.code.is_some() && ctx.view_data(c).level > 0 && ctx.reaches(c, MIND_CONTROL, true, false)).map(|c| Step::Borrow(c.at)));
        }
        let mut back: Vec<(CardRef, u32)> = Vec::new();
        if !ctx.valley() {
            for by in [LIMIT_REVERSE, staples::CALL_OF_THE_HAUNTED, ESCAPE_FROM_DD, staples::MONSTER_REBORN] {
                if t.activate(by).is_none() {
                    continue;
                }
                let pile = if by == ESCAPE_FROM_DD { ctx.banished(ctx.me) } else { ctx.graveyard(ctx.me) };
                let mut seen = Vec::new();
                for card in pile {
                    let Some(code) = card.code.map(|c| ctx.canonical(c)) else { continue };
                    let data = ctx.data(code);
                    let may = data.is_monster()
                        && !data.is_extra()
                        && data.level <= 5
                        && !matches!(code, DD_UNICORN_KNIGHT | CHAOS_SORCERER)
                        && (by != LIMIT_REVERSE || data.attack <= 1000)
                        && (by != ESCAPE_FROM_DD || data.attribute & attributes::DARK != 0);
                    if may && !seen.contains(&code) {
                        seen.push(code);
                        back.push((card.at, code));
                        options.push(Step::Raise(by, card.at));
                    }
                }
            }
        }
        if t.activate(EMERGENCY_TELEPORT).is_some() {
            options.push(Step::Teleport);
        }
        if t.activate_from(PLAGUESPREADER, Location::Graveyard).is_some() {
            options.push(Step::Plague);
        }
        let mut comes: Vec<u32> = Vec::new();
        if !ctx.obs.summon_used {
            for code in distinct(hand.clone()) {
                if !ctx.data(code).is_monster() || ctx.data(code).tributes() > 0 || t.find(ChoiceKind::NormalSummon, Some(code), None).is_none() {
                    continue;
                }
                comes.push(code);
                if code == JUNK_SYNCHRON {
                    if !ctx.valley() {
                        options.extend(distinct(grave.iter().copied().filter(|c| ctx.data(*c).is_monster() && ctx.data(*c).level <= 2 && !ctx.data(*c).is_tuner()).collect()).into_iter().map(|c| Step::Junk(Some(c))));
                    }
                    options.push(Step::Junk(None));
                } else {
                    options.push(Step::Summon(code));
                }
            }
        }
        if t.activate(FLUTE).is_some() {
            options.push(Step::Flute(if met(&ctx, &[KURIBOH, MULTIPLY, DETONATE]) && left(&ctx, KURIBOH, 3) > 0 { KURIBOH } else { WINGED_KURIBOH }));
        }
        if t.activate(MULTIPLY).is_some() || hand.contains(&MULTIPLY) || ctx.spell_traps(ctx.me).into_iter().any(|c| ctx.is(c, MULTIPLY)) {
            options.push(Step::Multiply);
        }
        if hand.contains(&DD_SPRITE) {
            options.extend(standing.iter().filter(|b| b.up && !b.tuner && !ctx.data(b.code).is_extra()).map(|b| Step::Sprite(b.code, b.at)));
            options.extend(comes.iter().copied().filter(|c| !ctx.data(*c).is_tuner()).map(|c| Step::Sprite(c, None)));
        }
        let light4 = |c: u32| ctx.data(c).level == 4 && ctx.data(c).attribute & attributes::LIGHT != 0 && !ctx.data(c).is_tuner();
        if hand.contains(&LIGHTWAVE_TUNING) {
            options.extend(standing.iter().filter(|b| b.up && light4(b.code)).map(|b| Step::Wave(b.code, b.at)));
            options.extend(comes.iter().copied().filter(|c| light4(*c)).map(|c| Step::Wave(c, None)));
        }
        let banished = codes(&ctx, ctx.me, Location::Banished);
        if hand.contains(&DD_UNICORN_KNIGHT) && !ctx.obs.summon_used && !ctx.monsters(ctx.opp).is_empty() {
            let mut returns = banished.clone();
            if hand.contains(&DD_SPRITE) {
                returns.extend(standing.iter().filter(|b| b.up).map(|b| b.code));
            }
            options.extend(distinct(returns).into_iter().filter(|c| ctx.data(*c).is_monster() && ctx.data(*c).level <= 3 && ctx.data(*c).level > 0 && !ctx.data(*c).is_tuner()).map(|c| Step::Knight(Some(c))));
            options.push(Step::Knight(None));
        }
        let line = Line { bodies: standing, steps: Vec::new(), price: 0.0, summoned: ctx.obs.summon_used, hand, banished };
        let offered = |code: u32| t.find(ChoiceKind::SpecialSummon, Some(code), Some(Location::Extra)).is_some();
        let legal = |step: Step| Self::first(t, step).is_some();
        let mut best = None;
        explore(&ctx, &line, &options, 0, &back, &extras, ahead, &offered, &legal, &mut best);
        // One that rules the field already is enough: the hand is kept for the
        // turn after it falls.
        let rules = ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && c.attack >= 2400 && c.attack > wall(&ctx, &[])) && !ctx.monsters(ctx.me).is_empty();
        best.filter(|p| p.gain >= if rules { 2300.0 + 300.0 * p.steps.len() as f64 } else { 800.0 })
    }

    /// The play that a step is now.
    fn first(t: &Turn, step: Step) -> Option<(usize, Vec<CardRef>)> {
        let hand = Some(Location::Hand);
        Some(match step {
            Step::Flip(at) => (t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at() == Some(at))?, vec![]),
            Step::Cyber => (t.find(ChoiceKind::SpecialSummon, Some(CYBER_DRAGON), hand)?, vec![]),
            Step::Borrow(at) => (t.activate(MIND_CONTROL)?, vec![at]),
            Step::Raise(by, at) => (t.activate(by)?, vec![at]),
            Step::Teleport => (t.activate(EMERGENCY_TELEPORT)?, vec![]),
            Step::Plague => (t.activate_from(PLAGUESPREADER, Location::Graveyard)?, vec![]),
            Step::Summon(code) => (t.find(ChoiceKind::NormalSummon, Some(code), None)?, vec![]),
            Step::Junk(_) => (t.find(ChoiceKind::NormalSummon, Some(JUNK_SYNCHRON), None)?, vec![]),
            Step::Flute(_) => (t.activate(FLUTE)?, vec![]),
            Step::Multiply => (t.activate(MULTIPLY)?, vec![]),
            Step::Sprite(_, at) => (t.find(ChoiceKind::SpecialSummon, Some(DD_SPRITE), hand).filter(|_| at.is_some())?, vec![]),
            Step::Wave(_, at) => (t.activate(LIGHTWAVE_TUNING)?, vec![at?]),
            Step::Knight(_) => (t.find(ChoiceKind::SpecialSummon, Some(DD_UNICORN_KNIGHT), hand)?, vec![]),
        })
    }

    /// Plays that belong to a plan only.
    fn planned(code: u32) -> bool {
        matches!(code, EMERGENCY_TELEPORT | PLAGUESPREADER | LIGHTWAVE_TUNING | LIMIT_REVERSE | ESCAPE_FROM_DD | DD_SPRITE | DD_UNICORN_KNIGHT)
    }

    /// What a card is worth as a price, the least first.
    fn spare(&self, ctx: &Ctx, code: u32) -> f64 {
        let held = count(ctx, Location::Hand, code) as f64;
        let goddess = ctx.face_up_on_field(ctx.me, CHAOS_GODDESS);
        let data = ctx.data(code);
        let price = match code {
            THUNDER_DRAGON => 100.0,
            PLAGUESPREADER | NECRO_GARDNA => 150.0,
            DOPPELWARRIOR if ctx.in_hand(JUNK_SYNCHRON) => 100.0,
            DANDYLION => 50.0,
            _ if goddess && called(ctx, code) => 60.0,
            PETEN => 250.0,
            CHAOS_SORCERER => 1900.0,
            STARDUST_PHANTOM | BLACK_POTAN => 300.0,
            GIANT_GERM | DOPPELWARRIOR | DD_SPRITE => 500.0,
            REANIMATION_WAVE | BARRIER_WAVE | SYNCHRO_STRIKE | BATTLE_TUNED | BATTLE_WALTZ if !ctx.monsters(ctx.me).iter().any(|c| ctx.view_data(c).is(types::SYNCHRO)) => 600.0,
            _ => data.attack.max(0) as f64 * 0.6 + if data.is_monster() { 200.0 } else { 1100.0 },
        };
        price - 200.0 * (held - 1.0).max(0.0)
    }

    /// One of ours has done its work, and is a Tribute.
    fn tribute(ctx: &Ctx, ahead: bool) -> bool {
        ctx.monsters(ctx.me).into_iter().any(|c| !ctx.view_data(c).is_extra() && !(ctx.view_data(c).is_tuner() && c.position.face_up) && stays(ctx, c, ahead) <= 560.0)
    }

    /// The cards that decide a battle, for the one that is being fought.
    fn decides(&self, t: &Turn, code: u32) -> Response {
        let ctx = t.ctx;
        let Some(attacker) = ctx.battle_attacker() else { return Response::no() };
        let target = ctx.battle_target();
        let ours = if attacker.at.controller == ctx.me { Some(attacker) } else { target };
        let theirs = if attacker.at.controller == ctx.me { target } else { Some(attacker) };
        let Some(ours) = ours.filter(|c| c.position.attack && c.position.face_up) else { return Response::no() };
        let Some((_, more)) = boosts(&ctx, ours).into_iter().find(|(c, _)| *c == code) else { return Response::no() };
        let at = vec![ours.at];
        match theirs {
            None => {
                let ends = ours.attack < ctx.opp_lp() && ours.attack + more >= ctx.opp_lp();
                if ends { Response::targeting(150.0, at) } else { Response::no() }
            }
            Some(theirs) => {
                let stat = ctx.battle_stat(theirs);
                let ends = ctx.my_turn() && theirs.position.attack && ours.attack - stat < ctx.opp_lp() && ours.attack + more - stat >= ctx.opp_lp();
                if ends || ours.attack <= stat && ours.attack + more > stat && !ctx.battle_proof(theirs) {
                    Response::targeting(97.0, at)
                } else {
                    Response::no()
                }
            }
        }
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if !ctx.my_turn() {
            return false;
        }
        if !t.planning() {
            // Nothing of the plan is thrown in at a window of our own turn.
            let from = choice.at().map(|at| at.location);
            return choice.kind == ChoiceKind::Activate && from != Some(Location::Graveyard) && (Self::planned(code) && ctx.data(code).is(types::SPELL | types::TRAP) || matches!(code, FLUTE | MULTIPLY));
        }
        match choice.kind {
            ChoiceKind::Activate if matches!(code, RAIGEKI_BREAK | KARMA_CUT) => removal(t, code, choice.at()).is_none(),
            ChoiceKind::Activate if Self::planned(code) => {
                let plan = self.plan(t);
                let used = |s: &Step| match *s {
                    Step::Raise(by, _) => by == code,
                    Step::Teleport => code == EMERGENCY_TELEPORT,
                    Step::Plague => code == PLAGUESPREADER,
                    Step::Wave(..) => code == LIGHTWAVE_TUNING,
                    _ => false,
                };
                !plan.map_or(false, |p| p.steps.first().map_or(false, used))
            }
            // The card that sits on a Synchro Monster, not on its material.
            ChoiceKind::Activate if code == SYNCHRO_BOOST => {
                let best = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).map(|c| c.attack).max().unwrap_or(0);
                best < 1800 || self.plan(t).is_some()
            }
            ChoiceKind::Activate if code == CHAOS_SORCERER => choice.at().and_then(|at| ctx.card(at)).map_or(true, |c| sorcery(t, c).is_none()),
            // She gives up the Battle Phase for it.
            ChoiceKind::Activate if code == ANCIENT_FAIRY_DRAGON => before_battle(t) && (ctx.monsters(ctx.opp).is_empty() || wall(&ctx, &[]) < ctx.my_best_attack()),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            THUNDER_DRAGON | PLAGUESPREADER | NECRO_GARDNA | DANDYLION => 250,
            DOPPELWARRIOR => 500,
            PETEN | GIANT_GERM => 600,
            JUNK_SYNCHRON | VYLON_CUBE | VYLON_PRISM | DD_UNICORN_KNIGHT => 1700,
            COUNSELOR_LILY | KREBONS | DD_SPRITE => 1400,
            CHAOS_GODDESS => 3300,
            DARK_END_DRAGON | LIGHT_END_DRAGON | AVENGING_KNIGHT | VYLON_EPSILON => 2900,
            BATTLE_TUNED | SYNCHRO_STRIKE | BATTLE_WALTZ | BARRIER_WAVE | REANIMATION_WAVE if !ctx.monsters(ctx.me).iter().any(|c| ctx.view_data(c).is(types::SYNCHRO)) => 700,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        if t.decision.kind != DecisionKind::Idle {
            return None;
        }
        let ctx = t.ctx;
        let ahead = before_battle(t);
        self.plan = self.plan(t);
        // Two more for one.
        if let Some(i) = t.activate_from(THUNDER_DRAGON, Location::Hand) {
            if !ctx.face_up_on_field(ctx.me, RAI_OH) && !ctx.face_up_on_field(ctx.opp, RAI_OH) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(CHAOS_GODDESS, Location::MonsterZone) {
            let best = ctx.graveyard(ctx.me).into_iter().filter(|c| c.code.map_or(false, |k| called(&ctx, ctx.canonical(k)))).max_by_key(|c| ctx.view_data(c).attack);
            if let Some(best) = best {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        if let Some(i) = t.activate_from(CHAOS_SORCERER, Location::MonsterZone) {
            let target = t.choice(i).at().and_then(|at| ctx.card(at)).and_then(|c| sorcery(t, c));
            if let Some(at) = target {
                return t.pick_targeting(i, vec![at]);
            }
        }
        // It takes their best, 500 of its own ATK each time.
        if let Some(i) = t.activate_from(DARK_END_DRAGON, Location::MonsterZone) {
            let own = t.choice(i).at().and_then(|at| ctx.card(at)).map_or(0, |c| c.attack);
            let target = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, DARK_END_DRAGON, true, false)).max_by_key(|c| ctx.threat(c));
            if let Some(target) = target {
                let bigger = ctx.battle_stat(target) >= own;
                let opens = ahead && ctx.monsters(ctx.opp).len() == 1 && ctx.threat(target) >= 1000;
                if bigger || opens && own >= 2100 || ctx.threat(target) >= 2200 {
                    return t.pick_targeting(i, vec![target.at]);
                }
            }
        }
        if let Some(i) = t.activate_from(AVENGING_KNIGHT, Location::MonsterZone) {
            let own = t.choice(i).at().and_then(|at| ctx.card(at)).map_or(0, |c| c.attack);
            let other = |c: &CardView| if c.position.attack { c.defense } else { c.attack };
            let target = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ahead && ctx.reaches(c, AVENGING_KNIGHT, true, false) && other(c) < own && other(c) < ctx.battle_stat(c)).max_by_key(|c| ctx.battle_stat(c) - other(c));
            if let Some(target) = target {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        // Prism for a LIGHT monster of the Graveyard: Sacred Crane draws, and the Prism equips itself.
        if let Some(i) = t.activate_from(CYBORG_DOCTOR, Location::MonsterZone) {
            let prism = ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, VYLON_PRISM));
            let back = ctx.graveyard(ctx.me).into_iter().any(|c| c.code.map_or(false, |k| matches!(ctx.canonical(k), SACRED_CRANE | RAI_OH)));
            let planned = self.plan.as_ref().map_or(false, |p| p.steps.is_empty());
            if let (Some(_), true, false) = (prism, back, planned) {
                return t.pick(i);
            }
        }
        for code in [RAIGEKI_BREAK, KARMA_CUT] {
            if let Some(i) = t.activate(code) {
                if let Some((_, at)) = removal(t, code, t.choice(i).at()) {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        if let Some(plan) = self.plan.clone() {
            if let Some(i) = staples::clear_backrow(self, t) {
                return Some(i);
            }
            match plan.steps.first() {
                Some(step) => {
                    if let Some((i, targets)) = Self::first(t, *step) {
                        if let Step::Wave(code, Some(at)) = *step {
                            self.tuned = Some((at, code));
                        }
                        return if targets.is_empty() { t.pick(i) } else { t.pick_targeting(i, targets) };
                    }
                }
                None => {
                    if let Some(down) = plan.of.iter().find(|b| !b.up) {
                        if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at() == down.at) {
                            return t.pick(i);
                        }
                    }
                    if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(plan.code), Some(Location::Extra)) {
                        return t.pick(i);
                    }
                }
            }
        }
        // A second one of its size: it fights, or stands in the way.
        if let Some(i) = t.activate(BATTLE_WALTZ) {
            let best = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).is(types::SYNCHRO)).max_by_key(|c| c.attack);
            if let Some(best) = best.filter(|c| c.attack >= 2000) {
                let prey = ctx.monsters(ctx.opp).into_iter().any(|c| ctx.battle_stat(c) < best.attack && !ctx.battle_proof(c));
                if ahead && prey || !ahead {
                    return t.pick_targeting(i, vec![best.at]);
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let ours = ctx.monsters(ctx.me);
        let theirs = ctx.monsters(ctx.opp);
        let threat = ctx.opp_best_attack();
        let data = ctx.data(code);
        let bare = ours.is_empty();
        // Anyone will do for the last attack.
        let strength: i32 = ours.iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
        if up && data.tributes() == 0 && before_battle(t) && theirs.is_empty() && ctx.attack_locks().is_empty() && strength + data.attack >= ctx.opp_lp() {
            return Some(Some(6000.0));
        }
        Some(match code {
            // Peten goes for him and is replaced; a Level 3 comes from the Deck.
            SPHERE_OF_CHAOS | CYBER_DRAGON if up && Self::tribute(&ctx, before_battle(t)) => (code == SPHERE_OF_CHAOS || threat < 2100 && threat > 0).then_some(2600.0),
            SPHERE_OF_CHAOS | CYBER_DRAGON | THUNDER_DRAGON => None,
            DD_SPRITE | ECCENTRIC_BOY | TOP_RUNNER | VYLON_CUBE | STARDUST_PHANTOM => (!up && bare && threat > 0).then_some(150.0 + data.defense as f64 / 10.0),
            COUNSELOR_LILY => (!up && bare).then_some(900.0),
            JUNK_SYNCHRON => if up { (theirs.is_empty() || threat <= 1200).then_some(700.0) } else { (bare && threat > 0).then_some(200.0) },
            PLAGUESPREADER => (!up && bare && threat > 0).then_some(400.0),
            DOPPELWARRIOR => (!up && bare).then_some(700.0),
            PETEN => if up { None } else { Some(1650.0) },
            GIANT_GERM => {
                // Up only for an attack: on an empty field, or into one that he may fall to.
                let meets = theirs.iter().any(|c| ctx.battle_stat(c) < 1000 || c.position.face_up && c.position.attack && c.attack <= 2200 && ctx.my_lp() > 3500);
                if up { (before_battle(t) && (theirs.is_empty() || meets)).then_some(1550.0) } else { Some(1500.0) }
            }
            DANDYLION => (!up).then_some(1450.0),
            NECRO_GARDNA => (!up).then_some(1000.0),
            BLACK_POTAN => (!up && bare).then_some(300.0),
            MARSHMALLON | SPIRIT_REAPER => (!up).then_some(1700.0),
            VYLON_PRISM => if up { (theirs.is_empty() || threat < 1500).then_some(1500.0) } else { (bare || threat >= 1500).then_some(1100.0) },
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(choice.code()?) {
            // In a plan only, as is the Synchro Monster itself.
            DD_SPRITE => Some(false),
            // A body for nothing, when the Normal Summon has no better one.
            DD_UNICORN_KNIGHT => Some(!ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0 && ctx.view_data(c).attack >= 1800 && !ctx.is(c, DD_UNICORN_KNIGHT))),
            _ => None,
        }
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        if !ctx.data(code).is(types::SYNCHRO) {
            return None;
        }
        Some(self.plan.as_ref().filter(|plan| plan.steps.is_empty() && plan.code == code).map(|plan| plan.gain))
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        let attacks = before_battle(t) || ctx.my_turn() && ctx.phase().is_some_and(|p| p.is_battle());
        match code {
            PETEN | DOPPELWARRIOR | GIANT_GERM | DANDYLION | VYLON_CUBE | COUNSELOR_LILY | KREBONS | BLACK_POTAN | DD_SPRITE | PLAGUESPREADER | TOP_RUNNER | JUNK_SYNCHRON => {
                Some(if attacks && ctx.monsters(ctx.opp).is_empty() { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE })
            }
            MARSHMALLON | SPIRIT_REAPER => Some(Position::FACE_UP_DEFENSE),
            // What clears the way as it comes attacks at once.
            MIST_WURM | TRISHULA | DARK_END_DRAGON | LIGHT_END_DRAGON | staples::BRIONAC | CATASTOR if before_battle(t) => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn attack_trick(&self, ctx: &Ctx, card: &CardView) -> i32 {
        let more: i32 = boosts(ctx, card).into_iter().map(|(_, more)| more).sum();
        let prism = self.wearer.map_or(false, |(at, code)| at == card.at && card.code.map(|c| ctx.canonical(c)) == Some(code) && ctx.spell_traps(ctx.me).into_iter().any(|c| c.position.face_up && ctx.is(c, VYLON_PRISM)));
        more + if prism { 1000 } else { 0 }
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        if ctx.is(attacker, LIGHT_END_DRAGON) && !attacker.negated && !ctx.battle_proof(target) {
            let stat = ctx.battle_stat(target);
            if attacker.attack <= stat && attacker.attack + 1000 > stat && target.position.face_up {
                return Some(Outcome::Win { trick: true });
            }
        }
        // The Prism's 1000 ATK is there in every battle.
        let worn = self.wearer.map_or(false, |(at, _)| at == attacker.at) && ctx.spell_traps(ctx.me).into_iter().any(|c| c.position.face_up && ctx.is(c, VYLON_PRISM));
        if worn {
            let mut strong = attacker.clone();
            strong.attack += 1000;
            return Some(default_outcome(ctx, &strong, target, 0));
        }
        // It lives by falling: another one comes from the Deck.
        if ctx.is(attacker, GIANT_GERM) && target.position.attack && target.position.face_up && left(ctx, GIANT_GERM, 3) > 0 {
            let dear = target.attack - attacker.attack;
            return (dear > 0 && dear <= 1200 && ctx.my_lp() > 3500).then_some(Outcome::Trade);
        }
        None
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        Some(match code {
            JUNK_SYNCHRON | DOPPELWARRIOR | VYLON_CUBE | SPHERE_OF_CHAOS | DD_UNICORN_KNIGHT | DANDYLION | SACRED_CRANE => Response::new(120.0),
            VYLON_PRISM if at.location == Location::Graveyard => {
                let best = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).max_by_key(|c| c.attack);
                match best.filter(|c| c.attack >= 1500 && ctx.my_lp() > 500) {
                    Some(best) => {
                        self.wearer = Some((best.at, best.code.map_or(0, |c| ctx.canonical(c))));
                        Response::targeting(115.0, vec![best.at])
                    }
                    None => Response::no(),
                }
            }
            // 1000 ATK for 500 Life Points, in a turn that has a battle.
            COUNSELOR_LILY if at.location == Location::Graveyard => {
                let fights = ctx.my_turn() && ctx.main1() && ctx.obs.turn > 1 && ctx.attack_locks().is_empty();
                let useful = ctx.monsters(ctx.opp).is_empty() || wall(&ctx, &[]) >= 2000 || ctx.monsters(ctx.opp).iter().any(|c| c.position.attack);
                Response::new(if fights && useful && ctx.my_lp() > 1000 { 115.0 } else { 0.0 })
            }
            BATTLE_TUNED | SYNCHRO_STRIKE => self.decides(t, code),
            RAIGEKI_BREAK | KARMA_CUT => removal(t, code, Some(at)).map_or_else(Response::no, |(score, at)| Response::targeting(score, vec![at])),
            LIGHT_END_DRAGON if at.location == Location::MonsterZone => {
                let (Some(a), Some(b)) = (ctx.battle_attacker(), ctx.battle_target()) else { return Some(Response::no()) };
                let (ours, theirs) = if a.at.controller == ctx.me { (a, b) } else { (b, a) };
                let stat = ctx.battle_stat(theirs);
                let ends = ctx.my_turn() && theirs.position.attack && ours.attack + 1000 - stat >= ctx.opp_lp();
                Response::new(if (ours.attack <= stat && ours.attack + 1000 > stat) || ends { 98.0 } else { 0.0 })
            }
            // Their attack that would take it, or end the duel, turns on them.
            BARRIER_WAVE => {
                let Some((attacker, target)) = ctx.incoming_attack() else { return Some(Response::no()) };
                let lost = target.map_or(false, |c| ctx.view_data(c).is(types::SYNCHRO) && c.position.face_up && ctx.battle_stat(c) <= attacker.attack);
                let deadly = staples::at_stake(&ctx, Some(attacker)) || ctx.opp_attack_potential() >= ctx.my_lp() && target.is_none();
                let ends = attacker.defense >= ctx.opp_lp();
                Response::new(if ends { 200.0 } else if lost || deadly { 88.0 } else { 0.0 })
            }
            REANIMATION_WAVE => Response::new(92.0),
            // They wait for the turn that needs them.
            LIMIT_REVERSE | ESCAPE_FROM_DD | EMERGENCY_TELEPORT if !ctx.my_turn() => {
                let falling = staples::before_it_goes(&ctx, code, at);
                let struck = ctx.incoming_attack().map_or(false, |(a, target)| target.is_none() && (a.attack >= ctx.my_lp() || ctx.opp_attack_potential() >= ctx.my_lp()));
                falling.unwrap_or_else(|| Response::new(if struck { 60.0 } else { 0.0 }))
            }
            EMERGENCY_TELEPORT | LIGHTWAVE_TUNING => Response::no(),
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let subject = t.decision.subject.map(|c| t.ctx.canonical(c))?;
        matches!(subject, JUNK_SYNCHRON | DOPPELWARRIOR | VYLON_CUBE | SPHERE_OF_CHAOS | DD_UNICORN_KNIGHT | DANDYLION | GIANT_GERM | PETEN | MYSTIC_TOMATO).then_some(true)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let mine = member.at.controller == ctx.me;
        let code = ctx.canonical(member.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let hint = t.decision.hint;
        let data = ctx.data(code);
        let attack = data.attack.max(0) as f64;
        let place = member.at.location;
        let step = self.plan.as_ref().and_then(|p| p.steps.first().copied());
        if hint == Hint::SynchroMaterial {
            let plan = self.plan.as_ref()?;
            let used = plan.of.iter().any(|b| b.at == Some(member.at) || b.at.is_none() && b.code == code && place == Location::Hand);
            return Some(if used { 20_000.0 } else { -attack - 500.0 });
        }
        if !mine {
            return None;
        }
        // D.D. Sprite's price.
        if let Some(Step::Sprite(_, at)) = step {
            if place == Location::MonsterZone && matches!(hint, Hint::Banish | Hint::Release | Hint::None | Hint::Other(_)) && source != Some(CHAOS_SORCERER) {
                return Some(if at == Some(member.at) { 20_000.0 } else { -attack });
            }
        }
        match hint {
            Hint::Discard => Some(2000.0 - self.spare(&ctx, code)),
            Hint::ToGraveyard | Hint::ToDeck if place == Location::Hand => {
                // Back on top of the Deck: what we like to draw again.
                Some(2000.0 - self.spare(&ctx, code))
            }
            // The price of Chaos Sorcerer: used Tuners and Germs, never what comes back.
            Hint::Banish if place == Location::Graveyard => {
                let goddess = count(&ctx, Location::Extra, CHAOS_GODDESS) > 0 || ctx.face_up_on_field(ctx.me, CHAOS_GODDESS);
                let keep = match code {
                    _ if goddess && called(&ctx, code) => 4000.0,
                    _ if data.is_extra() => 1500.0,
                    PETEN if ctx.in_hand(DD_UNICORN_KNIGHT) => -500.0,
                    NECRO_GARDNA | PLAGUESPREADER => 2000.0,
                    DOPPELWARRIOR if met(&ctx, &[JUNK_SYNCHRON]) && left(&ctx, JUNK_SYNCHRON, 3) + count(&ctx, Location::Hand, JUNK_SYNCHRON) > 0 => 1500.0,
                    VYLON_PRISM | JUNK_SYNCHRON | TOP_RUNNER if count(&ctx, Location::Hand, BATTLE_TUNED) + count(&ctx, Location::SpellTrapZone, BATTLE_TUNED) > 0 => 800.0,
                    _ => attack * 0.2,
                };
                // Battle Tuned takes the strongest Tuner.
                Some(if source == Some(BATTLE_TUNED) { attack } else { -keep })
            }
            Hint::Tribute | Hint::Release if place == Location::MonsterZone => {
                if source == Some(CYBORG_DOCTOR) {
                    return Some(if code == VYLON_PRISM { 9000.0 } else { -attack });
                }
                let card = ctx.card(member.at)?;
                Some(3000.0 - stays(&ctx, card, before_battle(t)) + if code == PETEN { 600.0 } else { 0.0 })
            }
            // What Sphere of Chaos finds.
            Hint::AddToHand if place == Location::Deck => match code {
                VYLON_CUBE => Some(if count(&ctx, Location::Hand, VYLON_CUBE) == 0 { 6000.0 } else { 1000.0 }),
                CARD_TROOPER => Some(4000.0),
                PETEN => Some(3000.0),
                _ => None,
            },
            Hint::Target | Hint::SpecialSummon if matches!(place, Location::Graveyard | Location::Banished) => {
                let wanted = match step {
                    Some(Step::Junk(Some(c))) if source == Some(JUNK_SYNCHRON) => Some(c),
                    Some(Step::Knight(Some(c))) if source == Some(DD_UNICORN_KNIGHT) || place == Location::Banished => Some(c),
                    _ => None,
                };
                if let Some(wanted) = wanted {
                    return Some(if code == wanted { 20_000.0 } else { attack });
                }
                match source {
                    Some(JUNK_SYNCHRON) => Some(if code == DOPPELWARRIOR { 3000.0 } else { data.level as f64 * 100.0 }),
                    Some(CHAOS_GODDESS) => Some(attack),
                    Some(CYBORG_DOCTOR) => Some(if code == SACRED_CRANE { 5000.0 } else { attack }),
                    Some(DD_UNICORN_KNIGHT) => Some(data.level as f64 * 500.0 + attack / 10.0),
                    _ => None,
                }
            }
            // What Mystic Tomato calls.
            Hint::SpecialSummon if place == Location::Deck && source == Some(MYSTIC_TOMATO) => {
                let more = !ctx.my_turn() && ctx.monsters(ctx.opp).iter().filter(|c| c.position.attack && c.battles == 0 && ctx.obs.battle_attacker != Some(c.at)).count() > 0;
                Some(match code {
                    MYSTIC_TOMATO if more => 5000.0,
                    GIANT_GERM if ctx.in_hand(VYLON_PRISM) || more => 4000.0,
                    PETEN if ctx.in_hand(VYLON_CUBE) => 3900.0,
                    PETEN => 3000.0,
                    _ => attack,
                })
            }
            Hint::SpecialSummon if place == Location::Deck && source == Some(EMERGENCY_TELEPORT) => Some(if code == KREBONS { 5000.0 } else { attack }),
            // What goes over to them.
            _ if source == Some(CREATURE_SWAP) && place == Location::MonsterZone => {
                let card = ctx.card(member.at)?;
                Some(3000.0 - stays(&ctx, card, false) + if matches!(code, PETEN | GIANT_GERM | MYSTIC_TOMATO) { 500.0 } else { 0.0 })
            }
            _ => None,
        }
    }

    fn set_spell_trap(&self, _t: &Turn, code: u32) -> Option<bool> {
        matches!(code, LIGHTWAVE_TUNING | BATTLE_WALTZ | MIND_CONTROL).then_some(false)
    }
}
