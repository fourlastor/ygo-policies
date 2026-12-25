//! The `crystal-beasts` theme: the hand-made Crystal pilot, and above it what
//! it does not know of this theme's list.
//!
//! Cobalt Eagle never returns a beast to the Deck (the pilot of any deck has
//! him send himself back, turn after turn, before the attack). Ruby Carbuncle
//! belongs in the back row, where Crystal Promise brings everybody out with
//! her: Pegasus places her first, and from the hand she is only ever Set. She
//! stays there while Crystal Abundance waits for its four beasts. With Crystal
//! Pair down a beast that falls in battle goes to the Graveyard for it, and
//! Counter Gem fills the back row for the Spell that spends it.
use ygo_policies::agent::{Response, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::crystal::Crystal;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{Choice, ChoiceKind, Hint, Location, Member};
use ygo_policies::Strategy;

const COBALT_EAGLE: u32 = 21698716;
const COUNTER_GEM: u32 = 11136371;
const CRYSTAL_ABUNDANCE: u32 = 72881007;
const CRYSTAL_PAIR: u32 = 47121070;
const CRYSTAL_PROMISE: u32 = 8275702;
const RAINBOW_RUINS: u32 = 34487429;
const RUBY_CARBUNCLE: u32 = 32710364;
/// "Select a card to place on the field."
const TO_FIELD: u64 = 527;
const CRYSTAL_BEAST: u16 = 0x1034;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Crystal>::default()]))
}

fn is_beast(ctx: &Ctx, code: u32) -> bool {
    let d = ctx.data(code);
    d.is_monster() && d.in_set(CRYSTAL_BEAST)
}

fn stored(ctx: &Ctx, code: u32) -> bool {
    ctx.spell_traps(ctx.me).into_iter().any(|c| c.position.face_up && ctx.is(c, code))
}

/// How many beasts lie in the back row.
fn row(ctx: &Ctx) -> usize {
    ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up && c.code.map_or(false, |k| is_beast(ctx, k))).count()
}

fn their_cards(ctx: &Ctx) -> usize {
    ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len()
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        choice.kind == ChoiceKind::Activate && choice.code().map(|c| t.ctx.canonical(c)) == Some(COBALT_EAGLE)
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let fallen = ctx.graveyard(ctx.me).into_iter().filter(|c| c.code.map_or(false, |k| is_beast(&ctx, k))).count();
        let ruby = stored(&ctx, RUBY_CARBUNCLE) || ctx.graveyard(ctx.me).into_iter().any(|c| ctx.is(c, RUBY_CARBUNCLE));
        let spends = (ctx.in_hand(CRYSTAL_ABUNDANCE) && their_cards(&ctx) >= 2) || (ctx.in_hand(CRYSTAL_PROMISE) && ruby);
        if ctx.main1() && spends && row(&ctx) < 4 && row(&ctx) + fallen >= 4 {
            if let Some(i) = t.activate(COUNTER_GEM) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        if t.ctx.canonical(choice.code()?) != RUBY_CARBUNCLE {
            return None;
        }
        Some((choice.kind == ChoiceKind::SetMonster).then_some(900.0))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        match ctx.canonical(t.choice(index).code()?) {
            CRYSTAL_PAIR => Some(Response::new(80.0)),
            // Its time is our own Main Phase.
            COUNTER_GEM => Some(Response::no()),
            _ => None,
        }
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me || ctx.canonical(member.code?) != RUBY_CARBUNCLE {
            return None;
        }
        match t.decision.hint {
            Hint::Other(TO_FIELD) if !stored(&ctx, RUBY_CARBUNCLE) => Some(if member.at.location == Location::Hand { 5000.0 } else { 4500.0 }),
            // The four that stay pay for Crystal Abundance.
            Hint::SpecialSummon if row(&ctx) >= 5 && ctx.in_hand(CRYSTAL_ABUNDANCE) && their_cards(&ctx) >= 2 => Some(0.0),
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        if !is_beast(&ctx, t.decision.subject?) {
            return None;
        }
        let pair = ctx.spell_traps(ctx.me).into_iter().any(|c| !c.position.face_up && ctx.is(c, CRYSTAL_PAIR));
        if pair && ctx.phase().map_or(false, |p| p.is_battle()) && !ctx.my_turn() {
            return Some(false);
        }
        // A full back row lets no Spell be activated.
        let taken = ctx.spell_traps(ctx.me).iter().filter(|c| c.at.sequence < 5).count();
        (taken >= 4 && !ctx.face_up_on_field(ctx.me, RAINBOW_RUINS)).then_some(false)
    }
}
