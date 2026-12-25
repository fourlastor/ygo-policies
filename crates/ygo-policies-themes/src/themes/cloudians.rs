//! The `cloudians` theme: weak Fairies no battle destroys, and the Fog
//! Counters that do their work.
//!
//! Nothing of the archetype's hand-made pilot stands here. What this one does:
//! a Cloudian always stands in Attack Position (face-up Defense destroys it,
//! so it is never Set and never turned); whoever costs no Normal Summon comes
//! first, for each Cloudian on the field is one more counter on the one that
//! is Normal Summoned; two counters are spent at once on the monster or the
//! Set card that is in the way; Smoke Balls are bodies for Nimbusman and for
//! the Typhoon; Spirit Barrier waits for the attack it takes the damage of.
use std::cell::Cell;

use ygo_policies::agent::{Outcome, Response, Turn};
use ygo_policies::cards::{attributes, races};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Position};
use ygo_policies::Strategy;

const ABYSS_SOLDIER: u32 = 18318842;
const ACID: u32 = 17810268;
const AFTER_THE_STRUGGLE: u32 = 25345186;
const ALTUS: u32 = 79703905;
const BARRIER: u32 = 53239672;
const CIRRO: u32 = 43318266;
const DIAMOND_DUST_CYCLONE: u32 = 19980975;
const FOG_CONTROL: u32 = 63741331;
const GHOST_FOG: u32 = 83604828;
const GRIZZLY: u32 = 57839750;
const LUCKY_CLOUD: u32 = 82760689;
const NATURAL_DISASTER: u32 = 18158397;
const NIMBUSMAN: u32 = 20003527;
const POISON_CLOUD: u32 = 83982270;
const RAIN_STORM: u32 = 45653036;
const SANCTUARY: u32 = 56433456;
const SMOKE_BALL: u32 = 80825553;
const SQUALL: u32 = 90135989;
const STATUE: u32 = 10963799;
const STORM_DRAGON: u32 = 13474291;
const SUMMON_CLOUD: u32 = 55375684;
const TURBULENCE: u32 = 16197610;
const TYPHOON: u32 = 57610714;
const UMIIRUKA: u32 = 82999629;
const UPDRAFT: u32 = 90557975;

/// Destroyed the moment they lie in face-up Defense Position.
const UPRIGHT: &[u32] = &[ACID, ALTUS, CIRRO, NIMBUSMAN, STORM_DRAGON, TURBULENCE, TYPHOON];
const CLOUDIAN: u16 = 0x18;

#[derive(Clone, Default)]
pub struct Pilot {
    /// The turn After the Struggle was activated: whoever fights in it goes.
    struggle: Cell<u32>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn ours<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, code)).max_by_key(|c| c.counters)
}

fn clouds(ctx: &Ctx) -> usize {
    [ctx.me, ctx.opp].into_iter().flat_map(|p| ctx.monsters(p)).filter(|c| c.position.face_up && ctx.view_data(c).in_set(CLOUDIAN)).count()
}

fn counters(ctx: &Ctx) -> u32 {
    [ctx.me, ctx.opp].into_iter().flat_map(|p| ctx.monsters(p)).map(|c| c.counters).sum()
}

fn sanctuary(ctx: &Ctx) -> bool {
    ctx.face_up_on_field(ctx.me, SANCTUARY) || ctx.face_up_on_field(ctx.opp, SANCTUARY)
}

/// Its battles cost us no Life Points.
fn covered(ctx: &Ctx, card: &CardView) -> bool {
    ctx.face_up_on_field(ctx.me, BARRIER) || (sanctuary(ctx) && ctx.view_data(card).race & races::FAIRY != 0)
}

fn free_backrow(ctx: &Ctx) -> usize {
    5usize.saturating_sub(ctx.spell_traps(ctx.me).iter().filter(|c| c.at.sequence < 5).count())
}

/// The monster of theirs two counters should destroy.
fn prey<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, CIRRO, true, true)).max_by_key(|c| ctx.threat(c))
}

/// The Spell or Trap of theirs two counters should destroy.
fn cover<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.spell_traps(ctx.opp).into_iter().filter(|c| ctx.reaches(c, ACID, true, true)).max_by_key(|c| ctx.threat(c))
}

/// How gladly a body of ours is Tributed: above zero it goes even where one
/// less would do, for each is 500 ATK on Nimbusman. A counter on it is lost.
fn given(ctx: &Ctx, card: &CardView) -> f64 {
    let code = ctx.canonical(card.code.unwrap_or(0));
    let body = match code {
        SMOKE_BALL => 3000.0,
        GHOST_FOG | POISON_CLOUD => 2000.0,
        TURBULENCE => 1500.0,
        ACID => 1200.0,
        STORM_DRAGON => 900.0,
        CIRRO => 800.0,
        ALTUS => 600.0,
        GRIZZLY => 100.0,
        STATUE => -500.0,
        ABYSS_SOLDIER => -1500.0,
        NIMBUSMAN => -1000.0 - card.attack as f64,
        TYPHOON => -9000.0,
        _ => 500.0 - card.attack as f64,
    };
    body - 700.0 * card.counters as f64
}

/// What Nimbusman would have, Tribute Summoned now.
fn nimbusman(ctx: &Ctx) -> i32 {
    let mut bodies: Vec<(f64, u32)> = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.view_data(c).attribute & attributes::WATER != 0).map(|c| (given(ctx, c), c.counters)).collect();
    bodies.sort_by(|a, b| b.0.total_cmp(&a.0));
    let paid: Vec<u32> = bodies.iter().enumerate().filter(|(i, (g, _))| *i == 0 || *g > 0.0).map(|(_, (_, n))| *n).collect();
    if paid.is_empty() {
        return 0;
    }
    let left = counters(ctx) as i32 - paid.iter().sum::<u32>() as i32 + paid.len() as i32;
    1000 + 500 * left + if ctx.face_up_on_field(ctx.me, UMIIRUKA) { 500 } else { 0 }
}

impl Pilot {
    /// Who goes with their best monster when After the Struggle has been
    /// activated: one whose battle costs no Life Points.
    fn struggler<'a>(&self, ctx: &Ctx<'a>) -> Option<&'a CardView> {
        let best = ctx.monsters(ctx.opp).into_iter().map(|c| ctx.battle_stat(c)).max()?;
        ctx.monsters(ctx.me)
            .into_iter()
            .filter(|c| c.position.face_up && c.position.attack && ctx.can_attack(c) && covered(ctx, c) && UPRIGHT.iter().any(|k| ctx.is(c, *k)))
            .filter(|c| c.attack < 2000 && best >= 1500 && best >= c.attack)
            .min_by_key(|c| c.attack)
    }

    fn counters_spent(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Every counter is 500 ATK on a Nimbusman who has still to attack:
        // before he has, only what he cannot pass is worth two of them.
        let swinging = ours(&ctx, NIMBUSMAN).filter(|c| ctx.main1() && ctx.can_attack(c) && t.has(ChoiceKind::EnterBattle));
        if let Some(i) = t.activate_from(CIRRO, Location::MonsterZone) {
            let target = match swinging {
                Some(n) => prey(&ctx).filter(|c| ctx.battle_stat(c) >= n.attack),
                None => prey(&ctx),
            };
            if let Some(c) = target {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        if let Some(i) = t.activate_from(ACID, Location::MonsterZone) {
            if let Some(c) = cover(&ctx) {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        // A zone stays free for the next Normal Summon.
        if ctx.free_monster_zones(ctx.me) >= 2 && swinging.is_none() {
            if let Some(i) = t.activate_from(TURBULENCE, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        None
    }

    /// Where Storm Dragon lays his counter.
    fn lacking<'a>(&self, ctx: &Ctx<'a>) -> Option<&'a CardView> {
        let odd = |code: u32| ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, code) && c.counters % 2 == 1);
        prey(ctx).and_then(|_| odd(CIRRO))
            .or_else(|| cover(ctx).and_then(|_| odd(ACID)))
            .or_else(|| ours(ctx, NIMBUSMAN))
            .or_else(|| ours(ctx, CIRRO))
            .or_else(|| ours(ctx, ACID))
            .or_else(|| ours(ctx, TURBULENCE))
            .or_else(|| ours(ctx, STORM_DRAGON))
    }
}

impl Strategy for Pilot {
    /// Turned to Defense Position a Cloudian is gone. After the Struggle waits
    /// for a battle that costs us only the smallest of them.
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        if choice.kind == ChoiceKind::Activate && choice.code() == Some(AFTER_THE_STRUGGLE) {
            return self.struggler(&t.ctx).is_none();
        }
        choice.kind == ChoiceKind::ChangePosition && t.view(choice).map_or(false, |c| c.position.attack && UPRIGHT.iter().any(|k| t.ctx.is(c, *k)))
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            TYPHOON => 3000,
            NIMBUSMAN => 1000 + 500 * counters(ctx) as i32,
            CIRRO => 2300,
            ALTUS => 2100,
            TURBULENCE => 2100,
            ACID => 1900,
            STORM_DRAGON => 1700,
            SQUALL => 2500,
            BARRIER if ctx.face_up_on_field(ctx.me, BARRIER) => 600,
            BARRIER => 2600,
            SANCTUARY if sanctuary(ctx) => 300,
            SANCTUARY => 2300,
            UMIIRUKA if ctx.face_up_on_field(ctx.me, UMIIRUKA) => 300,
            GHOST_FOG | POISON_CLOUD => 900,
            SMOKE_BALL => 700,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for field in [SANCTUARY, UMIIRUKA] {
            if !sanctuary(&ctx) && !ctx.face_up_on_field(ctx.me, field) {
                if let Some(i) = t.activate_from(field, Location::Hand) {
                    return t.pick(i);
                }
            }
        }
        if free_backrow(&ctx) >= 2 || (free_backrow(&ctx) == 1 && !ctx.face_up_on_field(ctx.me, SQUALL)) {
            if let Some(i) = t.activate_from(SQUALL, Location::Hand) {
                return t.pick(i);
            }
        }
        if let Some(i) = self.counters_spent(t) {
            return Some(i);
        }
        if let Some(i) = t.activate_from(STORM_DRAGON, Location::MonsterZone) {
            if let Some(c) = self.lacking(&ctx) {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        // Three counters at once make a Cirrostratus destroy: for a body that
        // has nothing else to do.
        if let Some(i) = t.activate(FOG_CONTROL) {
            let spare = ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && (ctx.is(c, SMOKE_BALL) || (ctx.is(c, TURBULENCE) && c.counters == 0)));
            let at = ours(&ctx, CIRRO).filter(|c| c.counters < 2 && prey(&ctx).is_some()).or_else(|| ours(&ctx, NIMBUSMAN).filter(|c| ctx.main1() && ctx.can_attack(c)));
            if let (true, Some(c)) = (spare, at) {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        // Whoever is too big goes back to the hand for a WATER monster we can
        // spare.
        if let Some(i) = t.activate_from(ABYSS_SOLDIER, Location::MonsterZone) {
            let spare = ctx.hand().into_iter().filter_map(|c| c.code).any(|c| ctx.data(c).is_monster() && ctx.data(c).attribute & attributes::WATER != 0);
            let big = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, ABYSS_SOLDIER, true, false)).filter(|c| ctx.battle_stat(c) >= ctx.my_best_attack() || ctx.view_data(c).is_extra()).max_by_key(|c| ctx.threat(c));
            if let (true, Some(c)) = (spare, big) {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        if let Some(i) = t.activate(AFTER_THE_STRUGGLE).filter(|_| ctx.main1()) {
            self.struggle.set(ctx.obs.turn);
            return t.pick(i);
        }
        // Two of a name Summoned this turn: two cards in the End Phase.
        if t.memory.activated.iter().filter(|c| **c == TURBULENCE).count() >= 2 {
            if let Some(i) = t.activate(LUCKY_CLOUD) {
                return t.pick(i);
            }
        }
        // Whoever comes for free comes first: a counter more on the next.
        if ctx.monsters(ctx.me).is_empty() {
            if let Some(i) = t.activate(SUMMON_CLOUD) {
                return t.pick(i);
            }
        }
        if ctx.free_monster_zones(ctx.me) >= 2 || t.ctx.obs.summon_used {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(STORM_DRAGON), None) {
                return t.pick(i);
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Three counters nobody else needs are a card of their hand.
        if !ctx.main1() && ctx.hand_size(ctx.opp) > 0 && ours(&ctx, NIMBUSMAN).is_none() {
            if let Some(i) = t.activate_from(ALTUS, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let set = choice.kind == ChoiceKind::SetMonster;
        if set && UPRIGHT.contains(&code) {
            return Some(None);
        }
        // The counters it comes with.
        let fog = clouds(&ctx) + 1 + usize::from(ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, STORM_DRAGON)) && !t.memory.activated.contains(&STORM_DRAGON));
        let threat = ctx.opp_best_attack();
        let open = ctx.monsters(ctx.opp).is_empty();
        Some(match code {
            NIMBUSMAN => {
                let attack = nimbusman(&ctx);
                (attack >= 2000 && attack > threat).then_some(2000.0 + attack as f64)
            }
            TYPHOON => {
                let mut bodies: Vec<f64> = ctx.monsters(ctx.me).into_iter().map(|c| given(&ctx, c)).collect();
                bodies.sort_by(|a, b| b.total_cmp(a));
                (bodies.len() >= 2 && bodies[1] > -1000.0).then_some(5500.0)
            }
            ABYSS_SOLDIER if !set => {
                let attack = ctx.attack_once_up(code) + if ctx.face_up_on_field(ctx.me, UMIIRUKA) { 500 } else { 0 };
                let pays = ctx.hand().into_iter().filter_map(|c| c.code).filter(|c| ctx.data(*c).is_monster() && ctx.data(*c).attribute & attributes::WATER != 0).count() >= 2;
                Some(if open || attack > threat { 3700.0 } else if pays { 3400.0 } else { 2100.0 })
            }
            ABYSS_SOLDIER => None,
            // She shuts out their Special Summons only face-up, and stands
            // only where nothing is bigger.
            STATUE if !set => {
                let attack = ctx.attack_once_up(code) + if ctx.face_up_on_field(ctx.me, UMIIRUKA) { 500 } else { 0 };
                (attack > threat && (attack >= 1500 || !open)).then_some(if attack >= 1500 { 3300.0 } else { 2500.0 })
            }
            STATUE => Some(400.0),
            GRIZZLY if set => Some(if ctx.monsters(ctx.me).is_empty() && !open { 2650.0 } else { 1800.0 }),
            CIRRO if fog >= 2 && prey(&ctx).is_some() => Some(4000.0),
            TURBULENCE if ctx.free_monster_zones(ctx.me) >= 2 && ctx.left(SMOKE_BALL) + ctx.count_in(ctx.me, Location::Graveyard, SMOKE_BALL) > 0 => Some(3500.0),
            ACID if fog >= 2 && cover(&ctx).is_some() => Some(3300.0),
            ALTUS => Some(if open || threat < 1300 { 3200.0 } else { 2600.0 }),
            CIRRO => Some(2700.0),
            ACID | TURBULENCE => Some(2300.0),
            SMOKE_BALL | GHOST_FOG | POISON_CLOUD => set.then_some(1500.0),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let card = ctx.card(member.at);
        match t.decision.hint {
            Hint::Tribute | Hint::Release if member.at.location == Location::MonsterZone => card.map(|c| given(&ctx, c)),
            Hint::SpecialSummon => match t.memory.last_activated.map(|c| ctx.canonical(c)) {
                // From the hand the card stays on the field; no counters come
                // with this Summon, so not the ones that live by them.
                Some(SUMMON_CLOUD) => {
                    let hand = if member.at.location == Location::Hand { 1000.0 } else { 0.0 };
                    Some(hand + match code {
                        ALTUS => 900.0,
                        ACID => 700.0,
                        CIRRO => 600.0,
                        TURBULENCE => 500.0,
                        _ => 100.0,
                    })
                }
                Some(GRIZZLY) => Some(match code {
                    NIMBUSMAN => 1600.0 + 500.0 * counters(&ctx) as f64 + if ctx.face_up_on_field(ctx.me, SQUALL) { 1000.0 } else { 0.0 },
                    ALTUS => 2100.0,
                    CIRRO => 1900.0,
                    GRIZZLY => 1800.0,
                    STATUE => 2000.0,
                    _ => 1000.0,
                }),
                _ => None,
            },
            _ => None,
        }
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        matches!(t.decision.hint, Hint::Tribute | Hint::Release)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let code = t.ctx.canonical(code);
        if UPRIGHT.contains(&code) {
            return Some(Position::FACE_UP_ATTACK);
        }
        (code == SMOKE_BALL).then_some(Position::FACE_UP_DEFENSE)
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        !card.position.attack || !UPRIGHT.iter().any(|c| t.ctx.is(card, *c))
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        if self.struggle.get() == ctx.obs.turn && target.position.face_up && target.battles == 0 && ctx.battle_stat(target) >= attacker.attack {
            return self.struggler(ctx).filter(|c| c.at == attacker.at).map(|_| Outcome::Win { trick: false });
        }
        // Under a barrier nothing is lost by looking at a Set monster; without
        // one the small ones only pay for its Defense.
        if target.position.face_up || target.known() || !UPRIGHT.iter().any(|c| ctx.is(attacker, *c)) {
            return None;
        }
        if covered(ctx, attacker) { Some(Outcome::Win { trick: false }) } else if attacker.attack < 1000 { Some(Outcome::Lose) } else { None }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        match code {
            BARRIER => {
                if ctx.face_up_on_field(ctx.me, BARRIER) {
                    return Some(Response::no());
                }
                let hurts = ctx.incoming_attack().map_or(false, |(attacker, target)| match target {
                    Some(c) if c.position.attack => attacker.attack - c.attack >= 300 && !covered(&ctx, c),
                    Some(_) => false,
                    None => !ctx.monsters(ctx.me).is_empty(),
                });
                Some(if hurts { Response::new(95.0) } else { Response::no() })
            }
            UPDRAFT => {
                let damage = 300 * counters(&ctx) as i32;
                Some(if damage >= ctx.opp_lp() { Response::new(200.0) } else { Response::no() })
            }
            DIAMOND_DUST_CYCLONE => {
                let target = ctx.monsters(ctx.opp).into_iter().filter(|c| c.counters >= 4 && ctx.reaches(c, code, true, true)).max_by_key(|c| (c.counters / 4, ctx.threat(c)));
                Some(target.map_or(Response::no(), |c| Response::targeting(90.0, vec![c.at])))
            }
            RAIN_STORM => {
                // The ATK of one that has fought, or that stands in their turn.
                let price = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.attack >= 2000 && ctx.view_data(c).in_set(CLOUDIAN) && (!ctx.my_turn() || c.battles > 0)).max_by_key(|c| c.attack);
                let theirs = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
                Some(match price {
                    Some(c) if theirs >= 2 => Response::targeting(85.0, vec![c.at]),
                    _ => Response::no(),
                })
            }
            NATURAL_DISASTER => Some(if ctx.face_up_on_field(ctx.me, NATURAL_DISASTER) { Response::no() } else { Response::new(60.0) }),
            FOG_CONTROL => Some(Response::no()),
            _ => None,
        }
    }
}
