//! The `dark-scorpions` theme: small DARK Warriors who each do something when
//! they deal battle damage.
//!
//! What the deck wants: an open way for 1000 to 1400 ATK. So one monster in
//! the way is removed even when it is not worth a card by itself, all the
//! thieves come down first (Marauding Captain, Trident Warrior, Mustering
//! beside Don Zaloog, Inferno Reckless Summon for the other Dons), and the
//! attacks go in the order of what they take: Cliff while Set cards are
//! there, then Don Zaloog, then the search of Meanae.
//!
//! robbery: behind Messenger of Peace, Gravity Bind and Level Limit - Area B
//! the hits are direct ones: Cyber Tutu, Goblin Black Ops, or whom Magic Hole
//! Golem sends, Mataza twice; Robbin' Goblin makes each a card.
use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Position};
use ygo_policies::tactics;

const SQUARE_ONE: u32 = 47453433;
const SOLDIER: u32 = 72989439;
const SORCERER: u32 = 9596126;
const COMMAND: u32 = 10375182;
const COMRADE: u32 = 83602069;
const TUTU: u32 = 49375719;
const ARMED: u32 = 65192027;
const CRUSADER: u32 = 91596726;
const CHICK: u32 = 61587183;
const CLIFF: u32 = 6967870;
const GORG: u32 = 48768179;
const MEANAE: u32 = 74153887;
const BURGLARS: u32 = 40933924;
const DON: u32 = 76922029;
const EXILED: u32 = 74131780;
const FREED: u32 = 49681811;
const BLACK_OPS: u32 = 66707058;
const BIND: u32 = 85742772;
const HIDDEN: u32 = 2047519;
const RECKLESS: u32 = 12247206;
const SOLIDARITY: u32 = 86780027;
const LEVEL_LIMIT: u32 = 3136426;
const VORTEX: u32 = 69162969;
const GOLEM: u32 = 82458280;
const CAPTAIN: u32 = 2460565;
const MATAZA: u32 = 22609617;
const MESSENGER: u32 = 44656491;
const MUSTERING: u32 = 68191243;
const PLASMA: u32 = 18161786;
const TOMATO: u32 = 83011277;
const PENGUIN: u32 = 93920745;
const RAIZA: u32 = 73125233;
const ARMY: u32 = 32807846;
const ROBBIN: u32 = 88279736;
const SMASHING: u32 = 97169186;
const TAKER: u32 = 81510157;
const REAPER: u32 = 23205979;
const NINJA: u32 = 41006930;
const FORCES: u32 = 403847;
const BANDIT: u32 = 99351431;
const RETURNING: u32 = 95281259;
const TRIDENT: u32 = 20474741;
const MARAUDER: u32 = 40225398;
const ZOMBYRA: u32 = 88472456;
const FUHMA: u32 = 21887179;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |code| ctx.canonical(code))
}

fn thief(code: u32) -> bool {
    matches!(code, DON | MEANAE | CLIFF | CHICK | GORG | BURGLARS)
}

/// The Synchro Monsters many decks make.
fn extra_value(code: u32) -> Option<i32> {
    Some(match code {
        44508094 => 2800, // Stardust Dragon
        23693634 => 2800, // Colossal Fighter
        97204936 => 2600, // Gaia Knight
        50321796 => 2700, // Brionac
        73580471 => 2000, // Black Rose Dragon
        _ => return None,
    })
}

/// The field changed under our attack: not into what it does not beat.
fn declined(ctx: &Ctx, m: &Member) -> Option<f64> {
    let (attacker, target) = (ctx.battle_attacker()?, ctx.card(m.at)?);
    let beaten = matches!(tactics::default_outcome(ctx, attacker, target, 0), Outcome::Win { .. });
    (attacker.at.controller == ctx.me && !beaten).then_some(-1000.0)
}

/// Locks of ours, or theirs, that keep Level 4 and higher from attacking.
fn level_lock(ctx: &Ctx) -> bool {
    [BIND, LEVEL_LIMIT].iter().any(|c| ctx.face_up_on_field(ctx.me, *c) || ctx.face_up_on_field(ctx.opp, *c))
}

/// ATK of a monster of the hand once it stands beside what is there.
fn strength(ctx: &Ctx, code: u32) -> i32 {
    let data = ctx.data(code);
    let warrior = data.race & races::WARRIOR != 0;
    let up = |code: u32| if ctx.face_up_on_field(ctx.me, code) { ctx.count_in(ctx.me, Location::SpellTrapZone, code).max(1) as i32 } else { 0 };
    let beside = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && ctx.view_data(c).race & races::WARRIOR != 0).count() as i32;
    let mut attack = data.attack.max(0);
    if warrior {
        attack += up(FORCES) * 200 * (beside + 1);
        let lies: Vec<_> = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).is_monster()).collect();
        if !lies.is_empty() && lies.iter().all(|c| ctx.view_data(c).race & races::WARRIOR != 0) {
            attack += up(SOLIDARITY) * 800;
        }
        attack += 400 * ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && matches!(code_of(ctx, c), COMMAND | COMRADE)).count() as i32;
        attack += if matches!(code, COMMAND | COMRADE) { 400 } else { 0 };
    }
    if data.attribute & attributes::DARK != 0 && (ctx.face_up_on_field(ctx.me, PLASMA) || ctx.face_up_on_field(ctx.opp, PLASMA)) {
        attack += 500;
    }
    attack
}

/// Could this monster attack if the way were open?
fn free_to_attack(ctx: &Ctx, level: u32, attack: i32) -> bool {
    let peace = ctx.face_up_on_field(ctx.me, MESSENGER) || ctx.face_up_on_field(ctx.opp, MESSENGER);
    !(level_lock(ctx) && level >= 4) && !(peace && attack >= 1500)
}

/// What a hit of this monster at the player is worth, in cards.
fn hit(ctx: &Ctx, code: u32, attack: i32) -> f64 {
    let hand = ctx.hand_size(ctx.opp);
    let robbed = if hand > 0 { ctx.count_in(ctx.me, Location::SpellTrapZone, ROBBIN) as f64 * f64::from(u8::from(ctx.face_up_on_field(ctx.me, ROBBIN))) } else { 0.0 };
    let backrow = !ctx.spell_traps(ctx.opp).is_empty();
    let field = !ctx.monsters(ctx.opp).is_empty() || backrow;
    let own = match code {
        DON => if hand > 0 { 1.0 } else { 0.3 },
        MEANAE => 0.9,
        CLIFF => if backrow { 1.0 } else { 0.2 },
        CHICK | GORG => if field { 0.8 } else { 0.1 },
        BURGLARS => 0.2,
        REAPER => if hand > 0 { 1.0 } else { 0.0 },
        _ => 0.0,
    };
    let once = f64::from(attack.max(0)) / 1600.0 + own + robbed;
    if code == MATAZA { once * 2.0 } else { once }
}

/// One monster stands in the way of thieves who are ready: what removes it
/// is worth its card, whatever the monster is.
fn opens(t: &Turn) -> bool {
    let ctx = t.ctx;
    if !ctx.main1() || !t.has(ChoiceKind::EnterBattle) || ctx.monsters(ctx.opp).len() != 1 {
        return false;
    }
    let ready: f64 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| hit(&ctx, code_of(&ctx, c), c.attack)).sum();
    let next = t
        .choices()
        .filter(|(_, c)| c.kind == ChoiceKind::NormalSummon)
        .filter_map(|(_, c)| c.code())
        .map(|c| ctx.canonical(c))
        .filter(|c| ctx.data(*c).tributes() == 0)
        .map(|c| hit(&ctx, c, ctx.data(c).attack))
        .fold(0.0, f64::max);
    ready + next >= 1.7
}

impl Pilot {
    /// Which Warrior the hand and the field want next.
    fn wanted(&self, ctx: &Ctx, code: u32) -> f64 {
        let has = |code: u32| ctx.in_hand(code) || ctx.face_up_on_field(ctx.me, code);
        let company = ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4 && !ctx.is(c, CAPTAIN));
        let thieves = ctx.hand().iter().filter(|c| matches!(code_of(ctx, c), MEANAE | CLIFF | CHICK | GORG | BURGLARS)).count();
        let walled = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.attack >= 1500);
        let locked = level_lock(ctx) || ctx.face_up_on_field(ctx.me, MESSENGER);
        let base = match code {
            MUSTERING if has(DON) && thieves >= 1 => 5200.0,
            MUSTERING => 1500.0,
            CAPTAIN if company => 5000.0,
            TUTU if locked => 4900.0,
            MATAZA if locked || ctx.face_up_on_field(ctx.me, PLASMA) => 4800.0,
            EXILED if walled => 4700.0,
            DON => 4600.0,
            CLIFF if !ctx.spell_traps(ctx.opp).is_empty() => 4000.0,
            MEANAE => 3900.0,
            MATAZA | TUTU => 3800.0,
            CAPTAIN => 3700.0,
            COMMAND | TRIDENT => 3600.0,
            CLIFF | CHICK => 3000.0,
            EXILED => 2800.0,
            BURGLARS => 1000.0,
            GORG => 1200.0,
            _ => 1500.0 + f64::from(ctx.data(code).attack) / 10.0,
        };
        if ctx.in_hand(code) { base - 2500.0 } else { base }
    }

    /// Whom another card brings to the field now.
    fn brought(&self, ctx: &Ctx, code: u32) -> f64 {
        let open = ctx.monsters(ctx.opp).is_empty();
        if !ctx.my_turn() {
            // He stands through their turn first.
            return match code {
                MEANAE => 3000.0,
                GOLEM => 2900.0,
                DON => 2700.0,
                CAPTAIN => 1500.0,
                _ => f64::from(ctx.data(code).defense.max(ctx.data(code).attack)),
            };
        }
        let data = ctx.data(code);
        match code {
            CAPTAIN if ctx.face_up_on_field(ctx.me, CAPTAIN) => 3500.0,
            DON => 3400.0,
            COMMAND => 3000.0,
            _ => 1500.0 * hit(ctx, code, data.attack) + if open { 0.0 } else { f64::from(data.attack) } + if data.race & races::WARRIOR != 0 { 1.0 } else { 0.0 },
        }
    }

    /// How gladly a card of the hand pays a cost.
    fn thrown(&self, ctx: &Ctx, code: u32) -> f64 {
        let twin = ctx.count_in(ctx.me, Location::Hand, code) > 1;
        match code {
            GORG => 3000.0,
            BURGLARS => 2800.0,
            MUSTERING if !ctx.in_hand(DON) && !ctx.face_up_on_field(ctx.me, DON) => 2000.0,
            CHICK => 1500.0,
            _ if twin => 1800.0,
            _ => -f64::from(value(self, ctx, Some(code), None)),
        }
    }

    /// Whom Magic Hole Golem sends past their monsters, and what for.
    fn sent(ctx: &Ctx) -> Option<(f64, CardView)> {
        ctx.monsters(ctx.me)
            .into_iter()
            .filter(|c| c.position.face_up && c.position.attack && ctx.can_attack(c) && !ctx.is(c, GOLEM))
            .filter(|c| free_to_attack(ctx, c.level, c.attack / 2))
            .map(|c| (hit(ctx, code_of(ctx, c), c.attack / 2), c.clone()))
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }
}

impl Strategy for Pilot {
    /// Monster Reborn waits for a body that is worth it.
    fn saves_reborn(&self) -> bool {
        true
    }

    /// No third body into a card that destroys them all.
    fn holds_back(&self) -> bool {
        true
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let robbery = ctx.face_up_on_field(ctx.me, ROBBIN);
        Some(match code {
            DON => 2200,
            MEANAE => 1900,
            CLIFF => 1700,
            CHICK => 1600,
            GORG => 1900,
            BURGLARS => 1100,
            CAPTAIN => 1900,
            MATAZA => if robbery { 2300 } else { 1900 },
            TUTU => if robbery { 2200 } else { 1600 },
            GOLEM => 1800,
            BLACK_OPS => 1700,
            SOLDIER => 3200,
            ARMED => 3000,
            SORCERER => 2700,
            FREED => 2500,
            ZOMBYRA => 2000,
            MESSENGER | BIND | LEVEL_LIMIT => 2200,
            ROBBIN => 1900,
            FORCES => 1700,
            PLASMA => 1700,
            ARMY => 1900,
            RETURNING => 1600,
            _ => return extra_value(code),
        })
    }

    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = c.code().map(|code| ctx.canonical(code)) else { return false };
        if c.at().map_or(true, |at| at.controller != ctx.me) {
            return false;
        }
        let hand = c.at().map(|at| at.location) == Some(Location::Hand);
        match code {
            // The second of a lock adds nothing while the first one stands.
            MESSENGER | BIND | LEVEL_LIMIT | PLASMA if hand => ctx.face_up_on_field(ctx.me, code),
            MUSTERING if c.kind == ChoiceKind::Activate => {
                !ctx.hand().iter().any(|c| matches!(code_of(&ctx, c), MEANAE | CLIFF | CHICK | GORG | BURGLARS))
            }
            // For a hit that comes this turn.
            BANDIT if c.kind == ChoiceKind::Activate => ctx.hand_size(ctx.opp) == 0 || !t.has(ChoiceKind::EnterBattle)
                || (!ctx.monsters(ctx.opp).is_empty() && !ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, TUTU) || ctx.is(c, BLACK_OPS))),
            // Three more bodies, and three of theirs: only behind an open way.
            RECKLESS if c.kind == ChoiceKind::Activate && t.planning() => true,
            GOLEM if c.kind == ChoiceKind::Activate => {
                let others: f64 = ctx.monsters(ctx.me).iter().filter(|c| matches!(code_of(&ctx, c), TUTU | BLACK_OPS) && ctx.can_attack(c)).map(|c| hit(&ctx, code_of(&ctx, c), c.attack)).sum();
                ctx.monsters(ctx.opp).is_empty() || !t.has(ChoiceKind::EnterBattle) || Self::sent(&ctx).map_or(true, |s| s.0 <= others)
            }
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [MESSENGER, LEVEL_LIMIT, FORCES, SOLIDARITY] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        // The Golem was Set to wait for someone worth sending.
        if t.has(ChoiceKind::EnterBattle) && !ctx.monsters(ctx.opp).is_empty() && Self::sent(&ctx).map_or(false, |s| s.0 >= 1.2) {
            let hidden = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at().and_then(|at| ctx.card(at)).map_or(false, |v| !v.position.face_up && ctx.is(v, GOLEM)));
            if let Some(i) = hidden {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(ARMY) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(MUSTERING) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(RETURNING) {
            let best = ctx.graveyard(ctx.me).iter().map(|c| self.wanted(&ctx, code_of(&ctx, c))).fold(0.0, f64::max);
            if best >= 3500.0 {
                return t.pick(i);
            }
        }
        // The way is open but for one: any card that removes it is well spent.
        if opens(t) {
            for code in [SMASHING, TAKER, SQUARE_ONE, VORTEX, EXILED] {
                if let Some(i) = t.activate(code) {
                    let target = ctx.monsters(ctx.opp).first().map(|c| c.at);
                    let up = ctx.monsters(ctx.opp).iter().all(|c| c.position.face_up);
                    if up || matches!(code, SQUARE_ONE | EXILED) {
                        return t.pick_targeting(i, target.into_iter().collect());
                    }
                }
            }
        }
        if let Some(i) = t.activate_from(GOLEM, Location::MonsterZone) {
            if let Some((_, sent)) = Self::sent(&ctx) {
                return t.pick_targeting(i, vec![sent.at]);
            }
        }
        if let Some(i) = t.activate(BANDIT) {
            let best = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).max_by(|a, b| hit(&ctx, code_of(&ctx, a), a.attack).total_cmp(&hit(&ctx, code_of(&ctx, b), b.attack)));
            if let Some(best) = best {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        let data = ctx.data(code);
        let open = ctx.monsters(ctx.opp).is_empty();
        let battle = t.has(ChoiceKind::EnterBattle);
        let threat = ctx.opp_best_attack();
        let small = |level: std::ops::RangeInclusive<u32>| ctx.hand().iter().filter(|v| ctx.view_data(v).is_monster() && level.contains(&ctx.view_data(v).level) && !(ctx.is(v, code) && ctx.count_in(ctx.me, Location::Hand, code) < 2)).count();
        let robbing = ctx.face_up_on_field(ctx.me, MESSENGER) || level_lock(&ctx);
        Some(match (c.kind, code) {
            // The thieves of the hand follow him at once.
            (ChoiceKind::NormalSummon, DON) if ctx.in_hand(MUSTERING) && ctx.hand().iter().any(|c| thief(code_of(&ctx, c)) && !ctx.is(c, DON)) => Some(3800.0),
            (ChoiceKind::NormalSummon, EXILED) => {
                let target = ctx.monsters(ctx.opp).iter().any(|c| ctx.threat(c) >= 1400);
                if target || opens(t) { return None; }
                if open && battle { Some(1600.0) } else { None }
            }
            // What is big does not attack through our lock: every body that
            // hits, or that the Golem sends, comes down.
            (ChoiceKind::NormalSummon, MATAZA | DON | CLIFF | CHICK | MEANAE | CAPTAIN) if robbing && free_to_attack(&ctx, data.level, data.attack) && threat >= 1500 => {
                let golem = ctx.in_hand(GOLEM) || ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, GOLEM));
                Some(2000.0 + 300.0 * hit(&ctx, code, data.attack) + if golem && matches!(code, MATAZA | DON) { 1000.0 } else { 0.0 })
            }
            // Two of him stop every attack. Without a Battle Phase two bodies
            // are only two to lose at once: they come on the turn they hit.
            (ChoiceKind::NormalSummon, CAPTAIN) if ctx.count_in(ctx.me, Location::Hand, CAPTAIN) > 1 || ctx.face_up_on_field(ctx.me, CAPTAIN) => Some(3750.0),
            (ChoiceKind::NormalSummon, CAPTAIN | TRIDENT) if !battle && ctx.obs.turn == 1 => None,
            (ChoiceKind::NormalSummon, CAPTAIN) if small(1..=4) > 0 => Some(3700.0),
            (ChoiceKind::NormalSummon, TRIDENT) if small(3..=3) > 0 => Some(3600.0),
            (ChoiceKind::NormalSummon, TUTU) if battle && (robbing || ctx.monsters(ctx.opp).iter().all(|c| c.position.face_up && c.attack > 1000)) => Some(3300.0),
            (ChoiceKind::NormalSummon, BLACK_OPS) if battle && !level_lock(&ctx) => Some(2900.0),
            (ChoiceKind::NormalSummon, GOLEM) => {
                // Beside someone worth sending, and nothing better to do.
                let sent = Self::sent(&ctx).map_or(0.0, |s| s.0);
                (battle && !open && sent >= 1.4 && (robbing || threat <= 1500 || ctx.my_lp() > 5000)).then_some(3400.0)
            }
            (ChoiceKind::NormalSummon, _) if battle && open && (thief(code) || code == MATAZA) && data.tributes() == 0 => Some(2000.0 + 700.0 * hit(&ctx, code, data.attack)),
            // With what stands behind them the small ones are big.
            (ChoiceKind::NormalSummon, _) if battle && !open && data.tributes() == 0 && data.race & races::WARRIOR != 0
                && strength(&ctx, code) > data.attack && strength(&ctx, code) > threat => Some(2000.0 + f64::from(strength(&ctx, code)) / 2.0 + 300.0 * hit(&ctx, code, data.attack)),
            (ChoiceKind::SetMonster, _) if battle && data.race & races::WARRIOR != 0 && strength(&ctx, code) > threat.max(1500) => None,
            (ChoiceKind::SetMonster, MEANAE) if !open || !battle => Some(2300.0),
            (ChoiceKind::SetMonster, DON) if ctx.monsters(ctx.me).is_empty() => Some(900.0),
            (ChoiceKind::SetMonster, DON | MATAZA | CHICK | CLIFF | TUTU | CAPTAIN | COMRADE | BURGLARS | COMMAND) if !ctx.monsters(ctx.me).is_empty() => None,
            // A body that has done its work is the Tribute.
            (ChoiceKind::NormalSummon, FREED | RAIZA | GORG) => {
                let food = ctx.monsters(ctx.me).iter().map(|c| value(self, &ctx, None, Some(c))).min().unwrap_or(9999);
                let worth = match code { RAIZA if !ctx.monsters(ctx.opp).is_empty() => 3300, FREED => 2700, RAIZA => 2600, _ => 2000 };
                (worth > food + 300).then_some(f64::from(worth) + 200.0)
            }
            _ => return None,
        })
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !ctx.monsters(ctx.opp).is_empty() {
            return None;
        }
        // The hits that take a card first, the one that opens the way for the
        // others (a Set card less) before them all.
        let backrow = !ctx.spell_traps(ctx.opp).is_empty();
        let rank = |code: u32, attack: i32| match code {
            CLIFF if backrow => 9000,
            DON | REAPER if ctx.hand_size(ctx.opp) > 0 => 8000,
            CHICK if backrow => 7500,
            MEANAE => 7000,
            _ => 3000 - attack,
        };
        let i = t
            .choices()
            .filter(|(i, c)| c.kind == ChoiceKind::Attack && t.fresh(*i))
            .filter_map(|(i, c)| t.view(c).map(|v| (i, v)))
            .filter(|(_, v)| v.attack > 0)
            .max_by_key(|(_, v)| rank(code_of(&ctx, v), v.attack))
            .map(|(i, _)| i)?;
        t.pick_targeting(i, vec![])
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(i);
        let code = ctx.canonical(choice.code()?);
        Some(match code {
            DON | MEANAE | CLIFF | CHICK | GORG | BURGLARS | CAPTAIN | TRIDENT | FREED | TOMATO | RAIZA => Response::new(130.0),
            RECKLESS => {
                // The Dons whose twins still lie in the Deck, when what they
                // get is one monster more at most.
                let ours = ctx.obs.event_cards.iter().any(|(at, code)| at.controller == ctx.me && code.map(|c| ctx.canonical(c)) == Some(DON));
                let seen = [Location::Hand, Location::MonsterZone, Location::Banished].iter().map(|l| ctx.count_in(ctx.me, *l, DON)).sum::<usize>();
                let alone = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.view_data(c).is_extra());
                let last = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).map(|c| c.attack).min().unwrap_or(0) <= 1400;
                if ours && seen < 3 && (alone || last) { Response::new(110.0) } else { Response::no() }
            }
            HIDDEN => {
                let ready = ctx.hand().iter().any(|c| matches!(code_of(&ctx, c), DON | MEANAE | GOLEM | MATAZA | CLIFF | CHICK | ZOMBYRA | MARAUDER | FUHMA | NINJA | CRUSADER));
                if ready && ctx.free_monster_zones(ctx.me) > 0 { Response::new(70.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(m.code?);
        let by = t.memory.last_activated.map(|c| ctx.canonical(c)).unwrap_or(0);
        let mine = m.at.controller == ctx.me;
        let hint = t.decision.hint;
        if hint == Hint::AttackTarget && !mine {
            return declined(&ctx, m);
        }
        if !mine {
            // Back to the hand or the Deck: a monster of the Extra Deck is
            // gone, a Tribute Monster a Summon lost; then what is Set.
            if matches!(by, CHICK | GORG) && matches!(hint, Hint::ReturnToHand | Hint::ToDeck | Hint::Target) {
                let v = ctx.card(m.at)?;
                let gone = if v.known() && ctx.view_data(v).is_extra() { 1500.0 } else { 0.0 };
                return Some(f64::from(ctx.threat(v)) + gone + if m.at.location == Location::MonsterZone { 500.0 } else { 0.0 });
            }
            return None;
        }
        match hint {
            Hint::AddToHand => Some(self.wanted(&ctx, code)),
            Hint::SpecialSummon if matches!(m.at.location, Location::Hand | Location::Deck) => {
                // Mustering brings every thief there is.
                if by == MUSTERING { return Some(1000.0 + f64::from(ctx.data(code).attack)); }
                Some(self.brought(&ctx, code))
            }
            Hint::Discard | Hint::ToGraveyard if m.at.location == Location::Hand => Some(self.thrown(&ctx, code)),
            Hint::Banish if m.at.location == Location::Graveyard => Some(match code {
                DON => -3000.0,
                CAPTAIN | EXILED if ctx.in_hand(RETURNING) => -2500.0,
                BURGLARS | GORG | TOMATO | PENGUIN => 1500.0,
                _ => -f64::from(ctx.data(code).attack),
            }),
            Hint::Destroy | Hint::ReturnToHand if matches!(by, CLIFF | CHICK) => Some(-5000.0),
            Hint::Release | Hint::Tribute => {
                let card = ctx.card(m.at)?;
                let known = thief(code) || ctx.data(code).race & races::WARRIOR != 0 || matches!(code, GOLEM | BLACK_OPS | REAPER | TOMATO | PENGUIN);
                Some(if known { -f64::from(value(self, &ctx, None, Some(card))) } else { 5000.0 })
            }
            Hint::SynchroMaterial => {
                let d = ctx.data(code);
                Some(-f64::from(d.attack.max(d.defense)) - if d.is(types::SYNCHRO) { 2000.0 } else { 0.0 } - if code == DON { 800.0 } else { 0.0 })
            }
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        let by = t.memory.last_activated.map(|c| ctx.canonical(c))?;
        // Each thief's first effect takes a card; the second only looks on.
        let first = match by {
            DON | MEANAE => true,
            CLIFF => !ctx.spell_traps(ctx.opp).is_empty(),
            CHICK => !ctx.spell_traps(ctx.opp).is_empty() || !ctx.monsters(ctx.opp).is_empty(),
            GORG => !ctx.monsters(ctx.opp).is_empty(),
            _ => return None,
        };
        let number = if first { 1 } else { 2 };
        t.choices().find(|(_, c)| c.kind == ChoiceKind::Option && c.description & 0xfffff == number).map(|(i, _)| i)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            GOLEM | REAPER => Some(Position::FACE_UP_DEFENSE),
            // In their turn a thief only stands; in ours he attacks.
            _ if !ctx.my_turn() && ctx.data(code).attack < 1900 && ctx.data(code).defense >= 1000 => Some(Position::FACE_UP_DEFENSE),
            DON | MEANAE | CLIFF | CHICK | MATAZA | CAPTAIN | TUTU if t.ctx.my_turn() && ctx.main1() => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        // Face-up in Attack Position he has nothing to show.
        !(t.ctx.is(card, GOLEM) && !card.position.attack && card.position.face_up)
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        // Several Warriors behind their banner hit harder than one Synchro.
        let banner = ctx.face_up_on_field(ctx.me, FORCES) || ctx.face_up_on_field(ctx.me, SOLIDARITY);
        if c.at().map(|at| at.location) == Some(Location::Extra) && banner && ctx.my_best_attack() > ctx.opp_best_attack() {
            return Some(false);
        }
        (ctx.canonical(c.code()?) == 73580471).then(|| ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 1800)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        // A quick-play that needs its moment in our own turn stays in the hand.
        (t.ctx.canonical(code) == RECKLESS).then_some(false)
    }

    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        matches!(code, CAPTAIN | TRIDENT) || (thief(code) && ctx.monsters(ctx.opp).is_empty())
    }
}
