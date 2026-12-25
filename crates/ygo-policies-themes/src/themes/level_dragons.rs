//! Level Dragons: Armed Dragon and Horus the Black Flame Dragon, who grow by
//! themselves or by Level Up!.
//!
//! What the pilot does for them: a LV monster that needs a battle won gets
//! the battle it can win, before any other attacks; Level Up! is kept for
//! the monster that cannot win one now, and played at once on Armed Dragon
//! LV3; the next level comes out of the Deck when the copy in the hand is
//! good for something else, out of the hand when it is dead there. Masked
//! Dragon is Set against bigger monsters and brings LV3 when their last
//! attack is spent. Armed Dragon LV5 and LV7 throw the cheapest monster that
//! is big enough, best a dead level or The White Stone of Legend. Behind a
//! wall (Messenger of Peace, Level Limit - Area B) Horus stays LV6, whom no
//! Spell touches, and Lava Golem takes two of their monsters. Vice Dragon is
//! the Tribute for Strong Wind Dragon and Tiger Dragon. Royal Decree is
//! flipped as soon as they have a Set card; Star Blast pays what the best
//! Dragon of the hand needs to come without a Tribute. A body is Summoned
//! face-up when it takes a weaker monster this turn ([`forward`]).
use ygo_policies::agent::{Hostile, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::tactics::default_outcome;
use crate::common::battle::wall;

const ARMED_LV3: u32 = 980973;
const ARMED_LV5: u32 = 46384672;
const ARMED_LV7: u32 = 73879377;
const HORUS_LV4: u32 = 75830094;
const HORUS_LV6: u32 = 11224103;
const HORUS_LV8: u32 = 48229808;
const LEVEL_UP: u32 = 25290459;
const LEVEL_MODULATION: u32 = 61850482;
const FOURTH_DIMENSION: u32 = 88089103;
const MASKED_DRAGON: u32 = 39191307;
const KAMAKIRI: u32 = 84834865;
const BLUE_EYES: u32 = 89631139;
const WHITE_STONE: u32 = 79814787;
const KAIBAMAN: u32 = 34627841;
const VANGUARD: u32 = 77135531;
const TRADE_IN: u32 = 38120068;
const SUMMONERS_ART: u32 = 79816536;
const STAR_BLAST: u32 = 67196946;
const COST_DOWN: u32 = 23265313;
const CAPSULE: u32 = 11961740;
const ROYAL_DECREE: u32 = 51452091;
const MESSENGER: u32 = 44656491;
const STEELCAGE: u32 = 58775978;
const LEVEL_LIMIT: u32 = 3136426;
const CONCEALING_LIGHT: u32 = 12923641;
const REVEALING_LIGHT: u32 = 72302403;
const MAUSOLEUM: u32 = 80921533;
const LAVA_GOLEM: u32 = 102380;
const GOLEM_DRAGON: u32 = 9666558;
const DRAGONIC_GUARD: u32 = 78009994;
const VICE_DRAGON: u32 = 54343893;
const STRONG_WIND: u32 = 23770284;
const TIGER_DRAGON: u32 = 10097168;
const BEHEMOTH: u32 = 43586926;
const LAVA_DRAGON: u32 = 41741922;
const WINGBEAT: u32 = 28596933;
const SOUL_EXCHANGE: u32 = 68005187;
const DARK_HOLE: u32 = 53129443;
const BLIZZARD_DRAGON: u32 = 61802346;

/// The next level of a LV monster.
fn next(code: u32) -> Option<u32> {
    Some(match code {
        ARMED_LV3 => ARMED_LV5,
        ARMED_LV5 => ARMED_LV7,
        HORUS_LV4 => HORUS_LV6,
        HORUS_LV6 => HORUS_LV8,
        _ => return None,
    })
}

/// Do we stand behind a wall that lets only Horus LV6 attack?
fn walled(ctx: &Ctx) -> bool {
    [MESSENGER, STEELCAGE, LEVEL_LIMIT].iter().any(|c| ctx.face_up_on_field(ctx.me, *c))
}

/// Would this attacker of ours destroy one of their monsters?
fn wins_a_battle(ctx: &Ctx, attacker: &CardView) -> bool {
    ctx.can_attack(attacker) && ctx.monsters(ctx.opp).iter().any(|c| matches!(default_outcome(ctx, attacker, c, 0), Outcome::Win { .. }))
}

fn one_tribute(ctx: &Ctx, code: u32) -> bool {
    let level = ctx.data(code).level;
    (level == 5 || level == 6) && ctx.data(code).is_monster()
}


/// A weaker monster of theirs that an attacker of `attack` takes this turn,
/// when what is left of theirs costs us little.
fn prey(t: &Turn, attack: i32) -> bool {
    let ctx = t.ctx;
    let gap = ctx.opp_best_attack() - attack;
    ctx.main1() && ctx.obs.turn > 1 && gap <= 1000 && ctx.my_lp() - gap.max(0) >= 2500
        && ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.battle_stat(c) < attack && !ctx.battle_proof(c))
}

/// Face-up though something of theirs is bigger: he takes a weaker one this
/// turn, or he would fall face-down as well and costs little more.
fn forward(t: &Turn, choice: &Choice, code: u32) -> Option<Option<f64>> {
    let ctx = t.ctx;
    let data = ctx.data(code);
    if !data.is_monster() || data.tributes() > 0 || data.is(types::FLIP) {
        return None;
    }
    let attack = ctx.attack_once_up(code);
    let gap = ctx.opp_best_attack() - attack;
    if attack < 1400 || gap <= 0 || ctx.monsters(ctx.opp).is_empty() {
        return None;
    }
    let falls = data.defense < ctx.opp_best_attack() && gap <= 500 && ctx.my_lp() - gap >= 4000;
    (prey(t, attack) || falls).then(|| (choice.kind == ChoiceKind::NormalSummon).then_some(attack as f64))
}

#[derive(Clone, Default)]
pub struct Pilot {
    /// What Armed Dragon is to send from the hand.
    ammunition: Option<u32>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

impl Pilot {
    /// What a card of the hand is worth keeping as against sending it.
    fn kept(ctx: &Ctx, code: u32) -> f64 {
        let held = ctx.count_in(ctx.me, Location::Hand, code) as f64;
        let base = match code {
            WHITE_STONE => -1500.0,
            // Dead in the hand, but the level below still looks for them.
            ARMED_LV7 => if ctx.face_up_on_field(ctx.me, ARMED_LV5) { 700.0 } else { 300.0 },
            HORUS_LV8 => if ctx.face_up_on_field(ctx.me, HORUS_LV6) { 1000.0 } else { 450.0 },
            BLUE_EYES => if ctx.in_hand(KAIBAMAN) || ctx.in_hand(TRADE_IN) { 1500.0 } else { 350.0 },
            VICE_DRAGON => 1200.0,
            LAVA_GOLEM => 800.0,
            KAIBAMAN => if ctx.in_hand(BLUE_EYES) { 1700.0 } else { 700.0 },
            ARMED_LV5 | HORUS_LV6 => 1300.0,
            HORUS_LV4 => 1700.0,
            LEVEL_UP => 1800.0,
            LEVEL_MODULATION => 600.0,
            FOURTH_DIMENSION => 100.0,
            STAR_BLAST | COST_DOWN => 700.0,
            SUMMONERS_ART => 900.0,
            _ => ctx.data(code).attack.max(900) as f64,
        };
        base - 250.0 * (held - 1.0)
    }

    /// The best throw of Armed Dragon: which card, at whom, and what it gains.
    fn throw(ctx: &Ctx, all: bool) -> Option<(u32, Option<CardRef>, f64)> {
        let by = if all { ARMED_LV7 } else { ARMED_LV5 };
        let theirs: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, by, !all, true)).collect();
        // Who can attack this turn, one in Defense Position turned first.
        let fights = |c: &&CardView| c.position.face_up && (ctx.can_attack(c) || (ctx.main1() && ctx.obs.turn > 1 && !c.position.attack && ctx.is(c, by)));
        let ours = ctx.monsters(ctx.me).into_iter().filter(fights).map(|c| c.attack).max().unwrap_or(0);
        // The one who throws grows by the battle he wins: that battle first.
        let grows = !all && ctx.main1() && ctx.monsters(ctx.me).into_iter().any(|c| ctx.is(c, by) && fights(&c));
        ctx.hand()
            .iter()
            .filter_map(|c| c.code.map(|k| ctx.canonical(k)))
            .filter(|code| ctx.data(*code).is_monster())
            .filter_map(|code| {
                let attack = ctx.data(code).attack;
                let hit = theirs.iter().filter(|c| c.attack <= attack);
                // What a battle takes anyway is worth less to a throw.
                let worth = |c: &&&CardView| ctx.threat(c) as f64 * if grows && ctx.data(by).attack > ctx.battle_stat(c) { 0.2 } else if ours > ctx.battle_stat(c) { 0.45 } else { 1.0 };
                if all {
                    let sum: f64 = hit.map(|c| worth(&c)).sum();
                    (sum > 0.0).then_some((code, None, sum - Self::kept(ctx, code)))
                } else {
                    hit.max_by(|a, b| worth(a).total_cmp(&worth(b))).map(|c| (code, Some(c.at), worth(&c) - Self::kept(ctx, code)))
                }
            })
            .max_by(|a, b| a.2.total_cmp(&b.2))
    }

    /// On whom Level Up! should be played now, if on anyone.
    fn level_up<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
        let first = ctx.obs.turn <= 1;
        let open = ctx.monsters(ctx.opp).is_empty();
        let wall = wall(ctx);
        ctx.monsters(ctx.me)
            .into_iter()
            .filter(|c| c.position.face_up)
            .filter_map(|c| {
                let code = ctx.canonical(c.code?);
                let grown = ctx.data(next(code)?).attack;
                // Behind our wall the one no Spell touches stays as he is.
                if code == HORUS_LV6 && walled(ctx) {
                    return None;
                }
                let gain = grown - c.attack;
                let after = !ctx.main1();
                let wanted = match code {
                    ARMED_LV3 => true,
                    // He grows by himself in the End Phase.
                    _ if c.battles > 0 && after && ctx.obs.turn > 1 && ctx.monsters(ctx.opp).len() < 5 && c.attack >= wall => false,
                    _ if wins_a_battle(ctx, c) => false,
                    _ => first || (open && code != ARMED_LV5) || (c.attack <= wall && grown > wall) || (c.attack < ctx.opp_best_attack() && grown >= ctx.opp_best_attack()),
                };
                wanted.then_some((gain, c))
            })
            .max_by_key(|(gain, _)| *gain)
            .map(|(_, c)| c)
    }

    /// A high Dragon waits in the hand for a cheaper Summon.
    fn waits_for_level(ctx: &Ctx) -> bool {
        !ctx.obs.summon_used && ctx.hand_codes().iter().any(|c| one_tribute(ctx, *c) && ctx.canonical(*c) != VICE_DRAGON)
    }

    fn sweeps_backrow(ctx: &Ctx) -> bool {
        let theirs = ctx.spell_traps(ctx.opp).len();
        let ours = ctx.spell_traps(ctx.me).len();
        let vice = ctx.face_up_on_field(ctx.me, VICE_DRAGON);
        theirs >= ours + if vice { 1 } else { 3 }
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if choice.kind == ChoiceKind::SpecialSummon && code == LAVA_GOLEM {
            let holds = ctx.face_up_on_field(ctx.me, MESSENGER) || ctx.face_up_on_field(ctx.me, LEVEL_LIMIT);
            let hunts = ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, HORUS_LV6) && c.position.face_up && c.attack > wall(ctx));
            return !holds || hunts;
        }
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        let hand = choice.at().map_or(false, |at| at.location == Location::Hand);
        match code {
            LEVEL_UP => Self::level_up(ctx).is_none(),
            LEVEL_MODULATION => {
                let best = ctx.graveyard(ctx.me).iter().filter(|c| c.code.map_or(false, |k| [ARMED_LV5, ARMED_LV7, HORUS_LV6, HORUS_LV8].contains(&ctx.canonical(k)))).map(|c| ctx.view_data(c).attack).max().unwrap_or(0);
                !(best >= 2300 && ctx.my_best_attack() < wall(ctx).max(1500))
            }
            FOURTH_DIMENSION => true,
            STAR_BLAST => !Self::waits_for_level(ctx),
            COST_DOWN => !Self::waits_for_level(ctx) || ctx.hand_size(ctx.me) < 3,
            WINGBEAT => !Self::sweeps_backrow(ctx),
            // One wall is enough, and what can still attack attacks first.
            MESSENGER | STEELCAGE | LEVEL_LIMIT | REVEALING_LIGHT if hand => {
                let strikes = ctx.main1() && ctx.obs.turn > 1 && ctx.monsters(ctx.me).iter().any(|c| ctx.can_attack(c) && c.attack >= 1000 && !ctx.is(c, HORUS_LV6) && (ctx.monsters(ctx.opp).is_empty() || wins_a_battle(ctx, c)));
                walled(ctx) || ctx.face_up_on_field(ctx.me, REVEALING_LIGHT) || (code != REVEALING_LIGHT && strikes)
            }
            KAIBAMAN => !ctx.in_hand(BLUE_EYES),
            // 300 ATK are worth a card only when it wants to be sent, or when
            // they win a battle for a dead one.
            VANGUARD if choice.at().map_or(false, |at| at.location == Location::MonsterZone) => {
                let wall = wall(ctx);
                let cheapest = ctx.hand().iter().filter(|c| ctx.view_data(c).race & races::DRAGON != 0).filter_map(|c| c.code).map(|c| Self::kept(ctx, ctx.canonical(c))).fold(f64::MAX, f64::min);
                let raises = ctx.main1() && ctx.obs.turn > 1 && t.view(choice).map_or(false, |c| c.attack <= wall && c.attack + 300 > wall);
                !(ctx.in_hand(WHITE_STONE) || (raises && cheapest <= 700.0))
            }
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            LEVEL_UP => 1900,
            ARMED_LV5 => 2500,
            HORUS_LV6 => 2700,
            HORUS_LV8 | ARMED_LV7 => 3300,
            HORUS_LV4 => 1900,
            STRONG_WIND => 2700,
            TIGER_DRAGON => 2500 + 200 * ctx.set_backrow(ctx.opp).len().min(2) as i32,
            WHITE_STONE => 300,
            FOURTH_DIMENSION => 300,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [SUMMONERS_ART, CAPSULE] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        // Blue-Eyes for two cards, unless Kaibaman is about to call him.
        if ctx.count_in(ctx.me, Location::Hand, BLUE_EYES) != 1 || !(ctx.in_hand(KAIBAMAN) || ctx.face_up_on_field(ctx.me, KAIBAMAN)) {
            if let Some(i) = t.activate_from(TRADE_IN, Location::Hand) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(KAIBAMAN, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(LEVEL_UP) {
            if let Some(c) = Self::level_up(&ctx) {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(LAVA_GOLEM), Some(Location::Hand)) {
            return t.pick(i);
        }
        // The Tribute first, then who asks for it.
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(VICE_DRAGON), Some(Location::Hand)) {
            return t.pick(i);
        }
        for (code, all) in [(ARMED_LV7, true), (ARMED_LV5, false)] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                if let Some((card, at, gain)) = Self::throw(&ctx, all).filter(|(_, _, gain)| *gain > 300.0) {
                    let _ = gain;
                    self.ammunition = Some(card);
                    return t.pick_targeting(i, at.into_iter().collect());
                }
            }
        }
        // Before we Summon or attack into Set cards no Trap may answer.
        if !ctx.set_backrow(ctx.opp).is_empty() && !ctx.face_up_on_field(ctx.me, ROYAL_DECREE) {
            if let Some(i) = t.activate_from(ROYAL_DECREE, Location::SpellTrapZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(WINGBEAT) {
            let back = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).race & races::DRAGON != 0 && c.level >= 5).min_by_key(|c| if ctx.is(c, VICE_DRAGON) { 0 } else { c.attack }).map(|c| c.at);
            return t.pick_targeting(i, back.into_iter().collect());
        }
        // Six counters are Horus LV6, five Armed Dragon LV5.
        if let Some(i) = t.activate_from(DRAGONIC_GUARD, Location::MonsterZone) {
            let counters = t.view(t.choice(i)).map_or(0, |c| c.counters);
            if counters >= 6 || (counters >= 5 && !walled(&ctx)) {
                return t.pick(i);
            }
        }
        for code in [STAR_BLAST, COST_DOWN] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                let bodies = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && (ctx.is(c, VICE_DRAGON) || c.battles > 0));
                if !bodies {
                    return t.pick(i);
                }
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let i = t.activate_from(LAVA_DRAGON, Location::MonsterZone)?;
        let ctx = t.ctx;
        let small = |c: &&CardView| ctx.view_data(c).race & races::DRAGON != 0 && ctx.view_data(c).level <= 3;
        (ctx.hand().iter().any(small) && ctx.graveyard(ctx.me).iter().any(small)).then(|| t.pick(i)).flatten()
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let normal = choice.kind == ChoiceKind::NormalSummon;
        let wall = wall(&ctx);
        let open = ctx.monsters(ctx.opp).is_empty();
        let bodies: Vec<&CardView> = ctx.monsters(ctx.me);
        // A one-Tribute Dragon over a body that has done its work.
        let cheap = bodies.iter().map(|c| if ctx.is(c, VICE_DRAGON) || ctx.is(c, BEHEMOTH) || ctx.is(c, MASKED_DRAGON) { 300 } else { c.attack.max(300) }).min();
        Some(match code {
            KAIBAMAN if ctx.in_hand(BLUE_EYES) => normal.then_some(5500.0),
            KAIBAMAN => (!normal && bodies.is_empty()).then_some(200.0),
            ARMED_LV3 if normal && ctx.in_hand(LEVEL_UP) => Some(2700.0),
            ARMED_LV3 if normal => (open || wall < 1200 || walled(&ctx) || ctx.face_up_on_field(ctx.me, REVEALING_LIGHT)).then_some(1450.0),
            ARMED_LV3 => (!open && bodies.is_empty()).then_some(400.0),
            HORUS_LV4 if normal && ctx.in_hand(LEVEL_UP) => Some(2600.0),
            HORUS_LV4 if normal && (open || wall < 1600 || prey(t, 1600)) => Some(2200.0),
            HORUS_LV4 if normal => None,
            HORUS_LV4 => (bodies.is_empty()).then_some(900.0),
            // Whom he freezes cannot attack him.
            BLIZZARD_DRAGON if normal => (!open || ctx.obs.turn > 1).then_some(2300.0),
            BLIZZARD_DRAGON => None,
            // The battle he wins costs him nothing: the next attack brings another.
            MASKED_DRAGON | KAMAKIRI if normal && prey(t, 1400) => Some(1800.0),
            MASKED_DRAGON | KAMAKIRI if normal => (open && ctx.obs.turn > 1).then_some(1400.0),
            MASKED_DRAGON | KAMAKIRI => (!open || ctx.obs.turn == 1).then_some(1750.0),
            GOLEM_DRAGON if normal => None,
            GOLEM_DRAGON => Some(1500.0),
            DRAGONIC_GUARD if normal => (walled(&ctx) || open).then_some(1650.0),
            WHITE_STONE | LAVA_GOLEM => None,
            VANGUARD if normal && ctx.hand().iter().any(|c| ctx.is(c, WHITE_STONE) || ctx.is(c, BLUE_EYES)) => Some(1950.0),
            ARMED_LV5 | HORUS_LV6 | STRONG_WIND | TIGER_DRAGON if normal => {
                // Star Blast, Cost Down or the Mausoleum: no Tribute at all.
                let free = t.memory.activated.iter().any(|c| matches!(ctx.canonical(*c), STAR_BLAST | COST_DOWN));
                let own = match code {
                    STRONG_WIND => 2400 + bodies.iter().filter(|c| ctx.view_data(c).race & races::DRAGON != 0).map(|c| ctx.view_data(c).attack / 2).max().unwrap_or(0),
                    TIGER_DRAGON => 2400 + 400 * ctx.set_backrow(ctx.opp).len().min(2) as i32,
                    ARMED_LV5 => 2500,
                    _ => 2450,
                };
                match cheap {
                    _ if free => Some(own as f64 + 800.0),
                    Some(cost) if own > cost + 700 => Some((own - cost) as f64 + 700.0),
                    _ => None,
                }
            }
            ARMED_LV5 | HORUS_LV6 | STRONG_WIND | TIGER_DRAGON | VICE_DRAGON | BLUE_EYES if !normal => None,
            _ => return forward(t, choice, code),
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        match t.ctx.canonical(choice.code()?) {
            VICE_DRAGON | LAVA_GOLEM => Some(true),
            _ => None,
        }
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Who grows by a battle won has the first choice of battles: the
        // biggest monster it beats.
        let grows = |c: &CardView| {
            let code = c.code.map_or(0, |k| ctx.canonical(k));
            matches!(code, HORUS_LV4 | ARMED_LV5) || (code == HORUS_LV6 && !walled(&ctx))
        };
        for hunter in ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c) && c.battles == 0 && grows(c)) {
            let prey = ctx
                .monsters(ctx.opp)
                .into_iter()
                .filter(|c| c.position.face_up && matches!(default_outcome(&ctx, hunter, c, 0), Outcome::Win { trick: false }))
                .max_by_key(|c| ctx.threat(c));
            if let Some(prey) = prey {
                if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::Attack && c.at() == Some(hunter.at)) {
                    return t.pick_targeting(i, vec![prey.at]);
                }
            }
        }
        None
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        Some(match code {
            ARMED_LV3 | ARMED_LV5 | HORUS_LV4 | MASKED_DRAGON | KAMAKIRI | BEHEMOTH | WHITE_STONE | TIGER_DRAGON | STRONG_WIND if !ctx.my_turn() || !ctx.main1() => Response::new(120.0),
            TIGER_DRAGON | WHITE_STONE | BEHEMOTH => Response::new(120.0),
            // Behind the wall he goes on attacking as LV6.
            HORUS_LV6 => if walled(&ctx) { Response::no() } else { Response::new(120.0) },
            HORUS_LV8 => match t.hostile_top() {
                Hostile::Link(link) if ctx.data(link.code).is(types::SPELL) => Response::new(110.0),
                Hostile::Unseen => Response::new(110.0),
                _ => Response::no(),
            },
            ROYAL_DECREE => {
                let trap = matches!(t.hostile_top(), Hostile::Link(link) if ctx.data(link.code).is_trap());
                // Turned up in their turn at the first Set card: in ours
                // nothing answers the Summon or the attack any more.
                let theirs = !ctx.set_backrow(ctx.opp).is_empty() || ctx.spell_traps(ctx.opp).iter().any(|c| c.position.face_up && ctx.view_data(c).is_trap());
                if trap || (theirs && !ctx.my_turn() && ctx.obs.chain.is_empty() && !ctx.face_up_on_field(ctx.me, ROYAL_DECREE)) { Response::new(115.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let mine = member.at.controller == ctx.me;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let hint = t.decision.hint;
        if !mine {
            // Lava Golem takes the two that count.
            return (matches!(hint, Hint::Tribute | Hint::Release)).then(|| ctx.card(member.at).map_or(0.0, |c| ctx.threat(c) as f64));
        }
        let code = ctx.canonical(member.code?);
        let attack = ctx.data(code).attack as f64;
        // The Capsule: what the hand lacks two turns from now.
        if source == Some(CAPSULE) && member.at.location == Location::Deck {
            let held = ctx.count_in(ctx.me, Location::Hand, code) as f64;
            return Some(match code {
                MESSENGER if !walled(&ctx) => 3500.0,
                DARK_HOLE => 3000.0,
                HORUS_LV4 if !ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4) => 3300.0,
                LEVEL_UP => 2800.0,
                HORUS_LV6 | ARMED_LV5 => 1500.0,
                FOURTH_DIMENSION | LEVEL_MODULATION => -500.0,
                _ => attack.min(1900.0),
            } - 900.0 * held);
        }
        if source == Some(STAR_BLAST) && member.at.location == Location::Hand {
            return Some(if one_tribute(&ctx, code) && code != VICE_DRAGON { attack } else { -10_000.0 + attack });
        }
        match hint {
            Hint::SpecialSummon => Some(match (source, code) {
                // Their attacks are not over: another Masked Dragon stands in.
                (Some(MASKED_DRAGON | KAMAKIRI), _) => {
                    let more = !ctx.my_turn() && ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.position.attack && c.battles == 0 && Some(c.at) != ctx.obs.battle_attacker);
                    let grows = !ctx.my_turn() || (ctx.in_hand(LEVEL_UP) && ctx.my_turn());
                    match code {
                        ARMED_LV3 if grows && !more => 5000.0,
                        MASKED_DRAGON | KAMAKIRI if more || !grows => 4000.0,
                        ARMED_LV3 => 1000.0,
                        _ => attack,
                    }
                }
                (Some(DRAGONIC_GUARD), HORUS_LV6) => 6000.0,
                (Some(DRAGONIC_GUARD), ARMED_LV5) => 5000.0,
                // Dead in the hand they come from there, else from the Deck.
                (_, ARMED_LV7 | HORUS_LV8) => 5000.0 + if member.at.location == Location::Hand { 500.0 } else { 0.0 },
                (_, ARMED_LV5 | HORUS_LV6) => 4000.0 + if member.at.location == Location::Hand { 0.0 } else { 500.0 },
                _ => return None,
            }),
            Hint::ToGraveyard | Hint::Discard if member.at.location == Location::Hand => {
                if matches!(source, Some(ARMED_LV5 | ARMED_LV7)) {
                    return Some(if Some(code) == self.ammunition { 10_000.0 } else { attack - 5000.0 });
                }
                Some(-Self::kept(&ctx, code))
            }
            Hint::Tribute | Hint::Release if member.at.location == Location::MonsterZone => {
                let card = ctx.card(member.at)?;
                Some(match code {
                    VICE_DRAGON => 5000.0,
                    BEHEMOTH => 3000.0,
                    MASKED_DRAGON | WHITE_STONE => 1000.0,
                    _ => -(card.attack.max(card.defense) as f64),
                })
            }
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            ARMED_LV3 | MASKED_DRAGON | KAMAKIRI if !ctx.my_turn() => Some(Position::FACE_UP_DEFENSE),
            GOLEM_DRAGON => Some(Position::FACE_UP_DEFENSE),
            // Whoever comes in our turn and beats something comes to attack.
            ARMED_LV5 | ARMED_LV7 | HORUS_LV6 | HORUS_LV8 | HORUS_LV4 | BLUE_EYES | STRONG_WIND | TIGER_DRAGON => {
                let attack = ctx.data(code).attack;
                let strikes = ctx.my_turn() && !matches!(ctx.phase(), Some(Phase::Main2 | Phase::End)) && ctx.obs.turn > 1;
                let beats = ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) < attack);
                (attack >= ctx.opp_best_attack() || (strikes && beats)).then_some(Position::FACE_UP_ATTACK)
            }
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        // Face-up in Defense Position he draws the attacks on himself.
        !(t.ctx.is(card, GOLEM_DRAGON) && card.position.face_up && !card.position.attack)
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        match t.decision.subject.map(|c| t.ctx.canonical(c)) {
            Some(HORUS_LV6) => Some(!walled(&t.ctx)),
            Some(MESSENGER) => Some(true),
            _ => None,
        }
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        // Star Blast: 500 for each Level, down to a Normal Summon without a Tribute.
        if t.memory.last_activated.map(|c| t.ctx.canonical(c)) != Some(STAR_BLAST) {
            return None;
        }
        let ctx = t.ctx;
        let levels = |code: u32| ctx.data(code).level.saturating_sub(4) as u64;
        let best = ctx.hand_codes().into_iter().filter(|c| one_tribute(&ctx, *c) && ctx.canonical(*c) != VICE_DRAGON).max_by_key(|c| ctx.data(*c).attack)?;
        let wanted = 500 * levels(best);
        t.choices().filter(|(_, c)| c.kind == ChoiceKind::Announce && c.description >= wanted).min_by_key(|(_, c)| c.description).map(|(i, _)| i)
            .or_else(|| t.choices().filter(|(_, c)| c.kind == ChoiceKind::Announce).max_by_key(|(_, c)| c.description).map(|(i, _)| i))
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let _ = (SOUL_EXCHANGE, MAUSOLEUM, CONCEALING_LIGHT, t);
        match code {
            ROYAL_DECREE => Some(!t.ctx.face_up_on_field(t.ctx.me, ROYAL_DECREE) && t.ctx.set_backrow(t.ctx.me).iter().all(|c| !t.ctx.is(c, ROYAL_DECREE))),
            _ => None,
        }
    }
}
