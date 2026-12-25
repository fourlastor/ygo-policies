//! Cards that many themes share and the pilot of any deck does not know. One
//! file a kind of card, each a strategy that answers for those cards alone.

use ygo_policies::layers::Layer;

pub mod equips;
pub mod monsters;
pub mod planner;
pub mod spells;
pub mod traps;

pub fn layers() -> [Box<dyn Layer>; 4] {
    [Box::new(equips::Equips), Box::new(spells::Spells), Box::new(traps::Traps), Box::new(monsters::Monsters)]
}
