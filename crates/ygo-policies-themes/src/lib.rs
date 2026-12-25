//! Pilots of deck themes. One strategy plays every list ("variant") of its
//! theme, so it speaks of the theme's cards and never of a list.
//!
//! A theme's strategy writes only what it knows better than what stands
//! below it: first the cards that many themes share ([`shared`]), then the
//! pilot that takes any deck ([`Generic`]), which here also knows what each
//! card's effects are ([`described`]). They are asked in that order
//! ([`Layers`]), and a hook that is not written costs nothing.
//!
//! What the strategies of several themes use lies in `common`: a theme takes
//! nothing from another theme.

use std::sync::{Arc, OnceLock};

use ygo_policies::cards::{CardData, CardDatabase, EffectDescriptor, EffectProfiles};
use ygo_policies::generic::Generic;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::{registry, Policy};

mod common;
pub mod shared;
mod table;
pub use table::THEMES;

/// A list of a theme and the pilot that plays it.
pub struct Entry {
    pub id: &'static str,
    /// The name of its file in `themes/`.
    pub deck: &'static str,
    /// That file: a player knows what their Deck was made of.
    pub list: &'static str,
    pub pilot: fn() -> Box<dyn Layer>,
}

/// The pilot of a theme's list, or of a deck of the registry's.
pub fn create_seeded(id: &str, db: Arc<dyn CardDatabase>, seed: u64) -> Option<Box<dyn Policy>> {
    let Some(entry) = THEMES.iter().copied().flatten().find(|entry| entry.id == id) else {
        return registry::create_seeded(id, db, seed);
    };
    let mut layers = vec![(entry.pilot)()];
    layers.extend(shared::layers());
    layers.push(Box::new(Generic));
    Some(registry::layered(Layers(layers), described(db), seed, &main_deck(entry.list)))
}

/// The passcodes of a list's Main Deck, one for each card.
fn main_deck(list: &str) -> Vec<u32> {
    let main = list.lines().skip_while(|line| *line != "#main").skip(1).take_while(|line| !line.starts_with('#'));
    main.filter_map(|line| line.trim().parse().ok()).collect()
}

/// The host's cards, with the effects each card's script registers
/// (`data/wc2011-effect-profiles.txt`) where the host does not give them.
struct Described(Arc<dyn CardDatabase>);

fn described(db: Arc<dyn CardDatabase>) -> Arc<dyn CardDatabase> {
    Arc::new(Described(db))
}

impl CardDatabase for Described {
    fn card(&self, code: u32) -> Option<&CardData> {
        self.0.card(code)
    }
    fn effects(&self, code: u32) -> &[EffectDescriptor] {
        let given = self.0.effects(code);
        if given.is_empty() {
            stored().get(&code).map_or(given, Vec::as_slice)
        } else {
            given
        }
    }
    fn all(&self) -> Box<dyn Iterator<Item = &CardData> + '_> {
        self.0.all()
    }
}

/// One line an effect: code category type range event description flags
/// has_cost card_target, bit sets in hex; a card with no effect has its code
/// alone.
fn stored() -> &'static EffectProfiles {
    static READ: OnceLock<EffectProfiles> = OnceLock::new();
    READ.get_or_init(|| {
        let mut read = EffectProfiles::new();
        for line in include_str!("../../../data/wc2011-effect-profiles.txt").lines().filter(|line| !line.starts_with('#')) {
            let field: Vec<&str> = line.split_whitespace().collect();
            let bits = |i: usize| u64::from_str_radix(field[i].trim_start_matches("0x"), 16).unwrap_or(0);
            let Some(Ok(code)) = field.first().map(|code| code.parse::<u32>()) else { continue };
            let effects = read.entry(code).or_default();
            if field.len() == 9 {
                effects.push(EffectDescriptor {
                    category: bits(1),
                    effect_type: bits(2) as u16,
                    range: bits(3) as u16,
                    event: field[4].parse().unwrap_or(0),
                    description: field[5].parse().unwrap_or(0),
                    flags: bits(6),
                    has_cost: field[7] == "1",
                    card_target: field[8] == "1",
                });
            }
        }
        read
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::path::Path;

    use super::*;
    use ygo_policies::cards::MemoryCards;
    use ygo_policies::model::*;

    fn lists() -> impl Iterator<Item = &'static Entry> {
        THEMES.iter().copied().flatten()
    }

    #[test]
    fn every_list_has_its_file_and_a_name_of_its_own() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes");
        let mut seen: HashSet<&str> = registry::POLICIES.iter().map(|entry| entry.id).collect();
        for entry in lists() {
            assert!(seen.insert(entry.id), "{} twice", entry.id);
            assert!(folder.join(format!("{}.ydk", entry.deck)).is_file(), "no list for {}", entry.id);
        }
        let files = std::fs::read_dir(folder).unwrap().filter(|file| file.as_ref().unwrap().path().extension().map_or(false, |end| end == "ydk"));
        assert_eq!(files.count(), lists().count(), "a list of `themes/` without a pilot");
    }

    #[test]
    fn every_pilot_answers_within_range() {
        let observation = Observation {
            me: 0,
            turn: 1,
            turn_player: Some(0),
            phase: Some(Phase::Main1),
            life_points: [8000, 8000],
            cards: Vec::new(),
            pile_sizes: Vec::new(),
            chain: Vec::new(),
            battle_attacker: None,
            battle_target: None,
            event_cards: Vec::new(),
            summon_used: false,
            chain_known: true,
            can_attack_known: true,
            coin_toss: None,
        };
        let choice = |kind| Choice { kind, card: None, members: Vec::new(), description: 0, place: None };
        let decision = Decision {
            kind: DecisionKind::Idle,
            hint: Hint::None,
            minimum: 0,
            maximum: 0,
            selected: Vec::new(),
            subject: None,
            choices: vec![choice(ChoiceKind::EnterBattle), choice(ChoiceKind::EndTurn)],
        };
        let db: Arc<dyn CardDatabase> = Arc::new(MemoryCards::default());
        for entry in lists() {
            let index = create_seeded(entry.id, db.clone(), 0).unwrap().choose(&observation, &decision);
            // Nothing to attack with: the turn ends.
            assert_eq!(decision.choices.get(index).map(|c| c.kind), Some(ChoiceKind::EndTurn), "{}", entry.id);
        }
    }

    #[test]
    fn a_host_that_gives_no_effects_has_the_stored_ones() {
        let db = described(Arc::new(MemoryCards::default()));
        // Monster Reborn: one effect, a card in a Graveyard its target.
        let effects = db.effects(83764718);
        assert_eq!(effects.len(), 1);
        assert!(effects[0].card_target && !effects[0].has_cost);
        assert!(db.effects(1).is_empty());
    }
}
