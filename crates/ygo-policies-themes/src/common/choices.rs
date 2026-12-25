//! What a question is about, and what a choice plays.
use ygo_policies::agent::Turn;
use ygo_policies::model::{Choice, ChoiceKind, Location};

/// The card a choice plays, an alternate printing read as the card.
pub fn card_of(t: &Turn, c: &Choice) -> Option<u32> {
    c.code().map(|code| t.ctx.canonical(code))
}

/// The card whose effect asks.
pub fn asker(t: &Turn) -> Option<u32> {
    t.memory.last_activated.map(|code| t.ctx.canonical(code))
}

/// Where a choice's card lies.
pub fn place(c: &Choice) -> Option<Location> {
    c.at().map(|at| at.location)
}

/// This turn's Normal Summon is offered for this card.
pub fn can_summon(t: &Turn, code: u32) -> bool {
    t.choices().any(|(i, c)| c.kind == ChoiceKind::NormalSummon && card_of(t, c) == Some(code) && place(c) == Some(Location::Hand) && t.fresh(i))
}
