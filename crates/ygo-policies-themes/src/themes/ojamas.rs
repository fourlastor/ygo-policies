//! The `ojamas` theme: the hand-made Ojama pilot, and above it what it does
//! not know of this theme's list.
//!
//! The Ojamas are ammunition. Ojamagic is the first card thrown to every cost
//! (it fetches three more), the Ojamas are the next, and Snipe Hunter shoots
//! them, where the shared rules let him, at what blocks the way first.
//! Summoner Monk throws Ojamagic and brings him. The tokens of Ojama Trio are
//! a wall for the other side: they come only beside Level Limit - Area A, which
//! turns them to 0 ATK for our attack, Ground Collapse or Ojama King.
use ygo_policies::agent::{Response, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::ojama::Ojama;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member};
use ygo_policies::Strategy;

const BERSERK_GORILLA: u32 = 39168895;
const LEVEL_LIMIT_AREA_A: u32 = 54976796;
const GROUND_COLLAPSE: u32 = 90502999;
const LIGHTNING_VORTEX: u32 = 69162969;
const OJAMA_BLACK: u32 = 79335209;
const OJAMA_GREEN: u32 = 12482652;
const OJAMA_KING: u32 = 90140980;
const OJAMA_TRIO: u32 = 29843091;
const OJAMA_YELLOW: u32 = 42941100;
const OJAMAGIC: u32 = 24643836;
const OJAMUSCLE: u32 = 98259197;
const POLYMERIZATION: u32 = 24094653;
const SNIPE_HUNTER: u32 = 84290642;
const SUMMONER_MONK: u32 = 423585;

const TRIO: [u32; 3] = [OJAMA_GREEN, OJAMA_YELLOW, OJAMA_BLACK];

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Ojama>::default()]))
}

/// The cards of the hand that are worth more thrown than held.
fn ammunition(ctx: &Ctx) -> usize {
    ctx.hand_codes().into_iter().map(|c| ctx.canonical(c)).filter(|c| *c == OJAMAGIC || *c == OJAMUSCLE || TRIO.contains(c)).count()
}

/// Whether tokens on their field serve us: turned to Attack Position by Area
/// A, or beside zones that are closed already.
fn tokens_pay(ctx: &Ctx) -> bool {
    let down = |code| ctx.spell_traps(ctx.me).into_iter().any(|c| ctx.is(c, code));
    ctx.in_hand(LEVEL_LIMIT_AREA_A) || down(LEVEL_LIMIT_AREA_A) || down(GROUND_COLLAPSE) || ctx.face_up_on_field(ctx.me, OJAMA_KING)
}

/// What Snipe Hunter shoots at: what our best attacker cannot beat, then the
/// strongest of the rest and the Set cards before the attack.
fn mark<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    let ours = ctx.my_best_attack();
    let monsters = ctx.monsters(ctx.opp).into_iter().filter(|c| !c.position.face_up || ctx.view_data(c).attack > 0 || ctx.view_data(c).defense > 1000);
    let scored = monsters
        .map(|c| (if c.position.face_up && ctx.battle_stat(c) >= ours { 4000 } else { 1000 } + ctx.threat(c), c))
        .chain(ctx.spell_traps(ctx.opp).into_iter().map(|c| (if c.position.face_up { ctx.threat(c) } else { 2500 }, c)));
    scored.filter(|(worth, c)| *worth >= 1000 && ctx.reaches(c, SNIPE_HUNTER, true, true)).max_by_key(|(worth, _)| *worth).map(|(_, c)| c)
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        match (choice.kind, choice.code().map(|c| ctx.canonical(c))) {
            // He is destroyed as soon as he lies in Defense Position.
            (ChoiceKind::ChangePosition, Some(BERSERK_GORILLA)) => choice.at().and_then(|at| ctx.card(at)).map_or(false, |c| c.position.face_up),
            // Not for tokens, nor for one that our attackers beat.
            (ChoiceKind::Activate, Some(LIGHTNING_VORTEX)) => {
                let theirs: Vec<i32> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).attack > 0).map(|c| ctx.battle_stat(c)).collect();
                theirs.len() < 2 && theirs.iter().all(|s| *s < 1900.max(ctx.my_best_attack()))
            }
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if ammunition(&ctx) > 0 {
            if let Some(target) = mark(&ctx) {
                if let Some(i) = t.activate_from(SNIPE_HUNTER, Location::MonsterZone) {
                    return t.pick_targeting(i, vec![target.at]);
                }
            }
        }
        let small = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && !c.position.attack && ctx.view_data(c).level <= 3 && c.attack < 1000).count();
        let attackers = ctx.monsters(ctx.me).into_iter().filter(|c| c.attack >= 1500 && ctx.can_attack(c)).count();
        if ctx.main1() && small > 1 && attackers > 0 && t.has(ChoiceKind::EnterBattle) {
            if let Some(i) = t.activate(LEVEL_LIMIT_AREA_A) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        if choice.kind != ChoiceKind::NormalSummon || mark(&ctx).is_none() {
            return None;
        }
        match ctx.canonical(choice.code()?) {
            SUMMONER_MONK if ctx.in_hand(OJAMAGIC) && ctx.left(SNIPE_HUNTER) > 0 => Some(Some(2600.0)),
            SNIPE_HUNTER if ammunition(&ctx) >= 2 || ctx.in_hand(OJAMAGIC) => Some(Some(2500.0)),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let code = t.ctx.canonical(t.choice(index).code()?);
        (code == OJAMA_TRIO && !tokens_pay(&t.ctx)).then(Response::no)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        (t.ctx.canonical(code) == OJAMA_TRIO && !tokens_pay(&t.ctx)).then_some(false)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        match (member.at.location, t.decision.hint) {
            (Location::Hand, hint) if hint.is_cost() || matches!(hint, Hint::Discard | Hint::ToGraveyard) => {
                let fusion = ctx.in_hand(POLYMERIZATION) && TRIO.iter().all(|k| ctx.in_hand(*k));
                Some(match code {
                    OJAMAGIC if TRIO.iter().any(|k| ctx.left(*k) > 0) => 10000.0,
                    OJAMUSCLE if !ctx.face_up_on_field(ctx.me, OJAMA_KING) => 9500.0,
                    _ if TRIO.contains(&code) && !fusion => 9000.0,
                    OJAMAGIC => 8800.0,
                    OJAMA_TRIO if !tokens_pay(&ctx) => 8500.0,
                    POLYMERIZATION if !fusion => 8000.0,
                    _ => return None,
                })
            }
            (Location::Deck, Hint::SpecialSummon) if source == Some(SUMMONER_MONK) && code == SNIPE_HUNTER => {
                let fetched = ctx.graveyard(ctx.me).last().map_or(false, |c| ctx.is(c, OJAMAGIC));
                ((fetched || ammunition(&ctx) > 0) && mark(&ctx).is_some()).then_some(9000.0)
            }
            _ => None,
        }
    }
}
