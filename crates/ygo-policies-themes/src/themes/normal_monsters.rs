//! The `normal-monsters` theme: monsters without effects, and the cards that
//! pay for having them.
//!
//! Heart of the Underdog keeps the hand full, so the plays that matter put
//! more bodies on the field in a turn (Birthright, Swing of Memories, Cry
//! Havoc!, The League of Uniform Nomenclature) and give one of ours for the
//! best of theirs (Order to Charge, on the monster that would fall anyway).
//! Heat Wave opens the turn it is drawn. Queen's Knight stands before King's
//! Knight comes; a Gemini monster takes its second Summon, or Supervise, when
//! its effect has something to destroy; Gravity Bind turns up as soon as a
//! monster of theirs would attack past our Level 3 ones.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;

const ATTACK_OF_THE_CORNERED_RAT: u32 = 84389640;
const BARK_OF_DARK_RULER: u32 = 41925941;
const BIRTHRIGHT: u32 = 35539880;
const CRY_HAVOC: u32 = 39712330;
const DARK_FACTORY_OF_MASS_PRODUCTION: u32 = 90928333;
const DARK_VALKYRIA: u32 = 83269557;
const DELTA_ATTACKER: u32 = 39719977;
const EVOCATOR_CHEVALIER: u32 = 96872283;
const FOOLISH_BURIAL: u32 = 81439173;
const FUTURE_SAMURAI: u32 = 90642597;
const GEMINI_SCORPION: u32 = 91798373;
const GRAND_TIKI_ELDER: u32 = 13676474;
const GRAVITY_BIND: u32 = 85742772;
const HEAT_WAVE: u32 = 45141013;
const JACKS_KNIGHT: u32 = 90876561;
const KINGS_KNIGHT: u32 = 64788463;
const LEVEL_LIMIT_AREA_B: u32 = 3136426;
const MASKED_BEAST_DES_GARDIUS: u32 = 48948935;
const MELCHID_THE_FOUR_FACE_BEAST: u32 = 86569121;
const MONSTER_REBORN: u32 = 83764718;
const ORDER_TO_CHARGE: u32 = 78986941;
const ORDER_TO_SMASH: u32 = 39019325;
const PHOENIX_GEARFRIED: u32 = 69488544;
const QUEENS_KNIGHT: u32 = 25652259;
const REINFORCEMENT_OF_THE_ARMY: u32 = 32807846;
const SHINING_ANGEL: u32 = 95956346;
const SOLIDARITY: u32 = 86780027;
const SUPERVISE: u32 = 95750695;
const SWING_OF_MEMORIES: u32 = 96765646;
const THE_LEAGUE_OF_UNIFORM_NOMENCLATURE: u32 = 55008284;
const THOUSAND_ENERGY: u32 = 5703682;
const TUNED_MAGICIAN: u32 = 47459126;

const REVIVERS: &[u32] = &[BIRTHRIGHT, SWING_OF_MEMORIES];
/// Life Points we do not go under for the ATK of a battle.
const LEFT: i32 = 1500;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

/// A Normal Monster, or a Gemini one, which is one on the field and below.
fn is_normal(ctx: &Ctx, card: &CardView) -> bool {
    let data = ctx.view_data(card);
    data.is_monster() && !data.is(types::TOKEN) && (data.is(types::NORMAL) || data.is(types::GEMINI))
}

fn ours_up(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

fn locked(ctx: &Ctx) -> bool {
    [GRAVITY_BIND, LEVEL_LIMIT_AREA_B].iter().any(|c| ours_up(ctx, *c))
}

/// Every monster of ours that we see is of Level 3 or less: the lock holds
/// only theirs.
fn small(ctx: &Ctx) -> bool {
    let seen = ctx.hand().into_iter().chain(ctx.monsters(ctx.me)).chain(ctx.graveyard(ctx.me));
    seen.filter(|c| ctx.view_data(c).is_monster() && !ctx.view_data(c).is_extra()).all(|c| ctx.view_data(c).level <= 3)
}

/// The Normal Monster of our Graveyard we want back first.
fn sleeper<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    let others = ctx.monsters(ctx.me).len();
    let score = |c: &CardView| {
        let code = c.code.map_or(0, |c| ctx.canonical(c));
        let data = ctx.view_data(c);
        data.attack
            + match code {
                QUEENS_KNIGHT if ctx.in_hand(KINGS_KNIGHT) && !ours_up(ctx, QUEENS_KNIGHT) => 6000,
                GRAND_TIKI_ELDER | MELCHID_THE_FOUR_FACE_BEAST if ctx.in_hand(MASKED_BEAST_DES_GARDIUS) && others > 0 => 5000,
                _ => 0,
            }
    };
    ctx.graveyard(ctx.me)
        .into_iter()
        .filter(|c| is_normal(ctx, c) && (!locked(ctx) || ctx.view_data(c).level <= 3))
        .max_by_key(|c| score(c))
}

/// An attacker of this size has something to hit.
fn hits(ctx: &Ctx, attack: i32) -> bool {
    ctx.attack_locks().is_empty() && (ctx.monsters(ctx.opp).is_empty() || ctx.monsters(ctx.opp).iter().any(|c| attack > ctx.battle_stat(c)))
}

/// Our monster in battle, theirs, and what ours lacks to win by ATK.
fn battle_gap(ctx: &Ctx) -> Option<(u32, i32)> {
    let (a, b) = (ctx.battle_attacker()?, ctx.battle_target()?);
    let (ours, theirs) = if a.at.controller == ctx.me { (a, b) } else { (b, a) };
    if theirs.at.controller != ctx.opp || !theirs.position.attack || !theirs.position.face_up {
        return None;
    }
    let stat = if ours.position.attack { ours.attack } else { ours.defense };
    Some((ctx.canonical(ours.code?), theirs.attack - stat))
}

/// What may be paid to win a battle, and what it takes.
fn payment(ctx: &Ctx, code: u32) -> Option<i32> {
    let (ours, gap) = battle_gap(ctx)?;
    let data = ctx.data(ours);
    let fits = match code {
        ATTACK_OF_THE_CORNERED_RAT => data.level <= 3 && data.is(types::NORMAL),
        BARK_OF_DARK_RULER => data.race == ygo_policies::cards::races::FIEND,
        _ => false,
    };
    let price = (gap / 100 + 1) * 100;
    (fits && gap >= 0 && price <= 1700 && ctx.my_lp() - price >= LEFT).then_some(price)
}

/// Copies of this card not seen anywhere yet.
fn in_deck(ctx: &Ctx, code: u32) -> usize {
    let piles = [Location::Hand, Location::MonsterZone, Location::Graveyard, Location::Banished];
    3usize.saturating_sub(piles.iter().map(|p| ctx.count_in(ctx.me, *p, code)).sum())
}

/// The small monster The League of Uniform Nomenclature calls the others of.
fn league(ctx: &Ctx) -> Option<CardRef> {
    if ctx.free_monster_zones(ctx.me) == 0 {
        return None;
    }
    ctx.monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up && is_normal(ctx, c) && c.level <= 2)
        .filter(|c| c.code.map_or(false, |c| in_deck(ctx, ctx.canonical(c)) >= 1))
        .max_by_key(|c| (c.code.map_or(0, |c| in_deck(ctx, ctx.canonical(c))), c.attack))
        .map(|c| c.at)
}

/// Three of one name that can attack, and their ATK together.
fn triplet(ctx: &Ctx) -> Option<i32> {
    let ours = ctx.monsters(ctx.me);
    ours.iter()
        .filter(|c| c.position.face_up && is_normal(ctx, c))
        .filter_map(|c| c.code)
        .find_map(|code| {
            let same: Vec<_> = ours.iter().filter(|c| c.code == Some(code) && c.position.attack && ctx.can_attack(c)).collect();
            (same.len() >= 3).then(|| same.iter().map(|c| c.attack).sum())
        })
}

/// Their face-up monster that an effect of ours should destroy.
fn prey<'a>(ctx: &Ctx<'a>, by: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, by, true, true)).max_by_key(|c| ctx.threat(c)).filter(|c| ctx.threat(c) >= 1400)
}

/// Any card of theirs for Evocator Chevalier.
fn quarry<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.monsters(ctx.opp)
        .into_iter()
        .chain(ctx.spell_traps(ctx.opp))
        .filter(|c| ctx.reaches(c, EVOCATOR_CHEVALIER, true, true))
        .max_by_key(|c| ctx.threat(c))
        .filter(|c| ctx.threat(c) >= 900)
}

/// How much a Gemini monster's effect is wanted now.
fn awake(ctx: &Ctx, code: u32, equipped: bool) -> f64 {
    let equip = equipped || ctx.spell_traps(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).is(types::EQUIP));
    let partner = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && c.level == 4 && ctx.view_data(c).is(types::GEMINI)).count() >= 2;
    let below = ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).is_monster());
    match code {
        EVOCATOR_CHEVALIER if equip && quarry(ctx).is_some() => 5000.0,
        DARK_VALKYRIA if prey(ctx, code).is_some() => 4900.0,
        FUTURE_SAMURAI if below && prey(ctx, code).is_some() => 4800.0,
        TUNED_MAGICIAN if partner && ctx.opp_best_attack() >= 1800 => 4700.0,
        PHOENIX_GEARFRIED => 2500.0,
        _ => 0.0,
    }
}

/// Our own turn with nothing to answer: the Main Phase's menu, and the
/// windows between its plays.
fn open(t: &Turn) -> bool {
    let ctx = &t.ctx;
    t.decision.kind == DecisionKind::Idle || (ctx.my_turn() && ctx.obs.chain.is_empty() && !ctx.phase().map_or(false, |p| p.is_battle()))
}

impl Strategy for Pilot {
    fn saves_reborn(&self) -> bool {
        true
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if choice.kind != ChoiceKind::Activate || !open(t) {
            return false;
        }
        match code {
            SUPERVISE => !ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.code.map_or(false, |x| awake(ctx, ctx.canonical(x), true) >= 4000.0)),
            DELTA_ATTACKER => triplet(ctx).is_none(),
            THOUSAND_ENERGY => true,
            SWING_OF_MEMORIES => sleeper(ctx).map_or(true, |c| !ctx.main1() || !hits(ctx, ctx.view_data(c).attack)),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Only at the very start of the turn, and it costs them theirs.
        if let Some(i) = t.activate(HEAT_WAVE) {
            return t.pick(i);
        }
        let three = triplet(&ctx);
        if let Some(total) = three {
            // Three of a name past every monster of theirs.
            let open = ctx.monsters(ctx.opp).is_empty();
            let direct = open || t.memory.activated.iter().any(|c| ctx.canonical(*c) == DELTA_ATTACKER);
            if direct && total < ctx.opp_lp() && total + 3000 >= ctx.opp_lp() {
                if let Some(i) = t.decision.choices.iter().position(|c| c.kind == ChoiceKind::Activate && c.code().map(|c| ctx.canonical(c)) == Some(THOUSAND_ENERGY)) {
                    return t.pick(i);
                }
            }
            if !open {
                if let Some(i) = t.activate(DELTA_ATTACKER) {
                    return t.pick(i);
                }
            }
        }
        // One lock at a time; the next answers the card that breaks it.
        if small(&ctx) && !locked(&ctx) && ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.level >= 4) {
            for lock in [LEVEL_LIMIT_AREA_B, GRAVITY_BIND] {
                if let Some(i) = t.activate(lock) {
                    return t.pick(i);
                }
            }
        }
        // A Set Queen turns up for the King.
        if ctx.in_hand(KINGS_KNIGHT) && !ctx.obs.summon_used && !ours_up(&ctx, QUEENS_KNIGHT) {
            let set = t.find_where(|c| {
                c.kind == ChoiceKind::ChangePosition && c.code().map(|x| ctx.canonical(x)) == Some(QUEENS_KNIGHT) && c.at().and_then(|a| ctx.card(a)).map_or(false, |v| !v.position.face_up)
            });
            if let Some(i) = set {
                return t.pick(i);
            }
            let below = ctx.graveyard(ctx.me).into_iter().find(|c| ctx.is(c, QUEENS_KNIGHT));
            if let Some(queen) = below.filter(|_| ctx.free_monster_zones(ctx.me) >= 2) {
                for card in [BIRTHRIGHT, SWING_OF_MEMORIES, MONSTER_REBORN] {
                    if let Some(i) = t.activate(card) {
                        return t.pick_targeting(i, vec![queen.at]);
                    }
                }
            }
        }
        // Effects of the Gemini monsters that destroy.
        if let Some(target) = quarry(&ctx) {
            if let Some(i) = t.activate(EVOCATOR_CHEVALIER) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        for code in [DARK_VALKYRIA, FUTURE_SAMURAI] {
            if let Some(target) = prey(&ctx, code) {
                if let Some(i) = t.activate(code) {
                    return t.pick_targeting(i, vec![target.at]);
                }
            }
        }
        if let Some(i) = t.activate(SUPERVISE) {
            let best = ctx
                .monsters(ctx.me)
                .into_iter()
                .filter(|c| c.position.face_up)
                .max_by(|a, b| {
                    let s = |c: &CardView| c.code.map_or(0.0, |x| awake(&ctx, ctx.canonical(x), true));
                    s(a).total_cmp(&s(b))
                });
            if let Some(best) = best {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        // Back from the Graveyard, for this turn's attack.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) {
            if let Some(card) = sleeper(&ctx).filter(|c| hits(&ctx, ctx.view_data(c).attack)) {
                for code in REVIVERS {
                    if let Some(i) = t.activate(*code) {
                        return t.pick_targeting(i, vec![card.at]);
                    }
                }
            }
            if let Some(at) = league(&ctx).filter(|_| ctx.in_hand(DELTA_ATTACKER) || ctx.monsters(ctx.opp).is_empty()) {
                if let Some(i) = t.activate(THE_LEAGUE_OF_UNIFORM_NOMENCLATURE) {
                    return t.pick_targeting(i, vec![at]);
                }
            }
            if ctx.monsters(ctx.me).iter().any(|c| c.level <= 3 && is_normal(&ctx, c)) && !ctx.monsters(ctx.opp).is_empty() && ctx.my_lp() > LEFT + 1000 && !ours_up(&ctx, ATTACK_OF_THE_CORNERED_RAT) {
                if let Some(i) = t.activate(ATTACK_OF_THE_CORNERED_RAT) {
                    return t.pick(i);
                }
            }
        }
        // A second Normal Summon for a card of the Graveyard.
        let spare = ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).is_monster()).count();
        let ready = ctx.hand().iter().any(|c| ctx.view_data(c).is(types::NORMAL) && ctx.view_data(c).tributes() == 0);
        if ctx.obs.summon_used && ready && spare > 0 && ctx.free_monster_zones(ctx.me) > 0 {
            if let Some(i) = t.activate(CRY_HAVOC) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        let summons = choice.kind == ChoiceKind::NormalSummon;
        let others = |except: u32| ctx.hand().iter().any(|c| !ctx.is(c, except) && ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0);
        // A monster on the field is Summoned again for its effect.
        if summons && choice.at().map(|a| a.location) == Some(Location::MonsterZone) {
            let score = awake(ctx, code, false);
            return Some(if score > 0.0 {
                Some(score)
            } else {
                (!others(0)).then_some(800.0)
            });
        }
        match code {
            KINGS_KNIGHT => {
                if ours_up(ctx, QUEENS_KNIGHT) {
                    return Some(summons.then_some(5600.0));
                }
                // He waits for her while another can be put down.
                others(KINGS_KNIGHT).then_some(None)
            }
            QUEENS_KNIGHT => {
                let waits = ctx.in_hand(KINGS_KNIGHT);
                let open = ctx.opp_best_attack() < 1500;
                Some((summons == open).then_some(if waits { 3600.0 } else { 2300.0 }))
            }
            SHINING_ANGEL if !ours_up(ctx, QUEENS_KNIGHT) => Some(summons.then_some(2900.0)),
            GRAND_TIKI_ELDER | MELCHID_THE_FOUR_FACE_BEAST if ctx.in_hand(MASKED_BEAST_DES_GARDIUS) => {
                let second = ctx.monsters(ctx.me).iter().any(|c| c.attack <= 2000);
                Some(summons.then_some(if second { 5000.0 } else { 2400.0 }))
            }
            GEMINI_SCORPION => {
                let friend = ctx.hand().iter().any(|c| !ctx.is(c, GEMINI_SCORPION) && ctx.view_data(c).is(types::GEMINI) && ctx.view_data(c).level <= 4);
                (friend && summons).then_some(Some(4200.0))
            }
            _ => None,
        }
    }

    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        matches!(code, KINGS_KNIGHT if ours_up(ctx, QUEENS_KNIGHT)) || code == GEMINI_SCORPION
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        if code == MASKED_BEAST_DES_GARDIUS {
            // Two bodies for 3300 ATK and, when it falls, the best of theirs.
            let mut bodies: Vec<i32> = ctx.monsters(ctx.me).iter().map(|c| c.attack).collect();
            bodies.sort_unstable();
            let ours = ctx.my_best_attack();
            let fights = ctx.opp_best_attack() >= ours || !ours_up(ctx, SOLIDARITY);
            return Some(fights && bodies.get(1).map_or(true, |b| *b < 2700));
        }
        // Under our own lock a bigger monster only stands there.
        if choice.at().map(|a| a.location) == Some(Location::Extra) && small(ctx) && locked(ctx) && ctx.data(code).level >= 4 {
            return Some(false);
        }
        None
    }

    fn attack_trick(&self, ctx: &Ctx, attacker: &CardView) -> i32 {
        if ours_up(ctx, ATTACK_OF_THE_CORNERED_RAT) && attacker.level <= 3 && is_normal(ctx, attacker) {
            (ctx.my_lp() - LEFT).clamp(0, 1700)
        } else {
            0
        }
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // The Angel falls for the Queen, when the King waits in the hand.
        (ctx.is(attacker, SHINING_ANGEL) && ctx.my_lp() > 3000 && in_deck(ctx, QUEENS_KNIGHT) > 0 && !ours_up(ctx, QUEENS_KNIGHT) && target.position.face_up && target.position.attack && target.attack >= attacker.attack && target.attack < attacker.attack + 1200)
            .then_some(Outcome::Win { trick: true })
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        let by = t.memory.last_activated.map(|c| t.ctx.canonical(c))?;
        let price = payment(&t.ctx, by)? as u64;
        t.choices().filter(|(_, c)| c.description >= price).min_by_key(|(_, c)| c.description).map(|(i, _)| i)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = &t.ctx;
        let code = ctx.canonical(code);
        if code == MASKED_BEAST_DES_GARDIUS {
            return Some(Position::FACE_UP_ATTACK);
        }
        // Behind the lock every small one attacks.
        let data = ctx.data(code);
        (data.is(types::NORMAL) && data.level <= 3 && (locked(ctx) || (ctx.my_turn() && ctx.main1() && hits(ctx, data.attack)))).then_some(Position::FACE_UP_ATTACK)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = &t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let data = ctx.data(code);
        let hint = t.decision.hint;
        let by = t.memory.last_activated.map(|c| ctx.canonical(c));
        let from = member.at.location;
        match by {
            Some(REINFORCEMENT_OF_THE_ARMY) if from == Location::Deck => {
                let have = |c: u32| ctx.in_hand(c) || ours_up(ctx, c);
                return Some(match code {
                    QUEENS_KNIGHT if !have(code) => 6000.0,
                    KINGS_KNIGHT if have(QUEENS_KNIGHT) && !ctx.in_hand(code) => 6500.0,
                    EVOCATOR_CHEVALIER if !have(code) => if ctx.in_hand(SUPERVISE) { 6000.0 } else { 3000.0 },
                    GEMINI_SCORPION if ctx.hand().iter().any(|c| ctx.view_data(c).is(types::GEMINI)) => 4000.0,
                    _ => f64::from(data.attack),
                });
            }
            Some(SHINING_ANGEL) if from == Location::Deck => {
                return Some(match code {
                    QUEENS_KNIGHT if !ours_up(ctx, code) => 5000.0,
                    SHINING_ANGEL => 1600.0,
                    _ => f64::from(data.attack),
                });
            }
            Some(FOOLISH_BURIAL) if from == Location::Deck => {
                return Some(match code {
                    GRAND_TIKI_ELDER if ctx.in_hand(MASKED_BEAST_DES_GARDIUS) => 5000.0,
                    _ if data.is(types::NORMAL) => 1000.0 + f64::from(data.attack),
                    _ => 0.0,
                });
            }
            // The least of the Graveyard pays for Cry Havoc!.
            Some(CRY_HAVOC) if from == Location::Graveyard => return Some(-f64::from(data.attack)),
            Some(DARK_FACTORY_OF_MASS_PRODUCTION) if from == Location::Graveyard => {
                return Some(f64::from(data.attack) + if data.is_tuner() && !ctx.hand().iter().any(|c| ctx.view_data(c).is_tuner()) { 1500.0 } else { 0.0 });
            }
            _ => {}
        }
        if REVIVERS.iter().any(|r| by == Some(*r)) && from == Location::Graveyard {
            return Some(sleeper(ctx).map_or(0.0, |s| if s.at == member.at { 9000.0 } else { f64::from(data.attack) }));
        }
        // The Beast eats the Elder and the weakest beside it.
        if hint == Hint::Release && from == Location::MonsterZone && ctx.in_hand(MASKED_BEAST_DES_GARDIUS) {
            let mask = matches!(code, GRAND_TIKI_ELDER | MELCHID_THE_FOUR_FACE_BEAST);
            return Some(if mask { 3000.0 } else { -f64::from(ctx.card(member.at)?.attack) });
        }
        // Jack comes from the Deck, not from the hand.
        if matches!(hint, Hint::Discard | Hint::Banish | Hint::ToGraveyard) && from == Location::Hand && code == JACKS_KNIGHT {
            return Some(500.0);
        }
        None
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = &t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let his_end = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
        let link = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp);
        let falls = |c: &CardView| link.map_or(false, |l| l.targets.contains(&c.at) || staples::destroys(ctx, l, c.at));
        let attacked = ctx.incoming_attack().and_then(|(a, target)| target.map(|x| (a, x))).filter(|(a, x)| ctx.attack_hurts(a, Some(x)));
        // The Normal Monster of ours that is lost anyway.
        let doomed = |least: u32| {
            ctx.monsters(ctx.me)
                .into_iter()
                .filter(|c| c.position.face_up && is_normal(ctx, c) && c.level <= least)
                .find(|c| falls(c) || attacked.map_or(false, |(_, x)| x.at == c.at))
                .map(|c| c.at)
        };
        Some(match code {
            BIRTHRIGHT => {
                let card = sleeper(ctx)?;
                let attack = ctx.view_data(card).attack;
                let blocks = ctx.incoming_attack().map_or(false, |(a, target)| ctx.attack_hurts(a, target) && attack > a.attack);
                let open = ctx.incoming_attack().map_or(false, |(a, target)| target.is_none() && (attack >= a.attack || ctx.opp_attack_potential() >= ctx.my_lp()));
                if his_end || blocks || open { Response::targeting(66.0, vec![card.at]) } else { Response::no() }
            }
            GRAVITY_BIND => {
                if !small(ctx) {
                    return None;
                }
                let comes = !ctx.my_turn() && ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.position.attack && c.level >= 4);
                let time = ctx.phase().map_or(false, |p| p.is_battle() || matches!(p, Phase::Main1 | Phase::Standby));
                if !locked(ctx) && comes && time { Response::new(89.0) } else { Response::no() }
            }
            ORDER_TO_CHARGE => match doomed(12) {
                Some(at) if ctx.monsters(ctx.opp).iter().any(|c| ctx.threat(c) >= 1200) => Response::targeting(79.0, vec![at]),
                _ => return None,
            },
            ORDER_TO_SMASH => match doomed(2) {
                Some(at) if !ctx.spell_traps(ctx.opp).is_empty() => Response::targeting(60.0, vec![at]),
                _ => Response::no(),
            },
            THE_LEAGUE_OF_UNIFORM_NOMENCLATURE => match league(ctx) {
                Some(at) if his_end || falls(ctx.card(at)?) => Response::targeting(65.0, vec![at]),
                _ => Response::no(),
            },
            ATTACK_OF_THE_CORNERED_RAT | BARK_OF_DARK_RULER => match payment(ctx, code) {
                Some(_) => Response::new(90.0),
                None if code == ATTACK_OF_THE_CORNERED_RAT && !ours_up(ctx, code) && attacked.is_some() && small(ctx) => Response::new(50.0),
                None => Response::no(),
            },
            _ => return None,
        })
    }
}
