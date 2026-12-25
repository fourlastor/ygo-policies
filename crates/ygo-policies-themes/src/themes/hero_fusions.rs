//! HERO Fusions: Level 4 HEROes that attack, die, and are banished from the
//! Graveyard for a Fusion.
//!
//! [`heroes`] plays them, as it plays the HEROes around Neos; the hand-made
//! pilot of the archetype answers what it does not.
use ygo_policies::decks::heroes::Heroes;
use ygo_policies::layers::{Layer, Layers};
use crate::common::heroes;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<heroes::Pilot>::default(), Box::<Heroes>::default()]))
}
