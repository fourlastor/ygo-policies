//! Equip, Field and Continuous Spells that many themes share.

use ygo_policies::agent::{Outcome, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member};
use ygo_policies::generic::Generic;
use ygo_policies::tactics::{default_outcome, extra_deck_summon, synchro_worth};
use ygo_policies::{knowledge, lethal, staples, Strategy};

// Worn by a monster of ours.
const AXE_OF_DESPAIR: u32 = 40619825;
const AXE_OF_FOOLS: u32 = 19578592;
const BAOU: u32 = 68427465;
const BIG_BANG_SHOT: u32 = 61127349;
const BLACK_PENDANT: u32 = 65169794;
const CESTUS_OF_DAGLA: u32 = 28106077;
const CYCLON_LASER: u32 = 5494820;
const DARK_ENERGY: u32 = 4614116;
const FAIRY_METEOR_CRUSH: u32 = 97687912;
const FIGHTING_SPIRIT: u32 = 6178850;
const FUHMA_SHURIKEN: u32 = 9373534;
const GRAVITY_AXE_GRARL: u32 = 32022366;
const HORN_OF_THE_UNICORN: u32 = 64047146;
const INSECT_ARMOR_WITH_LASER_CANNON: u32 = 3492538;
const LIGHTNING_BLADE: u32 = 55226821;
const LUCKY_IRON_AXE: u32 = 34664411;
const MAGE_POWER: u32 = 83746708;
const MALEVOLENT_NUZZLER: u32 = 99597615;
const MURASAME_BLADE: u32 = 37684215;
const MYSTICAL_MOON: u32 = 36607978;
const NEOS_FORCE: u32 = 47274077;
const OPTI_CAMOUFLAGE_ARMOR: u32 = 44762290;
const PHOENIX_BLADE: u32 = 31423101;
const REPTILIANNE_RAGE: u32 = 91580102;
const RITUAL_WEAPON: u32 = 54351224;
const SALAMANDRA: u32 = 32268901;
const SEVEN_COMPLETED: u32 = 86198326;
const SHINE_PALACE: u32 = 82878489;
const SHOOTING_STAR_BOW_CEAL: u32 = 95638658;
const STEEL_SHELL: u32 = 2370081;
const SWORD_OF_DEEP_SEATED: u32 = 98495314;
const THORN_OF_MALICE: u32 = 65079854;
const TRYCE: u32 = 21900719;
const UNITED_WE_STAND: u32 = 56747793;
const UNSTABLE_EVOLUTION: u32 = 62991886;
const VYLON_COMPONENT: u32 = 55046718;
const VYLON_MATERIAL: u32 = 74657662;

// Put on a monster of theirs.
const DARKWORLD_SHACKLES: u32 = 83584898;
const EKIBYO_DRAKMORD: u32 = 69954399;
const FALLING_DOWN: u32 = 32919136;
const FLINT: u32 = 75560629;
const GERM_INFECTION: u32 = 24668830;
const MARK_OF_THE_ROSE: u32 = 45247637;
const MASK_OF_THE_ACCURSED: u32 = 56948373;
const NITRO_UNIT: u32 = 23842445;
const PARALYZING_POTION: u32 = 50152549;
const PESTILENCE: u32 = 62472614;
const SNATCH_STEAL: u32 = 45986603;

const ELEMENTAL_HERO_NEOS: u32 = 89943723;
const GEARTOWN: u32 = 37694547;
const TERRAFORMING: u32 = 73628505;

const GRADIUS: u32 = 10992251;

/// The least an Equip Spell has to bring to be played.
const ENOUGH: i32 = 300;

/// What an Equip Spell gives the monster of ours that wears it.
#[derive(Clone, Copy, Default)]
struct Boost {
    attack: i32,
    /// It may attack the player past the monsters before it.
    direct: bool,
    /// It may attack twice a turn.
    twice: bool,
    /// Its attacks on Defense Position monsters do damage.
    piercing: bool,
    /// It fetches a card when it goes from the field to the Graveyard.
    fetches: bool,
    /// What the card costs us besides itself.
    price: i32,
}

/// What this Equip Spell would do for this monster of ours, which it fits.
fn boost(ctx: &Ctx, code: u32, wearer: &CardView) -> Option<Boost> {
    let data = ctx.view_data(wearer);
    let race = |r: u32| data.race & r != 0;
    let attribute = |a: u32| data.attribute & a != 0;
    let faces = |player: u8| ctx.monsters(player).into_iter().filter(|c| c.position.face_up).count() as i32;
    let plus = |attack: i32| Some(Boost { attack, ..Boost::default() });
    let fits = |fits: bool, attack: i32| if fits { plus(attack) } else { None };
    match code {
        AXE_OF_DESPAIR => plus(1000),
        // It silences its wearer and burns us every turn.
        AXE_OF_FOOLS => Some(Boost { attack: 1000, price: if data.is(types::EFFECT) { 500 } else { 250 }, ..Boost::default() }),
        BAOU => Some(Boost { attack: 500, price: 500, ..Boost::default() }),
        BIG_BANG_SHOT => Some(Boost { attack: 400, piercing: true, ..Boost::default() }),
        BLACK_PENDANT | GRAVITY_AXE_GRARL | LUCKY_IRON_AXE | SWORD_OF_DEEP_SEATED => plus(500),
        CESTUS_OF_DAGLA => fits(race(races::FAIRY), 500),
        CYCLON_LASER => fits(ctx.is(wearer, GRADIUS), 300),
        DARK_ENERGY => fits(race(races::FIEND), 300),
        FAIRY_METEOR_CRUSH => Some(Boost { piercing: true, ..Boost::default() }),
        FIGHTING_SPIRIT => plus(300 * ctx.monsters(ctx.opp).len() as i32),
        FUHMA_SHURIKEN => fits(data.in_set(0x2b), 700),
        HORN_OF_THE_UNICORN | MALEVOLENT_NUZZLER => plus(700),
        INSECT_ARMOR_WITH_LASER_CANNON => fits(race(races::INSECT), 700),
        LIGHTNING_BLADE => fits(race(races::WARRIOR), 800),
        MAGE_POWER => plus(500 * (ctx.spell_traps(ctx.me).len() as i32 + 1)),
        MURASAME_BLADE => fits(race(races::WARRIOR), 800),
        MYSTICAL_MOON => fits(race(races::BEAST_WARRIOR), 300),
        NEOS_FORCE => fits(ctx.is(wearer, ELEMENTAL_HERO_NEOS), 800),
        OPTI_CAMOUFLAGE_ARMOR if wearer.level == 1 => Some(Boost { direct: true, ..Boost::default() }),
        PHOENIX_BLADE => fits(race(races::WARRIOR), 300),
        REPTILIANNE_RAGE => plus(800),
        RITUAL_WEAPON => fits(data.is(types::RITUAL) && wearer.level <= 6, 1500),
        SALAMANDRA => fits(attribute(attributes::FIRE), 700),
        SEVEN_COMPLETED => fits(race(races::MACHINE), 700),
        SHINE_PALACE => fits(attribute(attributes::LIGHT), 700),
        SHOOTING_STAR_BOW_CEAL => Some(Boost { attack: -1000, direct: true, ..Boost::default() }),
        STEEL_SHELL => fits(attribute(attributes::WATER), 400),
        THORN_OF_MALICE if race(races::PLANT) => Some(Boost { attack: 600, piercing: true, ..Boost::default() }),
        TRYCE => Some(Boost { attack: -500, twice: true, price: 500, ..Boost::default() }),
        UNITED_WE_STAND => plus(800 * faces(ctx.me)),
        UNSTABLE_EVOLUTION if ctx.my_lp() < ctx.opp_lp() => plus(2400 - data.attack),
        VYLON_COMPONENT if data.in_set(0x30) => Some(Boost { piercing: true, fetches: true, ..Boost::default() }),
        VYLON_MATERIAL if data.in_set(0x30) => Some(Boost { attack: 600, fetches: true, ..Boost::default() }),
        _ => None,
    }
}

/// Is this Equip Spell put on a monster of theirs?
fn is_burden(ctx: &Ctx, code: u32) -> bool {
    match code {
        DARKWORLD_SHACKLES | EKIBYO_DRAKMORD | FALLING_DOWN | FLINT | GERM_INFECTION | MARK_OF_THE_ROSE | MASK_OF_THE_ACCURSED
        | NITRO_UNIT | PARALYZING_POTION | PESTILENCE | SNATCH_STEAL => true,
        UNSTABLE_EVOLUTION => ctx.my_lp() > ctx.opp_lp(),
        _ => false,
    }
}

/// What this Equip Spell does to this monster of theirs.
fn burden(t: &Turn, code: u32, card: &CardView) -> i32 {
    let ctx = t.ctx;
    if !ctx.reaches(card, code, true, false) {
        return 0;
    }
    let threat = ctx.threat(card);
    match code {
        // Battle has to destroy its wearer for the damage.
        NITRO_UNIT => if staples::battle_takes(t, card) { card.attack } else { 0 },
        UNSTABLE_EVOLUTION => (ctx.view_data(card).attack - 1000).min(threat),
        FALLING_DOWN | MARK_OF_THE_ROSE | SNATCH_STEAL => threat,
        // What battle takes anyway needs no card.
        _ => if staples::battle_takes(t, card) { threat / 4 } else { threat },
    }
}

/// What this Equip Spell brings us on this monster of ours, in ATK.
fn gain(t: &Turn, wearer: &CardView, given: Boost) -> i32 {
    let ctx = t.ctx;
    let grown = CardView { attack: (wearer.attack + given.attack).max(0), ..wearer.clone() };
    let theirs = ctx.monsters(ctx.opp);
    let mut gain = 0;
    if ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.can_attack(wearer) && ctx.attack_locks().is_empty() {
        let ours = lethal::attackers(&ctx);
        let mut with: Vec<CardView> = ours.iter().map(|c| if c.at == wearer.at { grown.clone() } else { c.clone() }).collect();
        if given.twice {
            with.push(CardView { at: CardRef { sequence: 100, ..grown.at }, ..grown.clone() });
        }
        let seen = theirs.iter().all(|c| c.position.face_up || c.known());
        let ends = seen && lethal::blows(&ctx, &with, &[]).is_some() && lethal::blows(&ctx, &ours, &[]).is_none();
        if ends || given.direct && !theirs.is_empty() && grown.attack >= ctx.opp_lp() {
            return 10_000;
        }
        if theirs.is_empty() {
            gain = if given.twice { grown.attack * 2 - wearer.attack } else { given.attack };
        } else if given.direct {
            gain = grown.attack;
        }
        for target in &theirs {
            let beats = matches!(default_outcome(&ctx, &grown, target, 0), Outcome::Win { trick: false });
            // More damage from an attack it makes anyway.
            if beats && target.position.face_up && target.position.attack {
                gain = gain.max(given.attack);
            }
            // A monster of theirs that nothing of ours beats as it stands.
            if beats && target.known() && !staples::battle_takes(t, target) {
                gain = gain.max(ctx.threat(target));
            }
            if beats && given.piercing && target.known() && !target.position.attack {
                gain = gain.max(grown.attack - target.defense);
            }
        }
    }
    // It stands up to what would run it over next turn.
    let best = ctx.opp_best_attack();
    if wearer.position.attack && wearer.attack <= best && best < grown.attack {
        gain = gain.max(800);
    }
    // Sent to the Graveyard from the field it fetches another one.
    if given.fetches {
        gain = gain.max(ENOUGH);
    }
    gain - given.price
}

/// The monster of ours this Equip Spell does the most for, and how much.
fn best_wearer(t: &Turn, code: u32) -> Option<(i32, CardRef)> {
    let ctx = t.ctx;
    ctx.monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up)
        .filter_map(|c| boost(&ctx, code, c).map(|given| (gain(t, c, given), c.attack, c.at)))
        .max_by_key(|(gain, attack, _)| (*gain, *attack))
        .map(|(gain, _, at)| (gain, at))
}

/// The monster of theirs this Equip Spell does the most to, and how much.
fn best_victim(t: &Turn, code: u32) -> Option<(i32, CardRef)> {
    let ctx = t.ctx;
    // A seat is not told which monster wears which card: one for each.
    let holds = |c: &&CardView| c.position.face_up && c.code.map_or(false, |worn| is_burden(&ctx, ctx.canonical(worn)));
    let held = ctx.spell_traps(ctx.me).into_iter().filter(holds).count();
    if held >= ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).count() {
        return None;
    }
    ctx.monsters(ctx.opp)
        .into_iter()
        .filter(|c| c.position.face_up)
        .map(|c| (burden(t, code, c), c.at))
        .max_by_key(|(worth, _)| *worth)
        .filter(|(worth, _)| *worth > 0)
}

/// An Equip Spell of ours not yet played: its code.
fn unplayed(t: &Turn, choice: &Choice) -> Option<u32> {
    let code = t.ctx.canonical(choice.code()?);
    let at = choice.at()?;
    let played = at.location == Location::SpellTrapZone && t.view(choice).map_or(false, |c| c.position.face_up);
    let ours = matches!(at.location, Location::Hand | Location::SpellTrapZone) && !played;
    (choice.kind == ChoiceKind::Activate && ours && t.ctx.data(code).is(types::EQUIP)).then_some(code)
}

/// Is this Equip Spell one the table above knows?
fn is_known(ctx: &Ctx, code: u32) -> bool {
    is_burden(ctx, code)
        || matches!(
            code,
            AXE_OF_DESPAIR | AXE_OF_FOOLS | BAOU | BIG_BANG_SHOT | BLACK_PENDANT | CESTUS_OF_DAGLA | CYCLON_LASER | DARK_ENERGY
                | FAIRY_METEOR_CRUSH | FIGHTING_SPIRIT | FUHMA_SHURIKEN | GRAVITY_AXE_GRARL | HORN_OF_THE_UNICORN
                | INSECT_ARMOR_WITH_LASER_CANNON | LIGHTNING_BLADE | LUCKY_IRON_AXE | MAGE_POWER | MALEVOLENT_NUZZLER | MURASAME_BLADE
                | MYSTICAL_MOON | NEOS_FORCE | OPTI_CAMOUFLAGE_ARMOR | PHOENIX_BLADE | REPTILIANNE_RAGE | RITUAL_WEAPON | SALAMANDRA
                | SEVEN_COMPLETED | SHINE_PALACE | SHOOTING_STAR_BOW_CEAL | STEEL_SHELL | SWORD_OF_DEEP_SEATED | THORN_OF_MALICE | TRYCE
                | UNITED_WE_STAND | UNSTABLE_EVOLUTION | VYLON_COMPONENT | VYLON_MATERIAL
        )
}

/// The best use of this Equip Spell now, and what it brings.
fn best_use(t: &Turn, code: u32) -> Option<(i32, CardRef)> {
    if is_burden(&t.ctx, code) { best_victim(t, code) } else { best_wearer(t, code) }
}

/// How much we want this Equip Spell in the hand: what it would bring now,
/// or the ATK it gives a monster to come.
pub fn worth(t: &Turn, code: u32) -> i32 {
    let ctx = t.ctx;
    let later = match code {
        AXE_OF_DESPAIR | UNITED_WE_STAND | MAGE_POWER => 1000,
        MURASAME_BLADE | LIGHTNING_BLADE | REPTILIANNE_RAGE => 800,
        HORN_OF_THE_UNICORN | MALEVOLENT_NUZZLER | FUHMA_SHURIKEN | SHINE_PALACE | SALAMANDRA | SEVEN_COMPLETED => 700,
        DARKWORLD_SHACKLES | EKIBYO_DRAKMORD => 900,
        _ => 300,
    };
    later + best_use(t, code).map_or(0, |(brings, _)| brings.max(0))
        - 600 * ctx.hand().iter().filter(|c| ctx.is(c, code)).count() as i32
}

/// This monster of ours is about to be the material of a Synchro Summon: what
/// it wears would go with it.
fn is_material(t: &Turn, at: CardRef) -> bool {
    let ctx = t.ctx;
    let Some(card) = ctx.card(at).filter(|c| c.at.controller == ctx.me && !ctx.view_data(c).is_extra()) else { return false };
    let tuner = |c: &CardView| ctx.view_data(c).is_tuner();
    let pairs = |c: &CardView| c.at != at && c.position.face_up && tuner(c) != tuner(card) && synchro_worth(&Equips, &ctx, c.level + card.level).is_some();
    ctx.monsters(ctx.me).into_iter().any(pairs) && extra_deck_summon(&Generic, t).is_some()
}

#[derive(Clone, Default)]
pub struct Equips;

impl Equips {
    /// The best of our Equip Spells now, if it brings at least so much.
    fn equip(&self, t: &mut Turn, least: i32) -> Option<usize> {
        let ctx = t.ctx;
        let (_, i, target) = t
            .choices()
            .filter(|(i, _)| t.fresh(*i))
            .filter_map(|(i, c)| unplayed(t, c).filter(|code| is_known(&ctx, *code) && !ctx.wasted(*code)).map(|code| (i, code)))
            .filter_map(|(i, code)| best_use(t, code).map(|(brings, at)| (brings, i, at)))
            .filter(|(brings, _, at)| *brings >= least && (*brings >= 10_000 || !is_material(t, *at)))
            .max_by_key(|(brings, _, _)| *brings)?;
        t.pick_targeting(i, vec![target])
    }
}

impl Strategy for Equips {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let (Some(code), Some(at), ChoiceKind::Activate) = (choice.code(), choice.at(), choice.kind) else { return false };
        let code = ctx.canonical(code);
        // Back on top of the Deck it costs a monster, and our next draw.
        if code == AXE_OF_DESPAIR && at.location == Location::Graveyard {
            return true;
        }
        // The same Field Spell again: the first would go for nothing.
        if at.location == Location::Hand && ctx.data(code).is(types::FIELD) && code != GEARTOWN {
            return ctx.spell_traps(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, code));
        }
        // With no monster to wear it, it would go on one of theirs.
        unplayed(t, choice).map_or(false, |code| is_known(&ctx, code) && best_use(t, code).map_or(true, |(brings, _)| brings < ENOUGH))
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        // What ends the duel comes before anything else.
        self.equip(t, 10_000)
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        self.equip(t, ENOUGH)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(t.memory.last_activated?);
        // Another Field Spell than the one that is up, or in the hand.
        if code == TERRAFORMING && t.decision.hint == Hint::AddToHand {
            let field = ctx.canonical(member.code?);
            let held = ctx.in_hand(field) || ctx.face_up_on_field(ctx.me, field);
            return Some((knowledge::owner_worth(field).max(1000) - if held { 900 } else { 0 }) as f64);
        }
        if t.decision.hint != Hint::Equip || !ctx.data(code).is(types::EQUIP) {
            return None;
        }
        let ours = member.at.controller == ctx.me;
        if ours == is_burden(&ctx, code) {
            return Some(-100_000.0);
        }
        let card = ctx.card(member.at)?;
        if !ours {
            return Some(burden(t, code, card) as f64);
        }
        Some(boost(&ctx, code, card).map_or(0, |given| gain(t, card, given)) as f64 + 0.01 * card.attack as f64)
    }
}
