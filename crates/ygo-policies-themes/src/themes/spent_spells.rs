//! The `spent-spells` theme: Continuous Spells that serve twice.
//!
//! First they protect, count or burn; when they are worn, Gravi-Crush Dragon
//! throws each for a monster, Magna-Slash Dragon for a Spell or Trap, Card
//! Breaker comes for one as the Tribute, and Dragon Queen of Tragic Endings
//! returns for one. Every spell has a price here, high while it serves and
//! low when it is worn, and it goes when it buys more than that. The win
//! behind the defence is an attack over the cleared field; in the siege the
//! Cannon and Gem Flash Energy count to it, in the deck of the Ectoplasmer
//! each End Phase takes one of his and burns, and the Rocks hold their cards
//! in the hand and are as large as the hand is.
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;

const AXE_DRAGONUTE: u32 = 84914462;
const BURDEN_OF_THE_MIGHTY: u32 = 44947065;
const CARD_BREAKER: u32 = 51047350;
const CARD_GUARD: u32 = 4694209;
const CARD_TRADER: u32 = 48712195;
const DARK_ARMED_DRAGON: u32 = 65192027;
const DARK_ROOM_OF_NIGHTMARE: u32 = 85562745;
const DARK_PIERCING_LIGHT: u32 = 45895206;
const DIFFERENT_DIMENSION_GATE: u32 = 56460688;
const DRAGON_QUEEN: u32 = 80513550;
const ECTOPLASMER: u32 = 97342942;
const ENRAGED_MUKA_MUKA: u32 = 91862578;
const FIVE_HEADED_DRAGON: u32 = 99267150;
const FUTURE_FUSION: u32 = 77565204;
const GAIA_POWER: u32 = 56594520;
const GEM_FLASH_ENERGY: u32 = 57753602;
const GIANT_ORC: u32 = 73698349;
const GIANT_RAT: u32 = 97017120;
const GIGANTES: u32 = 47606319;
const GOLDEN_LADYBUG: u32 = 87102774;
const GOLEM_DRAGON: u32 = 9666558;
const GRAVI_CRUSH_DRAGON: u32 = 9391354;
const GRAVITY_BIND: u32 = 85742772;
const INFINITE_CARDS: u32 = 94163677;
const JESTER_LORD: u32 = 72992744;
const BOULDER: u32 = 6320631;
const GUARDIAN: u32 = 45041488;
const SANDMAN: u32 = 49680980;
const LANCER_DRAGONUTE: u32 = 11125718;
const LEVEL_LIMIT_AREA_B: u32 = 3136426;
const LICH_LORD: u32 = 55818463;
const LUSTER_DRAGON: u32 = 11091375;
const MAGIC_REFLECTOR: u32 = 61844784;
const MAGNA_SLASH_DRAGON: u32 = 72903645;
const MALICE_DOLL: u32 = 72657739;
const MARSHMALLON: u32 = 31305911;
const MASKED_DRAGON: u32 = 39191307;
const MESSENGER_OF_PEACE: u32 = 44656491;
const MIST_ARCHFIEND: u32 = 28601770;
const MUKA_MUKA: u32 = 46657337;
const NIGHT_ASSAILANT: u32 = 16226786;
const ROYAL_MAGICAL_LIBRARY: u32 = 70791313;
const SEVEN: u32 = 67048711;
const SOLIDARITY: u32 = 86780027;
const SPIRIT_REAPER: u32 = 23205979;
const SWORDS_OF_CONCEALING_LIGHT: u32 = 12923641;
const SWORDS_OF_REVEALING_LIGHT: u32 = 72302403;
const THE_DARK_DOOR: u32 = 30606547;
const THUNDER_DRAGON: u32 = 31786629;
const TOTEM_DRAGON: u32 = 564541;
const SWIFT_SCARECROW: u32 = 18964575;
const VENGEFUL_BOG_SPIRIT: u32 = 95220856;
const WAVE_MOTION_CANNON: u32 = 38992735;
/// They throw a Continuous Spell of ours for a card of theirs.
const THROWERS: &[u32] = &[GRAVI_CRUSH_DRAGON, MAGNA_SLASH_DRAGON];
/// What the plan itself lays on the field, in this order.
const LASTING: &[u32] = &[
    FUTURE_FUSION, DARK_ROOM_OF_NIGHTMARE, WAVE_MOTION_CANNON, ECTOPLASMER, VENGEFUL_BOG_SPIRIT, BURDEN_OF_THE_MIGHTY, SOLIDARITY, CARD_TRADER, GAIA_POWER, THE_DARK_DOOR, SEVEN,
    INFINITE_CARDS, MAGIC_REFLECTOR, LEVEL_LIMIT_AREA_B, MESSENGER_OF_PEACE, SWORDS_OF_REVEALING_LIGHT, SWORDS_OF_CONCEALING_LIGHT, DIFFERENT_DIMENSION_GATE, DARK_PIERCING_LIGHT,
];

#[derive(Clone, Default)]
pub struct Pilot {
    /// Our Spells and Traps: zone, card, face-up, and the turn it was first
    /// seen that way.
    seen: Vec<(u32, u32, bool, u32)>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

fn standing(ctx: &Ctx, code: u32) -> usize {
    ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, code)).count()
}

fn zones_free(ctx: &Ctx) -> usize {
    5usize.saturating_sub(ctx.spell_traps(ctx.me).iter().filter(|c| c.at.sequence < 5).count())
}

fn continuous(ctx: &Ctx, card: &CardView) -> bool {
    let data = ctx.view_data(card);
    data.is_spell() && data.is(types::CONTINUOUS)
}

/// Our face-up Continuous Spells.
fn spells<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up && continuous(ctx, c)).collect()
}

fn turn_up(t: &Turn, code: u32) -> Option<usize> {
    let ctx = &t.ctx;
    t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at().and_then(|a| ctx.card(a)).map_or(false, |v| !v.position.face_up && ctx.is(v, code)))
}

fn before_battle(t: &Turn) -> bool {
    t.ctx.main1() && t.has(ChoiceKind::EnterBattle) && t.ctx.attack_locks().is_empty()
}

/// Our attackers this turn.
fn attackers(ctx: &Ctx) -> Vec<i32> {
    ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).collect()
}

/// This monster cannot attack us as things stand.
fn held(ctx: &Ctx, card: &CardView) -> bool {
    let level = card.level >= 4 && (up(ctx, GRAVITY_BIND) || up(ctx, LEVEL_LIMIT_AREA_B));
    level || (card.attack >= 1500 && up(ctx, MESSENGER_OF_PEACE)) || up(ctx, SWORDS_OF_REVEALING_LIGHT)
}

fn loose<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.attack >= 1000 && !held(ctx, c)).collect()
}

/// A lock is laid when it stops somebody whom nothing else stops.
fn stops(ctx: &Ctx, code: u32) -> bool {
    loose(ctx).iter().any(|c| match code {
        GRAVITY_BIND | LEVEL_LIMIT_AREA_B => c.level >= 4,
        MESSENGER_OF_PEACE => c.attack >= 1500 && ctx.my_lp() > 1000,
        _ => true,
    })
}

/// The deck that counts: Wave-Motion Cannon and Gem Flash Energy.
fn counts(ctx: &Ctx) -> bool {
    [WAVE_MOTION_CANNON, GEM_FLASH_ENERGY, ROYAL_MAGICAL_LIBRARY, SEVEN, VENGEFUL_BOG_SPIRIT].iter().any(|c| ctx.in_hand(*c) || up(ctx, *c) || ctx.count_in(ctx.me, Location::Graveyard, *c) > 0)
        && ctx.graveyard(ctx.me).iter().all(|c| !ctx.is(c, LUSTER_DRAGON) && !ctx.is(c, MASKED_DRAGON))
}

fn rocks_in_hand(ctx: &Ctx) -> usize {
    ctx.hand().iter().filter(|c| ctx.view_data(c).race == races::ROCK).count()
}

/// ATK of a Muka with this many cards in the hand.
fn muka(ctx: &Ctx, code: u32, cards: usize) -> i32 {
    let gaia = if up(ctx, GAIA_POWER) { 500 } else { 0 };
    gaia + if code == ENRAGED_MUKA_MUKA { 1200 + 400 * cards as i32 } else { 600 + 300 * cards as i32 }
}

/// What an attack of this strength does now.
fn blow(ctx: &Ctx, attack: i32) -> i32 {
    let theirs = ctx.monsters(ctx.opp);
    if !ctx.attack_locks().is_empty() || ctx.obs.turn == 1 {
        return 0;
    }
    if theirs.is_empty() {
        return attack;
    }
    theirs
        .iter()
        .map(|c| {
            if !c.position.face_up && !c.known() {
                if attack >= 1500 { 900 } else { 0 }
            } else if attack > ctx.battle_stat(c) && !ctx.battle_proof(c) {
                ctx.threat(c) + if c.position.attack { attack - c.attack } else { 0 }
            } else {
                0
            }
        })
        .max()
        .unwrap_or(0)
}

/// Who may go to the Ectoplasmer, the readiest first.
fn given(ctx: &Ctx, card: &CardView) -> f64 {
    let kneels = !card.position.attack;
    match code_of(ctx, card) {
        MALICE_DOLL => 5000.0,
        LICH_LORD => 4600.0,
        MIST_ARCHFIEND => 4300.0,
        GIANT_ORC => if kneels { 4000.0 } else { 2500.0 },
        CARD_GUARD => 2000.0,
        GRAVI_CRUSH_DRAGON | DARK_ARMED_DRAGON => -1000.0,
        _ => 1500.0 - f64::from(card.attack) / 10.0,
    }
}

fn most_dangerous(ctx: &Ctx) -> Option<CardRef> {
    let monsters = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.targetable(c, false)).map(|c| (ctx.threat(c), c.at));
    let others = ctx.spell_traps(ctx.opp).into_iter().map(|c| (if c.position.face_up { 1200 } else { 1000 }, c.at));
    monsters.chain(others).max_by_key(|(worth, _)| *worth).map(|(_, at)| at)
}

impl Pilot {
    fn note(&mut self, ctx: &Ctx) {
        let here: Vec<(u32, u32, bool)> = ctx.spell_traps(ctx.me).iter().map(|c| (c.at.sequence, code_of(ctx, c), c.position.face_up)).collect();
        self.seen.retain(|(seq, code, face_up, _)| here.contains(&(*seq, *code, *face_up)));
        for (seq, code, face_up) in here {
            if !self.seen.iter().any(|(s, ..)| *s == seq) {
                self.seen.push((seq, code, face_up, ctx.obs.turn));
            }
        }
    }

    /// Turns since this card of ours lies as it does.
    fn age(&self, ctx: &Ctx, seq: u32) -> u32 {
        self.seen.iter().find(|(s, ..)| *s == seq).map_or(0, |(_, _, _, turn)| ctx.obs.turn.saturating_sub(*turn))
    }

    /// Damage of each Wave-Motion Cannon, by our Standby Phases since.
    fn cannons(&self, ctx: &Ctx) -> i32 {
        let rooms = 300 * standing(ctx, DARK_ROOM_OF_NIGHTMARE) as i32;
        self.seen
            .iter()
            .filter(|(_, code, face_up, _)| *code == WAVE_MOTION_CANNON && *face_up)
            .map(|(seq, ..)| ((self.age(ctx, *seq) + 1) / 2) as i32)
            .filter(|n| *n > 0)
            .map(|n| 1000 * n + rooms)
            .sum()
    }

    /// What sending this Spell of ours to the Graveyard costs us.
    fn price(&self, ctx: &Ctx, card: &CardView) -> i32 {
        let code = code_of(ctx, card);
        if !card.position.face_up {
            return 900;
        }
        let again = standing(ctx, code) >= 2;
        let age = self.age(ctx, card.at.sequence);
        let theirs = !ctx.monsters(ctx.opp).is_empty();
        let burns = if up(ctx, GEM_FLASH_ENERGY) { 300 } else { 0 };
        burns + match code {
            DIFFERENT_DIMENSION_GATE => 0,
            // It ends in our second Standby Phase.
            SWORDS_OF_CONCEALING_LIGHT => if age >= 2 { 150 } else if theirs { 1000 } else { 300 },
            SEVEN => if standing(ctx, SEVEN) >= 2 { 500 } else { 100 },
            BURDEN_OF_THE_MIGHTY => if again { 300 } else if theirs { 800 } else { 400 },
            SOLIDARITY => if again { 300 } else { 900 },
            CARD_TRADER => 500,
            // Five-Headed Dragon goes with it.
            FUTURE_FUSION => if up(ctx, FIVE_HEADED_DRAGON) { 6000 } else if age >= 5 { 100 } else { 4000 },
            WAVE_MOTION_CANNON => 1500 + 1000 * ((age + 1) / 2) as i32,
            ECTOPLASMER => if again { 100 } else { 1500 },
            LEVEL_LIMIT_AREA_B => if theirs { 900 } else { 300 },
            MESSENGER_OF_PEACE => 400,
            THE_DARK_DOOR | VENGEFUL_BOG_SPIRIT => 500,
            DARK_ROOM_OF_NIGHTMARE => 600,
            INFINITE_CARDS => if ctx.hand().len() > 6 { 900 } else { 100 },
            _ => 600,
        }
    }

    fn cheapest(&self, ctx: &Ctx) -> Option<i32> {
        spells(ctx).into_iter().map(|c| self.price(ctx, c)).min()
    }

    /// Whom Gravi-Crush Dragon destroys, and whether the price is right.
    fn crushed(&self, t: &Turn) -> Option<CardRef> {
        let ctx = &t.ctx;
        let theirs = ctx.monsters(ctx.opp);
        let price = self.cheapest(ctx)?;
        let ours = attackers(ctx);
        // The way cleared ends the duel.
        if before_battle(t) && theirs.len() <= spells(ctx).len() && ours.iter().sum::<i32>() >= ctx.opp_lp() {
            return theirs.iter().map(|c| c.at).next();
        }
        let best = ours.iter().copied().max().unwrap_or(0);
        theirs
            .into_iter()
            .filter(|c| ctx.targetable(c, false))
            .map(|c| {
                let known = c.position.face_up || c.known();
                let worth = if known { ctx.threat(c) } else { 1000 };
                // Whom we beat anyway need not be paid for, unless the others
                // then attack past it.
                let beaten = before_battle(t) && best > ctx.battle_stat(c) && !ctx.battle_proof(c) && known;
                (if beaten { worth / 3 } else { worth }, c.at)
            })
            .filter(|(worth, _)| *worth >= price + 500)
            .max_by_key(|(worth, _)| *worth)
            .map(|(_, at)| at)
    }

    /// The Spell or Trap for Magna-Slash Dragon.
    fn slashed(&self, t: &Turn) -> Option<CardRef> {
        let ctx = &t.ctx;
        let price = self.cheapest(ctx)?;
        let fights = before_battle(t);
        ctx.spell_traps(ctx.opp)
            .into_iter()
            .map(|c| (if !c.position.face_up { if fights { 1100 } else { 800 } } else { 1200 }, c.at))
            .filter(|(worth, _)| *worth >= price + 400)
            .max_by_key(|(worth, _)| *worth)
            .map(|(_, at)| at)
    }

    /// Whether this card of the hand is laid now.
    fn lays(&self, t: &Turn, code: u32) -> bool {
        let ctx = &t.ctx;
        let free = zones_free(ctx);
        let theirs = ctx.monsters(ctx.opp);
        let ours = ctx.monsters(ctx.me);
        let once = !up(ctx, code);
        // Three of them bring the Queen.
        let queen = ctx.in_hand(DRAGON_QUEEN) && !up(ctx, DRAGON_QUEEN);
        let eats = queen || ours.iter().any(|c| THROWERS.contains(&code_of(ctx, c))) || ctx.in_hand(CARD_BREAKER) || THROWERS.iter().any(|c| ctx.in_hand(*c));
        let strong = !theirs.is_empty() && ctx.opp_best_attack() > ctx.my_best_attack();
        match code {
            FUTURE_FUSION => true,
            WAVE_MOTION_CANNON => true,
            DARK_ROOM_OF_NIGHTMARE => free >= 2 || queen,
            ECTOPLASMER => once && (ours.iter().any(|c| c.position.face_up && given(ctx, c) >= 2000.0) || ours.iter().all(|c| !c.position.face_up) && !theirs.is_empty() || ctx.in_hand(MALICE_DOLL) || ctx.in_hand(MIST_ARCHFIEND) && !ctx.obs.summon_used),
            VENGEFUL_BOG_SPIRIT | CARD_TRADER => once && (free >= 2 || queen),
            BURDEN_OF_THE_MIGHTY | SOLIDARITY => free >= 2 || queen || !theirs.is_empty(),
            GAIA_POWER => once && ours.iter().any(|c| c.position.face_up && ctx.view_data(c).attribute == attributes::EARTH && ctx.can_attack(c)),
            THE_DARK_DOOR => once && free >= 2 && (theirs.iter().filter(|c| c.attack >= 1000).count() >= 2 || ours.iter().any(|c| ctx.is(c, SPIRIT_REAPER) || ctx.is(c, MARSHMALLON)) || queen),
            SEVEN => {
                let all = standing(ctx, SEVEN) + ctx.count_in(ctx.me, Location::Hand, SEVEN);
                all >= 3 || free >= 3 || eats && free >= 2
            }
            INFINITE_CARDS => once && ctx.hand().len() >= 7,
            MAGIC_REFLECTOR => up(ctx, WAVE_MOTION_CANNON) || up(ctx, ECTOPLASMER),
            LEVEL_LIMIT_AREA_B | MESSENGER_OF_PEACE | SWORDS_OF_REVEALING_LIGHT => once && stops(ctx, code) && (strong || counts(ctx)),
            SWORDS_OF_CONCEALING_LIGHT => once && (strong && theirs.iter().any(|c| c.position.face_up && !held(ctx, c)) || queen && spells(ctx).len() >= 2),
            DIFFERENT_DIMENSION_GATE => {
                // His best for our least.
                let his = theirs.iter().filter(|c| ctx.targetable(c, false)).map(|c| ctx.threat(c)).max().unwrap_or(0);
                let least = ours.iter().map(|c| self.least(ctx, c)).min();
                least.map_or(false, |l| his >= l + 700 && his >= 1500) && (ctx.opp_best_attack() >= ctx.my_best_attack() || his >= 2300)
            }
            DARK_PIERCING_LIGHT => up(ctx, ECTOPLASMER) && !theirs.is_empty() && theirs.iter().all(|c| !c.position.face_up),
            _ => true,
        }
    }

    /// What it costs to give this monster of ours away.
    fn least(&self, ctx: &Ctx, card: &CardView) -> i32 {
        let kneels = !card.position.attack && card.position.face_up;
        match code_of(ctx, card) {
            CARD_BREAKER => 100,
            TOTEM_DRAGON => 200,
            MIST_ARCHFIEND => 600,
            MALICE_DOLL => 700,
            BOULDER | GIANT_RAT | MASKED_DRAGON => 700,
            GIANT_ORC | AXE_DRAGONUTE if kneels => 900,
            _ => ctx.view_data(card).attack.max(ctx.view_data(card).defense * 7 / 10).max(900),
        }
    }

    /// A monster that may go for a dragon of Level 6.
    fn tribute(&self, ctx: &Ctx) -> Option<i32> {
        ctx.monsters(ctx.me).into_iter().map(|c| self.least(ctx, c)).min()
    }
}

/// Our Main Phase, its open windows with it: what waits must be hidden there
/// too, because the plan of the Main Phase answers them.
fn planning(t: &Turn) -> bool {
    t.decision.kind == DecisionKind::Idle
        || matches!(t.decision.kind, DecisionKind::Chain { triggers: false, .. }) && t.ctx.my_turn() && t.ctx.obs.chain.is_empty() && matches!(t.ctx.phase(), Some(Phase::Main1 | Phase::Main2))
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            CARD_BREAKER => 200,
            TOTEM_DRAGON => 400,
            GRAVI_CRUSH_DRAGON => 2700,
            MAGNA_SLASH_DRAGON => 2400,
            DRAGON_QUEEN => 2300,
            GOLDEN_LADYBUG => if ctx.hand().len() > 5 { 300 } else { 700 },
            THUNDER_DRAGON => 500,
            ENRAGED_MUKA_MUKA => 1900,
            GUARDIAN | SANDMAN => 2000,
            WAVE_MOTION_CANNON => 1900,
            ECTOPLASMER => if up(ctx, ECTOPLASMER) { 700 } else { 1700 },
            SEVEN => 500,
            JESTER_LORD => 900,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if !planning(t) {
            return false;
        }
        let hand = choice.at().map(|a| a.location) == Some(Location::Hand);
        match choice.kind {
            // She works from the hand.
            ChoiceKind::NormalSummon | ChoiceKind::SetMonster if code == GOLDEN_LADYBUG => ctx.monsters(ctx.me).len() > 0 || ctx.opp_attack_potential() < ctx.my_lp(),
            ChoiceKind::Activate => match code {
                GRAVI_CRUSH_DRAGON => self.crushed(t).is_none(),
                MAGNA_SLASH_DRAGON => self.slashed(t).is_none(),
                WAVE_MOTION_CANNON if !hand => {
                    let all = self.cannons(ctx);
                    all < ctx.opp_lp() && all < 5000
                }
                CARD_GUARD => !up(ctx, ECTOPLASMER) && !(up(ctx, MIST_ARCHFIEND) && !before_battle(t)) || before_battle(t),
                THUNDER_DRAGON => ctx.count_in(ctx.me, Location::Hand, THUNDER_DRAGON) + ctx.count_in(ctx.me, Location::Graveyard, THUNDER_DRAGON) >= 3,
                _ if hand && LASTING.contains(&code) => !self.lays(t, code),
                _ => false,
            },
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        self.note(&ctx);
        if let Some(i) = t.activate_from(THUNDER_DRAGON, Location::Hand) {
            return t.pick(i);
        }
        // Three counters are a card.
        if let Some(i) = t.activate_from(ROYAL_MAGICAL_LIBRARY, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(WAVE_MOTION_CANNON, Location::SpellTrapZone) {
            return t.pick(i);
        }
        let playable = ctx.hand().iter().filter(|c| ctx.view_data(c).is_spell()).count();
        if playable >= 2 {
            if let Some(i) = turn_up(t, ROYAL_MAGICAL_LIBRARY) {
                return t.pick(i);
            }
        }
        for code in LASTING {
            if let Some(i) = t.activate_from(*code, Location::Hand) {
                if self.lays(t, *code) {
                    return t.pick(i);
                }
            }
        }
        if let (Some(i), Some(at)) = (t.activate_from(GRAVI_CRUSH_DRAGON, Location::MonsterZone), self.crushed(t)) {
            return t.pick_targeting(i, vec![at]);
        }
        if let (Some(i), Some(at)) = (t.activate_from(MAGNA_SLASH_DRAGON, Location::MonsterZone), self.slashed(t)) {
            return t.pick_targeting(i, vec![at]);
        }
        if let Some(i) = t.activate_from(DARK_ARMED_DRAGON, Location::MonsterZone) {
            if let Some(at) = most_dangerous(&ctx) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate_from(CARD_GUARD, Location::MonsterZone) {
            let kept = ctx
                .spell_traps(ctx.me)
                .into_iter()
                .find(|c| c.position.face_up && ctx.is(c, ECTOPLASMER))
                .or_else(|| ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, MIST_ARCHFIEND)));
            if let Some(c) = kept {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        let summons = choice.kind == ChoiceKind::NormalSummon;
        let first = ctx.obs.turn == 1;
        let theirs = ctx.monsters(ctx.opp);
        let open = theirs.is_empty();
        let best = ctx.opp_best_attack();
        let burns = up(ctx, ECTOPLASMER) || ctx.in_hand(ECTOPLASMER);
        let attacker = |attack: i32| -> Option<f64> {
            let does = blow(ctx, attack);
            let held = if attack >= best { 200.0 } else if does < 300 { -600.0 } else { 0.0 };
            summons.then(|| 1900.0 + f64::from(attack) / 5.0 + f64::from(does) / 4.0 + held)
        };
        let wall = |defense: i32| (!summons).then(|| if defense >= best { 2350.0 } else { 1500.0 } + f64::from(defense) / 10.0);
        Some(match code {
            GRAVI_CRUSH_DRAGON | MAGNA_SLASH_DRAGON | LICH_LORD => {
                let price = self.tribute(ctx).unwrap_or(9999);
                let attack = ctx.data(code).attack;
                // Under a lock of our own he comes only to throw it away.
                let throws = code == GRAVI_CRUSH_DRAGON && !open && !spells(ctx).is_empty();
                let slashes = code == MAGNA_SLASH_DRAGON && !ctx.spell_traps(ctx.opp).is_empty() && !spells(ctx).is_empty();
                let worth = attack + blow(ctx, attack) / 2 + if throws { 1200 } else if slashes { 600 } else { 0 } + if code == LICH_LORD && burns { 600 } else { 0 };
                (summons && worth >= price + 1300).then(|| 2100.0 + f64::from(worth - price) / 3.0)
            }
            MALICE_DOLL => if burns { summons.then_some(3100.0) } else { attacker(1600) },
            MIST_ARCHFIEND => {
                let does = blow(ctx, 2400);
                if !summons { None } else if burns || ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, CARD_GUARD) && c.position.face_up) { Some(3000.0 + f64::from(does) / 5.0) } else if does >= 1900 { Some(2400.0) } else { None }
            }
            CARD_GUARD => attacker(1900).map(|s| if up(ctx, ECTOPLASMER) { s + 200.0 } else { s }),
            GIANT_ORC => attacker(2200).map(|s| if first && !burns { s - 200.0 } else { s }),
            NIGHT_ASSAILANT => (!summons).then_some(if open { 1200.0 } else { 2100.0 }),
            LUSTER_DRAGON => attacker(1900),
            AXE_DRAGONUTE => attacker(2000).map(|s| s - 100.0),
            LANCER_DRAGONUTE => if summons { attacker(1500) } else { wall(1800) },
            GOLEM_DRAGON => wall(2000),
            MASKED_DRAGON => if summons { if open && !first { attacker(1400) } else { Some(1700.0) } } else { Some(2300.0) },
            TOTEM_DRAGON => {
                let big = THROWERS.iter().any(|c| ctx.in_hand(*c));
                (!summons).then_some(if big { 1900.0 } else { 900.0 })
            }
            ROYAL_MAGICAL_LIBRARY => {
                let playable = ctx.hand().iter().filter(|c| ctx.view_data(c).is_spell() && !ctx.wasted(code_of(ctx, c))).count();
                if summons { (playable >= 3 && (open || loose(ctx).is_empty())).then_some(2900.0) } else { Some(2600.0) }
            }
            SPIRIT_REAPER | MARSHMALLON => (!summons).then_some(2700.0),
            JESTER_LORD => {
                // Alone on both fields he is as large as all that lies there.
                let cards = ctx.spell_traps(ctx.me).len() + ctx.spell_traps(ctx.opp).len();
                let alone = open && ctx.monsters(ctx.me).is_empty() && !first && ctx.attack_locks().is_empty();
                (summons && alone && cards >= 2).then_some(3900.0)
            }
            GOLDEN_LADYBUG => (!summons).then_some(100.0),
            SWIFT_SCARECROW => None,
            ENRAGED_MUKA_MUKA => {
                let attack = muka(ctx, code, ctx.hand().len() - 1);
                let price = self.tribute(ctx).unwrap_or(9999);
                (summons && attack >= price + 1000).then(|| 1900.0 + f64::from(attack) / 4.0 + f64::from(blow(ctx, attack)) / 4.0)
            }
            MUKA_MUKA => attacker(muka(ctx, code, ctx.hand().len() - 1)),
            GUARDIAN | SANDMAN => {
                // He falls in our End Phase unless a Rock is shown.
                let shown = rocks_in_hand(ctx) >= 2;
                attacker(1900 + if up(ctx, GAIA_POWER) { 500 } else { 0 }).map(|s| if shown { s + 300.0 } else { s - 500.0 })
            }
            BOULDER => if summons { attacker(1200).map(|s| s - 100.0) } else { Some(2250.0) },
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = &t.ctx;
        Some(match ctx.canonical(choice.code()?) {
            DRAGON_QUEEN | DARK_ARMED_DRAGON => true,
            CARD_BREAKER => {
                // The Tribute for a dragon, for a card that has served.
                let big = !ctx.obs.summon_used && THROWERS.iter().any(|c| ctx.in_hand(*c)) && self.tribute(ctx).map_or(true, |l| l >= 700);
                let paid = ctx.spell_traps(ctx.me).into_iter().map(|c| self.price(ctx, c)).min().unwrap_or(9999);
                big && paid <= 900
            }
            GIGANTES => {
                let last = ctx.graveyard(ctx.me).iter().filter(|c| c.known() && ctx.view_data(c).attribute == attributes::EARTH).count();
                last > 0 && (rocks_in_hand(ctx) >= 2 || !up(ctx, GUARDIAN) && !up(ctx, SANDMAN))
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = &t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let by = t.memory.last_activated.map_or(0, |c| ctx.canonical(c));
        let hint = t.decision.hint;
        // Whatever asks for a Spell of ours gets the most worn one.
        if hint == Hint::ToGraveyard && member.at.location == Location::SpellTrapZone {
            let card = ctx.card(member.at)?;
            return Some(-f64::from(self.price(ctx, card)));
        }
        if member.at.location == Location::MonsterZone {
            let card = ctx.card(member.at)?;
            return match hint {
                Hint::Release if up(ctx, ECTOPLASMER) && ctx.phase() == Some(Phase::End) => Some(given(ctx, card)),
                Hint::Release | Hint::Tribute => Some(-f64::from(self.least(ctx, card))),
                Hint::Banish if by == DIFFERENT_DIMENSION_GATE => Some(-f64::from(self.least(ctx, card))),
                _ => None,
            };
        }
        let deck = member.at.location == Location::Deck;
        match (by, hint) {
            (FUTURE_FUSION, _) if deck => Some(match code {
                TOTEM_DRAGON => 5000.0,
                GOLEM_DRAGON => 4000.0,
                LANCER_DRAGONUTE => 3500.0,
                AXE_DRAGONUTE => 3000.0,
                LUSTER_DRAGON => 2500.0,
                MASKED_DRAGON => 2000.0,
                DRAGON_QUEEN => 1800.0,
                MAGNA_SLASH_DRAGON => 1000.0,
                _ => 100.0,
            }),
            (MASKED_DRAGON, Hint::SpecialSummon) => Some(dragon(ctx, code)),
            (GIANT_RAT, Hint::SpecialSummon) => Some(match code {
                ENRAGED_MUKA_MUKA if ctx.hand().len() >= 2 => 9000.0,
                BOULDER => 6000.0,
                MUKA_MUKA => 5500.0,
                GIANT_RAT => 5000.0,
                _ => return None,
            }),
            (GIGANTES, _) if member.at.location == Location::Graveyard => Some(match code {
                GIANT_RAT | BOULDER => 3000.0,
                _ => 1000.0 - f64::from(ctx.data(code).attack) / 10.0,
            }),
            // A Rock is shown, or stays, as long as there is another card.
            (_, Hint::Discard) if member.at.location == Location::Hand => {
                let rock = ctx.data(code).race == races::ROCK && rocks_in_hand(ctx) <= 1;
                match code {
                    MALICE_DOLL | GIANT_ORC | MIST_ARCHFIEND if by != 0 => Some(-600.0),
                    TOTEM_DRAGON => Some(200.0),
                    NIGHT_ASSAILANT => Some(-100.0),
                    _ if rock => Some(-5000.0),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        // Mist Archfiend without a Tribute.
        t.choices().find(|(_, c)| c.description == (MIST_ARCHFIEND as u64) << 20).map(|(i, _)| i)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = &t.ctx;
        let fights = ctx.my_turn() && ctx.main1() && ctx.obs.turn > 1;
        match ctx.canonical(code) {
            DRAGON_QUEEN if !fights || blow(ctx, 1900) == 0 => Some(Position::FACE_UP_DEFENSE),
            GOLEM_DRAGON => Some(Position::FACE_UP_DEFENSE),
            MALICE_DOLL if ctx.my_turn() => Some(Position::FACE_UP_ATTACK),
            TOTEM_DRAGON if !ctx.my_turn() => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = &t.ctx;
        self.note(ctx);
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let on = |go: bool, score: f64| if go { Response::new(score) } else { Response::no() };
        let link = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp);
        let dies = link.map_or(false, |l| l.targets.contains(&at) || staples::destroys(ctx, l, at));
        let his_end = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
        Some(match code {
            // Ours is given before it destroys itself.
            ECTOPLASMER => Response::new(210.0),
            MIST_ARCHFIEND => Response::new(5.0),
            DRAGON_QUEEN if at.location == Location::Graveyard => on(self.cheapest(ctx).map_or(false, |p| p <= 1000), 60.0),
            TOTEM_DRAGON if at.location == Location::Graveyard => on(true, 61.0),
            CARD_TRADER => on(ctx.hand().len() >= 2, 58.0),
            GOLDEN_LADYBUG => on(true, 62.0),
            // It ends the Battle Phase: for the last blow, or for a big one.
            SWIFT_SCARECROW => {
                let coming: i32 = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up && c.position.attack && (c.battles == 0 || ctx.obs.battle_attacker == Some(c.at))).map(|c| c.attack).sum();
                on(coming >= ctx.my_lp() || coming >= 2300, 64.0)
            }
            GEM_FLASH_ENERGY => on(spells(ctx).len() >= 1 && !up(ctx, GEM_FLASH_ENERGY) && (his_end || dies || spells(ctx).len() >= 3), 57.0),
            GRAVITY_BIND => on(!up(ctx, GRAVITY_BIND) && stops(ctx, GRAVITY_BIND) && (ctx.obs.battle_attacker.is_some() || dies || his_end && counts(ctx)), 75.0),
            _ => return None,
        })
    }
}

/// Whom Masked Dragon brings.
fn dragon(ctx: &Ctx, code: u32) -> f64 {
    let theirs = ctx.monsters(ctx.opp);
    let coming = !ctx.my_turn() && theirs.iter().any(|c| c.position.face_up && c.position.attack && c.battles == 0 && ctx.obs.battle_attacker != Some(c.at));
    let big = THROWERS.iter().any(|c| ctx.in_hand(*c));
    let lies = theirs.iter().any(|c| !c.position.attack);
    match code {
        MASKED_DRAGON if coming => 8500.0,
        GOLEM_DRAGON if coming => 8000.0,
        TOTEM_DRAGON if big && !coming => 9000.0,
        LANCER_DRAGONUTE => if lies { 7500.0 } else { 7000.0 },
        MASKED_DRAGON => 6000.0,
        TOTEM_DRAGON => 5500.0,
        GOLEM_DRAGON => 5000.0,
        _ => 1000.0,
    }
}
