//! A look ahead through our own turn, for decks whose cards count by the
//! Synchro Monster they make together. Before a card is spent, [`Planner`]
//! tries the Normal Summon, what comes by itself or is called, and every
//! Synchro Summon the Levels and materials allow; it weighs where each line
//! ends, plays the first step of the best one and looks again after it.
//!
//! To give a deck a plan, let `pilot()` return `planner::planned(Mine, Pilot)`:
//! ```ignore
//! #[derive(Clone)]
//! struct Mine;
//! const CARDS: &[Card] = &[Card::new(VICE, By::Hand).when(alone)]; // comes for nothing
//! impl Deck for Mine {
//!     fn cards(&self) -> &'static [Card] { CARDS }
//! }
//! ```
//! An empty `impl Deck` plays Tuners, non-Tuners and the cards of [`COMMON`]. A
//! row says what one card does, [`Deck::steps`] what no row can. `stands`,
//! `held` and `buried` give a card's worth on the field, in the hand and in the
//! Graveyard (a card is some 550), `first` what comes before any line. The
//! theme's own `main_phase` is asked only when there is no line.
use std::cell::RefCell;
use std::collections::HashSet;

use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types, CardData};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Position};

// ---- what a card does ------------------------------------------------------

/// How a step is played, or when a row holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum By {
    /// The Normal Summon. Every monster has it; a row says whom it brings.
    Summon,
    /// It comes from the hand by itself.
    Hand,
    /// Its effect in the Graveyard; it comes itself unless [`Cost::Itself`].
    Grave,
    /// Its effect on the field, once a turn.
    Field,
    /// A Spell of the hand, or one that lies Set.
    Spell,
    /// It comes from the hand behind a monster out of our Graveyard.
    Follow,
    /// Not played: it went to the Graveyard, from wherever.
    Fall,
    /// Not played: it went to the Graveyard from the field.
    Lost,
    /// Not played: a Synchro Monster was made of it (`State::made`, the last).
    Material,
    Flip,
    Synchro,
}

pub type Fits = fn(&CardData) -> bool;
pub type When = fn(&World, &State) -> bool;

#[derive(Clone, Copy)]
pub enum Cost {
    Nothing,
    /// A card of the hand goes to the Graveyard.
    Discard(Fits),
    /// A card of the hand goes back on the Deck.
    Return(Fits),
    /// A monster of ours.
    Tribute(Fits),
    Life(i32),
    /// Banished out of the Graveyard, it does not come.
    Itself,
}

#[derive(Clone, Copy)]
pub enum Gain {
    Nothing,
    /// A monster to our field, from the hand, the Graveyard, the Extra Deck or
    /// the Deck (which means: or the hand).
    Calls(Location, Fits),
    /// A card of the Deck to the hand.
    Fetches(Fits),
    /// A card of the Deck to the Graveyard.
    Buries(Fits),
    /// Passcode, Level, ATK and number.
    Tokens(u32, u32, i32, usize),
    Draws(u32),
    /// Anything else, in points (a card is about 550).
    Worth(i32),
    /// More ATK for the Synchro Monster made of it.
    Strength(i32),
}

/// What one card does in a turn.
#[derive(Clone, Copy)]
pub struct Card {
    pub code: u32,
    pub by: By,
    when: When,
    cost: Cost,
    gain: Gain,
    planned: bool,
    rests: bool,
    evening: bool,
    exile: bool,
}

impl Card {
    pub const fn new(code: u32, by: By) -> Self {
        Card { code, by, when: |_, _| true, cost: Cost::Nothing, gain: Gain::Nothing, planned: false, rests: false, evening: false, exile: false }
    }
    pub const fn when(self, when: When) -> Self {
        Card { when, ..self }
    }
    pub const fn costs(self, cost: Cost) -> Self {
        Card { cost, ..self }
    }
    pub const fn gives(self, gain: Gain) -> Self {
        Card { gain, ..self }
    }
    /// Only a line plays it: no rule below sees it otherwise.
    pub const fn planned(self) -> Self {
        Card { planned: true, ..self }
    }
    /// Whom it calls does not attack this turn.
    pub const fn rests(self) -> Self {
        Card { rests: true, ..self }
    }
    /// Whom it calls is gone at the end of the turn.
    pub const fn till_evening(self) -> Self {
        Card { evening: true, ..self }
    }
    /// It is banished when it leaves the field.
    pub const fn exiled(self) -> Self {
        Card { exile: true, ..self }
    }
}

/// Only the other player has a monster.
pub fn alone(w: &World, s: &State) -> bool {
    s.zones == 5 && s.gone < w.foes.len()
}

/// We have no monster.
pub fn bare(_: &World, s: &State) -> bool {
    s.zones == 5
}

fn any(_: &CardData) -> bool {
    true
}

fn monster(d: &CardData) -> bool {
    d.is_monster()
}

const JUNK_SYNCHRON: u32 = 63977008;
const CAPTAIN: u32 = 2460565;
const TRIDENT_WARRIOR: u32 = 20474741;
const DEBRIS_DRAGON: u32 = 14943837;
const DARK_BUG: u32 = 44341034;
const BLACK_SALVO: u32 = 88671720;
const DEEP_SEA_DIVA: u32 = 78868119;
const CYBER_DRAGON: u32 = 70095154;
const VICE_DRAGON: u32 = 54343893;
const ORACLE_OF_THE_SUN: u32 = 42280216;
const TRICKY: u32 = 14778250;
const JUNK_FORWARD: u32 = 56410040;
const TURRET_WARRIOR: u32 = 88559132;
const QUICKDRAW: u32 = 20932152;
const CREATION_RESONATOR: u32 = 5780210;
const PLAGUESPREADER: u32 = 33420078;
const QUILLBOLT: u32 = 23571046;
const GLOW_UP_BULB: u32 = 67441435;
const MEZUKI: u32 = 92826944;
const ONE_FOR_ONE: u32 = 2295440;
const FOOLISH_BURIAL: u32 = 81439173;
const MONSTER_REBORN: u32 = 83764718;
const INSTANT_FUSION: u32 = 1845204;
const EMERGENCY_TELEPORT: u32 = 67723438;
const BOOK_OF_LIFE: u32 = 2204140;
const REINFORCEMENT: u32 = 32807846;
const DOPPELWARRIOR: u32 = 53855409;
const DOPPEL_TOKEN: u32 = 53855410;
const TUNINGWARE: u32 = 92676637;
const FLARE_RESONATOR: u32 = 13708425;
const HYPER_SYNCHRON: u32 = 40348946;
const ARCANE_APPRENTICE: u32 = 40048324;
const DANDYLION: u32 = 15341821;
const FLUFF_TOKEN: u32 = 15341822;
const SANGAN: u32 = 26202165;
const FLEUR_SYNCHRON: u32 = 19642774;
const NITRO_SYNCHRON: u32 = 96182448;
const BRI_SYNCHRON: u32 = 52840598;
const LEVEL_EATER: u32 = 57421866;

/// The steps of cards that many decks play. A deck's own row for a card takes
/// the place of all of these for it.
pub const COMMON: &[Card] = &[
    Card::new(JUNK_SYNCHRON, By::Summon).gives(Gain::Calls(Location::Graveyard, |d| d.level <= 2)).rests(),
    Card::new(CAPTAIN, By::Summon).gives(Gain::Calls(Location::Hand, |d| d.level <= 4)),
    Card::new(TRIDENT_WARRIOR, By::Summon).gives(Gain::Calls(Location::Hand, |d| d.level == 3)),
    Card::new(DEBRIS_DRAGON, By::Summon).gives(Gain::Calls(Location::Graveyard, |d| d.attack <= 500)),
    Card::new(DARK_BUG, By::Summon).gives(Gain::Calls(Location::Graveyard, |d| d.is_tuner() && d.level == 3)),
    Card::new(BLACK_SALVO, By::Summon).gives(Gain::Calls(Location::Graveyard, |d| d.level == 4 && d.race & races::MACHINE != 0 && d.attribute & attributes::DARK != 0)).rests(),
    Card::new(DEEP_SEA_DIVA, By::Summon).gives(Gain::Calls(Location::Deck, |d| d.level <= 3 && d.race & races::SEA_SERPENT != 0)),
    Card::new(CYBER_DRAGON, By::Hand).when(alone),
    Card::new(VICE_DRAGON, By::Hand).when(alone),
    Card::new(ORACLE_OF_THE_SUN, By::Hand).when(alone),
    Card::new(JUNK_FORWARD, By::Hand).when(bare),
    Card::new(TRICKY, By::Hand).costs(Cost::Discard(any)),
    Card::new(TURRET_WARRIOR, By::Hand).costs(Cost::Tribute(|d| d.race & races::WARRIOR != 0)),
    Card::new(QUICKDRAW, By::Hand).costs(Cost::Discard(monster)).planned(),
    Card::new(CREATION_RESONATOR, By::Hand).when(|w, s| s.field.iter().any(|b| b.level >= 8 && w.ctx.data(b.code).is(types::SYNCHRO))),
    Card::new(PLAGUESPREADER, By::Grave).costs(Cost::Return(any)).exiled(),
    Card::new(QUILLBOLT, By::Grave).when(|_, s| s.field.iter().any(|b| b.tuner)).exiled(),
    Card::new(GLOW_UP_BULB, By::Grave).planned(),
    Card::new(MEZUKI, By::Grave).costs(Cost::Itself).gives(Gain::Calls(Location::Graveyard, |d| d.race & races::ZOMBIE != 0)),
    Card::new(ONE_FOR_ONE, By::Spell).costs(Cost::Discard(monster)).gives(Gain::Calls(Location::Deck, |d| d.level == 1)).planned(),
    Card::new(FOOLISH_BURIAL, By::Spell).gives(Gain::Buries(monster)),
    Card::new(MONSTER_REBORN, By::Spell).gives(Gain::Calls(Location::Graveyard, monster)),
    Card::new(BOOK_OF_LIFE, By::Spell).when(|w, _| !w.ctx.graveyard(w.ctx.opp).is_empty()).gives(Gain::Calls(Location::Graveyard, |d| d.race & races::ZOMBIE != 0)),
    Card::new(INSTANT_FUSION, By::Spell).costs(Cost::Life(1000)).gives(Gain::Calls(Location::Extra, |d| d.is(types::FUSION) && d.level <= 5)).rests().till_evening().planned(),
    Card::new(EMERGENCY_TELEPORT, By::Spell).gives(Gain::Calls(Location::Deck, |d| d.level <= 3 && d.race & races::PSYCHIC != 0)).till_evening(),
    Card::new(REINFORCEMENT, By::Spell).gives(Gain::Fetches(|d| d.level <= 4 && d.race & races::WARRIOR != 0)),
    Card::new(DOPPELWARRIOR, By::Follow),
    Card::new(DOPPELWARRIOR, By::Material).gives(Gain::Tokens(DOPPEL_TOKEN, 1, 400, 2)),
    Card::new(DANDYLION, By::Fall).gives(Gain::Tokens(FLUFF_TOKEN, 1, 0, 2)).rests(),
    Card::new(SANGAN, By::Lost).gives(Gain::Fetches(any)),
    Card::new(TUNINGWARE, By::Material).gives(Gain::Draws(1)),
    Card::new(FLARE_RESONATOR, By::Material).gives(Gain::Strength(300)),
    Card::new(ARCANE_APPRENTICE, By::Material).gives(Gain::Worth(500)),
    Card::new(FLEUR_SYNCHRON, By::Material).gives(Gain::Calls(Location::Hand, |d| d.level <= 2)),
    Card::new(NITRO_SYNCHRON, By::Material).when(|_, s| s.made.last() == Some(&NITRO_WARRIOR)).gives(Gain::Worth(700)),
];

// ---- what a Synchro Monster is made of -------------------------------------

/// What a Synchro Monster asks of a material.
#[derive(Clone, Copy)]
enum Is {
    Any,
    Card(u32),
    Set(u16),
    Race(u32),
    Attribute(u32),
    Level(u32),
    Kind(u32),
}

impl Is {
    fn fits(self, d: &CardData) -> bool {
        match self {
            Is::Any => true,
            Is::Card(code) => d.code == code || d.code == QUICKDRAW && SYNCHRONS.contains(&code),
            Is::Set(set) => d.in_set(set),
            Is::Race(race) => d.race & race != 0,
            Is::Attribute(attribute) => d.attribute & attribute != 0,
            Is::Level(level) => d.level == level,
            Is::Kind(kind) => d.is(kind),
        }
    }
}

struct Recipe {
    made: &'static [u32],
    tuner: Is,
    other: Is,
    /// How many that are no Tuners, at least and at most.
    others: (u32, u32),
    tuners: u32,
    /// One it asks for by name besides.
    named: u32,
}

const fn of(made: &'static [u32], tuner: Is, other: Is) -> Recipe {
    Recipe { made, tuner, other, others: (1, 5), tuners: 1, named: 0 }
}

const fn some(made: &'static [u32], tuner: Is, other: Is, least: u32, most: u32) -> Recipe {
    Recipe { others: (least, most), ..of(made, tuner, other) }
}

/// The `Synchron` Tuners a Synchro Monster names: Quickdraw stands for each.
const SYNCHRONS: [u32; 6] = [JUNK_SYNCHRON, NITRO_SYNCHRON, DRILL_SYNCHRON, ROAD_SYNCHRON, TURBO_SYNCHRON, FLEUR_SYNCHRON];
const DRILL_SYNCHRON: u32 = 56286179;
const ROAD_SYNCHRON: u32 = 71971554;
const TURBO_SYNCHRON: u32 = 67270095;
const GENEX_CONTROLLER: u32 = 68505803;
const MAJESTIC_DRAGON: u32 = 21159309;

pub const STARDUST: u32 = 44508094;
pub const RED_DRAGON: u32 = 70902743;
pub const MAJESTIC_RED: u32 = 67030233;
pub const RED_NOVA: u32 = 97489701;
pub const BLACK_ROSE: u32 = 73580471;
pub const BRIONAC: u32 = 50321796;
pub const SCRAP_DRAGON: u32 = 76774528;
pub const CATASTOR: u32 = 26593852;
pub const TRISHULA: u32 = 52687916;
pub const MIST_WURM: u32 = 27315304;
pub const ARCANITE: u32 = 31924889;
pub const COLOSSAL: u32 = 23693634;
pub const ARMORY_ARM: u32 = 29071332;
const MAJESTIC_STAR: u32 = 7841112;
const NITRO_WARRIOR: u32 = 18013090;
const JUNK_WARRIOR: u32 = 60800381;
const JUNK_ARCHER: u32 = 42810973;
const JUNK_DESTROYER: u32 = 74860293;
const JUNK_GARDNA: u32 = 37993923;
const DRILL_WARRIOR: u32 = 3429238;
const DARK_END: u32 = 88643579;
const NATURIA_BEAST: u32 = 33198837;
const NATURIA_BARKION: u32 = 2956282;
const THOUGHT_RULER: u32 = 70780151;

/// The Synchro Monsters that ask for more than a Tuner and a non-Tuner.
#[rustfmt::skip]
const MATERIALS: &[Recipe] = &[
    of(&[900787, 21249921, 25682811, 34116027, 80159717], Is::Race(races::DRAGON), Is::Race(races::WINGED_BEAST)), // Dragunity Knights
    of(&[39477584, 44155002, 47395382, 54048462, 89194103], Is::Set(0x35), Is::Any), // Fabled
    of(&[NATURIA_BARKION, 16527176, NATURIA_BEAST, 43932460], Is::Attribute(attributes::EARTH), Is::Attribute(attributes::EARTH)), // Naturia
    some(&[9888196, MIST_WURM, TRISHULA, 69461394], Is::Any, Is::Any, 2, 5), // Decisive Armor, Field Marshal
    of(&[10755984, 29552709, 84766279], Is::Any, Is::Set(0x10)), // Daigusto
    of(&[12986807, 20374351, 31632536, 75991898], Is::Any, Is::Attribute(attributes::FIRE)), // Laval
    of(&[ARCANITE, 33413279, 63101919], Is::Any, Is::Race(races::SPELLCASTER)), // Explosive, Tempest Magician
    of(&[2203790, 63612442], Is::Any, Is::Set(0x100d)), // Hyunlei, Souza
    of(&[13995824, 77506119], Is::Race(races::BEAST), Is::Any), // Voltic Bicorn, Thunder Unicorn
    some(&[22858242, 94515289], Is::Attribute(attributes::DARK), Is::Race(races::BEAST), 1, 1), // Zeman, Frozen Fitzgerald
    of(&[23874409, 66976526], Is::Any, Is::Race(races::MACHINE)), // Karakuri
    of(&[25958491, 75779210], Is::Attribute(attributes::LIGHT), Is::Any), // Ancient Sacred Wyvern, Vylon Epsilon
    some(&[31919988, 63465535], Is::Attribute(attributes::DARK), Is::Race(races::INSECT), 1, 1), // Dark Diviner, Underground Arachnid
    of(&[36407615, 86137485], Is::Race(races::FIEND), Is::Any), // Chaos King Archfiend, Stygian Sergeants
    of(&[JUNK_GARDNA, JUNK_DESTROYER, JUNK_ARCHER, JUNK_WARRIOR], Is::Card(JUNK_SYNCHRON), Is::Any),
    of(&[45215453, 69514125, 25132288], Is::Any, Is::Attribute(attributes::LIGHT)), // Vylon Delta, Parshath, Light End
    of(&[52709508, 66165755], Is::Set(0x2), Is::Any), // Triforce, Axel
    of(&[65749035, 70583986], Is::Any, Is::Attribute(attributes::WATER)), // Gungnir, Dewloren
    of(&[65961683, 80032567], Is::Any, Is::Race(races::DINOSAUR)), // Velphito, Giganoto
    some(&[2322421], Is::Card(ROAD_SYNCHRON), Is::Any, 2, 5), // Road Warrior
    of(&[2772236, 29765339], Is::Set(0xe), Is::Race(races::THUNDER)), // Wattchimera, Watthydra
    of(&[DRILL_WARRIOR], Is::Card(DRILL_SYNCHRON), Is::Any),
    of(&[5309481, 6021033], Is::Card(PLAGUESPREADER), Is::Race(races::ZOMBIE)), // Ha Des, Doomkaiser
    of(&[6588580], Is::Card(GENEX_CONTROLLER), Is::Attribute(attributes::FIRE)), // Thermal Genex
    of(&[7391448], Is::Attribute(attributes::EARTH), Is::Any), // Goyo Guardian
    Recipe { named: STARDUST, ..some(&[MAJESTIC_STAR], Is::Card(MAJESTIC_DRAGON), Is::Any, 1, 1) },
    Recipe { named: RED_DRAGON, ..some(&[MAJESTIC_RED], Is::Card(MAJESTIC_DRAGON), Is::Any, 1, 1) },
    Recipe { named: RED_DRAGON, tuners: 2, ..some(&[RED_NOVA], Is::Any, Is::Any, 0, 0) },
    Recipe { named: STARDUST, ..some(&[24696097], Is::Kind(types::SYNCHRO), Is::Any, 0, 0) }, // Shooting Star
    Recipe { tuners: 2, ..some(&[93157004], Is::Any, Is::Set(0x30), 1, 1) }, // Vylon Omega
    some(&[8310162, 13574687], Is::Card(0), Is::Any, 1, 1), // Malefic Paradox, Turbo Cannon: not by this plan
    some(&[17548456], Is::Set(0x22), Is::Race(races::DINOSAUR), 2, 5), // Jurrac Meteor
    of(&[17760003], Is::Card(GENEX_CONTROLLER), Is::Any), // Triarm
    of(&[NITRO_WARRIOR], Is::Card(NITRO_SYNCHRON), Is::Any),
    of(&[26304459], Is::Attribute(attributes::FIRE), Is::Race(races::PYRO)), // Ancient Flamvell Deity
    of(&[29981921], Is::Race(races::WARRIOR), Is::Set(0x3d)), // Shi En
    some(&[30604579], Is::Set(0x6042), Is::Any, 2, 5), // Thor
    some(&[67098114], Is::Set(0xa042), Is::Any, 2, 5), // Loki
    some(&[93483212], Is::Set(0x3042), Is::Any, 2, 5), // Odin
    some(&[31385077], Is::Attribute(attributes::LIGHT), Is::Attribute(attributes::DARK), 2, 5), // Chaos Goddess
    some(&[33236860], Is::Set(0x33), Is::Any, 2, 5), // Silverwind
    of(&[69031175, 76913983], Is::Set(0x33), Is::Any), // Armor Master, Armed Wing
    of(&[33972299], Is::Card(GENEX_CONTROLLER), Is::Attribute(attributes::EARTH)), // Geo Genex
    of(&[43925870], Is::Card(GENEX_CONTROLLER), Is::Attribute(attributes::WIND)), // Windmill Genex
    of(&[47421985], Is::Card(GENEX_CONTROLLER), Is::Attribute(attributes::WATER)), // Hydro Genex
    of(&[38354937], Is::Set(0x2), Is::Attribute(attributes::DARK)), // Locomotion
    of(&[73483491], Is::Set(0x2), Is::Attribute(attributes::WIND)), // Vindikite
    of(&[39402797], Is::Race(races::DRAGON), Is::Race(races::DRAGON)), // Trident Dragion
    of(&[39823987], Is::Card(78275321), Is::Any), // Sun Dragon Inti
    of(&[66818682], Is::Card(78552773), Is::Any), // Moon Dragon Quilla
    of(&[40529384], Is::Any, Is::Race(races::DRAGON)), // Exploder Dragonwing
    of(&[45037489], Is::Card(FLEUR_SYNCHRON), Is::Any), // Chevalier de Fleur
    of(&[45500495], Is::Any, Is::Race(races::PLANT)), // Queen of Thorns
    of(&[46195773], Is::Card(TURBO_SYNCHRON), Is::Any), // Turbo Warrior
    of(&[48370501], Is::Attribute(attributes::LIGHT), Is::Attribute(attributes::LIGHT)), // Vylon Sigma
    of(&[49389523], Is::Any, Is::Race(races::BEAST)), // Lightning Tricorn
    some(&[50091196], Is::Any, Is::Any, 1, 1), // Formula Synchron
    of(&[50278554], Is::Set(0x24), Is::Any), // Scrap Twin Dragon
    some(&[92361635], Is::Set(0x24), Is::Any, 2, 5), // Atomic Scrap Dragon
    of(&[52352005], Is::Any, Is::Attribute(attributes::EARTH)), // Gottoms
    of(&[56768355], Is::Set(0x30), Is::Any), // Vylon Alpha
    some(&[59969392], Is::Card(PLAGUESPREADER), Is::Race(races::ZOMBIE), 2, 5), // Archfiend Zombie-Skull
    of(&[60634565], Is::Set(0x3c), Is::Any), // Reptilianne Hydra
    of(&[67904682], Is::Attribute(attributes::DARK), Is::Race(races::MACHINE)), // Dark Flattop
    of(&[68319538], Is::Card(652362), Is::Set(0xc)), // Gol'gar
    of(&[72896720], Is::Attribute(attributes::DARK), Is::Any), // Infernity Doom Dragon
    of(&[75326861], Is::Race(races::FIEND), Is::Race(races::FIEND)), // Dark Highlander
    some(&[76891401], Is::Any, Is::Level(3), 1, 1), // Gishilnodon
    of(&[DARK_END], Is::Any, Is::Attribute(attributes::DARK)),
    of(&[89310929], Is::Any, Is::Set(0x37)), // Mist Valley Thunder Lord
    of(&[93353691], Is::Race(races::WARRIOR), Is::Race(races::WARRIOR)), // Driven Daredevil
    of(&[95453143], Is::Attribute(attributes::DARK), Is::Race(races::FIEND)), // Hundred Eyes Dragon
    of(&[95526884], Is::Any, Is::Race(races::PSYCHIC)), // Hyper Psychic Blaster
    of(&[96029574], Is::Any, Is::Kind(types::GEMINI)), // Black Brutdrago
];
const PLAIN: Recipe = of(&[], Is::Any, Is::Any);

/// Materials that not every Synchro Monster can be made of.
fn lends(w: &World, code: u32, made: u32, with: &[u32]) -> bool {
    let d = w.ctx.data(made);
    let all = |pred: &dyn Fn(&CardData) -> bool| with.iter().all(|c| *c == code || pred(w.ctx.data(*c)));
    match code {
        QUICKDRAW => MATERIALS.iter().any(|r| r.made.contains(&made) && matches!(r.tuner, Is::Card(c) if SYNCHRONS.contains(&c))),
        DEBRIS_DRAGON => d.race & races::DRAGON != 0 && all(&|d| d.level != 4),
        MAJESTIC_DRAGON => matches!(made, MAJESTIC_STAR | MAJESTIC_RED),
        37953640 => all(&|d| d.race & races::FISH != 0),            // Royal Swamp Eel
        83370323 => d.race & races::WARRIOR != 0,                   // Torapart
        87319876 => d.level >= 7,                                   // Trust Guardian
        89258906 => d.in_set(0x33),                                 // Breeze
        93369354 => all(&|d| d.attribute & attributes::WATER != 0), // Fishborg Blaster
        10178757 => d.in_set(0x2),                                  // R-Genex Oracle
        56746202 => d.in_set(0x24) && all(&|d| d.in_set(0x24)),     // Scrap Chimera
        65503206 => d.in_set(0x24),                                 // Scrap Soldier
        96930127 => d.race & races::BEAST != 0,                     // Chain Dog
        // Vayu, the Steelswarm's, and two that tune with the hand.
        72714392 | 54338958 | 90727556 | 16825874 | 74509280 => false,
        _ => true,
    }
}

// ---- the turn played through -----------------------------------------------

/// The card a Sangan will find: any, so good.
pub const FOUND: u32 = 0;
/// Lines followed at once behind each first step, and how many steps.
const WIDTH: usize = 20;
const DEPTH: usize = 7;
/// Each step more is one more that can be answered.
const STEP: f64 = 40.0;
/// A second big monster is worth this much of what it is alone, a third...
const CROWD: f64 = 0.8;
/// What the cards kept in the hand weigh against those played.
const HOLD: f64 = 1.0;
/// What a line has to gain over doing nothing.
const MARGIN: f64 = 150.0;
const WINS: f64 = 20_000.0;

/// A monster of ours, there already or on the way.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub code: u32,
    pub level: u32,
    pub tuner: bool,
    pub attack: i32,
    /// It can attack this turn,
    pub able: bool,
    /// so many times.
    pub strikes: usize,
    /// It is gone at the end of the turn.
    pub evening: bool,
    /// It is banished when it leaves the field.
    pub exile: bool,
    pub at: Option<CardRef>,
}

/// Our side of the table at some point of a line.
#[derive(Clone, Debug)]
pub struct State {
    pub field: Vec<Body>,
    /// Ours that can be Flip Summoned.
    pub set: Vec<u32>,
    pub hand: Vec<u32>,
    /// Spells of ours that lie Set.
    pub spells: Vec<u32>,
    /// The monsters of our Graveyard.
    pub grave: Vec<u32>,
    pub extra: Vec<u32>,
    /// Taken out of the Deck on the way.
    pub drawn: Vec<u32>,
    pub zones: usize,
    /// The Normal Summon is still ours.
    pub summon: bool,
    /// Whose effect is spent for this turn.
    pub used: Vec<u32>,
    /// Life Points paid.
    pub life: i32,
    /// Points for what a line does besides.
    pub bonus: f64,
    /// The monsters a line is made for, in their order: the Synchro Monsters.
    pub made: Vec<u32>,
    /// Monsters of theirs that are out of the way, the strongest first.
    pub gone: usize,
}

/// A step of a line, as it is played.
#[derive(Clone, Debug)]
pub struct Step {
    pub code: u32,
    pub by: By,
    /// What is given up for it, out of the hand, and what it brings: the
    /// prompts that follow choose these.
    pub pays: Vec<u32>,
    pub takes: Vec<u32>,
    /// Cards on our field it uses: Materials, a Tribute, a target.
    pub with: Vec<CardRef>,
    /// Black Rose Dragon clears the field.
    pub wipes: bool,
}

impl Step {
    pub fn new(code: u32, by: By) -> Self {
        Step { code, by, pays: Vec::new(), takes: Vec::new(), with: Vec::new(), wipes: false }
    }
    pub fn pays(mut self, code: u32) -> Self {
        self.pays.push(code);
        self
    }
    pub fn takes(mut self, code: u32) -> Self {
        self.takes.push(code);
        self
    }
    pub fn with(mut self, at: impl IntoIterator<Item = CardRef>) -> Self {
        self.with.extend(at);
        self
    }
}

/// A turn, by its first step and where it ends.
#[derive(Clone, Debug)]
pub struct Line {
    pub worth: f64,
    /// What it gains over doing nothing.
    pub gain: f64,
    pub first: Step,
    pub end: State,
}

pub struct Foe {
    /// What an attacker has to beat.
    pub stat: i32,
    pub attack: i32,
    /// It lies open to damage: face-up in Attack Position.
    pub up: bool,
    pub dark: bool,
    /// It destroys what is not DARK before any damage (Catastor).
    pub spares_dark: bool,
    /// A battle destroys it.
    pub falls: bool,
}

/// What does not change along a line.
pub struct World<'a> {
    pub ctx: Ctx<'a>,
    /// Their monsters, the strongest first.
    pub foes: Vec<Foe>,
    /// All their cards on the field.
    pub theirs: usize,
    /// Our Battle Phase is still to come.
    pub fights: bool,
    rows: Vec<Card>,
    /// The cards of our list, each once.
    stock: Vec<u32>,
}

pub fn distinct(codes: &[u32]) -> Vec<u32> {
    let mut all = codes.to_vec();
    all.sort_unstable();
    all.dedup();
    all
}

fn take(cards: &mut Vec<u32>, code: u32) -> bool {
    cards.iter().position(|c| *c == code).map(|i| cards.remove(i)).is_some()
}

impl State {
    pub fn take_hand(&mut self, code: u32) -> bool {
        take(&mut self.hand, code)
    }
    pub fn take_grave(&mut self, code: u32) -> bool {
        take(&mut self.grave, code)
    }
    pub fn stands(&self, code: u32) -> bool {
        self.field.iter().any(|b| b.code == code)
    }

    /// The same table reached in another order has the same key.
    fn key(&self) -> u64 {
        let mix = |x: u64, tag: u64| {
            let mut z = (x.wrapping_add(tag << 40)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z ^ (z >> 27)
        };
        let pile = |cards: &[u32], tag: u64| cards.iter().fold(0u64, |sum, c| sum.wrapping_add(mix(*c as u64, tag)));
        let mut key = mix(self.summon as u64 | (self.gone as u64) << 1 | (self.made.len() as u64) << 8 | (self.life as u64) << 16, 1);
        key = key.wrapping_add(pile(&self.hand, 2)).wrapping_add(pile(&self.grave, 3)).wrapping_add(pile(&self.spells, 4)).wrapping_add(pile(&self.set, 5));
        key = key.wrapping_add(pile(&self.used, 6)).wrapping_add(pile(&self.extra, 7));
        self.field.iter().fold(key, |sum, b| sum.wrapping_add(mix(b.code as u64 | (b.level as u64) << 32 | (b.able as u64) << 37, 8)))
    }
}

impl<'a> World<'a> {
    fn new<D: Deck>(ctx: Ctx<'a>, deck: &D, fights: bool) -> Self {
        let mut foes: Vec<Foe> = ctx
            .monsters(ctx.opp)
            .into_iter()
            .map(|c| Foe {
                stat: if c.known() { ctx.battle_stat(c) } else { 1500 },
                attack: if c.known() { c.attack } else { 1500 },
                up: c.position.face_up && c.position.attack,
                dark: !c.known() || !c.position.face_up || ctx.view_data(c).attribute & attributes::DARK != 0,
                spares_dark: c.position.face_up && ctx.is(c, CATASTOR) && !c.negated,
                falls: !(c.position.face_up && ctx.battle_proof(c)),
            })
            .collect();
        foes.sort_by_key(|f| -f.stat);
        let theirs = foes.len() + ctx.spell_traps(ctx.opp).len();
        let own = deck.cards();
        let mut stock: Vec<u32> = ctx.list.iter().map(|c| ctx.canonical(*c)).collect();
        stock.sort_unstable();
        stock.dedup();
        let known = |code: u32| stock.is_empty() || stock.binary_search(&code).is_ok() || ctx.pile(ctx.me, Location::Graveyard).iter().chain(ctx.hand().iter()).any(|c| ctx.is(c, code));
        let rows = own.iter().chain(COMMON.iter().filter(|r| !own.iter().any(|o| o.code == r.code))).filter(|r| known(r.code)).copied().collect();
        World { ctx, foes, theirs, fights, rows, stock }
    }

    pub fn rows(&self, code: u32, by: By) -> impl Iterator<Item = &Card> + '_ {
        self.rows.iter().filter(move |r| r.code == code && r.by == by)
    }

    /// Where a copy of it lies in our Graveyard.
    pub fn lies(&self, code: u32) -> Option<CardRef> {
        self.ctx.graveyard(self.ctx.me).into_iter().find(|c| self.ctx.is(c, code)).map(|c| c.at)
    }

    /// Is a copy of it still in our Deck?
    pub fn left(&self, s: &State, code: u32) -> bool {
        self.ctx.left(code) > s.drawn.iter().filter(|c| **c == code).count()
    }

    /// A monster comes to our field.
    pub fn enter(&self, s: &mut State, code: u32, able: bool) {
        if s.zones == 0 {
            return;
        }
        s.zones -= 1;
        let d = self.ctx.data(code);
        s.field.push(Body { code, level: d.level, tuner: d.is_tuner(), attack: d.attack, able, strikes: 1, evening: false, exile: false, at: None });
    }

    /// One goes to the Graveyard: `how` is [`By::Fall`] (out of the hand or the
    /// Deck), [`By::Lost`] (from the field) or [`By::Material`].
    pub fn bury(&self, s: &mut State, code: u32, how: By) {
        if self.ctx.data(code).is_monster() && !self.ctx.data(code).is(types::TOKEN) && !matches!(code, FLUFF_TOKEN | DOPPEL_TOKEN) {
            s.grave.push(code);
        }
        for row in self.rows.iter().filter(|r| r.code == code) {
            let holds = row.by == By::Fall || row.by == By::Lost && how != By::Fall || row.by == By::Material && how == By::Material;
            if holds && (row.when)(self, s) {
                self.effect(s, row);
            }
        }
    }

    /// What a row gives without a choice of ours.
    fn effect(&self, s: &mut State, row: &Card) {
        match row.gain {
            Gain::Tokens(code, level, attack, count) => {
                for _ in 0..count.min(s.zones) {
                    s.zones -= 1;
                    s.field.push(Body { code, level, tuner: false, attack, able: !row.rests, strikes: 1, evening: false, exile: false, at: None });
                }
            }
            Gain::Fetches(_) => s.hand.push(FOUND),
            Gain::Draws(n) => s.bonus += 450.0 * n as f64,
            Gain::Worth(points) => s.bonus += points as f64,
            Gain::Strength(attack) => {
                let last = s.made.last().copied().unwrap_or(0);
                if let Some(b) = s.field.iter_mut().rev().find(|b| b.code == last) {
                    b.attack += attack;
                }
            }
            Gain::Calls(Location::Hand, fits) => {
                let best = distinct(&s.hand).into_iter().filter(|c| *c != FOUND && self.ctx.data(*c).is_monster() && fits(self.ctx.data(*c))).max_by_key(|c| (self.ctx.data(*c).is_tuner(), self.ctx.data(*c).attack));
                if let Some(code) = best {
                    s.take_hand(code);
                    self.enter(s, code, !row.rests);
                }
            }
            _ => {}
        }
    }

    /// What a card is worth in the hand of a deck that has no word on it.
    fn usual(&self, code: u32) -> f64 {
        let d = self.ctx.data(code);
        match code {
            FOUND => 800.0,
            MONSTER_REBORN => 1100.0,
            _ if !d.is_monster() => 550.0,
            _ if d.is_tuner() => 600.0,
            _ if d.level <= 4 => 350.0 + 0.1 * d.attack.max(0) as f64,
            _ if self.rows.iter().any(|r| r.code == code) => 500.0,
            _ => 300.0,
        }
    }

    /// What a Synchro Monster brings when it arrives, at the end of `s.field`.
    /// Black Rose Dragon may go two ways: the second is returned.
    fn arrives(&self, s: &mut State, code: u32, others: usize) -> Option<State> {
        let ctx = self.ctx;
        let left = self.foes.len() - s.gone.min(self.foes.len());
        let cards = self.theirs - s.gone.min(self.theirs);
        let place = s.field.len() - 1;
        let hits = |s: &mut State, n: usize, points: f64| {
            let n = n.min(cards);
            s.bonus += points * n as f64;
            s.gone += n.min(left);
            n
        };
        match code {
            JUNK_DESTROYER => {
                hits(s, others, 550.0);
            }
            MIST_WURM => {
                hits(s, 3, 500.0);
            }
            TRISHULA => {
                hits(s, 1, 550.0);
                s.bonus += if ctx.hand_size(ctx.opp) > 0 { 450.0 } else { 0.0 } + if ctx.graveyard(ctx.opp).is_empty() { 0.0 } else { 100.0 };
            }
            ARCANITE => {
                let spent = hits(s, 2, 500.0);
                s.field[place].attack += 1000 * (2 - spent as i32);
            }
            JUNK_ARCHER if self.fights && left > 0 => {
                s.bonus += 150.0;
                s.gone += 1;
            }
            DARK_END if left > 0 => {
                s.bonus += 450.0;
                s.gone += 1;
            }
            SCRAP_DRAGON if cards > 0 => s.bonus += 350.0,
            BRIONAC => s.bonus += 250.0 * s.hand.len().min(cards).min(2) as f64,
            JUNK_WARRIOR => s.field[place].attack += s.field.iter().filter(|b| b.level <= 2).map(|b| b.attack).sum::<i32>(),
            COLOSSAL => {
                let warrior = |c: u32| ctx.data(c).race & races::WARRIOR != 0;
                let theirs = ctx.graveyard(ctx.opp).iter().filter(|c| c.code.map_or(false, |k| warrior(k))).count();
                s.field[place].attack += 100 * (s.grave.iter().filter(|c| warrior(**c)).count() + theirs) as i32;
            }
            RED_NOVA => s.field[place].attack += 500 * s.grave.iter().filter(|c| ctx.data(**c).is_tuner()).count() as i32,
            BLACK_ROSE if cards > 0 => {
                let mut wiped = s.clone();
                let ours = ctx.spell_traps(ctx.me).len();
                wiped.zones += wiped.field.len();
                for b in std::mem::take(&mut wiped.field) {
                    if !b.exile {
                        self.bury(&mut wiped, b.code, By::Lost);
                    }
                }
                wiped.bonus += 550.0 * cards as f64 + self.foes.iter().skip(s.gone).map(|f| f.stat as f64 * 0.25).sum::<f64>() - 400.0 * ours as f64;
                wiped.gone = self.foes.len();
                return Some(wiped);
            }
            _ => {}
        }
        None
    }
}

/// What a theme tells the planner of its deck. Nothing is needed.
pub trait Deck: Clone + Send + 'static {
    /// What its cards do, besides those of [`COMMON`].
    fn cards(&self) -> &'static [Card] {
        &[]
    }
    /// Steps that no row can say: push each with the table it leads to.
    fn steps(&self, _w: &World, _s: &State, _out: &mut Vec<(Step, State)>) {}
    /// What is true at the start of the turn that the table does not show.
    fn begins(&self, _t: &Turn, _w: &World, _s: &mut State) {}
    /// What a card is worth in the hand (a good one 550),
    fn held(&self, _w: &World, _s: &State, _code: u32) -> Option<f64> {
        None
    }
    /// a monster in the Graveyard (50),
    fn buried(&self, _w: &World, _s: &State, _code: u32) -> Option<f64> {
        None
    }
    /// and one that stands at the end of the turn.
    fn stands(&self, _w: &World, _s: &State, _b: &Body) -> Option<f64> {
        None
    }
    /// What else a monster brings that was just made of these.
    fn made(&self, _w: &World, _s: &mut State, _code: u32, _of: &[Body]) {}
    /// What is played before any line: a search, a draw, what is for free.
    fn first(&self, _t: &mut Turn) -> Option<usize> {
        None
    }
    /// Searches the theme has no word on fetch the card with which the turn
    /// goes furthest.
    fn searches(&self) -> bool {
        true
    }
}

/// The whole pilot of a theme: the lines first, then the theme's own rules,
/// then what the planner does when no line goes.
pub fn planned<D: Deck>(deck: D, pilot: impl Layer + 'static) -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::new(Planner::new(deck.clone())), Box::new(pilot), Box::new(Rest(Planner::new(deck)))]))
}

struct Look<'a, 'd, D: Deck> {
    w: World<'a>,
    deck: &'d D,
}

impl<'a, 'd, D: Deck> Look<'a, 'd, D> {
    fn new(ctx: Ctx<'a>, deck: &'d D, fights: bool) -> Self {
        Look { w: World::new(ctx, deck, fights), deck }
    }

    fn root(&self, t: &Turn) -> State {
        let ctx = self.w.ctx;
        let code = |c: &CardView| c.code.map_or(0, |k| ctx.canonical(k));
        let known = |cards: Vec<&CardView>| -> Vec<u32> { cards.into_iter().map(code).filter(|c| *c != 0).collect() };
        let field = ctx
            .monsters(ctx.me)
            .into_iter()
            .filter(|c| c.position.face_up)
            .map(|c| Body { code: code(c), level: c.level, tuner: ctx.view_data(c).is_tuner(), attack: c.attack, able: c.position.attack && ctx.can_attack(c), strikes: 1, evening: false, exile: false, at: Some(c.at) })
            .collect();
        let set = t.choices().filter(|(_, c)| c.kind == ChoiceKind::ChangePosition).filter_map(|(_, c)| t.view(c)).filter(|c| !c.position.face_up).map(|c| code(c)).collect();
        let mut s = State {
            field,
            set,
            hand: known(ctx.hand()),
            spells: known(ctx.spell_traps(ctx.me).into_iter().filter(|c| !c.position.face_up && ctx.view_data(c).is_spell()).collect()),
            grave: known(ctx.graveyard(ctx.me)).into_iter().filter(|c| ctx.data(*c).is_monster()).collect(),
            extra: known(ctx.pile(ctx.me, Location::Extra)),
            drawn: Vec::new(),
            zones: ctx.free_monster_zones(ctx.me),
            summon: !ctx.obs.summon_used,
            used: Vec::new(),
            life: 0,
            bonus: 0.0,
            made: Vec::new(),
            gone: 0,
        };
        self.deck.begins(t, &self.w, &mut s);
        // What could be done and is not offered was done before this turn
        // (Glow-Up Bulb: this duel), or something forbids it.
        if t.decision.kind == DecisionKind::Idle {
            let spent: Vec<u32> = self.w.rows.iter().filter(|r| self.has(&s, r))
                .filter(|r| Planner::<D>::index(t, &Step::new(r.code, r.by)).is_none() && !self.plays(&s, r).is_empty())
                .map(|r| r.code).collect();
            s.used.extend(spent);
        }
        s
    }

    /// Is this card where the row plays it from, and may it still?
    fn has(&self, s: &State, row: &Card) -> bool {
        let there = match row.by {
            By::Hand => s.hand.contains(&row.code),
            By::Grave => s.grave.contains(&row.code),
            By::Spell => s.hand.contains(&row.code) || s.spells.contains(&row.code),
            By::Field => s.stands(row.code),
            _ => return false,
        };
        there && !s.used.contains(&row.code) && (row.when)(&self.w, s)
    }

    /// The ways a card is played.
    fn plays(&self, s: &State, row: &Card) -> Vec<(Step, State)> {
        let mut out = Vec::new();
        for (step, next) in self.paid(row, s) {
            self.gives(row, step, next, &mut out);
        }
        out
    }

    fn held(&self, s: &State, i: usize) -> f64 {
        let code = s.hand[i];
        self.deck.held(&self.w, s, code).unwrap_or_else(|| self.w.usual(code) * if s.hand[..i].contains(&code) { 0.7 } else { 1.0 })
    }

    fn buried(&self, s: &State, code: u32) -> f64 {
        self.deck.buried(&self.w, s, code).unwrap_or_else(|| if self.w.rows(code, By::Grave).next().is_some() && !s.used.contains(&code) { 300.0 } else { 50.0 })
    }

    fn stands(&self, s: &State, b: &Body) -> f64 {
        if let Some(worth) = self.deck.stands(&self.w, s, b) {
            return worth;
        }
        let d = self.w.ctx.data(b.code);
        if b.evening {
            return 40.0;
        }
        if matches!(b.code, FLUFF_TOKEN | DOPPEL_TOKEN) || d.is(types::TOKEN) {
            return 60.0;
        }
        if !d.is_extra() {
            return 150.0 + 0.2 * d.attack.max(0) as f64;
        }
        let more = match b.code {
            RED_NOVA => 900.0,
            JUNK_GARDNA => 450.0,
            SCRAP_DRAGON | NATURIA_BEAST | TRISHULA => 400.0,
            STARDUST | JUNK_ARCHER | CATASTOR | DRILL_WARRIOR | ARCANITE | THOUGHT_RULER | NATURIA_BARKION => 300.0,
            // It is worth something on another that attacks.
            ARMORY_ARM => if s.field.iter().any(|o| o.code != ARMORY_ARM && o.attack >= 1400) { -500.0 } else { -1100.0 },
            _ => 100.0,
        };
        900.0 + 0.5 * d.attack as f64 + 0.3 * (b.attack - d.attack).max(0) as f64 + more
    }

    /// What the attacks of this turn bring, in points and in damage.
    fn battle(&self, s: &State) -> (f64, i32) {
        let foes: Vec<&Foe> = self.w.foes.iter().skip(s.gone).collect();
        let mut ours: Vec<(i32, u32)> = s.field.iter().filter(|b| b.able && b.attack >= 400).flat_map(|b| std::iter::repeat((b.attack, b.code)).take(b.strikes)).collect();
        ours.sort_unstable();
        let (mut open, mut damage, mut total) = (true, 0, 0.0);
        let won = |f: &Foe| 350.0 + 0.25 * f.stat as f64;
        // The Dragon's attack on one in Defense Position takes them all.
        let flat = foes.iter().filter(|f| !f.up).map(|f| f.stat).min();
        let burns = ours.iter().position(|(a, code)| matches!(*code, RED_DRAGON | MAJESTIC_RED) && flat.map_or(false, |stat| *a > stat));
        if let Some(k) = burns {
            ours.remove(k);
            total += foes.iter().filter(|f| !f.up).map(|f| won(f)).sum::<f64>();
        }
        for f in foes.into_iter().filter(|f| burns.is_none() || f.up) {
            let dark = |code: u32| self.w.ctx.data(code).attribute & attributes::DARK != 0;
            match ours.iter().position(|(a, code)| (*a > f.stat || *code == CATASTOR && !f.dark) && (!f.spares_dark || dark(*code))).filter(|_| f.falls) {
                Some(k) => {
                    let (a, _) = ours.remove(k);
                    total += won(f);
                    damage += if f.up { (a - f.stat).max(0) } else { 0 };
                }
                None => open = false,
            }
        }
        if open {
            damage += ours.iter().map(|(a, _)| *a).sum::<i32>();
        }
        let lp = self.w.ctx.opp_lp();
        (total + 0.2 * damage.min(lp) as f64 + if damage >= lp { WINS } else { 0.0 }, damage)
    }

    fn score(&self, s: &State) -> f64 {
        let mut total = s.bonus - 0.15 * s.life as f64;
        let mut bodies: Vec<f64> = s.field.iter().map(|b| self.stands(s, b)).collect();
        bodies.sort_by(|a, b| b.total_cmp(a));
        total += bodies.iter().enumerate().map(|(i, worth)| if *worth > 0.0 { worth * CROWD.powi(i as i32) } else { *worth }).sum::<f64>();
        total += HOLD * (0..s.hand.len()).map(|i| self.held(s, i)).sum::<f64>();
        total += s.grave.iter().map(|c| self.buried(s, *c)).sum::<f64>();
        total += s.set.len() as f64 * 300.0 + s.spells.len() as f64 * 500.0;
        if self.w.fights {
            total += self.battle(s).0;
        }
        // In our own End Phase the Dragon destroys what did not attack.
        if s.stands(RED_DRAGON) {
            total -= s.field.iter().filter(|b| b.code != RED_DRAGON && !(self.w.fights && b.able)).map(|b| self.stands(s, b)).sum::<f64>();
        }
        let best = s.field.iter().map(|b| b.attack).max().unwrap_or(0);
        if best >= 1900 && self.w.foes.iter().skip(s.gone).all(|f| f.stat <= best) {
            total += 300.0;
        }
        total
    }

    /// Behind a monster out of the Graveyard others may come along.
    fn push(&self, out: &mut Vec<(Step, State)>, step: Step, s: State, raised: bool) {
        if raised && s.zones > 0 {
            for row in self.w.rows.iter().filter(|r| r.by == By::Follow && s.hand.contains(&r.code)) {
                let mut both = s.clone();
                both.take_hand(row.code);
                self.w.enter(&mut both, row.code, true);
                out.push((step.clone(), both));
            }
        }
        out.push((step, s));
    }

    fn calls(&self, s: &State, from: Location, fits: Fits) -> Vec<u32> {
        let ctx = self.w.ctx;
        let pile = match from {
            Location::Hand => distinct(&s.hand),
            Location::Graveyard => distinct(&s.grave),
            Location::Extra => distinct(&s.extra),
            _ => self.w.stock.iter().copied().filter(|c| self.w.left(s, *c) || s.hand.contains(c)).collect(),
        };
        pile.into_iter().filter(|c| *c != FOUND && ctx.data(*c).is_monster() && fits(ctx.data(*c))).collect()
    }

    /// The ways one row's effect goes.
    fn gives(&self, row: &Card, step: Step, s: State, out: &mut Vec<(Step, State)>) {
        let w = &self.w;
        let raised = row.by == By::Grave && !matches!(row.cost, Cost::Itself);
        match row.gain {
            Gain::Calls(from, fits) => {
                if s.zones == 0 {
                    return;
                }
                for code in self.calls(&s, from, fits) {
                    let mut next = s.clone();
                    match from {
                        Location::Hand => next.take_hand(code),
                        Location::Graveyard => next.take_grave(code),
                        Location::Extra => take(&mut next.extra, code),
                        _ if w.left(&s, code) => {
                            next.drawn.push(code);
                            true
                        }
                        _ => next.take_hand(code),
                    };
                    w.enter(&mut next, code, !row.rests);
                    if let Some(b) = next.field.last_mut() {
                        b.evening = row.evening;
                    }
                    self.push(out, step.clone().takes(code), next, raised || from == Location::Graveyard);
                }
            }
            Gain::Fetches(fits) => {
                for code in w.stock.iter().copied().filter(|c| w.left(&s, *c) && fits(w.ctx.data(*c))) {
                    let mut next = s.clone();
                    next.drawn.push(code);
                    next.hand.push(code);
                    self.push(out, step.clone().takes(code), next, raised);
                }
            }
            Gain::Buries(fits) => {
                for code in w.stock.iter().copied().filter(|c| w.left(&s, *c) && fits(w.ctx.data(*c)) && (self.buried(&s, *c) >= 200.0 || w.rows(*c, By::Fall).next().is_some())) {
                    let mut next = s.clone();
                    next.drawn.push(code);
                    w.bury(&mut next, code, By::Fall);
                    self.push(out, step.clone().takes(code), next, raised);
                }
            }
            Gain::Nothing => self.push(out, step, s, raised),
            _ => {
                let mut next = s;
                w.effect(&mut next, row);
                self.push(out, step, next, raised);
            }
        }
    }

    /// The ways a row's price is paid, the card itself played.
    fn paid(&self, row: &Card, s: &State) -> Vec<(Step, State)> {
        let w = &self.w;
        let step = Step::new(row.code, row.by);
        let mut next = s.clone();
        match row.by {
            By::Hand => {
                next.take_hand(row.code);
            }
            By::Grave => {
                next.take_grave(row.code);
                next.used.push(row.code);
            }
            By::Spell => {
                if !next.take_hand(row.code) {
                    take(&mut next.spells, row.code);
                }
            }
            By::Field => next.used.push(row.code),
            _ => {}
        }
        let mut all = Vec::new();
        let mut more = 0;
        match row.cost {
            Cost::Nothing | Cost::Itself => all.push((step, next)),
            Cost::Life(points) => {
                if w.ctx.my_lp() - next.life > points {
                    next.life += points;
                    all.push((step, next));
                }
            }
            Cost::Discard(fits) | Cost::Return(fits) => {
                let back = matches!(row.cost, Cost::Return(_));
                for code in distinct(&next.hand).into_iter().filter(|c| *c != FOUND && fits(w.ctx.data(*c))) {
                    let mut paid = next.clone();
                    let i = paid.hand.iter().position(|c| *c == code).unwrap_or(0);
                    if back {
                        // It is the next draw.
                        paid.bonus += 0.4 * self.held(&paid, i);
                    }
                    paid.hand.remove(i);
                    if !back {
                        w.bury(&mut paid, code, By::Fall);
                    }
                    all.push((step.clone().pays(code), paid));
                }
            }
            Cost::Tribute(fits) => {
                let mut seen = Vec::new();
                for i in 0..next.field.len() {
                    let b = next.field[i];
                    if seen.contains(&(b.code, b.able)) || !fits(w.ctx.data(b.code)) {
                        continue;
                    }
                    seen.push((b.code, b.able));
                    let mut paid = next.clone();
                    paid.field.remove(i);
                    paid.zones += 1;
                    if !b.exile {
                        w.bury(&mut paid, b.code, By::Lost);
                    }
                    more = if row.code == TURRET_WARRIOR { w.ctx.data(b.code).attack } else { 0 };
                    if matches!(row.by, By::Hand | By::Grave) && paid.zones > 0 {
                        self.comes(row, &mut paid, more);
                    }
                    all.push((step.clone().with(b.at), paid));
                }
                return all;
            }
        }
        if matches!(row.by, By::Hand | By::Grave) && !matches!(row.cost, Cost::Itself) {
            all.retain(|(_, s)| s.zones > 0);
            for (_, s) in &mut all {
                self.comes(row, s, more);
            }
        }
        all
    }

    fn comes(&self, row: &Card, s: &mut State, more: i32) {
        self.w.enter(s, row.code, true);
        if let Some(b) = s.field.last_mut() {
            b.exile = row.exile;
            b.attack += more;
            if row.code == VICE_DRAGON {
                b.attack /= 2;
            }
        }
    }

    fn steps(&self, s: &State) -> Vec<(Step, State)> {
        let w = &self.w;
        let ctx = w.ctx;
        let mut out = Vec::new();
        self.synchros(s, &mut out);
        for row in w.rows.iter().filter(|r| self.has(s, r)) {
            out.append(&mut self.plays(s, row));
        }
        self.deck.steps(w, s, &mut out);
        if s.summon {
            for code in distinct(&s.hand).into_iter().filter(|c| *c != FOUND && ctx.data(*c).is_monster()) {
                let tribute = Card::new(code, By::Summon).costs(Cost::Tribute(any));
                let ways = match ctx.data(code).level {
                    0..=4 if s.zones > 0 => vec![(Step::new(code, By::Summon), s.clone())],
                    5 | 6 => self.paid(&tribute, s),
                    _ => continue,
                };
                for (step, mut next) in ways {
                    next.summon = false;
                    next.take_hand(code);
                    w.enter(&mut next, code, true);
                    for row in w.rows(code, By::Summon).filter(|r| (r.when)(w, &next)) {
                        self.gives(row, step.clone(), next.clone(), &mut out);
                    }
                    out.push((step, next));
                }
            }
        }
        for code in distinct(&s.set) {
            let mut next = s.clone();
            take(&mut next.set, code);
            // It lies in its zone already.
            next.zones += 1;
            w.enter(&mut next, code, true);
            out.push((Step::new(code, By::Flip), next));
        }
        out
    }

    fn synchros(&self, s: &State, out: &mut Vec<(Step, State)>) {
        let ctx = self.w.ctx;
        let bodies: Vec<usize> = (0..s.field.len()).filter(|i| s.field[*i].level > 0).collect();
        for code in distinct(&s.extra).into_iter().filter(|c| ctx.data(*c).is(types::SYNCHRO)) {
            let recipe = MATERIALS.iter().find(|r| r.made.contains(&code)).unwrap_or(&PLAIN);
            let need = ctx.data(code).level;
            for mask in 1u32..1 << bodies.len() {
                if mask.count_ones() < 2 {
                    continue;
                }
                let picked: Vec<usize> = bodies.iter().enumerate().filter(|(k, _)| mask >> k & 1 == 1).map(|(_, i)| *i).collect();
                if self.makes(s, code, recipe, need, &picked) {
                    self.synchro(s, code, &picked, out);
                }
            }
        }
    }

    fn makes(&self, s: &State, code: u32, recipe: &Recipe, need: u32, picked: &[usize]) -> bool {
        let ctx = self.w.ctx;
        let (mut tuners, mut others, mut named, mut sum, mut slack) = (0, 0, recipe.named == 0, 0, 0);
        for i in picked {
            let b = &s.field[*i];
            let d = ctx.data(b.code);
            // Two that count for other Levels.
            sum += if b.code == ROAD_SYNCHRON && code != 2322421 { b.level.saturating_sub(2) } else { b.level };
            slack += (b.code == TUNINGWARE) as u32;
            if !named && b.code == recipe.named {
                named = true;
            } else if b.tuner {
                if !recipe.tuner.fits(d) {
                    return false;
                }
                tuners += 1;
            } else {
                if !recipe.other.fits(d) {
                    return false;
                }
                others += 1;
            }
        }
        if tuners != recipe.tuners || !named || others < recipe.others.0 || others > recipe.others.1 || !(sum..=sum + slack).contains(&need) {
            return false;
        }
        let with: Vec<u32> = picked.iter().map(|i| s.field[*i].code).collect();
        with.iter().all(|c| lends(&self.w, *c, code, &with))
    }

    fn synchro(&self, s: &State, code: u32, picked: &[usize], out: &mut Vec<(Step, State)>) {
        let w = &self.w;
        let used: Vec<Body> = picked.iter().map(|i| s.field[*i]).collect();
        let step = Step::new(code, By::Synchro).with(used.iter().filter_map(|b| b.at));
        let mut next = s.clone();
        next.field = s.field.iter().enumerate().filter(|(i, _)| !picked.contains(i)).map(|(_, b)| *b).collect();
        next.zones += used.len();
        take(&mut next.extra, code);
        w.enter(&mut next, code, true);
        let place = next.field.len() - 1;
        next.made.push(code);
        for b in &used {
            if b.exile {
                continue;
            }
            w.bury(&mut next, b.code, By::Material);
        }
        // What came along lies behind it: it is last again for what it does.
        let made = next.field.remove(place);
        next.field.push(made);
        let last = next.field.len() - 1;
        if used.iter().any(|b| b.code == HYPER_SYNCHRON) && w.ctx.data(code).race & races::DRAGON != 0 {
            next.field[last].attack += 800;
            next.field[last].evening = true;
        }
        let mut wiped = None;
        if used.iter().any(|b| b.code == BRI_SYNCHRON) {
            next.field[last].attack += 600;
        } else {
            wiped = w.arrives(&mut next, code, used.iter().filter(|b| !b.tuner).count());
        }
        self.deck.made(w, &mut next, code, &used);
        if let Some(wiped) = wiped {
            out.push((Step { wipes: true, ..step.clone() }, wiped));
        }
        out.push((step, next));
    }

    /// Where the best line from here ends, if one makes anything.
    fn follow(&self, from: State) -> Option<(f64, State)> {
        let mut best: Option<(f64, State)> = None;
        let mut seen = HashSet::new();
        let mut lines = vec![(self.score(&from), from)];
        for depth in 0..=DEPTH {
            for (worth, s) in &lines {
                let worth = worth - STEP * depth as f64;
                if !s.made.is_empty() && best.as_ref().map_or(true, |b| worth > b.0) {
                    best = Some((worth, s.clone()));
                }
            }
            if depth == DEPTH || lines.is_empty() {
                break;
            }
            // Those with a pair on the field are nearer to something.
            let promise = |(worth, s): &(f64, State)| {
                let tuner = s.field.iter().any(|b| b.tuner);
                worth + if tuner && s.field.iter().any(|b| !b.tuner) { 900.0 } else if tuner { 300.0 } else { 0.0 }
            };
            lines.sort_by(|a, b| promise(b).total_cmp(&promise(a)));
            lines.truncate(WIDTH);
            let mut next = Vec::new();
            for (_, s) in &lines {
                for (_, n) in self.steps(s) {
                    if seen.insert(n.key()) {
                        next.push((self.score(&n), n));
                    }
                }
            }
            lines = next;
        }
        best
    }

    /// The lines that make something, by their first step, the best first. Of
    /// two ways to the same end the one that risks less comes first.
    fn lines(&self, root: &State, may: &dyn Fn(&Step) -> bool) -> Vec<Line> {
        let idle = self.score(root);
        let mut all: Vec<Line> = Vec::new();
        for (first, next) in self.steps(root) {
            if may(&first) {
                if let Some((worth, end)) = self.follow(next) {
                    all.push(Line { worth, gain: worth - idle, first, end });
                }
            }
        }
        all.sort_by(|a, b| b.worth.total_cmp(&a.worth));
        all
    }
}

// ---- the layer -------------------------------------------------------------

/// We can still attack this turn, as far as the table tells.
fn to_fight(ctx: &Ctx) -> bool {
    ctx.my_turn() && ctx.main1() && ctx.obs.turn > 1 && ctx.attack_locks().is_empty()
}

/// The planner as a layer under a theme's pilot, or on its own.
#[derive(Clone)]
pub struct Planner<D: Deck> {
    pub deck: D,
    /// The step in hand: the prompts after it are its own.
    step: Option<Step>,
    /// The line of this table, thought through once.
    thought: RefCell<Option<(u64, Option<Line>)>>,
}

impl<D: Deck + Default> Default for Planner<D> {
    fn default() -> Self {
        Planner::new(D::default())
    }
}

impl<D: Deck> Planner<D> {
    pub fn new(deck: D) -> Self {
        Planner { deck, step: None, thought: RefCell::new(None) }
    }

    fn table(t: &Turn) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let obs = t.ctx.obs;
        (obs.turn, obs.life_points, obs.summon_used, t.ctx.main1(), t.has(ChoiceKind::EnterBattle)).hash(&mut h);
        for c in &obs.cards {
            (c.at.controller, c.at.location as u32, c.at.sequence, c.code, c.position.face_up, c.position.attack, c.attack, c.level, c.can_attack).hash(&mut h);
        }
        h.finish()
    }

    fn think(&self, t: &Turn) -> Option<Line> {
        let look = Look::new(t.ctx, &self.deck, to_fight(&t.ctx) && t.has(ChoiceKind::EnterBattle));
        let root = look.root(t);
        look.lines(&root, &|step| Self::index(t, step).is_some()).into_iter().next().filter(|l| l.gain >= MARGIN)
    }

    /// The best line of this turn whose first step is offered, if it gains
    /// anything. Only a Main Phase command has one.
    pub fn line(&self, t: &Turn) -> Option<Line> {
        if t.decision.kind != DecisionKind::Idle {
            return None;
        }
        let table = Self::table(t);
        if let Some((known, line)) = self.thought.borrow().as_ref() {
            if *known == table {
                return line.clone();
            }
        }
        let line = self.think(t);
        *self.thought.borrow_mut() = Some((table, line.clone()));
        line
    }

    /// How good our turn is with this card in the hand: this one, or on their
    /// turn our next.
    pub fn outlook(&self, t: &Turn, code: u32) -> f64 {
        let look = Look::new(t.ctx, &self.deck, to_fight(&t.ctx) || !t.ctx.my_turn());
        let mut root = look.root(t);
        root.summon |= !t.ctx.my_turn();
        let twice = if root.hand.contains(&code) { 250.0 } else { 0.0 };
        root.hand.push(code);
        look.lines(&root, &|_| true).first().map_or(0.0, |l| l.worth).max(look.score(&root)) - twice
    }

    /// The Synchro Summons of what stands there now, at any moment (Urgent
    /// Tuning), the best first.
    pub fn tunes(&self, t: &Turn) -> Vec<Line> {
        let look = Look::new(t.ctx, &self.deck, false);
        let root = look.root(t);
        let idle = look.score(&root);
        let mut all = Vec::new();
        look.synchros(&root, &mut all);
        let mut lines: Vec<Line> = all.into_iter().map(|(first, end)| (look.score(&end), first, end)).map(|(worth, first, end)| Line { worth, gain: worth - idle, first, end }).collect();
        lines.sort_by(|a, b| b.worth.total_cmp(&a.worth));
        lines
    }

    /// The offered play that is this step.
    fn index(t: &Turn, step: &Step) -> Option<usize> {
        let ctx = t.ctx;
        let code = Some(step.code);
        match step.by {
            By::Summon => t.find(ChoiceKind::NormalSummon, code, Some(Location::Hand)),
            By::Flip => t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.code().map(|k| ctx.canonical(k)) == code && c.at().and_then(|at| ctx.card(at)).map_or(false, |c| !c.position.face_up)),
            By::Hand | By::Grave => {
                let from = if step.by == By::Hand { Location::Hand } else { Location::Graveyard };
                t.find(ChoiceKind::SpecialSummon, code, Some(from)).or_else(|| t.activate_from(step.code, from))
            }
            By::Field => t.activate_from(step.code, Location::MonsterZone),
            By::Spell => t.activate(step.code),
            By::Synchro => t.find(ChoiceKind::SpecialSummon, code, Some(Location::Extra)),
            _ => None,
        }
    }

    /// Plays the first step of the best line, or attacks first where that is
    /// worth as much.
    pub fn play(&mut self, t: &mut Turn) -> Option<usize> {
        self.step = None;
        let mut line = self.line(t)?;
        if Self::index(t, &line.first).is_none() {
            // Another rule hides that step: what is left?
            line = self.think(t)?;
        }
        let ctx = t.ctx;
        let ours: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack.max(0)).sum();
        // On an open field all of them attack, and are a Synchro Monster after that.
        if line.first.by == By::Synchro && ctx.monsters(ctx.opp).is_empty() && ours > 0 && t.has(ChoiceKind::EnterBattle) && to_fight(&ctx) {
            let then: i32 = line.end.field.iter().filter(|b| b.able).map(|b| b.attack * b.strikes as i32).sum();
            if then < ctx.opp_lp() && ours >= then {
                if let Some(i) = t.find(ChoiceKind::EnterBattle, None, None) {
                    return t.pick(i);
                }
            }
        }
        self.commit(t, line.first)
    }

    /// Plays one step: the prompts that follow will choose what it says.
    pub fn commit(&mut self, t: &mut Turn, step: Step) -> Option<usize> {
        let ctx = t.ctx;
        let i = Self::index(t, &step)?;
        let mut intent: Vec<(CardRef, Option<u32>)> = Vec::new();
        for code in &step.pays {
            // The card itself leaves the hand first, and the rest move up.
            for c in ctx.hand().into_iter().filter(|c| ctx.is(c, *code)) {
                intent.push((c.at, c.code));
                if c.at.sequence > 0 {
                    intent.push((CardRef { sequence: c.at.sequence - 1, ..c.at }, c.code));
                }
            }
        }
        if step.by != By::Synchro {
            intent.extend(step.with.iter().map(|at| (*at, ctx.card(*at).and_then(|c| c.code))));
            for code in &step.takes {
                intent.extend(ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.is(c, *code)).take(1).map(|c| (c.at, c.code)));
            }
        }
        self.step = Some(step);
        let i = t.pick(i);
        t.memory.intent = intent;
        i
    }

    /// Is this choice the first step of the best line?
    fn is_next(&self, t: &Turn, choice: &Choice) -> bool {
        self.line(t).and_then(|l| Self::index(t, &l.first)).map_or(false, |i| std::ptr::eq(t.choice(i), choice))
    }

    fn row(&self, t: &Turn, choice: &Choice) -> Option<Card> {
        let code = t.ctx.canonical(choice.code()?);
        let by = match (choice.kind, choice.at()?.location) {
            (ChoiceKind::SpecialSummon, Location::Hand) => By::Hand,
            (ChoiceKind::SpecialSummon | ChoiceKind::Activate, Location::Graveyard) => By::Grave,
            (ChoiceKind::Activate, Location::MonsterZone) => By::Field,
            (ChoiceKind::Activate, Location::Hand | Location::SpellTrapZone) => if t.ctx.data(code).is_spell() { By::Spell } else { By::Hand },
            _ => return None,
        };
        let own = self.deck.cards();
        own.iter().chain(COMMON.iter().filter(|r| !own.iter().any(|o| o.code == r.code))).find(|r| r.code == code && r.by == by).copied()
    }
}

impl<D: Deck> Strategy for Planner<D> {
    /// A Synchro Summon, and what only a line plays, waits for its line.
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        if !t.planning() {
            return false;
        }
        let from_extra = choice.kind == ChoiceKind::SpecialSummon && choice.at().map(|at| at.location) == Some(Location::Extra);
        let synchro = from_extra && choice.code().map_or(false, |c| t.ctx.data(c).is(types::SYNCHRO));
        if !synchro && !self.row(t, choice).map_or(false, |r| r.planned) {
            return false;
        }
        !self.is_next(t, choice)
    }

    /// No rule below hides the step of a line.
    fn times(&self, t: &Turn, choice: &Choice) -> bool {
        t.decision.kind == DecisionKind::Idle && self.is_next(t, choice)
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        if t.decision.kind != DecisionKind::Idle {
            return None;
        }
        self.step = None;
        self.deck.first(t).or_else(|| self.play(t))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let from = choice.at()?.location;
        if code == BLACK_ROSE && from == Location::MonsterZone {
            let ours = ctx.monsters(ctx.me).len() + ctx.spell_traps(ctx.me).len();
            let theirs = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
            let wipes = self.step.as_ref().map_or(false, |s| s.code == code && s.wipes);
            return Some(Response::new(if wipes || theirs >= ours + 2 { 125.0 } else { 0.0 }));
        }
        if from == Location::MonsterZone {
            let step = self.step.as_ref().filter(|s| s.code == code && s.by == By::Summon && !s.takes.is_empty())?;
            let there = ctx.graveyard(ctx.me).into_iter().chain(ctx.hand());
            let aim: Vec<CardRef> = there.filter(|c| step.takes.iter().any(|k| ctx.is(c, *k))).map(|c| c.at).take(1).collect();
            return Some(Response::targeting(125.0, aim));
        }
        if from == Location::Hand && COMMON.iter().chain(self.deck.cards()).any(|r| r.code == code && r.by == By::Follow) {
            if !ctx.my_turn() {
                return Some(Response::new(125.0));
            }
            let look = Look::new(ctx, &self.deck, to_fight(&ctx));
            let stays = look.root(t);
            let mut comes = stays.clone();
            comes.take_hand(code);
            look.w.enter(&mut comes, code, true);
            let worth = |s: &State| look.follow(s.clone()).map_or(f64::MIN, |b| b.0).max(look.score(s));
            return Some(Response::new(if worth(&comes) > worth(&stays) { 125.0 } else { 0.0 }));
        }
        None
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let hint = t.decision.hint;
        let code = ctx.canonical(m.code?);
        if let Some(step) = &self.step {
            let from_deck = m.at.location == Location::Deck;
            let on_field = m.at.location == Location::MonsterZone;
            match hint {
                Hint::SynchroMaterial if step.by == By::Synchro => return Some(if step.with.contains(&m.at) { 9000.0 } else { -1000.0 }),
                Hint::Tribute | Hint::Release | Hint::FusionMaterial if !step.with.is_empty() => return Some(if step.with.contains(&m.at) { 9000.0 } else { -1000.0 }),
                _ if hint.is_cost() && !from_deck && step.pays.contains(&code) => return Some(20_000.0),
                _ if (hint.is_gain() || from_deck || hint == Hint::Target && !on_field) && step.takes.contains(&code) => return Some(20_000.0),
                _ => {}
            }
        }
        None
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        t.decision.hint == Hint::SynchroMaterial && self.step.as_ref().map_or(false, |s| s.by == By::Synchro)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let d = ctx.data(ctx.canonical(code));
        (d.is(types::SYNCHRO) && d.attack >= 2000 && (to_fight(&ctx) || d.attack > ctx.opp_best_attack())).then_some(Position::FACE_UP_ATTACK)
    }
}

/// What the planner does below the theme's own rules.
#[derive(Clone)]
pub struct Rest<D: Deck>(pub Planner<D>);

impl<D: Deck> Strategy for Rest<D> {
    /// A Tuner without a partner waits while another can hold the field.
    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let small = |c: &CardView| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4 && !ctx.view_data(c).is_tuner();
        let other = !ctx.monsters(ctx.me).is_empty() || ctx.hand().into_iter().any(small);
        (ctx.data(code).is_tuner() && other).then_some(None)
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let search = t.decision.hint == Hint::AddToHand && m.at.controller == t.ctx.me && m.at.location == Location::Deck;
        (search && self.0.deck.searches()).then(|| self.0.outlook(t, t.ctx.canonical(m.code.unwrap_or(0))))
    }
}

/// A deck the planner knows nothing of.
#[derive(Clone, Default)]
pub struct Plain;

impl Deck for Plain {}

/// Level Eater comes out of the Graveyard for a Level of one that has five.
pub fn level_eater(w: &World, s: &State, out: &mut Vec<(Step, State)>) {
    if s.zones == 0 || !s.grave.contains(&LEVEL_EATER) {
        return;
    }
    let mut seen = Vec::new();
    for i in 0..s.field.len() {
        let from = s.field[i];
        if from.level < 5 || seen.contains(&from.code) {
            continue;
        }
        seen.push(from.code);
        let mut next = s.clone();
        next.take_grave(LEVEL_EATER);
        next.field[i].level -= 1;
        w.enter(&mut next, LEVEL_EATER, true);
        let step = Step::new(LEVEL_EATER, By::Grave).with(from.at);
        if s.hand.contains(&DOPPELWARRIOR) && next.zones > 0 {
            let mut both = next.clone();
            both.take_hand(DOPPELWARRIOR);
            w.enter(&mut both, DOPPELWARRIOR, true);
            out.push((step.clone(), both));
        }
        out.push((step, next));
    }
}
