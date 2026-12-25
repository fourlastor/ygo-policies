//! The `clock-tower` theme: small Destiny HEROes and a clock, in four plans
//! that share little but Diamond Dude. The cards we have seen of our own list
//! tell which one is played.
//!
//! - Waiting: Final Countdown, one stopper a turn, and Clock Tower Prison,
//!   behind which no stopper is needed any more. The hand-made pilot of the
//!   Countdown deck decides the clock, the locks and the covers; here are the
//!   tower, its counters and what is spared once it holds.
//! - Burning: Wave-Motion Cannon grows until all of them win at once, while
//!   the tower counts; the second tower over a full one is the blow, when
//!   Dreadmaster and two HEROes of the Graveyard win through it.
//! - Draining: Skill Drain as soon as Beast King Barbaros or Fusilier Dragon
//!   stands, Dark City behind the HEROes, bodies back out of the Graveyard.
//! - Fusing: Elemental HERO Prisma takes the name that is missing for Destiny
//!   End Dragoon, King of the Swamp stands for the WATER half of Absolute
//!   Zero, from the hand by Polymerization or from the Graveyard by Miracle
//!   Fusion.
//!
//! The hand-made pilot of the Destiny HEROes stands under all of it.
use ygo_policies::agent::{Hostile, Response, Strategy, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::countdown::Countdown;
use ygo_policies::decks::destiny_hero::DestinyHero;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use crate::common::choices::{asker, card_of};

const ABSOLUTE_ZERO: u32 = 40854197;
const ADORATION: u32 = 45170821;
const ALLURE: u32 = 1475311;
const ARMAGEDDON: u32 = 28985331;
const BARBAROS: u32 = 78651105;
const CLOCK_TOWER: u32 = 75041269;
const CYBER_VALLEY: u32 = 3657444;
const CYCLONE_BLADE: u32 = 22147147;
const DARK_CITY: u32 = 53527835;
const DASHER: u32 = 81866673;
const DEFENDER: u32 = 54749427;
const DEMISE: u32 = 48934760;
const DEPTH_AMULET: u32 = 8279188;
const DESTRUCTION: u32 = 62980542;
const DIAMOND_DUDE: u32 = 13093792;
const DOGMA: u32 = 17132130;
const DREAD_SERVANT: u32 = 36625827;
const DREADMASTER: u32 = 40591390;
const DUNKER: u32 = 93431862;
const D_COUNTER: u32 = 8698851;
const D_FORTUNE: u32 = 9201964;
const END_DRAGOON: u32 = 76263644;
const ETERNAL_DREAD: u32 = 35787450;
const FADER: u32 = 19665973;
const FEAR_MONGER: u32 = 80744121;
const FINAL_COUNTDOWN: u32 = 95308449;
const FIRES: u32 = 46173679;
const FLASHBANG: u32 = 9267769;
const FUSILIER: u32 = 51632798;
const FUTURE_FUSION: u32 = 77565204;
const GOLDEN_APPLES: u32 = 42671151;
const GRAVITY_BIND: u32 = 85742772;
const GREPHER: u32 = 14536035;
const HALF_OR_NOTHING: u32 = 15552258;
const KING: u32 = 79109599;
const MALICIOUS: u32 = 9411399;
const MESSENGER: u32 = 44656491;
const MIRACLE_FUSION: u32 = 45906428;
const MIRAGE: u32 = 15294090;
const NIGHTMARE_WHEEL: u32 = 54704216;
const PLASMA: u32 = 83965310;
const POLYMERIZATION: u32 = 24094653;
const POT_OF_DUALITY: u32 = 98645731;
const PRISMA: u32 = 89312388;
const PYRO_CLOCK: u32 = 1082946;
const ROAR: u32 = 36361633;
const SATELLITE: u32 = 50400231;
const SCARECROW: u32 = 18964575;
const SHINING: u32 = 22061412;
const SIGNAL: u32 = 35464895;
const SKILL_DRAIN: u32 = 82732705;
const STEELCAGE: u32 = 58775978;
const STRATOS: u32 = 40044918;
const SWORDS: u32 = 72302403;
const TERRAFORMING: u32 = 73628505;
const TIME_MACHINE: u32 = 80987696;
const TORNADO: u32 = 3642509;
const TRADE_IN: u32 = 38120068;
const TRINITY: u32 = 46759931;
const UPSTART: u32 = 70368879;
const VISER_DES: u32 = 56043446;
const WAVE_CANNON: u32 = 38992735;
const DESTINY_HERO: u16 = 0xc008;

const WAITS: &[u32] = &[FINAL_COUNTDOWN, SCARECROW, FADER, CYBER_VALLEY, STEELCAGE, POT_OF_DUALITY, UPSTART, PYRO_CLOCK, GOLDEN_APPLES, HALF_OR_NOTHING, DEMISE, ROAR, GRAVITY_BIND];
const DRAINS: &[u32] = &[BARBAROS, FUSILIER, DARK_CITY, SKILL_DRAIN, FEAR_MONGER, SIGNAL, TIME_MACHINE, D_COUNTER, CYCLONE_BLADE, GREPHER, MIRAGE, ALLURE];
/// The hand-made Countdown pilot answers with these.
const COVERS: &[u32] = &[ROAR, CYBER_VALLEY, SCARECROW, FADER, GRAVITY_BIND];

#[derive(Clone, Copy, PartialEq)]
enum Plan {
    Wait,
    Burn,
    Drain,
    Fuse,
}

#[derive(Clone, Default)]
pub struct Pilot {
    countdown: Countdown,
    /// Our Wave-Motion Cannons and the turn we first saw them.
    cannons: Vec<(CardRef, u32)>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<DestinyHero>::default()]))
}

fn code_of(ctx: &Ctx, c: &CardView) -> u32 {
    c.code.map_or(0, |code| ctx.canonical(code))
}

fn plan(ctx: &Ctx) -> Plan {
    if !ctx.pile(ctx.me, Location::Extra).is_empty() {
        return Plan::Fuse;
    }
    let places = [Location::Hand, Location::SpellTrapZone, Location::MonsterZone, Location::Graveyard, Location::Banished];
    let count = |of: &[u32]| places.iter().flat_map(|at| ctx.pile(ctx.me, *at)).filter(|c| of.contains(&code_of(ctx, c))).count();
    match (count(WAITS), count(DRAINS)) {
        (0, 0) => Plan::Burn,
        (w, d) if w >= d => Plan::Wait,
        _ => Plan::Drain,
    }
}

fn is_hero(ctx: &Ctx, code: u32) -> bool {
    let d = ctx.data(code);
    d.is_monster() && d.in_set(DESTINY_HERO)
}

/// Our tower's Clock Counters, if it stands.
fn clocks(ctx: &Ctx) -> Option<u32> {
    ctx.spell_traps(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, CLOCK_TOWER)).map(|c| c.counters)
}

/// The tower takes the battle damage from us.
fn safe(ctx: &Ctx) -> bool {
    clocks(ctx).map_or(false, |n| n >= 4)
}

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.spell_traps(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, code))
}

/// We can still attack this turn.
fn before_battle(t: &Turn) -> bool {
    t.ctx.my_turn() && t.ctx.main1() && t.has(ChoiceKind::EnterBattle) && t.ctx.attack_locks().is_empty()
}

/// Damage of these attacks through their monsters.
fn through(ctx: &Ctx, mut attacks: Vec<i32>) -> i32 {
    attacks.sort_unstable();
    let mut foes: Vec<(i32, bool)> = ctx
        .monsters(ctx.opp)
        .into_iter()
        .map(|c| (if c.known() { ctx.battle_stat(c) } else { 1500 }, c.position.face_up && c.position.attack))
        .collect();
    foes.sort_by_key(|f| -f.0);
    let mut damage = 0;
    for (stat, open) in foes {
        let Some(k) = attacks.iter().position(|a| *a > stat) else { return damage };
        let a = attacks.remove(k);
        damage += if open { a - stat } else { 0 };
    }
    damage + attacks.iter().sum::<i32>()
}

/// What Dreadmaster and two HEROes of the Graveyard deal this turn if a second
/// tower breaks the full one.
fn blow(ctx: &Ctx) -> i32 {
    if !safe(ctx) {
        return 0;
    }
    let mut dead: Vec<i32> = ctx.graveyard(ctx.me).iter().map(|c| code_of(ctx, c)).filter(|c| is_hero(ctx, *c) && !matches!(*c, DREADMASTER | DOGMA | PLASMA)).map(|c| ctx.data(c).attack).collect();
    dead.sort_unstable_by(|a, b| b.cmp(a));
    let ours: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && is_hero(ctx, code_of(ctx, c))).collect();
    dead.truncate(2usize.min(4usize.saturating_sub(ours.len())));
    let all: i32 = dead.iter().sum::<i32>() + ours.iter().map(|c| ctx.view_data(c).attack).sum::<i32>();
    let mut attacks = dead;
    attacks.extend(ours.iter().filter(|c| ctx.can_attack(c) && c.position.attack).map(|c| c.attack));
    attacks.push(all);
    // Under Messenger of Peace the big ones stay at home.
    if up(ctx, MESSENGER) {
        attacks.retain(|a| *a < 1500);
    }
    through(ctx, attacks)
}

impl Pilot {
    /// The clock runs: the hand-made pilot has no use for another copy.
    fn ticking(&self, ctx: &Ctx) -> bool {
        ctx.count_in(ctx.me, Location::Graveyard, FINAL_COUNTDOWN) > 0
            && ctx.count_in(ctx.me, Location::Hand, FINAL_COUNTDOWN) <= 1
            && self.countdown.value(ctx, FINAL_COUNTDOWN) == Some(0)
    }

    /// What our cannons would deal now.
    fn charge(&mut self, ctx: &Ctx) -> i32 {
        let there: Vec<CardRef> = ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, WAVE_CANNON)).map(|c| c.at).collect();
        self.cannons.retain(|(at, _)| there.contains(at));
        for at in there {
            if !self.cannons.iter().any(|(k, _)| *k == at) {
                self.cannons.push((at, ctx.obs.turn));
            }
        }
        self.cannons.iter().map(|(_, since)| (ctx.obs.turn.saturating_sub(*since) / 2) as i32 * 1000).sum()
    }

    /// What Destiny End Dragoon or his halves still need from the hand.
    fn halves(ctx: &Ctx) -> usize {
        [DOGMA, PLASMA].iter().filter(|c| ctx.in_hand(**c)).count()
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        if plan(ctx) == Plan::Wait {
            if let Some(v) = self.countdown.value(ctx, code) {
                return Some(v);
            }
        }
        Some(match code {
            END_DRAGOON => 4200,
            ABSOLUTE_ZERO => 3400,
            TORNADO | TRINITY => 3000,
            ADORATION => 2900,
            SHINING => 2700,
            CLOCK_TOWER => if clocks(ctx).is_some() { 900 } else { 2600 },
            WAVE_CANNON => 2200,
            DARK_CITY => if up(ctx, DARK_CITY) { 500 } else { 1900 },
            SKILL_DRAIN => if up(ctx, SKILL_DRAIN) { 300 } else { 2300 },
            BARBAROS | FUSILIER => 2400,
            POLYMERIZATION => 1700,
            PRISMA => 2100,
            KING => 1700,
            STRATOS => 2200,
            DASHER if ctx.in_hand(DASHER) => 700,
            MALICIOUS if ctx.in_hand(MALICIOUS) => 600,
            DREADMASTER if ctx.in_hand(DREADMASTER) => 500,
            ETERNAL_DREAD => 1300,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = card_of(t, c) else { return false };
        if c.kind != ChoiceKind::Activate {
            return false;
        }
        let from_field = c.at().map(|a| a.location) == Some(Location::SpellTrapZone) && c.at().and_then(|at| ctx.card(at)).map_or(false, |c| c.position.face_up);
        match code {
            // One tower at a time, but for the blow.
            CLOCK_TOWER if clocks(&ctx).is_some() => blow(&ctx) < ctx.opp_lp().min(6000),
            DARK_CITY => up(&ctx, DARK_CITY),
            TERRAFORMING => {
                let field = up(&ctx, DARK_CITY) || ctx.in_hand(DARK_CITY) || ctx.in_hand(CLOCK_TOWER);
                field || (clocks(&ctx).is_some() && blow(&ctx) < ctx.opp_lp().min(6000))
            }
            // All of them at once, when that wins.
            WAVE_CANNON if from_field => {
                let heroes = ctx.hand().iter().filter(|c| is_hero(&ctx, code_of(&ctx, c))).count() as i32;
                let dunker = if ctx.face_up_on_field(ctx.me, DUNKER) { 500 * heroes } else { 0 };
                let charge: i32 = self.cannons.iter().map(|(_, since)| (ctx.obs.turn.saturating_sub(*since) / 2) as i32 * 1000).sum();
                charge + dunker < ctx.opp_lp()
            }
            // Behind a full tower they are kept for the day it falls.
            STEELCAGE | SWORDS if !from_field => safe(&ctx),
            MESSENGER if !from_field => safe(&ctx) || up(&ctx, MESSENGER),
            CYCLONE_BLADE => ctx.spell_traps(ctx.opp).is_empty(),
            KING => ctx.in_hand(POLYMERIZATION),
            TRADE_IN => Self::halves(&ctx) == 2 && ctx.in_hand(POLYMERIZATION),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let plan = plan(&ctx);
        let charge = self.charge(&ctx);
        if t.decision.kind != DecisionKind::Idle {
            return if plan == Plan::Wait { self.countdown.main_phase(t) } else { None };
        }
        // The Spell Diamond Dude found costs nothing.
        let found = t.find_where(|c| {
            c.kind == ChoiceKind::Activate
                && c.at().map_or(false, |a| a.location == Location::Graveyard && a.controller == ctx.me)
                && c.code().map_or(false, |k| ctx.data(k).is_spell() && !matches!(ctx.canonical(k), FINAL_COUNTDOWN | MIRACLE_FUSION))
        });
        if let Some(i) = found {
            return t.pick(i);
        }
        for code in [CLOCK_TOWER, DARK_CITY, TERRAFORMING] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        if plan == Plan::Wait {
            if let Some(i) = t.activate_from(DIAMOND_DUDE, Location::MonsterZone) {
                return t.pick(i);
            }
            return self.countdown.main_phase(t);
        }
        for code in [WAVE_CANNON, MESSENGER] {
            if !(code == MESSENGER && up(&ctx, MESSENGER)) {
                if let Some(i) = t.activate_from(code, Location::Hand) {
                    return t.pick(i);
                }
            }
        }
        if charge > 0 {
            if let Some(i) = t.activate_from(WAVE_CANNON, Location::SpellTrapZone) {
                return t.pick(i);
            }
        }
        if plan == Plan::Drain {
            // The big ones stand: now their Summon costs them nothing.
            let big = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && matches!(code_of(&ctx, c), BARBAROS | FUSILIER) && c.attack < 2800);
            if big && !up(&ctx, SKILL_DRAIN) && ctx.my_lp() > 1500 {
                if let Some(i) = t.activate(SKILL_DRAIN) {
                    return t.pick(i);
                }
            }
        }
        if plan == Plan::Fuse {
            if let Some(i) = t.activate_from(PRISMA, Location::MonsterZone) {
                return t.pick(i);
            }
            if let Some(i) = t.activate_from(END_DRAGOON, Location::MonsterZone) {
                // His effect against what his attack would bring.
                let best = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).max_by_key(|c| c.attack);
                if let Some(best) = best {
                    let attacks = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c) && c.position.attack).map(|c| c.attack).collect();
                    let battle = if before_battle(t) { through(&ctx, attacks) } else { 0 };
                    if best.attack >= battle || best.attack >= 3000 || best.attack >= ctx.opp_lp() {
                        return t.pick_targeting(i, vec![best.at]);
                    }
                }
            }
            for code in [KING, FUTURE_FUSION, TRADE_IN] {
                if let Some(i) = t.activate(code) {
                    return t.pick(i);
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let normal = c.kind == ChoiceKind::NormalSummon;
        let plan = plan(&ctx);
        let strong = ctx.opp_best_attack();
        let held = safe(&ctx) || up(&ctx, MESSENGER) || up(&ctx, SWORDS) || up(&ctx, STEELCAGE);
        if plan == Plan::Wait {
            return match code {
                // Cyber Valley first where something gets through the locks.
                DIAMOND_DUDE => {
                    let pressed = !held && !ctx.monsters(ctx.opp).is_empty();
                    Some((normal && !ctx.face_up_on_field(ctx.me, DIAMOND_DUDE)).then_some(if pressed { 150.0 } else { 250.0 }))
                }
                DREADMASTER => Some(None),
                _ => self.countdown.summon_score(t, c),
            };
        }
        Some(match (normal, code) {
            (true, STRATOS) => Some(2300.0),
            (true, PRISMA) => Some(if Self::halves(&ctx) >= 1 { 2400.0 } else { 2100.0 }),
            (true, BARBAROS) => Some(if up(&ctx, SKILL_DRAIN) { 3600.0 } else if strong < 1900 { 2250.0 } else { 1500.0 }),
            (true, FUSILIER) => Some(if up(&ctx, SKILL_DRAIN) { 3500.0 } else if ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, SKILL_DRAIN)) { 2260.0 } else { 700.0 }),
            (false, BARBAROS | FUSILIER) => None,
            (true, DREAD_SERVANT) if clocks(&ctx).map_or(false, |n| (1..4).contains(&n)) => Some(1950.0),
            (true, DUNKER) => (ctx.in_hand(DASHER) || ctx.in_hand(MALICIOUS) || ctx.opp_lp() <= 1500).then_some(1900.0),
            (false, DUNKER) => Some(1500.0),
            (true, VISER_DES) => (strong >= 1900 && held).then_some(1980.0),
            (true, ARMAGEDDON) => Some(1920.0),
            (true, SATELLITE) => (held && !ctx.monsters(ctx.me).is_empty()).then_some(1700.0),
            (true, DASHER) => {
                let cheap = ctx.monsters(ctx.me).iter().any(|c| ctx.view_data(c).attack <= 1000);
                (cheap && before_battle(t)).then_some(2150.0)
            }
            (false, FEAR_MONGER) => Some(1550.0),
            (true, FEAR_MONGER) => {
                // Destroyed in battle he brings back a better one.
                let back = ctx.graveyard(ctx.me).iter().any(|c| matches!(code_of(&ctx, c), DASHER | MALICIOUS | DIAMOND_DUDE));
                (back && up(&ctx, DARK_CITY) && before_battle(t) && strong > 0 && strong < 2000).then_some(1700.0)
            }
            (_, KING | MALICIOUS | DREADMASTER | DOGMA | PLASMA) => None,
            _ => return None,
        })
    }

    fn wants_battle(&self, t: &Turn) -> Option<bool> {
        (plan(&t.ctx) == Plan::Wait).then_some(false)
    }

    fn attack_trick(&self, ctx: &Ctx, c: &CardView) -> i32 {
        let hero = is_hero(ctx, code_of(ctx, c));
        if hero && up(ctx, DARK_CITY) && ctx.monsters(ctx.opp).iter().any(|f| f.position.face_up && f.position.attack && f.attack > c.attack) { 1000 } else { 0 }
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        let code = card_of(t, c)?;
        let plan = plan(&ctx);
        let attack = ctx.incoming_attack();
        let theirs = !ctx.my_turn();
        let hurt = attack.map_or(0, |(a, b)| match b {
            None => a.attack,
            Some(b) if b.position.face_up && b.position.attack => (a.attack - b.attack).max(0),
            _ => 0,
        });
        if COVERS.contains(&code) {
            return if safe(&ctx) && code != CYBER_VALLEY { Some(Response::no()) } else { self.countdown.chain(t, i) };
        }
        Some(match code {
            ETERNAL_DREAD => Response::new(if clocks(&ctx).map_or(false, |n| n < 4) { 92.0 } else { 0.0 }),
            DEMISE => Response::new(if clocks(&ctx).is_none() { 92.0 } else { 0.0 }),
            PYRO_CLOCK => Response::new(if plan == Plan::Wait && self.ticking(&ctx) { 91.0 } else { 0.0 }),
            GOLDEN_APPLES | DREADMASTER => Response::new(120.0),
            HALF_OR_NOTHING => Response::new(if theirs && !safe(&ctx) && hurt >= 1000 { 93.0 } else { 0.0 }),
            DEPTH_AMULET => {
                let spare = ctx.hand().iter().any(|c| matches!(code_of(&ctx, c), DASHER | MALICIOUS | CLOCK_TOWER)) || ctx.hand_size(ctx.me) >= 2;
                Response::new(if theirs && !safe(&ctx) && spare && hurt >= 900 { 84.0 } else { 0.0 })
            }
            D_FORTUNE => {
                let coming: i32 = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up && c.position.attack && ctx.can_attack(c)).map(|c| c.attack).sum();
                Response::new(if !safe(&ctx) && hurt > 0 && hurt.max(coming) >= 1500 { 86.0 } else { 0.0 })
            }
            FLASHBANG => Response::new(if safe(&ctx) { 0.0 } else { 90.0 }),
            NIGHTMARE_WHEEL if safe(&ctx) && attack.is_some() => Response::no(),
            // He breaks our tower only where the blow would follow.
            DREAD_SERVANT => {
                let heroes = ctx.graveyard(ctx.me).iter().filter(|c| is_hero(&ctx, code_of(&ctx, c))).count();
                Response::new(if c.at().map(|a| a.location) == Some(Location::MonsterZone) || (safe(&ctx) && heroes >= 3) { 120.0 } else { 0.0 })
            }
            SKILL_DRAIN => {
                let ours = ctx.monsters(ctx.me).iter().any(|c| matches!(code_of(&ctx, c), BARBAROS | FUSILIER));
                let effects = ctx.monsters(ctx.opp).iter().filter(|c| c.known() && c.position.face_up && c.attack >= 1800).count();
                let go = !up(&ctx, SKILL_DRAIN) && ctx.my_lp() > 1500;
                match t.hostile_top() {
                    Hostile::Link(link) if go && link.source.location == Location::MonsterZone => Response::new(95.0),
                    _ => Response::new(if go && (ours || effects >= 1) { 88.0 } else { 0.0 }),
                }
            }
            // In their turn it is ours that fell.
            TIME_MACHINE => Response::new(if theirs { 88.0 } else { 0.0 }),
            SIGNAL => Response::new(90.0),
            STRATOS | ARMAGEDDON | VISER_DES | FEAR_MONGER | DASHER | END_DRAGOON => Response::new(120.0),
            MIRAGE => Response::new(100.0),
            FIRES => {
                // Two bodies at the end of their turn for the one who asks for three.
                let asks = Self::halves(&ctx) >= 1 && theirs && ctx.phase() == Some(Phase::End) && ctx.free_monster_zones(ctx.me) >= 2;
                let wall = theirs && attack.map_or(false, |(_, b)| b.is_none()) && hurt >= 1500;
                Response::new(if asks || wall { 86.0 } else { 0.0 })
            }
            DESTRUCTION => Response::new(if ctx.my_lp() >= 5500 && ctx.in_hand(MIRACLE_FUSION) && theirs { 60.0 } else { 0.0 }),
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        // Messenger of Peace is not paid for on the turn of the blow.
        let subject = t.decision.subject.map(|c| ctx.canonical(c));
        (subject == Some(MESSENGER)).then(|| !(ctx.in_hand(CLOCK_TOWER) && safe(&ctx)))
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            FADER | CYBER_VALLEY | DEFENDER => Some(Position::FACE_UP_DEFENSE),
            DREADMASTER => Some(Position::FACE_UP_ATTACK),
            k if ctx.data(k).is_extra() && ctx.my_turn() => Some(Position::FACE_UP_ATTACK),
            k if ctx.my_turn() && asker(t) == Some(DREADMASTER) && ctx.data(k).attack >= 1000 => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(m.code?);
        let by = asker(t);
        // The turn that Pyro Clock of Destiny adds is the countdown's.
        if by == Some(PYRO_CLOCK) {
            return Some(if code == FINAL_COUNTDOWN { 9000.0 } else { 0.0 });
        }
        if m.at.controller != ctx.me {
            return None;
        }
        let plan = plan(&ctx);
        let missing = |k: u32| !ctx.in_hand(k);
        if m.at.location == Location::Extra && matches!(by, Some(PRISMA | FUTURE_FUSION)) {
            return Some(match code {
                ABSOLUTE_ZERO if by == Some(FUTURE_FUSION) && ctx.in_hand(MIRACLE_FUSION) => 9500.0,
                END_DRAGOON => 9000.0,
                _ => 1000.0,
            });
        }
        match t.decision.hint {
            Hint::AddToHand if plan == Plan::Wait && code == CLOCK_TOWER && clocks(&ctx).is_none() && missing(CLOCK_TOWER) => {
                Some(if self.ticking(&ctx) || ctx.in_hand(FINAL_COUNTDOWN) { 8000.0 } else { 2800.0 })
            }
            Hint::AddToHand if plan == Plan::Wait => self.countdown.select(t, m),
            // Prisma sends the half we do not hold.
            Hint::ToGraveyard if by == Some(PRISMA) => Some(if missing(code) { 5000.0 } else { 1000.0 }),
            Hint::ToGraveyard if m.at.location == Location::Deck => Some(match code {
                MALICIOUS if ctx.count_in(ctx.me, Location::Graveyard, MALICIOUS) == 0 && ctx.count_in(ctx.me, Location::Banished, MALICIOUS) == 0 => 5000.0,
                DASHER => 4500.0,
                DIAMOND_DUDE => 2000.0,
                _ => 1000.0,
            }),
            Hint::AddToHand if by == Some(STRATOS) => Some(match code {
                PRISMA => 5000.0,
                DIAMOND_DUDE => 4500.0,
                DUNKER => 4000.0,
                DASHER if plan == Plan::Drain => 4200.0,
                MALICIOUS => 3500.0,
                _ => 1000.0,
            }),
            Hint::Discard if by == Some(TRADE_IN) || matches!(code, DOGMA | PLASMA) => Some(if ctx.count_in(ctx.me, Location::Hand, code) >= 2 { 2500.0 } else { 800.0 }),
            // What brings Destiny End Dragoon back is the least use of the Graveyard.
            Hint::Banish if by == Some(END_DRAGOON) || m.at.location == Location::Graveyard && is_hero(&ctx, code) => {
                let grave = if m.at.location == Location::Graveyard { 5000.0 } else { 0.0 };
                Some(grave + match code {
                    DEFENDER | FEAR_MONGER => 900.0,
                    DOGMA | PLASMA => 800.0,
                    DIAMOND_DUDE => 500.0,
                    _ => 100.0,
                })
            }
            Hint::SpecialSummon if by == Some(SIGNAL) => Some(match code {
                FEAR_MONGER if ctx.graveyard(ctx.me).iter().any(|c| matches!(code_of(&ctx, c), DASHER | DIAMOND_DUDE | MALICIOUS)) => 5000.0,
                DEFENDER => 4000.0,
                DIAMOND_DUDE => 3500.0,
                _ => 1000.0,
            }),
            Hint::SpecialSummon if m.at.location == Location::Graveyard && is_hero(&ctx, code) => Some(ctx.data(code).attack as f64),
            Hint::FusionMaterial => Some(match code {
                MALICIOUS => 5000.0,
                KING => 4500.0,
                FEAR_MONGER | DEFENDER | DIAMOND_DUDE => 4000.0,
                DOGMA | PLASMA => 3800.0,
                PRISMA => 3500.0,
                STRATOS => 3000.0,
                _ => 0.0,
            }),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        match plan(&ctx) {
            Plan::Wait if ctx.data(code).is_trap() && !matches!(code, ETERNAL_DREAD | PYRO_CLOCK | HALF_OR_NOTHING | DEMISE | GOLDEN_APPLES) => self.countdown.set_spell_trap(t, code),
            _ if matches!(code, CLOCK_TOWER | DARK_CITY | WAVE_CANNON | MESSENGER | STEELCAGE | SWORDS | FINAL_COUNTDOWN | POLYMERIZATION | MIRACLE_FUSION | TRADE_IN) => Some(false),
            _ => None,
        }
    }
}
