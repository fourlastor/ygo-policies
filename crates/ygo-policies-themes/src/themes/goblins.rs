//! Goblins: 2300 and 2200 ATK without a Tribute, on their knees for a turn
//! after each attack.
//!
//! What the deck wants: that nobody kneels (Skill Drain, Final Attack Orders,
//! Gaap the Divine Soldier, Labyrinth of Nightmare go up as soon as a Goblin
//! gains by it), or that the one who kneels is spent before he falls for
//! nothing. So a hand with something to spend him on attacks first and
//! Summons in Main Phase 2: Zaborg, Gaap, Puppet Master, Dark Resonator's
//! Synchro Monster; Turret Warrior needs no Summon. In the opponent's turn he
//! is the Tribute for Horn of Heaven, Chaos Burst or a Virus. Dream Clown,
//! Blade Rabbit and Crass Clown are turned by hand or by the Labyrinth, a
//! monster gone each time.
use ygo_policies::agent::{Hostile, Response, Turn};
use ygo_policies::cards::{attributes, races};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::tactics;
use ygo_policies::Strategy;

const ATTACK_FORCE: u32 = 78658564;
const ELITE: u32 = 85306040;
const ORC: u32 = 73698349;
const DECOY: u32 = 18960169;
const BLACK_OPS: u32 = 66707058;
const LOYAL: u32 = 35215622;
const ZALOOG: u32 = 76922029;
const EXILED: u32 = 74131780;
const CLOWN: u32 = 13215230;
const RABBIT: u32 = 58268433;
const SAMURAI: u32 = 64926005;
const CRASS: u32 = 93889755;
const KING: u32 = 18590133;
const GAAP: u32 = 37955049;
const PUPPET: u32 = 41442341;
const RESONATOR: u32 = 97021916;
const SECURITY: u32 = 50732780;
const SOLDIER: u32 = 49881766;
const ZOMBYRA: u32 = 88472456;
const CHAINSAW: u32 = 77252217;
const FUSILIER: u32 = 51632798;
const DRAGONUTE: u32 = 84914462;
const TURRET: u32 = 88559132;
const ZABORG: u32 = 51945556;
const SKILL_DRAIN: u32 = 82732705;
const ATTACK_ORDERS: u32 = 52503575;
const LABYRINTH: u32 = 66526672;
const PLANTER: u32 = 1073952;
const HOUSEKEEPING: u32 = 9744376;
const PLASMA_ZONE: u32 = 18161786;
const GUARD_PENALTY: u32 = 48653261;
const EARTHQUAKE: u32 = 82828051;
const TRAGEDY: u32 = 35686187;
const CURSE: u32 = 12470447;
const RECURRING: u32 = 81191584;
const RELIEVE: u32 = 37507488;
const DROP_OFF: u32 = 4440873;
const HORN_OF_HEAVEN: u32 = 98069388;
const CHAOS_BURST: u32 = 4923662;
const VIRUS: u32 = 35027493;
const HIGHLANDER: u32 = 75326861;
const CHAOS_KING: u32 = 36407615;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn face_up<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).collect()
}

fn goblin(code: u32) -> bool {
    matches!(code, ATTACK_FORCE | ELITE | ORC | DECOY | BLACK_OPS)
}

/// He has attacked and sits: he falls to anything, and cannot attack before
/// a card or a turn more stands him up.
fn knelt(ctx: &Ctx, card: &CardView) -> bool {
    card.position.face_up && !card.position.attack && matches!(code_of(ctx, card), ATTACK_FORCE | ELITE | ORC | DECOY | BLACK_OPS | DRAGONUTE)
}

fn kneeling<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| knelt(ctx, c)).collect()
}

/// Nobody kneels while one of these stands.
fn upright(ctx: &Ctx) -> bool {
    ctx.effects_drained() || [ctx.me, ctx.opp].into_iter().any(|p| ctx.face_up_on_field(p, ATTACK_ORDERS) || ctx.face_up_on_field(p, GAAP))
}

fn fiends(ctx: &Ctx, cards: &[&CardView]) -> usize {
    cards.iter().filter(|c| c.known() && ctx.view_data(c).race & races::FIEND != 0).count()
}

/// The best monster of theirs an effect of ours can take.
fn prey<'a>(ctx: &Ctx<'a>, spell_trap: bool) -> Option<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.targetable(c, spell_trap)).max_by_key(|c| ctx.threat(c))
}

/// What one of ours is worth as a price: the least goes first.
fn price(ctx: &Ctx, code: u32, view: Option<&CardView>) -> f64 {
    if let Some(card) = view {
        if knelt(ctx, card) && !upright(ctx) {
            return match code {
                ELITE => 200.0,
                DECOY | BLACK_OPS => 50.0,
                _ => 100.0,
            };
        }
        if card.position.face_up {
            return match code {
                ZOMBYRA => card.attack as f64 - 300.0,
                GAAP => 4000.0,
                CLOWN | CRASS | RABBIT => 2600.0,
                _ => card.attack.max(card.defense) as f64,
            };
        }
    }
    let copies = ctx.hand().iter().filter(|c| ctx.is(c, code)).count();
    let spare = if view.is_none() && copies >= 2 { 300.0 } else { 0.0 };
    let base = match code {
        SECURITY => 200.0,
        KING => 500.0,
        DECOY | BLACK_OPS => 900.0,
        ORC => 1700.0,
        ELITE => 1900.0,
        PUPPET => 700.0,
        RESONATOR => 1200.0,
        TURRET => 1300.0,
        _ => {
            let data = ctx.data(code);
            if data.is_monster() { data.attack.max(data.defense) as f64 } else { 1400.0 }
        }
    };
    base - spare
}

/// The engine asks once more whether to attack when their field has changed
/// under the attack (its question 30): on only where there is something left
/// to win.
fn goes_on(t: &Turn) -> Option<bool> {
    if !t.choices().any(|(_, c)| c.description == 30) {
        return None;
    }
    let ctx = t.ctx;
    let attacker = ctx.battle_attacker()?;
    let foes = ctx.monsters(ctx.opp);
    let beats = |c: &&CardView| if c.position.face_up { matches!(ygo_policies::tactics::default_outcome(&ctx, attacker, c, 0), ygo_policies::agent::Outcome::Win { .. }) } else { attacker.attack >= 1500 };
    Some(foes.is_empty() || foes.iter().any(beats))
}

impl Pilot {
    /// A Goblin of ours has a fight to win or an open way.
    fn strikes(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        ctx.main1()
            && t.has(ChoiceKind::EnterBattle)
            && face_up(&ctx).into_iter().filter(|c| goblin(code_of(&ctx, c)) && ctx.can_attack(c)).any(|c| {
                let foes = ctx.monsters(ctx.opp);
                foes.is_empty() || foes.iter().any(|f| matches!(tactics::default_outcome(&ctx, c, f, 0), ygo_policies::agent::Outcome::Win { .. }))
            })
    }

    /// Something of the hand is paid with the Goblin that will have attacked.
    fn spender(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        !upright(&ctx)
            && ctx.hand().iter().any(|c| match code_of(&ctx, c) {
                ZABORG => !ctx.monsters(ctx.opp).is_empty(),
                GAAP => true,
                PUPPET => ctx.my_lp() > 3000 && fiends(&ctx, &ctx.graveyard(ctx.me)) >= 1,
                RESONATOR => ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, HIGHLANDER) || ctx.is(c, CHAOS_KING)),
                _ => false,
            })
    }

    /// A card that turns our monster by hand or by itself has something to
    /// take.
    fn turns(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = t.ctx;
        if ctx.effects_drained() || prey(&ctx, false).is_none() {
            return false;
        }
        match code_of(&ctx, card) {
            CLOWN | RABBIT => card.position.face_up,
            CRASS => card.position.face_up,
            _ => false,
        }
    }
}

impl Strategy for Pilot {
    fn patient(&self) -> bool {
        true
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            ATTACK_FORCE => 2300,
            ELITE => 2250,
            ORC => 2200,
            GAAP => 2900,
            PUPPET => 1200,
            TURRET => 2000,
            CLOWN => if ctx.face_up_on_field(ctx.me, LABYRINTH) { 2700 } else { 1700 },
            CRASS => if ctx.face_up_on_field(ctx.me, LABYRINTH) { 2400 } else { 1500 },
            KING => 900,
            DECOY | BLACK_OPS => 1300,
            FUSILIER => if ctx.effects_drained() { 2900 } else { 1400 },
            HIGHLANDER => 3400,
            CHAOS_KING => 3300,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let own = face_up(&ctx);
        let foes = ctx.monsters(ctx.opp);
        let knees = kneeling(&ctx);
        let army = own.iter().filter(|c| goblin(code_of(&ctx, c)) || matches!(code_of(&ctx, c), CHAINSAW | ZOMBYRA | FUSILIER | DRAGONUTE)).count();
        // Up they stand, and nobody sits down again.
        if !upright(&ctx) && army > 0 {
            if ctx.main1() || !knees.is_empty() {
                if let Some(i) = t.activate(ATTACK_ORDERS) {
                    return t.pick(i);
                }
                if ctx.my_lp() > 2000 {
                    if let Some(i) = t.activate(SKILL_DRAIN) {
                        return t.pick(i);
                    }
                }
            }
        }
        if !ctx.face_up_on_field(ctx.me, LABYRINTH) {
            if let Some(i) = t.activate(LABYRINTH) {
                return t.pick(i);
            }
        }
        // The second lock does the work of the first.
        let locks = [ATTACK_ORDERS, SKILL_DRAIN].into_iter().filter(|c| ctx.face_up_on_field(ctx.me, *c)).count();
        let twice = ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && matches!(code_of(&ctx, c), ATTACK_ORDERS | SKILL_DRAIN | LABYRINTH)).count();
        if locks >= 2 || twice >= 2 {
            if let Some(i) = t.activate(PLANTER) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(RECURRING) {
            return t.pick(i);
        }
        // Turned by hand: Dream Clown sits and a monster is destroyed, Crass
        // Clown stands and one goes home. Under the Labyrinth he who sat is
        // stood up first, for he sits again in the End Phase.
        let turn = t.choices().find(|(i, c)| {
            c.kind == ChoiceKind::ChangePosition
                && t.fresh(*i)
                && c.at().and_then(|at| ctx.card(at)).is_some_and(|card| {
                    let labyrinth = ctx.face_up_on_field(ctx.me, LABYRINTH);
                    self.turns(t, card)
                        && match code_of(&ctx, card) {
                            CLOWN | RABBIT => card.position.attack != labyrinth,
                            CRASS => !card.position.attack,
                            _ => false,
                        }
                })
        });
        if let Some((i, _)) = turn {
            return t.pick(i);
        }
        let sitters = own.iter().any(|c| c.position.attack && matches!(code_of(&ctx, c), CLOWN | RABBIT));
        let tragedy = ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, TRAGEDY) && !c.position.face_up);
        if !foes.is_empty() && (sitters || tragedy && foes.iter().any(|c| c.position.face_up && c.position.attack)) {
            if let Some(i) = t.activate(EARTHQUAKE) {
                return t.pick(i);
            }
        }
        // He will sit down after his attack: a card for it.
        if self.strikes(t) && !upright(&ctx) {
            if let Some(i) = t.activate(GUARD_PENALTY) {
                if let Some(c) = own.iter().find(|c| goblin(code_of(&ctx, c)) && ctx.can_attack(c)) {
                    return t.pick_targeting(i, vec![c.at]);
                }
            }
        }
        if ctx.main1() && ctx.hand().iter().any(|c| ctx.view_data(c).race & races::FIEND != 0) {
            if let Some(i) = t.activate_from(GAAP, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        None
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        match (choice.kind, code) {
            (ChoiceKind::Activate, GUARD_PENALTY) => ctx.my_turn() && (!self.strikes(t) || upright(&ctx)),
            (ChoiceKind::Activate, PLANTER) => {
                ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && matches!(code_of(&ctx, c), ATTACK_ORDERS | SKILL_DRAIN | LABYRINTH)).count() < 2
            }
            (ChoiceKind::Activate, GAAP) => !ctx.main1(),
            (ChoiceKind::Activate, EARTHQUAKE) => {
                let sitters = face_up(&ctx).iter().any(|c| c.position.attack && matches!(code_of(&ctx, c), CLOWN | RABBIT));
                let tragedy = ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, TRAGEDY) && !c.position.face_up);
                ctx.monsters(ctx.opp).is_empty() || !sitters && !tragedy
            }
            _ => false,
        }
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let threat = ctx.opp_best_attack();
        let foes = ctx.monsters(ctx.opp);
        let open = foes.is_empty();
        let own = face_up(&ctx);
        let drained = ctx.effects_drained();
        let labyrinth = ctx.face_up_on_field(ctx.me, LABYRINTH);
        // Attack first: who kneels then is the Tribute in Main Phase 2.
        if self.strikes(t) && self.spender(t) {
            return Some(None);
        }
        let cheapest = ctx.monsters(ctx.me).into_iter().map(|c| price(&ctx, code_of(&ctx, c), Some(c))).fold(f64::MAX, f64::min);
        // Mystic Plasma Zone makes 500 of being DARK.
        let dark = if ctx.data(code).attribute & attributes::DARK != 0 && (ctx.face_up_on_field(ctx.me, PLASMA_ZONE) || ctx.in_hand(PLASMA_ZONE)) { 500.0 } else { 0.0 };
        let others = fiends(&ctx, &own) + fiends(&ctx, &foes.iter().copied().filter(|c| c.position.face_up).collect::<Vec<_>>());
        Some(match (up, code) {
            (false, ATTACK_FORCE | ORC | ZOMBYRA | CHAINSAW | DRAGONUTE | GAAP | PUPPET | ZABORG | TURRET | FUSILIER | BLACK_OPS | LOYAL) => (code == BLACK_OPS && own.is_empty() && threat >= 2300).then_some(100.0),
            (true, ZABORG) => (cheapest <= 1500.0 && prey(&ctx, false).is_some_and(|c| ctx.threat(c) >= 1200)).then_some(5600.0),
            (true, GAAP) => (cheapest <= 1900.0 && !drained && !ctx.face_up_on_field(ctx.me, GAAP)).then_some(5400.0),
            (true, PUPPET) => (cheapest <= 1500.0 && !drained && ctx.my_lp() > 3000 && ctx.free_monster_zones(ctx.me) >= 2 && {
                let grave = ctx.graveyard(ctx.me);
                fiends(&ctx, &grave) + own.iter().any(|c| knelt(&ctx, c) && ctx.view_data(c).race & races::FIEND != 0) as usize >= 2
            })
            .then_some(5500.0),
            (true, TURRET) => None,
            (true, RESONATOR) => {
                let four = own.iter().any(|c| c.level == 4 && (knelt(&ctx, c) || threat > c.attack));
                if four && ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, CHAOS_KING)) { Some(5200.0) } else { Some(1300.0) }
            }
            (true, KING) => (others >= 2 && !drained).then_some(1500.0 + 700.0 * others as f64),
            (false, KING) => (own.is_empty() && !open).then_some(50.0),
            (true, CLOWN | RABBIT) if labyrinth && !open && !drained => Some(5000.0 - if code == RABBIT { 100.0 } else { 0.0 }),
            (true, CLOWN) => Some(if threat <= 1200 { 2000.0 } else { return Some(None) }),
            // Turned up from the Set he stands, and under the Labyrinth sits again.
            (false, CLOWN) => Some(1000.0),
            (false, RABBIT) if own.is_empty() || labyrinth => Some(700.0),
            (true, RABBIT) => None,
            (true, CRASS) if labyrinth && open => Some(1400.0),
            (true, CRASS) => (threat <= 1300).then_some(1400.0),
            (false, CRASS) => Some(1450.0),
            (true, SAMURAI) if labyrinth => Some(2350.0),
            (true, ATTACK_FORCE) => Some(2900.0),
            (true, ELITE) => Some(dark + if upright(&ctx) { 2800.0 } else { 2880.0 }),
            (true, ORC) => Some(2850.0 + dark),
            (true, CHAINSAW) => Some(if drained { 3000.0 } else { 2300.0 }),
            (true, ZOMBYRA) => Some(if drained { 2700.0 } else if open { 2150.0 } else { 2600.0 }),
            (true, FUSILIER) => (drained || ctx.my_lp() > 2000 && t.activate(SKILL_DRAIN).is_some()).then_some(5000.0),
            (true, DECOY | ZALOOG) => Some(if open && ctx.obs.turn > 1 { 2950.0 } else if threat <= 1000 { 1500.0 } else { return Some(None) }),
            (false, DECOY | ZALOOG) => (own.is_empty() && !open).then_some(200.0),
            (true, BLACK_OPS) => {
                let robs = ctx.spell_traps(ctx.me).iter().any(|c| c.position.face_up && matches!(code_of(&ctx, c), 88279736 | 68875140));
                Some(if robs && !open { 3500.0 } else { 1400.0 })
            }
            (true, EXILED) => return None,
            (true, SOLDIER) => Some(2500.0 + dark),
            (true, SECURITY) => own.iter().any(|c| c.level == 4 && knelt(&ctx, c)).then_some(2000.0),
            (false, SECURITY) => (own.is_empty() && !open).then_some(700.0),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        if ctx.canonical(choice.code()?) != TURRET {
            return None;
        }
        let warriors: Vec<&CardView> = face_up(&ctx).into_iter().filter(|c| ctx.view_data(c).race & races::WARRIOR != 0 && !ctx.is(c, TURRET)).collect();
        // Who kneels becomes 3500 that stands; a standing one only where the
        // field asks for more than he has.
        let threat = ctx.opp_best_attack();
        Some(warriors.iter().any(|c| {
            let grown = 1200 + ctx.view_data(c).attack;
            grown >= 2900 && (knelt(&ctx, c) && !upright(&ctx) || c.attack <= threat && grown > threat || ctx.is(c, ZOMBYRA) && c.attack < 2100)
        }))
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let foe = ctx.opp_best_attack();
        Some(match code {
            HIGHLANDER | CHAOS_KING => {
                let spent = kneeling(&ctx).iter().any(|c| c.level == 4) && !upright(&ctx) || foe > ctx.my_best_attack() || !ctx.main1();
                spent.then_some(if code == HIGHLANDER { 3500.0 } else { 3300.0 })
            }
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            CLOWN | RABBIT => Some(Position::FACE_UP_ATTACK),
            ATTACK_FORCE | ORC | ELITE | TURRET | GAAP | ZOMBYRA | CHAINSAW => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = t.ctx;
        // These are turned for what it brings, not for their numbers; with
        // 0 DEF nobody hides by sitting down.
        !matches!(code_of(&ctx, card), CLOWN | RABBIT | CRASS) && !(card.position.attack && card.position.face_up && matches!(code_of(&ctx, card), ATTACK_FORCE | ORC | CHAINSAW))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let knees = kneeling(&ctx);
        let theirs = !ctx.my_turn();
        let attack = ctx.incoming_attack();
        let on_knees = attack.and_then(|(a, target)| target.filter(|c| c.at.controller == ctx.me && knelt(&ctx, c)).map(|c| (a, c)));
        let summoned = ctx.obs.event_cards.iter().filter(|(at, _)| at.controller == ctx.opp).filter_map(|(at, _)| ctx.card(*at)).map(|c| ctx.threat(c)).max().unwrap_or(0);
        Some(match code {
            CLOWN | RABBIT | CRASS | SAMURAI | PUPPET | ZABORG | DECOY | ZALOOG => Response::new(120.0),
            // The one they attack stands up in their way.
            ATTACK_ORDERS => {
                if upright(&ctx) {
                    Response::no()
                } else if on_knees.is_some_and(|(a, c)| a.attack <= ctx.view_data(c).attack) {
                    Response::new(95.0)
                } else {
                    Response::no()
                }
            }
            SKILL_DRAIN => {
                let army = face_up(&ctx).iter().any(|c| goblin(code_of(&ctx, c)) || ctx.is(c, FUSILIER));
                let effect = matches!(t.hostile_top(), Hostile::Link(l) if ctx.data(l.code).is_monster() && l.source.location == Location::MonsterZone && ctx.card(l.source).is_some_and(|c| c.position.face_up));
                if ctx.effects_drained() || ctx.my_lp() <= 2000 || t.own_top() { Response::no() } else if effect || army && theirs && ctx.phase() == Some(Phase::End) { Response::new(83.0) } else { Response::no() }
            }
            LABYRINTH => {
                if ctx.face_up_on_field(ctx.me, LABYRINTH) { Response::no() } else { Response::new(45.0) }
            }
            // The kneeling stand, their attackers sit, the Clown takes one.
            CURSE => {
                let theirs_up = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up && c.position.attack && c.attack >= 1500).count();
                let sitters = face_up(&ctx).iter().any(|c| c.position.attack && matches!(code_of(&ctx, c), CLOWN | RABBIT));
                if ctx.my_turn() && (!knees.is_empty() || sitters && !ctx.monsters(ctx.opp).is_empty() || theirs_up >= 2) { Response::new(60.0) } else { Response::no() }
            }
            RELIEVE => match on_knees {
                Some((_, c)) => Response::targeting(92.0, vec![c.at]),
                None => match attack {
                    Some((a, Some(target))) if theirs && target.at.controller == ctx.me && a.attack >= ctx.battle_stat(target) && ctx.hand().iter().any(|c| ctx.view_data(c).level == 4 && ctx.view_data(c).attack > a.attack) => Response::targeting(70.0, vec![target.at]),
                    _ => Response::no(),
                },
            },
            // One draw for one card; a search, or the last card, is worth more.
            DROP_OFF => {
                if ctx.phase() != Some(Phase::Draw) || ctx.hand_size(ctx.opp) <= 2 { Response::new(60.0) } else { Response::no() }
            }
            HORN_OF_HEAVEN if !knees.is_empty() && !upright(&ctx) => {
                if summoned >= 1500 { Response::new(88.0) } else { Response::no() }
            }
            CHAOS_BURST if !knees.is_empty() && !upright(&ctx) => match attack {
                Some((a, _)) if theirs && ctx.targetable(a, true) => Response::targeting(84.0, vec![a.at]),
                _ => Response::no(),
            },
            VIRUS => {
                let spent = knees.iter().any(|c| ctx.view_data(c).attribute & attributes::DARK != 0 && c.attack >= 2000);
                if spent && !upright(&ctx) { Response::new(86.0) } else { return None }
            }
            // It draws one more for each that lies below, and one card of the
            // hand goes back: with nothing to give it costs what it draws.
            HOUSEKEEPING => {
                let below = ctx.graveyard(ctx.me).iter().filter(|c| ctx.is(c, HOUSEKEEPING)).count();
                let poor = ctx.hand().into_iter().map(|c| price(&ctx, code_of(&ctx, c), None)).fold(f64::MAX, f64::min) <= 1450.0;
                if theirs && ctx.phase() == Some(Phase::End) && (below >= 1 || poor) {
                    Response::new(40.0)
                } else {
                    ygo_policies::staples::before_it_goes(&ctx, code, choice.at()?).filter(|_| below >= 1 || !ctx.hand().is_empty()).unwrap_or(Response::no())
                }
            }
            GUARD_PENALTY if theirs => Response::no(),
            _ => return None,
        })
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            // Offered only in our Standby Phase, so it has to lie there.
            CURSE => Some(true),
            GUARD_PENALTY => Some(false),
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        if let Some(on) = goes_on(t) {
            return Some(on);
        }
        matches!(t.decision.subject.map(|c| t.ctx.canonical(c)), Some(PUPPET | DECOY | ZALOOG)).then_some(true)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let data = ctx.data(code);
        let on_field = member.at.location == Location::MonsterZone;
        if source == Some(PLANTER) && matches!(t.decision.hint, Hint::ToGraveyard | Hint::Release) {
            // The dearer to keep stays.
            return Some(match code {
                ATTACK_ORDERS => 300.0,
                SKILL_DRAIN => 100.0,
                LABYRINTH => 200.0,
                _ => 0.0,
            });
        }
        if source == Some(GAAP) && matches!(t.decision.hint, Hint::Confirm | Hint::Other(_)) {
            return Some(100.0);
        }
        match t.decision.hint {
            Hint::Release | Hint::Tribute | Hint::Discard | Hint::ToGraveyard | Hint::SynchroMaterial => {
                if member.at.location == Location::Deck || !data.is_monster() {
                    return None;
                }
                let view = ctx.card(member.at).filter(|_| on_field);
                Some(-price(&ctx, code, view))
            }
            Hint::ToDeck if source == Some(HOUSEKEEPING) && member.at.location == Location::Hand => Some(-price(&ctx, code, None)),
            Hint::SpecialSummon | Hint::AddToHand | Hint::Target if data.is_monster() && matches!(member.at.location, Location::Deck | Location::Graveyard | Location::Hand) => Some(match code {
                ATTACK_FORCE => 2900.0,
                CLOWN if ctx.face_up_on_field(ctx.me, LABYRINTH) && !ctx.in_hand(CLOWN) && !ctx.face_up_on_field(ctx.me, CLOWN) => 3200.0,
                ORC => 2850.0,
                ELITE => 2800.0,
                GAAP => 3000.0,
                RESONATOR if source == Some(PUPPET) => 2820.0,
                TURRET => 1500.0,
                DECOY => 1200.0,
                ZOMBYRA => 2500.0,
                KING => 800.0,
                PUPPET => 900.0,
                _ => data.attack as f64,
            }),
            _ => None,
        }
    }
}
