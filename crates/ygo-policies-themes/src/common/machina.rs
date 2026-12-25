//! The Machines that win: Cyber Dragon, Machina Gearframe and Machina
//! Fortress.
use ygo_policies::agent::{Outcome, Strategy, Turn};
use ygo_policies::cards::races;
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::machina::Machina;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Position};
use ygo_policies::{staples, tactics};
use super::battle::{before_battle, wins_now};
use super::choices::{asker, can_summon, card_of, place};
use super::copies::seen;

const BARREL_DRAGON: u32 = 81480460;
const COMMANDER_COVINGTON: u32 = 22666164;
const CYBER_DINOSAUR: u32 = 39439590;
const CYBER_DRAGON: u32 = 70095154;
const CYBER_LASER_DRAGON: u32 = 4162088;
const GREEN_GADGET: u32 = 41172955;
const HEAVY_MECH_SUPPORT_PLATFORM: u32 = 23265594;
const JINZO: u32 = 77585513;
const JINZO_LORD: u32 = 35803249;
const LINEAR_ACCELERATOR_CANNON: u32 = 64238008;
const MACHINA_CANNON: u32 = 39284521;
const MACHINA_FORCE: u32 = 58054262;
const MACHINA_FORTRESS: u32 = 5556499;
const MACHINA_GEARFRAME: u32 = 42940404;
const MACHINA_PEACEKEEPER: u32 = 78349103;
const MACHINA_SNIPER: u32 = 23782705;
const MACHINA_SOLDIER: u32 = 60999392;
const RED_GADGET: u32 = 86445415;
const SPELL_CANCELLER: u32 = 84636823;
const YELLOW_GADGET: u32 = 13839120;
const MACHINA: u16 = 0x36;

/// A Machine among the monsters.
pub fn machine(ctx: &Ctx, card: &CardView) -> bool {
    let data = ctx.view_data(card);
    data.is_monster() && data.race & races::MACHINE != 0
}

/// The Gadget each Gadget finds.
fn next_gadget(code: u32) -> Option<u32> {
    match code {
        RED_GADGET => Some(YELLOW_GADGET),
        YELLOW_GADGET => Some(GREEN_GADGET),
        GREEN_GADGET => Some(RED_GADGET),
        _ => None,
    }
}

/// What a card is worth as long as it stays in our hand: what Fortress and
/// the discards are paid with, the least first.
pub fn kept(ctx: &Ctx, code: u32) -> i32 {
    let data = ctx.data(code);
    let copies = ctx.count_in(ctx.me, Location::Hand, code);
    let alone = ctx.monsters(ctx.me).is_empty();
    let up = |code: u32| ctx.face_up_on_field(ctx.me, code);
    match code {
        // These never come out of the hand by themselves.
        MACHINA_FORCE => 20,
        CYBER_LASER_DRAGON => 40,
        MACHINA_CANNON => 60,
        JINZO_LORD => if up(JINZO) { 2600 } else { 80 },
        CYBER_DINOSAUR => 250,
        MACHINA_FORTRESS => 150,
        BARREL_DRAGON => 300,
        COMMANDER_COVINGTON => 200,
        MACHINA_PEACEKEEPER => 500,
        // Beaten or thrown away he is worth the same: Jinzo - Returner finds him.
        JINZO => if copies >= 2 || (alone && ctx.count_in(ctx.me, Location::Graveyard, JINZO) == 0) { 120 } else { 900 },
        SPELL_CANCELLER => if copies >= 2 || alone { 300 } else { 900 },
        MACHINA_GEARFRAME => if seen(ctx, MACHINA_FORTRESS) < 3 { 2100 } else { 1300 },
        CYBER_DRAGON => if alone { 2000 } else { 600 },
        _ if next_gadget(code).is_some() => if seen(ctx, next_gadget(code).unwrap_or(0)) < 2 { 1500 } else { 900 },
        _ if data.is_monster() && data.tributes() > 0 => 400,
        _ if data.is_monster() => data.attack.max(data.defense * 2 / 3).max(300) - if copies >= 2 { 200 } else { 0 },
        _ => staples::value(code).unwrap_or(1000),
    }
}

/// The Machines of the hand that pay for the Fortress lying `there` (8 Levels
/// in all; himself in the hand counts and comes back), and what they are worth.
fn payment(ctx: &Ctx, there: CardRef, worth: impl Fn(&CardView) -> i32) -> Option<(Vec<CardRef>, i32)> {
    let hand: Vec<&CardView> = ctx.hand().into_iter().filter(|c| machine(ctx, c)).take(10).collect();
    let mut best: Option<(Vec<CardRef>, i32)> = None;
    for set in 1u32..1 << hand.len() {
        let paid: Vec<&CardView> = hand.iter().enumerate().filter(|(i, _)| set >> i & 1 == 1).map(|(_, c)| *c).collect();
        if paid.iter().map(|c| ctx.view_data(c).level).sum::<u32>() < 8 {
            continue;
        }
        // Each is a card less of the hand besides what it is worth there.
        let cost: i32 = paid.iter().map(|c| if c.at == there { 0 } else { worth(c) + 350 }).sum();
        if best.as_ref().map_or(true, |b| cost < b.1) {
            best = Some((paid.iter().map(|c| c.at).collect(), cost));
        }
    }
    best
}

/// The strongest monster this turn's Normal Summon could still bring, from the hand.
fn next_body(t: &Turn) -> i32 {
    t.choices()
        .filter(|(_, c)| c.kind == ChoiceKind::NormalSummon && place(c) == Some(Location::Hand))
        .filter_map(|(_, c)| card_of(t, c))
        .filter(|code| t.ctx.data(*code).tributes() == 0)
        .map(|code| t.ctx.attack_once_up(code))
        .max()
        .unwrap_or(0)
}

/// A Normal Summon that finds or brings another card comes before Fortress
/// is paid for: it may be the payment, or spare it.
fn summon_first(t: &Turn) -> bool {
    let ctx = t.ctx;
    can_summon(t, MACHINA_GEARFRAME) && seen(&ctx, MACHINA_FORTRESS) < 3
        || can_summon(t, MACHINA_SOLDIER) && ctx.monsters(ctx.me).is_empty() && ctx.in_hand(MACHINA_FORTRESS)
        || [RED_GADGET, GREEN_GADGET, YELLOW_GADGET].iter().any(|g| can_summon(t, *g) && next_gadget(*g).map_or(false, |n| seen(&ctx, n) < 2))
}

/// The plan of every Machina list: Cyber Dragon, Gearframe, Fortress.
#[derive(Clone, Default)]
pub struct Engine;

impl Engine {
    /// Machina Fortress, for the least the hand can pay, where he is worth it:
    /// the Summon and its payment.
    fn fortress(&self, t: &Turn) -> Option<(usize, Vec<CardRef>)> {
        let ctx = t.ctx;
        if summon_first(t) || tactics::body_waits(&Machina, t, MACHINA_FORTRESS) && !wins_now(t, 2500) {
            return None;
        }
        let summon = next_body(t);
        let best = t
            .choices()
            .filter(|(i, c)| c.kind == ChoiceKind::SpecialSummon && card_of(t, c) == Some(MACHINA_FORTRESS) && t.fresh(*i))
            .filter_map(|(i, c)| {
                // The monster this turn's Normal Summon would bring is spared.
                let worth = |c: &CardView| {
                    let code = ctx.canonical(c.code.unwrap_or(0));
                    kept(&ctx, code) + if summon > 0 && ctx.attack_once_up(code) == summon && ctx.data(code).tributes() == 0 { 600 } else { 0 }
                };
                payment(&ctx, c.at()?, worth).map(|(paid, cost)| (cost, i, paid))
            })
            .min_by_key(|(cost, _, _)| *cost)?;
        let (cost, i, paid) = best;
        let (theirs, ours) = (ctx.opp_best_attack(), ctx.my_best_attack().max(summon));
        let limit = if wins_now(t, 2500) {
            i32::MAX
        } else if paid.iter().filter(|at| **at != t.choice(i).at().unwrap_or(**at)).count() >= 3 {
            return None;
        } else if theirs > 0 && theirs >= ours {
            4000
        } else if ctx.monsters(ctx.me).is_empty() {
            2900
        } else {
            1900
        };
        (cost <= limit).then_some((i, paid))
    }

    /// What Machina Gearframe fetches.
    fn fetched(&self, ctx: &Ctx, code: u32) -> f64 {
        let hand = ctx.count_in(ctx.me, Location::Hand, MACHINA_FORTRESS);
        let both = hand + ctx.count_in(ctx.me, Location::Graveyard, MACHINA_FORTRESS);
        // With Fortress in the hand another Machine pays for him: is there one?
        let pays = ctx.hand().iter().any(|c| machine(ctx, c) && !ctx.is(c, MACHINA_FORTRESS));
        match code {
            MACHINA_FORTRESS if hand == 0 || !pays => 6000.0,
            // One of 8 Levels pays for him alone, also when he lies in the Graveyard.
            MACHINA_CANNON if both >= 1 => 5500.0,
            MACHINA_FORTRESS if both < 2 => 5400.0,
            MACHINA_PEACEKEEPER => 5200.0,
            MACHINA_FORTRESS => 5000.0,
            MACHINA_SNIPER | MACHINA_SOLDIER => 3000.0,
            MACHINA_CANNON => 1500.0,
            _ => 1000.0,
        }
    }
}

impl Strategy for Engine {
    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        match (c.kind, card_of(t, c)) {
            // Himself he is a small body for a whole hand; he pays for Fortress.
            (ChoiceKind::SpecialSummon, Some(MACHINA_CANNON)) => true,
            (ChoiceKind::NormalSummon | ChoiceKind::SetMonster, Some(MACHINA_FORTRESS)) => true,
            // A Union attacks first and rides in Main Phase 2: at the window
            // after a Summon or a search it would get on before the battle.
            (ChoiceKind::Activate, Some(MACHINA_GEARFRAME | MACHINA_PEACEKEEPER | HEAVY_MECH_SUPPORT_PLATFORM)) if place(c) == Some(Location::MonsterZone) => {
                matches!(t.decision.kind, DecisionKind::Chain { triggers: false, .. }) && ctx.my_turn() && ctx.main1()
            }
            // Only at the price reckoned in `fortress`.
            (ChoiceKind::SpecialSummon, Some(MACHINA_FORTRESS)) => self.fortress(t).map_or(true, |(i, _)| t.choice(i).at() != c.at()),
            // The last blow, or nothing.
            (ChoiceKind::Activate, Some(LINEAR_ACCELERATOR_CANNON)) => !ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).attack / 2 >= ctx.opp_lp()),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(CYBER_DRAGON), Some(Location::Hand)).filter(|_| !staples::hole_first(t, 2100)) {
            return t.pick(i);
        }
        if let Some((i, paid)) = self.fortress(t) {
            return t.pick_targeting(i, paid);
        }
        if ctx.face_up_on_field(ctx.me, COMMANDER_COVINGTON) {
            if let Some(i) = t.activate_from(COMMANDER_COVINGTON, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let alone = ctx.monsters(ctx.me).is_empty();
        let summon = c.kind == ChoiceKind::NormalSummon;
        Some(match code {
            MACHINA_GEARFRAME if summon && seen(&ctx, MACHINA_FORTRESS) < 3 => Some(4000.0),
            MACHINA_SOLDIER if summon && alone => {
                // He brings a Machina of the hand, Fortress for nothing.
                if ctx.in_hand(MACHINA_FORTRESS) { Some(4400.0) } else if ctx.in_hand(MACHINA_SNIPER) { Some(2500.0) } else { return None }
            }
            _ => return None,
        })
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // Destroyed in battle he destroys a card: the one that beat him.
        let known = target.position.face_up && target.position.attack && !ctx.battle_proof(target);
        let beaten = target.attack - attacker.attack;
        (ctx.is(attacker, MACHINA_FORTRESS) && !attacker.negated && known && beaten > 0 && beaten <= 1000 && ctx.my_lp() - beaten >= 2000
            && ctx.reaches(target, MACHINA_FORTRESS, true, true) && !ctx.monsters_banished())
        .then_some(Outcome::Trade)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let best = ctx.opp_best_attack();
        // He attacks what is somewhat stronger: his effect takes it.
        (ctx.canonical(code) == MACHINA_FORTRESS && before_battle(t) && best <= 3500 && ctx.my_lp() - (best - 2500) >= 2000).then_some(Position::FACE_UP_ATTACK)
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let by = asker(t);
        match t.decision.hint {
            Hint::AddToHand if m.at.location == Location::Deck && by == Some(MACHINA_GEARFRAME) => Some(self.fetched(&ctx, code)),
            Hint::AddToHand if m.at.location == Location::Deck && by == Some(MACHINA_PEACEKEEPER) => Some(match code {
                MACHINA_GEARFRAME => 5000.0,
                MACHINA_PEACEKEEPER => 3000.0,
                _ => 2000.0 + ctx.data(code).attack as f64,
            }),
            Hint::Discard | Hint::ToGraveyard if m.at.location == Location::Hand => Some(-(kept(&ctx, code) as f64)),
            Hint::SpecialSummon if by == Some(MACHINA_SOLDIER) => Some(match code {
                MACHINA_FORTRESS => 5000.0,
                MACHINA_GEARFRAME if seen(&ctx, MACHINA_FORTRESS) < 3 => 100.0,
                _ => ctx.data(code).attack as f64,
            }),
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        // Gearframe finds more Summoned from the hand than brought by Soldier.
        let only_gearframe = !ctx.hand().iter().any(|c| ctx.view_data(c).in_set(MACHINA) && ctx.view_data(c).is_monster() && !ctx.is(c, MACHINA_GEARFRAME) && !ctx.is(c, MACHINA_SOLDIER) && !ctx.is(c, MACHINA_CANNON));
        (t.decision.subject.map(|c| ctx.canonical(c)) == Some(MACHINA_SOLDIER) && only_gearframe && seen(&ctx, MACHINA_FORTRESS) < 3).then_some(false)
    }

    fn brings(&self, _ctx: &Ctx, code: u32) -> bool {
        code == MACHINA_SOLDIER
    }
}
