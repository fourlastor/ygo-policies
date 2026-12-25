//! The `ice-barriers` theme: what the hand-made pilot of the archetype does not know.
//!
//! Strategist comes first with a large monster to throw away, Dance Princess when the hand can show as many of her kind as
//! they have Set cards. Gungnir takes a second card for a second card of the hand, and none of them is thrown away for
//! Geomancer.
use ygo_policies::agent::{Strategy, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::ice_barrier::IceBarrier;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member};

const STRATEGIST: u32 = 50032342;
const PRINCESS: u32 = 59546528;
const GEOMANCER: u32 = 56704140;
const GUNGNIR: u32 = 65749035;
const DEWDARK: u32 = 90311614;
const SAMURAI: u32 = 64926005;
const ICE_BARRIER: u16 = 0x2f;


#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<IceBarrier>::default()]))
}

fn ours<'a>(ctx: &Ctx<'a>, card: &CardView) -> bool {
    ctx.view_data(card).in_set(ICE_BARRIER)
}

/// The cards of theirs worth a card of our hand each.
fn worthy(ctx: &Ctx) -> usize {
    ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, GUNGNIR, true, true) && ctx.threat(c) >= 1200).count()
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        // A card of the hand for one Attribute that cannot attack her: the card is worth more, to Gungnir first.
        choice.kind == ChoiceKind::Activate && choice.code().is_some_and(|k| t.ctx.canonical(k) == GEOMANCER)
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        if choice.kind != ChoiceKind::NormalSummon {
            return None;
        }
        let threat = ctx.opp_best_attack();
        let beside = ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && ours(&ctx, c));
        match code {
            // He changes an Ice Barrier of the hand for a card: without one that can be spared he is 1600 ATK.
            STRATEGIST => {
                let hand: Vec<&CardView> = ctx.hand().into_iter().filter(|c| !ctx.is(c, STRATEGIST) && ours(&ctx, c)).collect();
                let heavy = hand.iter().any(|c| ctx.view_data(c).tributes() > 0);
                let better = threat > 1600 && threat < 1800 && hand.iter().any(|c| ctx.is(c, PRINCESS) || ctx.is(c, SAMURAI));
                Some(Some(if heavy { 2700.0 } else if better { 1500.0 } else if hand.len() >= 2 { 2300.0 } else if hand.len() == 1 { 1750.0 } else { 1600.0 }))
            }
            PRINCESS => {
                let sets = ctx.set_backrow(ctx.opp).len();
                let shown = ctx.hand().into_iter().filter(|c| ours(&ctx, c)).count().saturating_sub(1);
                let clears = if beside { sets.min(shown) } else { 0 };
                (threat <= 1700 || clears > 0).then_some(Some(1900.0 + 500.0 * clears as f64))
            }
            // Alone he attacks them directly.
            DEWDARK if ctx.monsters(ctx.me).is_empty() && !ctx.monsters(ctx.opp).is_empty() && ctx.opp_lp() <= 1200 => Some(Some(9000.0)),
            _ => None,
        }
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        // Gungnir's second card of the hand, for a second card of theirs.
        t.memory.last_activated.is_some_and(|c| t.ctx.canonical(c) == GUNGNIR) && t.decision.hint == Hint::Discard && worthy(&t.ctx) >= 2 && t.ctx.my_turn()
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let paid = t.memory.last_activated.is_some_and(|c| ctx.canonical(c) == GUNGNIR) && matches!(t.decision.hint, Hint::Discard | Hint::ToGraveyard);
        if !paid || member.at.location != Location::Hand {
            return None;
        }
        let data = ctx.data(member.code?);
        Some(if data.is_monster() { 3000.0 + 500.0 * data.tributes() as f64 - data.attack.max(0) as f64 / 10.0 } else { 1000.0 })
    }
}
