//! Copies of a card: those we have seen, and those that may be left.
use ygo_policies::ctx::Ctx;
use ygo_policies::model::Location;

/// Copies of a card of ours that are no longer in the Deck, as far as we see.
pub fn seen(ctx: &Ctx, code: u32) -> usize {
    [Location::Hand, Location::MonsterZone, Location::SpellTrapZone, Location::Graveyard, Location::Banished].iter().map(|at| ctx.count_in(ctx.me, *at, code)).sum()
}

/// Copies of a card of ours in one place.
pub fn count(ctx: &Ctx, location: Location, code: u32) -> usize {
    ctx.count_in(ctx.me, location, code)
}

/// Copies of a card that may still lie in our Deck, of the `most` a list
/// plays: what lies there is not ours to see.
pub fn left(ctx: &Ctx, code: u32, most: usize) -> usize {
    let seen: usize = [Location::Hand, Location::MonsterZone, Location::SpellTrapZone, Location::Graveyard, Location::Banished].into_iter().map(|l| count(ctx, l, code)).sum();
    most.saturating_sub(seen)
}

/// Any of these cards of ours has been seen in this duel.
pub fn met(ctx: &Ctx, any: &[u32]) -> bool {
    [Location::Hand, Location::MonsterZone, Location::SpellTrapZone, Location::Graveyard, Location::Banished].into_iter().any(|l| any.iter().any(|c| count(ctx, l, *c) > 0))
}

/// Does our list play this card?
pub fn plays(ctx: &Ctx, code: u32) -> bool {
    ctx.list.iter().any(|c| ctx.canonical(*c) == code)
}
