//! The `exodia` theme: what the hand-made pilot of the archetype does not know.
use ygo_policies::decks::exodia::Exodia;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::Strategy;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Exodia>::default()]))
}

impl Strategy for Pilot {}
