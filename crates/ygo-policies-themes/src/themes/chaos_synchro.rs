//! The `chaos-synchro` theme: small DARK and LIGHT monsters, and out of them
//! one big Synchro Monster on the second or third turn, helped along in the
//! battle.
//!
//! [`chaos`] plays it, and stands under the pilots of two other themes too.
use ygo_policies::layers::Layer;
use crate::common::chaos;

pub fn pilot() -> Box<dyn Layer> {
    Box::<chaos::Pilot>::default()
}
