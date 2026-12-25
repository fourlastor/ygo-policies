//! The Nordic monsters: small bodies that leave more small bodies behind, and
//! the god they are together, Thor, Loki or Odin with Level 10.
//!
//! [`Pilot::plan`] counts the Synchro Summon of a turn before the first step
//! to it: Tanngnjostr turned to Attack Position with the Nordic Beast he
//! brings, the monster Gleipnir fetches, Guldfaxe by himself, the Normal
//! Summon with whatever it puts beside itself (Dverg's second, Ljosalf's
//! from the hand, Valkyrie's two tokens). The first step of the best one is
//! taken and the rest counted again. Without one the goats are Set to fall:
//! Tanngrisnir leaves two tokens, Tanngnjostr waits in the hand while he
//! stands. The god's own effect comes before his attack, Gungnir banishes
//! the monster that would have been lost, and Gotterdammerung lends the god
//! out only after he has attacked and with something against his blow.
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;
use crate::common::battle::{before_battle, wearer};
use crate::common::cards::{LOKI, ODIN, THOR};
use crate::common::copies::count;
use crate::common::naturia::denies;
use crate::common::synchro::{best_synchro, bodies, body_cost, synchro_value, Body, Synchro};

const GULDFAXE: u32 = 41788781;
const TANNGNJOSTR: u32 = 14677495;
const TANNGRISNIR: u32 = 15394083;
const GARMR: u32 = 88283496;
const TYR: u32 = 2333365;
const LJOSALF: u32 = 40666140;
const SVARTALF: u32 = 77060848;
const DVERG: u32 = 13455953;
const MIMIR: u32 = 76348260;
const VALKYRIE: u32 = 40844552;
const HAMSTER: u32 = 5220687;
const GLEIPNIR: u32 = 14464864;
const REINFORCEMENT: u32 = 32807846;
const DRAUPNIR: u32 = 55154048;
const GUNGNIR: u32 = 15286412;
const BRISINGAMEN: u32 = 42793609;
const LAEVATEINN: u32 = 89792713;
const MJOLLNIR: u32 = 89914395;
const GOTTERDAMMERUNG: u32 = 91148083;
const RAGNAROK: u32 = 28643791;
const SOLEMN_AUTHORITY: u32 = 16308000;
const BATTLE_INSTINCT: u32 = 60534585;
const CREATURE_SWAP: u32 = 31036355;
const SOUL_EXCHANGE: u32 = 68005187;
const THREATENING_ROAR: u32 = 36361633;
const WABOKU: u32 = 12607053;
const SWORDS: u32 = 72302403;
const TOMATO: u32 = 83011277;
const GIANT_RAT: u32 = 97017120;
const ANGEL: u32 = 95956346;
const RYKO: u32 = 21502796;
/// Valkyrie's token.
const EINHERJAR: u32 = 40844553;

const SET_NORDIC: u16 = 0x42;

/// One step towards the Synchro Summon.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Step {
    /// A monster turned up or to Attack Position, and what it brings.
    Turn(CardRef, Option<u32>),
    Fetch(u32),
    /// Guldfaxe against a Synchro Monster, by himself.
    Call,
    Summon(u32),
    Beside(u32),
}

#[derive(Clone, Debug)]
struct Plan {
    steps: Vec<Step>,
    synchro: Synchro,
}

fn nordic(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).in_set(SET_NORDIC)
}

fn god(code: u32) -> bool {
    matches!(code, THOR | LOKI | ODIN)
}

fn is_god(ctx: &Ctx, card: &CardView) -> bool {
    card.position.face_up && card.code.map_or(false, |c| god(ctx.canonical(c)))
}

/// Copies nobody has seen yet, with `held` of them in the list.
fn left(ctx: &Ctx, code: u32, held: usize) -> usize {
    let seen: usize = [Location::Hand, Location::MonsterZone, Location::Graveyard, Location::Banished].iter().map(|l| count(ctx, *l, code)).sum();
    held.saturating_sub(seen)
}

/// Another face-up Nordic monster of ours keeps Tyr on the field.
fn company(ctx: &Ctx) -> bool {
    ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.code.map_or(false, |k| nordic(ctx, k) && ctx.canonical(k) != TYR))
}

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

fn token(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).is(types::TOKEN)
}

#[derive(Clone, Default)]
pub struct Pilot {
    plan: Option<Plan>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

impl Pilot {
    /// The best Synchro Summon of this turn and the steps to it.
    fn plan(t: &Turn) -> Option<Plan> {
        let ctx = &t.ctx;
        let held: Vec<u32> = ctx.hand_codes().into_iter().map(|c| ctx.canonical(c)).collect();
        let turns = |at: CardRef| t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at() == Some(at)).is_some();
        // What stands face-up, and what can be turned up.
        let mut standing = bodies(ctx);
        let mut downs: Vec<CardRef> = Vec::new();
        for card in ctx.monsters(ctx.me).into_iter().filter(|c| !c.position.face_up && turns(c.at)) {
            let Some(code) = card.code.map(|c| ctx.canonical(c)) else { continue };
            let data = ctx.data(code);
            standing.push(Body { at: Some(card.at), code, level: data.level, tuner: data.is_tuner(), cost: body_cost(ctx, card) });
            downs.push(card.at);
        }
        let goat = ctx.monsters(ctx.me).into_iter().find(|c| ctx.is(c, TANNGNJOSTR) && !c.position.attack && turns(c.at)).map(|c| c.at);
        let mut brought: Vec<Option<u32>> = vec![None];
        if goat.is_some() && ctx.free_monster_zones(ctx.me) > 0 {
            brought = [GULDFAXE, TANNGRISNIR, GARMR].into_iter().filter(|c| left(ctx, *c, if *c == GARMR { 1 } else { 2 }) > 0).map(Some).collect();
            brought.push(None);
        }
        let mut fetched: Vec<Option<u32>> = vec![None];
        if t.find(ChoiceKind::Activate, Some(GLEIPNIR), None).is_some() {
            fetched.extend([GULDFAXE, TANNGRISNIR, TANNGNJOSTR, LJOSALF, VALKYRIE].into_iter().filter(|c| left(ctx, *c, 2) > 0 && !held.contains(c)).map(Some));
        }
        let calls: &[bool] = if t.find(ChoiceKind::SpecialSummon, Some(GULDFAXE), Some(Location::Hand)).is_some() { &[false, true] } else { &[false] };
        let highest = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).map(|c| c.level).max().unwrap_or(0);
        let alone = ctx.monsters(ctx.me).is_empty() && ctx.spell_traps(ctx.me).is_empty() && !ctx.monsters(ctx.opp).is_empty();
        let room = ctx.free_monster_zones(ctx.me);
        // Svartalf's Tribute: a monster of theirs by Soul Exchange, or the
        // least of ours.
        let offered = t.memory.activated.contains(&SOUL_EXCHANGE);
        let price_of = standing.iter().filter(|b| b.at.is_some()).min_by(|a, b| a.cost.total_cmp(&b.cost)).filter(|b| b.cost <= 450.0).and_then(|b| b.at);
        let price = |code: u32| 250.0 + 0.2 * ctx.data(code).attack as f64;
        let mut best: Option<Plan> = None;
        let mut most = 700.0;
        for bring in &brought {
            for fetch in &fetched {
                let mut hand = held.clone();
                hand.extend(*fetch);
                hand.sort_unstable();
                let mut kinds = hand.clone();
                kinds.dedup();
                // The Normal Summon and what comes with it.
                let mut summons: Vec<(Vec<Step>, Vec<Body>)> = vec![(Vec::new(), Vec::new())];
                if !ctx.obs.summon_used {
                    let small = |c: &&u32| ctx.data(**c).is_monster() && ctx.data(**c).tributes() == 0;
                    if hand.contains(&SVARTALF) && (offered || price_of.is_some()) {
                        summons.push((vec![Step::Summon(SVARTALF)], vec![Body::new(ctx, SVARTALF, 400.0)]));
                    }
                    for &code in kinds.iter().filter(small) {
                        let body = Body::new(ctx, code, price(code));
                        summons.push((vec![Step::Summon(code)], vec![body]));
                        if code == VALKYRIE && alone && hand.iter().filter(|c| nordic(ctx, **c)).count() >= 3 {
                            let shield = Body { at: None, code: EINHERJAR, level: 4, tuner: false, cost: 300.0 };
                            summons.push((vec![Step::Summon(code)], vec![body, shield, shield]));
                        }
                        if !matches!(code, DVERG | LJOSALF) {
                            continue;
                        }
                        for &other in kinds.iter().filter(small).filter(|c| nordic(ctx, **c) && (**c != code || hand.iter().filter(|h| *h == *c).count() > 1)) {
                            if code == DVERG || ctx.data(other).level <= highest {
                                summons.push((vec![Step::Summon(code), Step::Beside(other)], vec![body, Body::new(ctx, other, price(other))]));
                            }
                        }
                    }
                }
                for &call in calls {
                    for (steps, bodies) in &summons {
                        let mut all: Vec<Step> = Vec::new();
                        let mut pool = standing.clone();
                        if steps.first() == Some(&Step::Summon(SVARTALF)) && !offered {
                            pool.retain(|b| b.at != price_of);
                        }
                        if let (Some(at), Some(_)) = (goat, bring) {
                            all.push(Step::Turn(at, *bring));
                        }
                        // The one he brings costs nothing.
                        pool.extend(bring.map(|code| Body::new(ctx, code, 0.0)));
                        all.extend(fetch.map(Step::Fetch));
                        if call {
                            all.push(Step::Call);
                            pool.push(Body::new(ctx, GULDFAXE, price(GULDFAXE)));
                        }
                        all.extend(steps.iter().copied());
                        pool.extend(bodies.iter().copied());
                        let coming = pool.iter().filter(|b| b.at.is_none() && b.cost > 0.0).count();
                        // A card fetched is used, or it is another plan.
                        let used = fetch.map_or(true, |f| call && f == GULDFAXE || steps.iter().any(|s| *s == Step::Summon(f) || *s == Step::Beside(f)) || f != VALKYRIE && steps.first() == Some(&Step::Summon(VALKYRIE)));
                        if !used || coming + bring.iter().count() > room {
                            continue;
                        }
                        let ask = |chosen: &[Body]| chosen.iter().filter(|b| b.at.is_none() && b.cost > 0.0).count() == coming;
                        let Some(synchro) = best_synchro(ctx, &pool, &ask, &|code, used| Some(synchro_value(ctx, code, used))) else { continue };
                        let worth = synchro.worth - if fetch.is_some() { 350.0 } else { 0.0 } - 20.0 * all.len() as f64;
                        if worth > most {
                            most = worth;
                            // What lies face-down is turned up first.
                            let mut steps: Vec<Step> = downs.iter().filter(|at| synchro.uses(**at) && !all.iter().any(|s| matches!(s, Step::Turn(a, _) if a == *at))).map(|at| Step::Turn(*at, None)).collect();
                            steps.extend(all);
                            best = Some(Plan { steps, synchro });
                        }
                    }
                }
            }
        }
        best
    }

    /// Svartalf for a token, and a Nordic monster back in the hand.
    fn darker(ctx: &Ctx) -> bool {
        let back = ctx.graveyard(ctx.me).iter().any(|c| c.code.map_or(false, |k| nordic(ctx, k) && ctx.data(k).is_monster()));
        back && ctx.monsters(ctx.me).iter().any(|c| token(ctx, c))
    }

    /// How much we want this monster in the hand, when no Synchro Summon
    /// asks for one.
    fn fetch(&self, ctx: &Ctx, code: u32) -> f64 {
        if let Some(plan) = &self.plan {
            if plan.steps.iter().any(|s| matches!(s, Step::Fetch(c) if *c == code)) {
                return 9000.0;
            }
        }
        let have = |code: u32| count(ctx, Location::Hand, code) + count(ctx, Location::MonsterZone, code) > 0;
        let tokens = ctx.monsters(ctx.me).iter().filter(|c| token(ctx, c)).count();
        let score = match code {
            TYR if company(ctx) && !have(TYR) => 3300.0,
            GULDFAXE => if tokens > 0 || have(TANNGRISNIR) && have(TANNGNJOSTR) { 3400.0 } else { 2000.0 },
            TANNGNJOSTR => 2900.0,
            TANNGRISNIR => 2800.0 + if have(TANNGNJOSTR) { 300.0 } else { 0.0 },
            SVARTALF if Self::darker(ctx) => 3000.0,
            DVERG if have(TYR) => 2600.0,
            VALKYRIE => 1500.0,
            GARMR => 1700.0,
            _ => ctx.data(code).attack as f64,
        };
        score - if have(code) { 1500.0 } else { 0.0 }
    }

    /// The card of theirs that goes, and what it is worth.
    fn hit(ctx: &Ctx) -> Option<(CardRef, i32)> {
        let monsters = ctx.monsters(ctx.opp).into_iter().map(|c| (c.at, ctx.sweep_worth(c)));
        let others = ctx.spell_traps(ctx.opp).into_iter().map(|c| (c.at, if c.position.face_up { 1000 } else { 900 }));
        monsters.chain(others).max_by_key(|(_, worth)| *worth)
    }

    /// The monster of ours that Gungnir banishes for two turns: what would
    /// be lost anyway, or a token.
    fn banished(ctx: &Ctx, lost: Option<CardRef>) -> Option<CardRef> {
        let ours: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.code.map_or(false, |k| nordic(ctx, k) || god(ctx.canonical(k)))).collect();
        if let Some(at) = lost.filter(|at| ours.iter().any(|c| c.at == *at)) {
            return Some(at);
        }
        // Nobody leaves Tyr alone, or he falls.
        let only = |c: &CardView| up(ctx, TYR) && !ctx.is(c, TYR) && ours.iter().filter(|o| !ctx.is(o, TYR) && nordic(ctx, o.code.unwrap_or(0))).count() == 1;
        ours.iter().filter(|c| !is_god(ctx, c) && !only(c)).min_by_key(|c| if token(ctx, c) { 0 } else { c.attack.max(c.defense / 2) + 200 }).map(|c| c.at)
    }

    /// Will the lent god not end us? Their monsters and his blow against our
    /// Life Points, or something that stops the attack.
    fn lends(ctx: &Ctx, card: &CardView) -> bool {
        let covered = ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, THREATENING_ROAR) || ctx.is(c, WABOKU) || ctx.is(c, SWORDS) && c.position.face_up) || [THREATENING_ROAR, WABOKU, SWORDS].iter().any(|c| ctx.in_hand(*c));
        let cards = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
        let blow: i32 = card.attack + ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).map(|c| c.attack.max(0)).sum::<i32>();
        let spared = ctx.monsters(ctx.me).iter().filter(|c| !is_god(ctx, c)).count();
        cards >= 2 && covered || cards >= 3 && (ctx.my_lp() > blow + 1500 || spared >= 2 && ctx.my_lp() > card.attack)
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if choice.kind != ChoiceKind::Activate || !ctx.my_turn() {
            return false;
        }
        let theirs = ctx.monsters(ctx.opp);
        let striker = || ctx.monsters(ctx.me).into_iter().any(|c| is_god(ctx, c) && ctx.can_attack(c));
        match code {
            // Kept for the turn that needs it, while there is a Summon
            // without it.
            GLEIPNIR => {
                let planned = self.plan.as_ref().map(|p| p.steps.iter().any(|s| matches!(s, Step::Fetch(_))));
                let starter = ctx.hand().iter().any(|c| c.code.map_or(false, |k| matches!(ctx.canonical(k), TANNGNJOSTR | TANNGRISNIR | HAMSTER | GARMR | TOMATO | GIANT_RAT | ANGEL)));
                let spare = count(ctx, Location::Hand, GLEIPNIR) >= 2;
                planned != Some(true) && starter && !spare
            }
            THOR => !before_battle(t) || !theirs.iter().any(|c| c.position.face_up && ctx.view_data(c).is(types::EFFECT)),
            ODIN => !before_battle(t) || ctx.spell_traps(ctx.opp).is_empty(),
            MJOLLNIR => !before_battle(t) || !striker(),
            RAGNAROK => !before_battle(t) || !striker() || ctx.set_backrow(ctx.opp).is_empty(),
            GOTTERDAMMERUNG => before_battle(t) || !ctx.monsters(ctx.me).into_iter().any(|c| is_god(ctx, c) && Self::lends(ctx, c)),
            DRAUPNIR => wearer(t, 800, &|c| c.code.map_or(false, |k| nordic(ctx, k) || god(ctx.canonical(k)))).is_none(),
            // A token goes over to them, nothing that still makes a god.
            CREATURE_SWAP => {
                let gift = ctx.monsters(ctx.me).iter().map(|c| c.attack.max(ctx.view_data(c).attack)).min().unwrap_or(9999);
                gift > 900 || theirs.iter().any(|c| ctx.threat(c) < 1200) || self.plan.is_some()
            }
            SOUL_EXCHANGE => !ctx.in_hand(SVARTALF) || ctx.obs.summon_used || theirs.iter().all(|c| ctx.threat(c) < 1500),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let twice = count(ctx, Location::Hand, code) > 1;
        Some(match code {
            ODIN => 4100,
            THOR => 3900,
            LOKI => 3800,
            TANNGNJOSTR => if twice { 1100 } else { 2400 },
            GULDFAXE => if twice { 1000 } else { 2100 },
            TANNGRISNIR => if twice { 1300 } else { 1900 },
            GLEIPNIR => 2300,
            VALKYRIE => if twice { 600 } else { 1300 },
            SVARTALF => 1500,
            TYR => if twice { 700 } else { 1500 },
            GARMR => 1300,
            LJOSALF => 1200,
            DVERG => 900,
            // He comes back out of the Graveyard.
            MIMIR => 150,
            GUNGNIR => 1600,
            BATTLE_INSTINCT | BRISINGAMEN | LAEVATEINN => 900,
            MJOLLNIR | GOTTERDAMMERUNG | RAGNAROK | SOLEMN_AUTHORITY => if ctx.monsters(ctx.me).iter().any(|c| is_god(ctx, c)) { 1700 } else { 350 },
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        self.plan = Self::plan(t);
        for code in [THOR, ODIN] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        // Hamster and Ryko do their work as they turn up.
        if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && matches!(c.code().map(|k| ctx.canonical(k)), Some(HAMSTER | RYKO)) && c.at().and_then(|at| ctx.card(at)).map_or(false, |c| !c.position.face_up)) {
            return t.pick(i);
        }
        if let Some(plan) = self.plan.clone() {
            match plan.steps.first() {
                Some(Step::Turn(at, _)) => {
                    if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at() == Some(*at)) {
                        return t.pick(i);
                    }
                }
                Some(Step::Fetch(_)) => {
                    if let Some(i) = t.activate(GLEIPNIR) {
                        return t.pick(i);
                    }
                }
                Some(Step::Call) => {
                    if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(GULDFAXE), Some(Location::Hand)) {
                        return t.pick(i);
                    }
                }
                None => {
                    if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(plan.synchro.code), Some(Location::Extra)) {
                        return t.pick(i);
                    }
                }
                _ => {}
            }
        }
        for code in [REINFORCEMENT, GLEIPNIR] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        // Their monster for Svartalf.
        if let Some(i) = t.activate_from(SOUL_EXCHANGE, Location::Hand) {
            if let Some(card) = ctx.monsters(ctx.opp).into_iter().max_by_key(|c| ctx.threat(c)) {
                return t.pick_targeting(i, vec![card.at]);
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Guldfaxe comes for nothing against a Synchro Monster.
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(GULDFAXE), Some(Location::Hand)) {
            if self.plan.is_some() {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(DRAUPNIR, Location::Hand) {
            if let Some(at) = wearer(t, 800, &|c| c.code.map_or(false, |k| nordic(&ctx, k) || god(ctx.canonical(k)))) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        let gods = |able: bool| ctx.monsters(ctx.me).into_iter().filter(|c| is_god(&ctx, c) && (!able || ctx.can_attack(c))).max_by_key(|c| c.attack).map(|c| c.at);
        for code in [RAGNAROK, MJOLLNIR] {
            if let (Some(i), Some(at)) = (t.activate(code), gods(true)) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let (Some(i), Some(at)) = (t.activate(GOTTERDAMMERUNG), gods(false)) {
            return t.pick_targeting(i, vec![at]);
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let normal = choice.kind == ChoiceKind::NormalSummon;
        let ours = ctx.monsters(ctx.me);
        let threat = ctx.opp_best_attack();
        let strikes = before_battle(t) && ctx.monsters(ctx.opp).is_empty();
        if normal {
            if let Some(plan) = &self.plan {
                let next = plan.steps.iter().find(|s| matches!(s, Step::Summon(_) | Step::Beside(_)));
                if matches!(next, Some(Step::Summon(c) | Step::Beside(c)) if *c == code) {
                    return Some(Some(4500.0 + plan.synchro.worth));
                }
            }
        }
        let held = |code: u32| ctx.in_hand(code);
        let brings = ctx.hand().iter().filter(|c| Some(c.at) != choice.at()).filter_map(|c| c.code).any(|k| nordic(&ctx, k) && ctx.data(k).is_monster() && ours.iter().any(|o| o.position.face_up && o.level >= ctx.data(k).level));
        Some(match code {
            // Beside another one he holds the field for both.
            TYR if normal => company(&ctx).then_some(2700.0),
            TYR => None,
            DVERG if normal => held(TYR).then_some(2600.0),
            // Better than nothing: Gungnir asks for one of them, and Mimir
            // wants to be in the Graveyard.
            MIMIR => (!normal && ours.is_empty()).then_some(400.0),
            DVERG => (!normal && ours.is_empty()).then_some(120.0),
            VALKYRIE => (!normal && ours.is_empty() && threat > 0).then_some(110.0),
            TANNGRISNIR if normal => strikes.then_some(2000.0),
            // He falls, and his brother follows out of the hand.
            TANNGRISNIR => (!strikes).then_some(if held(TANNGNJOSTR) { 2650.0 } else { 2350.0 }),
            TANNGNJOSTR if normal => None,
            TANNGNJOSTR => (!ours.iter().any(|c| ctx.is(c, TANNGRISNIR))).then_some(2300.0),
            HAMSTER => (!normal).then_some(2500.0),
            GARMR => (!normal).then_some(2100.0),
            GULDFAXE if normal => strikes.then_some(1500.0),
            GULDFAXE => (ours.is_empty() && threat > 0).then_some(300.0),
            LJOSALF if normal => if brings { Some(2400.0) } else { strikes.then_some(1700.0) },
            LJOSALF => (ours.is_empty() && threat > 0).then_some(500.0),
            SVARTALF if normal => (t.memory.activated.contains(&SOUL_EXCHANGE) || Self::darker(&ctx)).then_some(4000.0),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let code = t.ctx.canonical(choice.code()?);
        (code == GULDFAXE).then_some(false)
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        if !ctx.data(code).is(types::SYNCHRO) {
            return None;
        }
        Some(self.plan.as_ref().filter(|plan| plan.steps.is_empty() && plan.synchro.code == code).map(|plan| plan.synchro.worth))
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let code = t.ctx.canonical(code);
        match code {
            TANNGNJOSTR | GARMR | GULDFAXE | MIMIR | DVERG => Some(Position::FACE_UP_DEFENSE),
            _ if t.ctx.data(code).is(types::TOKEN) => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = t.ctx;
        // Tanngnjostr is turned by the plan alone.
        !(ctx.is(card, TANNGNJOSTR) && !card.position.attack && self.plan.is_none() && ctx.opp_best_attack() > 800)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        if let Some(response) = denies(t, code) {
            return Some(response);
        }
        let from = choice.at().map(|at| at.location);
        let hostile = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp);
        let struck = ctx.incoming_attack().filter(|(a, b)| ctx.attack_hurts(a, *b));
        let closing = !ctx.my_turn() && ctx.phase() == Some(Phase::End) && ctx.obs.chain.is_empty();
        let ours = ctx.monsters(ctx.me);
        Some(match code {
            TANNGNJOSTR | TANNGRISNIR | LJOSALF | HAMSTER | DVERG | SVARTALF | GARMR | RYKO => Response::new(130.0),
            // The two monsters of the hand are Odin, or they stay there.
            VALKYRIE => Response::new(if ctx.count_in(ctx.me, Location::Extra, ODIN) > 0 { 130.0 } else { 0.0 }),
            THOR | ODIN | LOKI if from == Some(Location::Graveyard) => Response::new(130.0),
            LOKI => Response::new(if hostile.is_some() { 98.0 } else { 0.0 }),
            THOR | ODIN => Response::new(if ctx.obs.chain.is_empty() && !ctx.my_turn() { 0.0 } else { 120.0 }),
            MIMIR => {
                let spells = ctx.hand().iter().filter(|c| ctx.view_data(c).is_spell()).count();
                let least = ctx.hand().iter().filter(|c| ctx.view_data(c).is_spell()).filter_map(|c| c.code).filter_map(|c| self.value(&ctx, ctx.canonical(c))).min().unwrap_or(1000);
                Response::new(if spells >= 2 || spells == 1 && least <= 400 { 60.0 } else { 0.0 })
            }
            BATTLE_INSTINCT => Response::new(90.0),
            // A Trap: in their End Phase, for the turn that begins, or
            // before it is destroyed.
            GLEIPNIR => {
                let lost = hostile.map_or(false, |l| choice.at().map_or(false, |at| l.targets.contains(&at) || staples::doomed(&ctx, l, at)));
                Response::new(if lost { 96.0 } else if closing { 80.0 } else { 0.0 })
            }
            // A trade at least with whatever destroyed one of ours.
            LAEVATEINN => match ctx.monsters(ctx.opp).into_iter().filter(|c| c.battles > 0).max_by_key(|c| ctx.threat(c)) {
                Some(card) if !ctx.my_turn() => Response::targeting(90.0, vec![card.at]),
                _ => Response::no(),
            },
            GUNGNIR => {
                let lost = struck.and_then(|(_, b)| b.map(|b| b.at)).or_else(|| {
                    let link = hostile?;
                    ours.iter().map(|c| c.at).find(|at| link.targets.contains(at) || staples::doomed(&ctx, link, *at))
                });
                let (Some((target, worth)), Some(price)) = (Self::hit(&ctx), Self::banished(&ctx, lost)) else { return Some(Response::no()) };
                let attacker = struck.map(|(a, _)| (a.at, ctx.sweep_worth(a)));
                match (lost, attacker) {
                    // The attacker, unless something far better stands there.
                    (Some(_), Some((at, attack))) => Response::targeting(92.0, vec![price, if worth > attack + 800 { target } else { at }]),
                    (Some(_), None) => Response::targeting(96.0, vec![price, target]),
                    (None, Some((at, _))) if ctx.my_lp() <= 3000 => Response::targeting(90.0, vec![price, at]),
                    _ if closing && worth >= 1700 => Response::targeting(50.0, vec![price, target]),
                    _ => Response::no(),
                }
            }
            BRISINGAMEN => match struck {
                Some((a, Some(b))) if b.position.face_up && b.position.attack => {
                    let model = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).max_by_key(|c| ctx.view_data(c).attack);
                    match model {
                        Some(c) if ctx.view_data(c).attack > a.attack || ctx.view_data(c).attack == a.attack && ctx.threat(a) >= ctx.threat(b) + 400 => Response::targeting(88.0, vec![b.at, c.at]),
                        _ => Response::no(),
                    }
                }
                _ => Response::no(),
            },
            SOLEMN_AUTHORITY => Response::new(if ours.iter().any(|c| is_god(&ctx, c)) && !ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, SOLEMN_AUTHORITY) && c.position.face_up) { 60.0 } else { 0.0 }),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let mine = member.at.controller == ctx.me;
        let code = ctx.canonical(member.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let hint = t.decision.hint;
        let data = ctx.data(code);
        let attack = data.attack as f64;
        if !mine {
            return None;
        }
        if hint == Hint::SynchroMaterial {
            let plan = self.plan.as_ref()?;
            return Some(if god(code) { -15_000.0 } else if plan.synchro.uses(member.at) { 20_000.0 } else { -attack - 500.0 });
        }
        if member.at.location == Location::MonsterZone && matches!(hint, Hint::Tribute | Hint::Release) {
            let card = ctx.card(member.at)?;
            return Some(if token(&ctx, card) { 5000.0 } else { -(card.attack as f64) });
        }
        if member.at.location == Location::MonsterZone && source == Some(CREATURE_SWAP) {
            let card = ctx.card(member.at)?;
            return Some(if token(&ctx, card) { 5000.0 } else { -(card.attack as f64) });
        }
        let beside = |code: u32| self.plan.as_ref().map_or(false, |p| p.steps.iter().any(|s| *s == Step::Beside(code)));
        let turned = |code: u32| self.plan.as_ref().map_or(false, |p| p.steps.iter().any(|s| matches!(s, Step::Turn(_, Some(c)) if *c == code)));
        match hint {
            Hint::AddToHand if matches!(source, Some(GLEIPNIR | REINFORCEMENT)) => Some(self.fetch(&ctx, code)),
            Hint::Target | Hint::AddToHand if source == Some(SVARTALF) => Some(self.fetch(&ctx, code)),
            Hint::Banish if source == Some(VALKYRIE) => Some(3000.0 - self.value(&ctx, code).unwrap_or(1000) as f64),
            Hint::SpecialSummon if source == Some(TANNGNJOSTR) => Some(match code {
                _ if turned(code) => 9000.0,
                GULDFAXE => 5000.0,
                TANNGRISNIR => 4000.0,
                _ => attack,
            }),
            Hint::SpecialSummon if source == Some(LJOSALF) => Some(match code {
                _ if beside(code) => 9000.0,
                TYR => 4000.0,
                TANNGNJOSTR => 3500.0,
                TANNGRISNIR => 3000.0,
                GARMR => 2500.0,
                _ => attack,
            }),
            Hint::SpecialSummon if source == Some(HAMSTER) => Some(match code {
                TANNGNJOSTR => 6500.0,
                TANNGRISNIR => 5000.0,
                _ => attack,
            }),
            // He leaves two tokens, whoever fells him.
            Hint::SpecialSummon if matches!(source, Some(GIANT_RAT | BATTLE_INSTINCT)) => match code {
                TANNGRISNIR => Some(5000.0),
                GARMR => Some(3500.0),
                _ => None,
            },
            Hint::SpecialSummon if source == Some(TOMATO) => (code == SVARTALF).then_some(4000.0),
            Hint::SpecialSummon if source == Some(ANGEL) => (code == LJOSALF).then_some(3000.0),
            _ => None,
        }
    }
}
