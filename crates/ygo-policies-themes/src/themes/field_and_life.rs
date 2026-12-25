//! The `field-and-life` theme: one Field Spell the list is built on, and Life
//! Points as a resource.
//!
//! The Field Spell, or what fetches it, comes first, and a second copy stays
//! in the hand. The Sanctuary in the Sky turns a lead in Life Points into the
//! ATK of The Agent of Force - Mars and the last blow of The Agent of
//! Judgment - Saturn, so Aegis of Gaia turns up for them. Savage Colosseum
//! destroys what did not attack: ours attack or lie down, theirs are stopped
//! in their Battle Phase. What feeds on banished cards waits until enough
//! lie there; Brain Research Lab gives the second Summon, and its costs are
//! paid in Life Points while there are enough, for every counter burns us.
//!
//! The planner goes over the whole turn first; under our own rules the hand-made pilots of the Agents and of the Psychics play
//! the lists of their archetypes.
use crate::shared::planner::{self, Deck};
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::agents::Agents;
use ygo_policies::decks::psychic::Psychic;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;
use crate::common::layers::Under;

const AEGIS_OF_GAIA: u32 = 47060347;
const AIRKNIGHT_PARSHATH: u32 = 18036057;
const ANCIENT_SACRED_WYVERN: u32 = 25958491;
const ARMORED_AXON_KICKER: u32 = 62742651;
const BRAIN_RESEARCH_LAB: u32 = 85668449;
const CLEAR_VICE_DRAGON: u32 = 97811903;
const CLEAR_WORLD: u32 = 33900648;
const DNA_TRANSPLANT: u32 = 56769674;
const D_D_DYNAMITE: u32 = 8628798;
const D_D_SCOUT_PLANE: u32 = 3773196;
const D_D_SURVIVOR: u32 = 48092532;
const FUTURE_VISIONS: u32 = 87902575;
const GOLDEN_HOMUNCULUS: u32 = 27408609;
const GREN_MAJU_DA_EIZA: u32 = 36584821;
const HELIOS_DUO_MEGISTUS: u32 = 80887952;
const HELIOS_THE_PRIMORDIAL_SUN: u32 = 54493213;
const MACRO_COSMOS: u32 = 30241314;
const NECROFACE: u32 = 28297833;
const PSYCHIC_COMMANDER: u32 = 21454943;
const PSYCHIC_JUMPER: u32 = 52430902;
const PSYCHIC_REJUVENATION: u32 = 21488686;
const PSYCHIC_SNAIL: u32 = 58453942;
const PSYCHOKINESIS: u32 = 32180819;
const SAVAGE_COLOSSEUM: u32 = 32391631;
const SOUL_ABSORPTION: u32 = 68073522;
const TERRAFORMING: u32 = 73628505;
const THE_AGENT_OF_FORCE_MARS: u32 = 91123920;
const THE_AGENT_OF_JUDGMENT_SATURN: u32 = 91345518;
const THE_AGENT_OF_MYSTERY_EARTH: u32 = 91188343;
const THE_SANCTUARY_IN_THE_SKY: u32 = 56433456;
const WALL_OF_REVEALING_LIGHT: u32 = 17078030;
const ZERADIAS_HERALD_OF_HEAVEN: u32 = 12171659;

const FIELDS: &[u32] = &[THE_SANCTUARY_IN_THE_SKY, SAVAGE_COLOSSEUM, CLEAR_WORLD, BRAIN_RESEARCH_LAB, FUTURE_VISIONS];
/// Banished, they come back by themselves the same turn.
const RETURNING: &[u32] = &[D_D_SURVIVOR, D_D_SCOUT_PLANE];

#[derive(Clone, Default)]
pub struct Pilot;

/// What the planner cannot know of these decks.
#[derive(Clone)]
struct Mine;

impl Deck for Mine {}

pub fn pilot() -> Box<dyn Layer> {
    planner::planned(Mine, Layers(vec![Box::<Pilot>::default(), Box::new(Under(&[THE_AGENT_OF_MYSTERY_EARTH], Agents)), Box::new(Under(&[BRAIN_RESEARCH_LAB], Psychic))]))
}

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

/// How far our Life Points are above theirs.
fn lead(ctx: &Ctx) -> i32 {
    ctx.my_lp() - ctx.opp_lp()
}

/// Copies of Aegis of Gaia that can turn up now.
fn shields(t: &Turn) -> i32 {
    t.choices().filter(|(_, c)| c.kind == ChoiceKind::Activate && c.code().map(|x| t.ctx.canonical(x)) == Some(AEGIS_OF_GAIA)).count() as i32
}

fn psychics(ctx: &Ctx) -> i32 {
    ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && ctx.view_data(c).race == races::PSYCHIC).count() as i32
}

/// What Psychic Commander takes from a monster of theirs in battle.
fn commanded(ctx: &Ctx) -> i32 {
    if up(ctx, PSYCHIC_COMMANDER) && !ctx.effects_drained() { (ctx.my_lp() - 600).clamp(0, 500) } else { 0 }
}

/// The Life Points that win this battle for our Psychic.
fn price(ctx: &Ctx) -> Option<i32> {
    let (a, b) = (ctx.battle_attacker()?, ctx.battle_target()?);
    let (ours, theirs) = if a.at.controller == ctx.me { (a, b) } else { (b, a) };
    if theirs.at.controller != ctx.opp || ctx.view_data(ours).race != races::PSYCHIC {
        return None;
    }
    let stat = |c: &CardView| if c.position.attack { c.attack } else { c.defense };
    let gap = stat(theirs) - stat(ours);
    let cost = (gap / 100 + 1) * 100;
    (gap >= 0 && cost <= commanded(ctx)).then_some(cost)
}

/// Their best monster for our least Psychic, by Psychic Jumper.
fn swap(ctx: &Ctx) -> Option<Vec<CardRef>> {
    let prize = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.targetable(c, false)).max_by_key(|c| ctx.threat(c))?;
    let least = ctx
        .monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up && ctx.view_data(c).race == races::PSYCHIC && !ctx.is(c, PSYCHIC_JUMPER))
        .min_by_key(|c| c.attack)?;
    (ctx.my_lp() > 2000 && ctx.threat(prize) >= ctx.threat(least) + 500).then(|| vec![prize.at, least.at])
}

fn banished(ctx: &Ctx) -> i32 {
    ctx.banished(ctx.me).len() as i32
}

/// An attacker of this size has something to hit.
fn hits(ctx: &Ctx, attack: i32) -> bool {
    ctx.attack_locks().is_empty() && (ctx.monsters(ctx.opp).is_empty() || ctx.monsters(ctx.opp).iter().any(|c| attack > ctx.battle_stat(c)))
}

/// The weakest body of ours as a Tribute, and what the king is over it.
fn for_one(ctx: &Ctx, worth: i32) -> Option<f64> {
    let cost = ctx.monsters(ctx.me).iter().filter(|c| c.level <= 4).map(|c| if c.position.face_up { c.attack } else { 800 }).min()?;
    (worth >= cost + 500).then(|| f64::from(3400 + (worth - cost) / 2))
}

/// The card of theirs that Psychokinesis should take.
fn broken<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    let monster = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.targetable(c, true)).max_by_key(|c| ctx.threat(c));
    if let Some(card) = monster.filter(|c| ctx.threat(c) >= 1500 && ctx.my_lp() > 1500) {
        return Some(card);
    }
    // A Set card before we attack, while 1000 Life Points are cheap.
    (ctx.my_lp() >= 4000 && ctx.main1() && ctx.my_best_attack() >= 1400).then(|| ctx.set_backrow(ctx.opp).into_iter().next()).flatten()
}

/// Our own turn with nothing to answer: the Main Phase's menu, and the
/// windows between its plays.
fn open(t: &Turn) -> bool {
    let ctx = &t.ctx;
    t.decision.kind == DecisionKind::Idle || (ctx.my_turn() && ctx.obs.chain.is_empty() && !ctx.phase().map_or(false, |p| p.is_battle()))
}

impl Strategy for Pilot {
    fn holds_back(&self) -> bool {
        true
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if choice.kind != ChoiceKind::Activate || !open(t) {
            return false;
        }
        let have = FIELDS.iter().any(|f| up(ctx, *f) || ctx.in_hand(*f));
        let from_hand = choice.at().map(|a| a.location) == Some(Location::Hand);
        match code {
            TERRAFORMING => have,
            // She fetches the Sanctuary once; later she fights beside it.
            ZERADIAS_HERALD_OF_HEAVEN if from_hand => have || ctx.in_hand(TERRAFORMING),
            FUTURE_VISIONS if from_hand => {
                let waits = !ctx.obs.summon_used && ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4 && !c.code.map_or(false, |x| RETURNING.contains(&ctx.canonical(x))));
                up(ctx, FUTURE_VISIONS) || waits
            }
            CLEAR_WORLD if from_hand => up(ctx, CLEAR_WORLD) || ctx.my_lp() <= 2000,
            _ if FIELDS.contains(&code) && from_hand => up(ctx, code),
            PSYCHOKINESIS => broken(ctx).is_none(),
            PSYCHIC_JUMPER => swap(ctx).is_none(),
            // It gives up its own 1900 ATK for another's second attack.
            PSYCHIC_SNAIL => {
                let twice = |c: &CardView| c.position.attack && c.attack >= 2100 && !ctx.is(c, PSYCHIC_SNAIL) && ctx.can_attack(c) && hits(ctx, c.attack);
                !t.has(ChoiceKind::EnterBattle) || ctx.monsters(ctx.opp).len() == 1 || !ctx.monsters(ctx.me).iter().any(|c| twice(c))
            }
            // Everything it has over them, for the last blow or when it is no
            // longer the stronger one.
            THE_AGENT_OF_JUDGMENT_SATURN => {
                let blow = lead(ctx);
                blow < ctx.opp_lp() && (blow < 2500 || ctx.opp_best_attack() < 2400)
            }
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for field in FIELDS {
            if let Some(i) = t.activate_from(*field, Location::Hand) {
                return t.pick(i);
            }
        }
        for search in [TERRAFORMING, ZERADIAS_HERALD_OF_HEAVEN] {
            if let Some(i) = t.activate_from(search, Location::Hand) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(SOUL_ABSORPTION).filter(|_| !up(&ctx, SOUL_ABSORPTION)) {
            return t.pick(i);
        }
        // Life Points as the ATK of Mars and the blow of Saturn.
        if up(&ctx, THE_SANCTUARY_IN_THE_SKY) {
            let more = shields(t);
            let blow = up(&ctx, THE_AGENT_OF_JUDGMENT_SATURN) && lead(&ctx) + 3000 * more >= ctx.opp_lp() && lead(&ctx) < ctx.opp_lp();
            let mars = up(&ctx, THE_AGENT_OF_FORCE_MARS) || ctx.in_hand(THE_AGENT_OF_FORCE_MARS) && !ctx.obs.summon_used || up(&ctx, ANCIENT_SACRED_WYVERN);
            if blow || (mars && more > 0) {
                if let Some(i) = t.activate(AEGIS_OF_GAIA) {
                    return t.pick(i);
                }
            }
            if let Some(i) = t.activate(THE_AGENT_OF_JUDGMENT_SATURN) {
                return t.pick(i);
            }
        }
        if let Some(card) = broken(&ctx) {
            if let Some(i) = t.activate(PSYCHOKINESIS) {
                return t.pick_targeting(i, vec![card.at]);
            }
        }
        if let Some(both) = swap(&ctx) {
            if let Some(i) = t.activate(PSYCHIC_JUMPER) {
                return t.pick_targeting(i, both);
            }
        }
        // In the Colosseum what does not attack is destroyed: it lies down.
        if up(&ctx, SAVAGE_COLOSSEUM) && ctx.main1() {
            let idle = t.find_where(|c| {
                c.kind == ChoiceKind::ChangePosition
                    && c.at().and_then(|a| ctx.card(a)).map_or(false, |v| v.position.face_up && v.position.attack && !hits(&ctx, v.attack))
            });
            if let Some(i) = idle {
                return t.pick(i);
            }
        }
        None
    }

    fn attack_trick(&self, ctx: &Ctx, attacker: &CardView) -> i32 {
        if ctx.view_data(attacker).race == races::PSYCHIC { commanded(ctx) } else { 0 }
    }

    fn wants_battle(&self, t: &Turn) -> Option<bool> {
        let ctx = &t.ctx;
        (up(ctx, SAVAGE_COLOSSEUM) && ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.position.attack && ctx.can_attack(c) && hits(ctx, c.attack))).then_some(true)
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        let summons = choice.kind == ChoiceKind::NormalSummon;
        let away = banished(ctx);
        let heaven = up(ctx, THE_SANCTUARY_IN_THE_SKY);
        match code {
            THE_AGENT_OF_FORCE_MARS => {
                let size = lead(ctx) + 3000 * shields(t);
                Some((summons && heaven && size >= 1500).then(|| 3000.0 + f64::from(size.min(6000)) / 2.0))
            }
            THE_AGENT_OF_JUDGMENT_SATURN => {
                let worth = 2400 + if heaven { lead(ctx).clamp(0, 4000) / 2 } else { 0 };
                Some(for_one(ctx, worth).filter(|_| summons))
            }
            // No Tribute beside another Psychic.
            ARMORED_AXON_KICKER if psychics(ctx) > 0 => Some(summons.then_some(4600.0)),
            AIRKNIGHT_PARSHATH => Some(for_one(ctx, 2600).filter(|_| summons)),
            ZERADIAS_HERALD_OF_HEAVEN => Some((summons && heaven).then_some(4100.0)),
            GREN_MAJU_DA_EIZA => {
                if away >= 4 {
                    return Some(summons.then_some(f64::from(1500 + 400 * away)));
                }
                // Alone in the hand it may still stand in the way.
                (summons || ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster()).count() > 1).then_some(None)
            }
            GOLDEN_HOMUNCULUS => Some(for_one(ctx, 1500 + 300 * away).filter(|_| summons)),
            HELIOS_THE_PRIMORDIAL_SUN => {
                let monsters = [ctx.me, ctx.opp].iter().map(|p| ctx.banished(*p).iter().filter(|c| ctx.view_data(c).is_monster()).count()).sum::<usize>() as i32;
                if ctx.in_hand(HELIOS_DUO_MEGISTUS) && monsters >= 8 { Some(summons.then_some(4000.0)) } else { (monsters < 14).then_some(None) }
            }
            // Banished as they come, they are back in the End Phase.
            D_D_SURVIVOR | D_D_SCOUT_PLANE if up(ctx, FUTURE_VISIONS) => Some(summons.then_some(4200.0)),
            NECROFACE => {
                let feast = up(ctx, FUTURE_VISIONS) && up(ctx, SOUL_ABSORPTION);
                Some(if feast { summons.then_some(4500.0) } else if away >= 10 { summons.then_some(2600.0) } else { (!summons).then_some(1500.0) })
            }
            CLEAR_VICE_DRAGON => {
                let bodies = ctx.monsters(ctx.me).iter().filter(|c| c.attack <= 2000).count();
                Some((summons && bodies >= 2 && ctx.opp_best_attack() >= 2000).then_some(4300.0))
            }
            _ if up(ctx, SAVAGE_COLOSSEUM) && summons && ctx.main1() && ctx.data(code).tributes() == 0 && !hits(ctx, ctx.data(code).attack) => Some(None),
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = &t.ctx;
        match ctx.canonical(code) {
            THE_AGENT_OF_FORCE_MARS => Some(if lead(ctx) >= 1500 { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE }),
            HELIOS_THE_PRIMORDIAL_SUN => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = &t.ctx;
        let code = ctx.canonical(member.code?);
        let hint = t.decision.hint;
        if member.at.controller == ctx.me && hint == Hint::Tribute {
            let card = ctx.card(member.at)?;
            return (card.level >= 5).then_some(-6000.0);
        }
        // Agents below first: Saturn and Mars are still to come.
        if member.at.controller == ctx.me && hint == Hint::Banish && matches!(code, THE_AGENT_OF_JUDGMENT_SATURN | THE_AGENT_OF_FORCE_MARS) && member.at.location != Location::Graveyard {
            return Some(-3000.0);
        }
        None
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = &t.ctx;
        match t.decision.subject.map(|c| ctx.canonical(c))? {
            // Each counter is 1000 damage on the day the Lab leaves.
            BRAIN_RESEARCH_LAB => {
                let burns = ctx.spell_traps(ctx.me).iter().filter(|c| ctx.is(c, BRAIN_RESEARCH_LAB)).map(|c| c.counters as i32).sum::<i32>() * 1000;
                Some(ctx.my_lp() <= 2500 || ctx.my_lp() - burns >= 6000)
            }
            MACRO_COSMOS => Some(true),
            _ => None,
        }
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        let ctx = &t.ctx;
        match t.memory.last_activated.map(|c| ctx.canonical(c))? {
            WALL_OF_REVEALING_LIGHT => {
                let size = ctx.opp_best_attack().max(1000) as u64;
                t.choices().filter(|(_, c)| c.description >= size).min_by_key(|(_, c)| c.description).map(|(i, _)| i)
            }
            PSYCHIC_COMMANDER => {
                let cost = price(ctx)? as u64;
                t.choices().filter(|(_, c)| c.description >= cost).min_by_key(|(_, c)| c.description).map(|(i, _)| i)
            }
            // Two or more of theirs cannot attack as DARK ones.
            DNA_TRANSPLANT => t.choices().find(|(_, c)| c.description == attributes::DARK as u64).map(|(i, _)| i),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = &t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let link = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp);
        let dies = link.map_or(false, |l| l.targets.contains(&at) || staples::destroys(ctx, l, at));
        let his_end = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
        let battle = !ctx.my_turn() && ctx.phase().map_or(false, |p| p.is_battle());
        let last = battle && ctx.opp_attack_potential() >= ctx.my_lp();
        let on = |go: bool, score: f64| if go { Response::new(score) } else { Response::no() };
        let theirs = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).count();
        Some(match code {
            // Gained now or lost with it later, it is even: never into its
            // own destruction.
            AEGIS_OF_GAIA => on(!dies && (his_end || last), 64.0),
            D_D_DYNAMITE => {
                let burn = 300 * ctx.banished(ctx.opp).len() as i32;
                on(burn >= ctx.opp_lp() || (burn >= 1500 && his_end) || (burn >= 600 && dies) || (burn >= 900 && last), 76.0)
            }
            PSYCHIC_COMMANDER => on(price(ctx).is_some(), 85.0),
            PSYCHIC_REJUVENATION => {
                let count = psychics(ctx);
                on(count >= 2 && (his_end || battle || dies) || count >= 1 && (last || dies), 66.0)
            }
            WALL_OF_REVEALING_LIGHT => {
                let price = (ctx.opp_best_attack() + 999) / 1000 * 1000;
                on(battle && theirs > 0 && price > 0 && ctx.my_lp() - price >= 2000 && !up(ctx, code), 82.0)
            }
            DNA_TRANSPLANT => on(battle && up(ctx, CLEAR_WORLD) && theirs >= 2 && ctx.monsters(ctx.me).len() <= 1 && !up(ctx, code), 80.0),
            _ => return None,
        })
    }
}
