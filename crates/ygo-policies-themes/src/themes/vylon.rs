//! The `vylon` theme: a small Vylon Tuner and a LIGHT body are a LIGHT
//! Synchro Monster, and what it wears wins the duel.
//!
//! What the pilot does, in this order: Trident Warrior with a Level 3 Tuner
//! in the hand, or the Tuner beside a body that stands, is a Synchro Monster
//! at once. Vylon Epsilon and Seven Swords Warrior send a card they wear to
//! the Graveyard and destroy a monster, every turn: first the Vylon Spells,
//! which fetch the next one, then the Tuners that dress the Synchro Monster
//! they made. Vylon Delta waits in Defense Position and fetches in our End
//! Phase. Vylon Hept takes a worn Tuner off for the next Synchro Monster.
//! With Vylon Element face-up our own Spells break a Vylon Equip Card: its
//! search, a Tuner from the Deck and a card of theirs for one. Where the hand
//! holds Equip Spells instead, they go on the body that beats what stands
//! before it, as many as that takes.
use crate::shared::planner::{Body, By, Card, Deck, Gain, Planner, Rest, State, World};
use ygo_policies::agent::{Hostile, Outcome, Response, Turn};
use ygo_policies::cards::{attributes, races, types, CardData};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Position};
use ygo_policies::{staples, tactics, Strategy};
use crate::common::layers::When;

const ANCIENT_SACRED_WYVERN: u32 = 25958491;
const AVENGING_KNIGHT_PARSHATH: u32 = 69514125;
const BIG_BANG_SHOT: u32 = 61127349;
const BLACK_PENDANT: u32 = 65169794;
const BLACK_ROSE_DRAGON: u32 = 73580471;
const CESTUS_OF_DAGLA: u32 = 28106077;
const CYBER_DRAGON: u32 = 70095154;
const DARKWORLD_SHACKLES: u32 = 83584898;
const DOUBLE_CYCLONE: u32 = 75652080;
const EKIBYO_DRAKMORD: u32 = 69954399;
const FAIRY_ARCHER: u32 = 48742406;
const FIGHTING_SPIRIT: u32 = 6178850;
const GENEX_NEUTRON: u32 = 19182751;
const GRAVITY_AXE_GRARL: u32 = 32022366;
const LEVEL_WARRIOR: u32 = 97385276;
const LIGHT_END_DRAGON: u32 = 25132288;
const LIGHTNING_WARRIOR: u32 = 87259077;
const LUCKY_IRON_AXE: u32 = 34664411;
const MAGE_POWER: u32 = 83746708;
const MAGICAL_ANDROID: u32 = 43385557;
const MAHA_VAILO: u32 = 93013676;
const MASK_OF_THE_ACCURSED: u32 = 56948373;
const POWER_TOOL_DRAGON: u32 = 2403771;
const RELEASE_RESTRAINT_WAVE: u32 = 98847704;
const SEVEN_SWORDS_WARRIOR: u32 = 43366227;
const SHINE_PALACE: u32 = 82878489;
const SUNLIGHT_UNICORN: u32 = 10321588;
const TRIDENT_WARRIOR: u32 = 20474741;
const TRUST_GUARDIAN: u32 = 87319876;
const UNITED_WE_STAND: u32 = 56747793;
const URGENT_TUNING: u32 = 94634433;
const ROYAL_DECREE: u32 = 51452091;
const VYLON_ALPHA: u32 = 56768355;
const VYLON_COMPONENT: u32 = 55046718;
const VYLON_CUBE: u32 = 41431329;
const VYLON_DELTA: u32 = 45215453;
const VYLON_ELEMENT: u32 = 92035412;
const VYLON_EPSILON: u32 = 75779210;
const VYLON_HEPT: u32 = 168917;
const VYLON_MATERIAL: u32 = 74657662;
const VYLON_OHM: u32 = 5237827;
const VYLON_OMEGA: u32 = 93157004;
const VYLON_PRISM: u32 = 74064212;
const VYLON_SIGMA: u32 = 48370501;
const VYLON_STELLA: u32 = 38679204;
const VYLON_TETRA: u32 = 1281505;

const SET_VYLON: u16 = 0x30;

/// ATK an Equip Spell of ours gives a monster that may wear it, when `cards`
/// Spells and Traps and `bodies` face-up monsters of ours are on the field.
pub fn boost(ctx: &Ctx, gear: u32, wearer: &CardData, cards: usize, bodies: usize) -> i32 {
    let vylon = wearer.in_set(SET_VYLON);
    let given = match gear {
        VYLON_MATERIAL if vylon => 600,
        VYLON_COMPONENT if vylon => 0,
        BLACK_PENDANT | GRAVITY_AXE_GRARL | LUCKY_IRON_AXE => 500,
        CESTUS_OF_DAGLA if wearer.race & races::FAIRY != 0 => 500,
        BIG_BANG_SHOT => 400,
        SHINE_PALACE if wearer.attribute & attributes::LIGHT != 0 => 700,
        FIGHTING_SPIRIT => 300 * ctx.monsters(ctx.opp).len() as i32,
        MAGE_POWER => 500 * (cards as i32 + 1),
        UNITED_WE_STAND => 800 * bodies.max(1) as i32,
        _ => return -1,
    };
    given + if ctx.canonical(wearer.code) == MAHA_VAILO { 500 } else { 0 }
}

/// The Equip Spells in our hand this monster can wear, the strongest first,
/// and the ATK it has with as many of them as our field has room for.
pub fn arsenal(ctx: &Ctx, wearer: &CardData, attack: i32, stands: bool) -> (i32, Vec<u32>) {
    let cards = ctx.spell_traps(ctx.me).len();
    let room = 5usize.saturating_sub(cards);
    let bodies = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).count() + if stands { 0 } else { 1 };
    let mut gear: Vec<(i32, u32)> = ctx
        .hand_codes()
        .into_iter()
        .map(|code| ctx.canonical(code))
        .map(|code| (boost(ctx, code, wearer, cards, bodies), code))
        .filter(|(given, _)| *given > 0)
        .collect();
    gear.sort_by_key(|(given, _)| -given);
    gear.truncate(room);
    (attack + gear.iter().map(|(given, _)| given).sum::<i32>(), gear.into_iter().map(|(_, code)| code).collect())
}

/// The monster of theirs that nothing of ours beats as it stands, the worst
/// of them, and the number an attacker has to exceed.
pub fn obstacle<'a>(ctx: &Ctx<'a>) -> Option<(&'a CardView, i32)> {
    let ours = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && c.position.attack).map(|c| c.attack).max().unwrap_or(0);
    ctx.monsters(ctx.opp)
        .into_iter()
        .filter(|c| c.position.face_up && !ctx.battle_proof(c))
        .map(|c| (c, ctx.battle_stat(c)))
        .filter(|(_, stat)| *stat >= ours)
        .max_by_key(|(c, _)| ctx.threat(c))
}

/// Dress the attacker that, with Equip Spells of the hand, beats what none of
/// ours beats now.
pub fn arm(t: &mut Turn) -> Option<usize> {
    let ctx = t.ctx;
    if !ctx.main1() || !t.has(ChoiceKind::EnterBattle) || !ctx.attack_locks().is_empty() {
        return None;
    }
    let (_, stat) = obstacle(&ctx)?;
    let (wearer, gear) = ctx
        .monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up && ctx.can_attack(c))
        .filter_map(|c| {
            let (reach, gear) = arsenal(&ctx, ctx.view_data(c), c.attack, true);
            (reach > stat && !gear.is_empty()).then_some((reach, c, gear))
        })
        .max_by_key(|(reach, _, _)| *reach)
        .map(|(_, c, gear)| (c, gear))?;
    // One card that is enough, or the strongest first.
    let bodies = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).count();
    let given = |code: u32| boost(&ctx, code, ctx.view_data(wearer), ctx.spell_traps(ctx.me).len(), bodies);
    let enough = gear.iter().copied().filter(|code| wearer.attack + given(*code) > stat).min_by_key(|code| given(*code));
    let first = enough.or(gear.first().copied())?;
    let i = t.activate_from(first, Location::Hand)?;
    t.pick_targeting(i, vec![wearer.at])
}

/// Cards worn on our side of the field: Equip Spells and Tuners.
fn worn<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.spell_traps(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up && (ctx.view_data(c).is(types::EQUIP) || ctx.view_data(c).is_monster()))
        .collect()
}

/// What Epsilon or Seven Swords Warrior gives up when it sends this card: a
/// Vylon Spell fetches the next one.
fn price(code: u32) -> i32 {
    match code {
        VYLON_COMPONENT => 0,
        VYLON_MATERIAL => 100,
        BLACK_PENDANT => 200,
        VYLON_STELLA => 500,
        VYLON_PRISM => 600,
        VYLON_TETRA => 700,
        _ => 900,
    }
}

/// Is there something for Epsilon to spend, now or as soon as it stands?
fn has_gear(ctx: &Ctx) -> bool {
    !worn(ctx).is_empty()
        || ctx.hand_codes().iter().any(|code| ctx.data(*code).is(types::EQUIP))
        || ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && [VYLON_STELLA, VYLON_PRISM, VYLON_TETRA, VYLON_CUBE].iter().any(|k| ctx.is(c, *k)))
}

/// What this monster of the Extra Deck is worth to us as things stand.
fn extra_worth(ctx: &Ctx, code: u32) -> Option<i32> {
    let best = ctx.opp_best_attack();
    let theirs = !ctx.monsters(ctx.opp).is_empty();
    let gear = has_gear(ctx);
    let first = ctx.obs.turn == 1;
    Some(match code {
        VYLON_OMEGA => if theirs { 3500 } else { 3100 },
        VYLON_EPSILON => if gear { 3400 } else { 2900 },
        SEVEN_SWORDS_WARRIOR => if gear && theirs { 2950 } else { 2300 },
        POWER_TOOL_DRAGON => if best <= 2300 { 2750 } else { 2350 },
        // It attacks alone, dressed from the Deck.
        VYLON_SIGMA => if !first && best < 2500 { 2700 } else { 1900 },
        VYLON_DELTA => if best <= 2800 { 2650 } else { 2000 },
        AVENGING_KNIGHT_PARSHATH => 2650,
        LIGHT_END_DRAGON => 2600,
        LIGHTNING_WARRIOR => 2400,
        MAGICAL_ANDROID => 2400,
        VYLON_ALPHA => 2300,
        ANCIENT_SACRED_WYVERN => 2100 + (ctx.my_lp() - ctx.opp_lp()).clamp(-2000, 1500),
        _ => return None,
    })
}

/// The best Synchro Monster of this Level in our Extra Deck.
fn makes(ctx: &Ctx, level: u32) -> i32 {
    ctx.pile(ctx.me, Location::Extra)
        .into_iter()
        .filter_map(|c| c.code)
        .filter(|code| ctx.data(*code).is(types::SYNCHRO) && ctx.data(*code).level == level)
        .map(|code| extra_worth(ctx, ctx.canonical(code)).unwrap_or(ctx.data(code).attack - 200))
        .max()
        .unwrap_or(0)
}

/// The best Synchro Monster a Tuner of this Level makes with a body of ours.
fn with_body(ctx: &Ctx, tuner: u32) -> i32 {
    ctx.monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up && !ctx.view_data(c).is_tuner() && !ctx.view_data(c).is(types::SYNCHRO))
        .map(|c| makes(ctx, c.level + tuner))
        .max()
        .unwrap_or(0)
}

/// How much we want this card out of the Deck, or into the hand.
fn wanted(t: &Turn, code: u32) -> f64 {
    let ctx = t.ctx;
    let data = ctx.data(code);
    let held = ctx.hand().iter().filter(|c| ctx.is(c, code)).count() as f64;
    let vylon = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).in_set(SET_VYLON));
    let spends = ctx.face_up_on_field(ctx.me, VYLON_EPSILON) || ctx.face_up_on_field(ctx.me, SEVEN_SWORDS_WARRIOR);
    let stuck = obstacle(&ctx).is_some();
    let bodies = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).count().max(1) as f64;
    let worth = match code {
        VYLON_ELEMENT if !ctx.face_up_on_field(ctx.me, VYLON_ELEMENT) => 2600.0,
        VYLON_ELEMENT => 700.0,
        DARKWORLD_SHACKLES => if stuck { 2500.0 } else { 1500.0 },
        EKIBYO_DRAKMORD => if stuck { 2400.0 } else { 1100.0 },
        MASK_OF_THE_ACCURSED => if stuck { 2200.0 } else { 1300.0 },
        VYLON_MATERIAL => if spends { 2700.0 } else if vylon { 1700.0 } else { 1200.0 },
        VYLON_COMPONENT => if spends { 2300.0 } else { 900.0 },
        UNITED_WE_STAND => 800.0 * bodies + 300.0,
        MAGE_POWER => 500.0 * (ctx.spell_traps(ctx.me).len() as f64 + 1.0) + 200.0,
        SHINE_PALACE => 1000.0,
        BLACK_PENDANT => 950.0,
        VYLON_CUBE => 2800.0,
        VYLON_PRISM => 2600.0,
        VYLON_STELLA => 2500.0,
        TRUST_GUARDIAN => 2100.0,
        VYLON_TETRA => 1900.0,
        _ if data.is(types::EQUIP) => 600.0,
        _ => return staples::needed(&Plain, t, code),
    };
    worth - 900.0 * held
}

/// The judgement of cards without a word of ours: for [`staples::needed`].
struct Plain;
impl Strategy for Plain {}

#[derive(Clone, Default)]
pub struct Pilot;

const CARDS: &[Card] = &[
    // Sent to the Graveyard they fetch, or dress the Synchro Monster.
    Card::new(VYLON_CUBE, By::Material).gives(Gain::Fetches(|d| d.is(types::EQUIP))),
    Card::new(VYLON_STELLA, By::Material).gives(Gain::Worth(250)),
    Card::new(VYLON_PRISM, By::Material).gives(Gain::Worth(250)),
    Card::new(VYLON_TETRA, By::Material).gives(Gain::Worth(200)),
    Card::new(GENEX_NEUTRON, By::Summon).gives(Gain::Worth(300)),
];

/// What the planner cannot know of this deck.
#[derive(Clone)]
struct Mine;

impl Deck for Mine {
    fn cards(&self) -> &'static [Card] {
        CARDS
    }

    fn stands(&self, w: &World, s: &State, b: &Body) -> Option<f64> {
        let worth = extra_worth(&w.ctx, b.code)? as f64;
        // Sigma dresses itself only alone.
        Some(900.0 + 0.5 * worth + 0.3 * (b.attack - w.ctx.data(b.code).attack).max(0) as f64 - if b.code == VYLON_SIGMA && s.field.len() > 1 { 500.0 } else { 0.0 })
    }

    fn first(&self, t: &mut Turn) -> Option<usize> {
        Pilot.shoot(t)
    }
}

/// Trident Warrior, Vylon Element and Maha Vailo have plans of their own for
/// the bodies, which the planner does not see to the end. A list that plays
/// one Trident Warrior does not live from him.
fn tunes(ctx: &Ctx) -> bool {
    let copies = |code: u32| ctx.list.iter().filter(|c| ctx.canonical(**c) == code).count();
    copies(TRIDENT_WARRIOR) < 2 && copies(VYLON_ELEMENT) == 0 && copies(MAHA_VAILO) == 0
}

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::new(When(Planner::new(Mine), tunes)), Box::<Pilot>::default(), Box::new(When(Rest(Planner::new(Mine)), tunes))]))
}

impl Pilot {
    /// Epsilon or Seven Swords Warrior sends a card it wears and destroys a
    /// monster.
    fn shoot(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for shooter in [VYLON_EPSILON, SEVEN_SWORDS_WARRIOR] {
            if ctx.effects_drained() || !ctx.face_up_on_field(ctx.me, shooter) || t.memory.activated.contains(&shooter) {
                continue;
            }
            let Some(target) = ctx
                .monsters(ctx.opp)
                .into_iter()
                .filter(|c| ctx.reaches(c, shooter, true, true))
                .max_by_key(|c| (!staples::battle_takes(t, c), ctx.threat(c)))
            else {
                continue;
            };
            let taken = staples::battle_takes(t, target);
            let least = |gear: Vec<u32>| gear.into_iter().filter(|code| !taken || price(*code) <= 200).min_by_key(|code| price(*code));
            let ready = t.activate_from(shooter, Location::MonsterZone);
            let dressed = least(worn(&ctx).iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).collect());
            let hand = least(ctx.hand_codes().into_iter().map(|c| ctx.canonical(c)).filter(|c| {
                matches!(*c, VYLON_COMPONENT | VYLON_MATERIAL if shooter == VYLON_EPSILON)
                    || matches!(*c, BLACK_PENDANT | SHINE_PALACE | LUCKY_IRON_AXE | BIG_BANG_SHOT | FIGHTING_SPIRIT) && ctx.data(*c).is(types::EQUIP)
            }).collect());
            // A Vylon Spell from the hand goes before a Tuner that is worn.
            if let Some(code) = hand.filter(|code| dressed.map_or(true, |worn| price(worn) > price(*code) + 200)) {
                let wearer = ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, shooter))?;
                if let Some(i) = t.activate_from(code, Location::Hand) {
                    return t.pick_targeting(i, vec![wearer.at]);
                }
            }
            if let (Some(i), Some(_)) = (ready, dressed) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        None
    }

    /// Our own Spells break a Vylon Equip Card: it fetches the next Vylon
    /// Spell, and Vylon Element brings a Tuner.
    fn engine(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let elements = ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, VYLON_ELEMENT)).count();
        if elements < 2 && ctx.spell_traps(ctx.me).len() < 4 {
            if let Some(i) = t.activate_from(VYLON_ELEMENT, Location::Hand) {
                return t.pick(i);
            }
        }
        let breakers = [DOUBLE_CYCLONE, RELEASE_RESTRAINT_WAVE];
        if !breakers.iter().any(|code| t.activate(*code).is_some() || ctx.in_hand(*code)) {
            return None;
        }
        let theirs = ctx.spell_traps(ctx.opp);
        let set = ctx.set_backrow(ctx.opp).len();
        let bait = worn(&ctx).into_iter().filter(|c| [VYLON_MATERIAL, VYLON_COMPONENT].iter().any(|k| ctx.is(c, *k))).min_by_key(|c| ctx.is(c, VYLON_COMPONENT));
        let body = ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.view_data(c).in_set(SET_VYLON));
        match (bait, body) {
            (Some(bait), _) => {
                if set >= 2 || set >= 1 && elements > 0 {
                    if let Some(i) = t.activate(RELEASE_RESTRAINT_WAVE) {
                        return t.pick_targeting(i, vec![bait.at]);
                    }
                }
                if let (Some(i), Some(prey)) = (t.activate(DOUBLE_CYCLONE), theirs.into_iter().max_by_key(|c| ctx.threat(c))) {
                    return t.pick_targeting(i, vec![bait.at, prey.at]);
                }
                None
            }
            (None, Some(body)) if !theirs.is_empty() => {
                let i = t.activate_from(VYLON_MATERIAL, Location::Hand).or_else(|| t.activate_from(VYLON_COMPONENT, Location::Hand))?;
                t.pick_targeting(i, vec![body.at])
            }
            _ => None,
        }
    }

    /// The hand and the field hold the whole of it but the body.
    fn breaks(&self, ctx: &Ctx) -> bool {
        let has = |codes: &[u32]| codes.iter().any(|code| ctx.in_hand(*code));
        (ctx.face_up_on_field(ctx.me, VYLON_ELEMENT) || ctx.in_hand(VYLON_ELEMENT))
            && has(&[VYLON_MATERIAL, VYLON_COMPONENT])
            && has(&[DOUBLE_CYCLONE, RELEASE_RESTRAINT_WAVE])
            && !ctx.spell_traps(ctx.opp).is_empty()
    }

    /// Vylon Hept takes a worn Tuner off, and the two are a Synchro Monster.
    fn undress(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let i = t.activate_from(VYLON_HEPT, Location::MonsterZone)?;
        // An open field is attacked first, by the bodies that stand.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.monsters(ctx.opp).is_empty() {
            return None;
        }
        let tuner = worn(&ctx)
            .into_iter()
            .filter(|c| ctx.view_data(c).is_tuner())
            .max_by_key(|c| makes(&ctx, 4 + ctx.view_data(c).level))?;
        (makes(&ctx, 4 + ctx.view_data(tuner).level) >= 2300).then(|| t.pick_targeting(i, vec![tuner.at]))?
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            VYLON_CUBE => 2300,
            VYLON_PRISM => 2200,
            VYLON_STELLA => 2100,
            VYLON_MATERIAL => 1500,
            VYLON_ELEMENT => 2400,
            _ => return extra_worth(ctx, code),
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|code| ctx.canonical(code)) else { return false };
        match (choice.kind, code) {
            // Delta fetches a card every turn, behind 2800 DEF.
            (ChoiceKind::Attack, VYLON_DELTA) => false,
            // Their use is planned above, on what is ours.
            (ChoiceKind::Activate, DOUBLE_CYCLONE | RELEASE_RESTRAINT_WAVE) => {
                !worn(&ctx).iter().any(|c| ctx.view_data(c).is(types::EQUIP))
            }
            (ChoiceKind::Activate, VYLON_ELEMENT) => {
                choice.at().map(|at| at.location) == Some(Location::Hand) && ctx.spell_traps(ctx.me).len() >= 4
            }
            _ => false,
        }
    }

    fn flips_for_synchro(&self) -> bool {
        true
    }

    fn set_spell_trap(&self, _: &Turn, code: u32) -> Option<bool> {
        // It breaks a card of ours in our own turn.
        (code == DOUBLE_CYCLONE).then_some(false)
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate(ROYAL_DECREE).filter(|_| !ctx.set_backrow(ctx.opp).is_empty() && !ctx.face_up_on_field(ctx.me, ROYAL_DECREE)) {
            return t.pick(i);
        }
        if let Some(i) = self.shoot(t) {
            return Some(i);
        }
        if let Some(i) = self.engine(t) {
            return Some(i);
        }
        // The body that comes for nothing stands before the Tuner is Summoned.
        for code in [CYBER_DRAGON, LEVEL_WARRIOR] {
            let tuner = ctx.hand_codes().iter().any(|c| ctx.data(*c).is_tuner());
            if code == CYBER_DRAGON || tuner && !ctx.obs.summon_used {
                if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(code), Some(Location::Hand)) {
                    return t.pick(i);
                }
            }
        }
        for code in [POWER_TOOL_DRAGON, SUNLIGHT_UNICORN] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = self.undress(t) {
            return Some(i);
        }
        // Delta to Defense Position, where it fetches.
        let turned = t.find_where(|c| {
            c.kind == ChoiceKind::ChangePosition
                && c.at().and_then(|at| ctx.card(at)).map_or(false, |v| v.position.face_up && v.position.attack && ctx.is(v, VYLON_DELTA))
        });
        if let Some(i) = turned {
            return t.pick(i);
        }
        // Their best monster is laid in chains before ours is Summoned.
        if let Some((prey, _)) = obstacle(&ctx).filter(|(c, _)| ctx.reaches(c, DARKWORLD_SHACKLES, true, false)) {
            for code in [DARKWORLD_SHACKLES, EKIBYO_DRAKMORD, MASK_OF_THE_ACCURSED] {
                if let Some(i) = t.activate_from(code, Location::Hand) {
                    return t.pick_targeting(i, vec![prey.at]);
                }
            }
        }
        arm(t)
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // 400 for each LIGHT monster, where her attack would do no more.
        let i = t.activate_from(FAIRY_ARCHER, Location::MonsterZone)?;
        let light = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && ctx.view_data(c).attribute & attributes::LIGHT != 0).count();
        let open = ctx.monsters(ctx.opp).is_empty() && ctx.own_attack_locks().is_empty() && ctx.main1() && t.has(ChoiceKind::EnterBattle);
        (!open || light >= 4).then(|| t.pick(i))?
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        let data = ctx.data(code);
        let up = c.kind == ChoiceKind::NormalSummon;
        let hand = |pred: &dyn Fn(&CardData) -> bool| ctx.hand_codes().iter().any(|code| pred(ctx.data(*code)));
        // The Equip Spells of the hand on this body beat what stands there.
        let armed = obstacle(&ctx).filter(|_| up && data.tributes() == 0 && ctx.main1() && ctx.obs.turn > 1).and_then(|(_, stat)| {
            let (reach, gear) = arsenal(&ctx, data, data.attack, false);
            (data.attack <= stat && reach > stat && !gear.is_empty()).then_some(reach as f64)
        });
        if data.is_tuner() {
            let made = with_body(&ctx, data.level);
            return Some(match up {
                true if made >= 2300 => Some(4000.0 + made as f64 / 10.0 + if code == VYLON_CUBE { 60.0 } else { 0.0 }),
                // Alone it attacks an open field, and waits there for its body.
                true => armed.map(|reach| 3500.0 + reach / 100.0).or_else(|| {
                    let best = ctx.opp_best_attack();
                    let way = ctx.monsters(ctx.opp).is_empty() || best > 0 && best < data.attack;
                    (way && ctx.main1() && ctx.obs.turn > 1).then_some(900.0 + data.attack as f64 / 10.0)
                }),
                // Alone it only holds the field for a turn.
                false if ctx.monsters(ctx.me).is_empty() => Some(200.0 + data.defense as f64 / 10.0),
                false => None,
            });
        }
        // Before a stronger monster a body waits face-down for its Tuner.
        let outclassed = data.tributes() == 0 && data.attack < ctx.opp_best_attack();
        if !up {
            return (outclassed && !data.is(types::FLIP)).then(|| Some(1200.0 + data.defense as f64 / 10.0));
        }
        if let Some(reach) = armed {
            return Some(Some(3700.0 + reach / 100.0));
        }
        match code {
            TRIDENT_WARRIOR if hand(&|d| d.is_tuner() && d.level == 3) && ctx.free_monster_zones(ctx.me) >= 2 => Some(Some(4700.0)),
            VYLON_HEPT if worn(&ctx).iter().any(|c| ctx.view_data(c).is_tuner() && makes(&ctx, 4 + ctx.view_data(c).level) >= 2300) => Some(Some(4600.0)),
            GENEX_NEUTRON if !hand(&|d| d.is_tuner()) => Some(Some(3500.0)),
            VYLON_OHM if ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).is(types::EQUIP)) => Some(Some(1900.0)),
            MAHA_VAILO if hand(&|d| d.is(types::EQUIP)) => Some(Some(2300.0)),
            _ if self.breaks(&ctx) && data.in_set(SET_VYLON) => Some(Some(4400.0)),
            _ if outclassed => Some(None),
            SUNLIGHT_UNICORN => Some(Some(2000.0)),
            _ => None,
        }
    }

    fn extra_summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        if code == BLACK_ROSE_DRAGON {
            return None;
        }
        let worth = extra_worth(&ctx, code)?;
        // An open field: the bodies attack, the Synchro Monster comes after.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.monsters(ctx.opp).is_empty() {
            let swing: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack.max(0)).sum();
            let hits = match code {
                VYLON_DELTA => 0,
                VYLON_SIGMA => 2500,
                _ => ctx.data(code).attack,
            };
            if swing >= hits {
                return Some(None);
            }
        }
        Some(Some(worth as f64))
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        // It destroys our own field with theirs.
        (t.ctx.canonical(c.code()?) == BLACK_ROSE_DRAGON).then(|| t.ctx.field_strength(t.ctx.opp) > t.ctx.field_strength(t.ctx.me) + 1800)
    }

    fn position(&self, _: &Turn, code: u32) -> Option<Position> {
        (code == VYLON_DELTA).then_some(Position::FACE_UP_DEFENSE)
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = t.ctx;
        if !ctx.is(card, VYLON_DELTA) || card.position.attack {
            return true;
        }
        let swing: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack.max(0)).sum();
        ctx.monsters(ctx.opp).is_empty() && swing + card.attack >= ctx.opp_lp()
    }

    fn attack_trick(&self, ctx: &Ctx, attacker: &CardView) -> i32 {
        // Alone it dresses itself from the Deck as it attacks.
        if ctx.is(attacker, VYLON_SIGMA) && ctx.monsters(ctx.me).len() == 1 && !ctx.effects_drained() {
            700
        } else {
            0
        }
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let one = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).count() == 1;
        let wears = |code: u32| one && worn(ctx).iter().any(|c| ctx.is(c, code));
        if !target.position.face_up || !(wears(VYLON_PRISM) || wears(VYLON_STELLA)) {
            return None;
        }
        let bonus = if wears(VYLON_PRISM) { 1000 } else { 0 };
        let grown = CardView { attack: attacker.attack + bonus, ..attacker.clone() };
        let outcome = tactics::default_outcome(ctx, &grown, target, 0);
        // What battles the bearer of Stella is destroyed after it.
        Some(match outcome {
            Outcome::Bounce if wears(VYLON_STELLA) => Outcome::Win { trick: false },
            other => other,
        })
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(i);
        let from = choice.at().map(|at| at.location);
        Some(match ctx.canonical(choice.code()?) {
            // Their traps are nothing from here on, and we hardly have any.
            ROYAL_DECREE => {
                let trap = matches!(t.hostile_top(), Hostile::Link(link) if ctx.data(link.code).is(types::TRAP));
                let set = ctx.my_turn() && !ctx.set_backrow(ctx.opp).is_empty();
                if (trap || set) && !ctx.face_up_on_field(ctx.me, ROYAL_DECREE) { Response::new(140.0) } else { Response::no() }
            }
            VYLON_CUBE | VYLON_MATERIAL | VYLON_COMPONENT if from == Some(Location::Graveyard) => Response::new(130.0),
            VYLON_ELEMENT if from == Some(Location::SpellTrapZone) => Response::new(125.0),
            VYLON_STELLA | VYLON_PRISM | VYLON_TETRA if from == Some(Location::Graveyard) => {
                if ctx.my_lp() > 1000 { Response::new(120.0) } else { Response::no() }
            }
            VYLON_DELTA | GENEX_NEUTRON | TRIDENT_WARRIOR | VYLON_SIGMA | SEVEN_SWORDS_WARRIOR => Response::new(120.0),
            // A new attacker once ours have attacked, or a body that would
            // fall becomes a Synchro Monster.
            URGENT_TUNING => {
                let done = ctx.my_turn() && !ctx.monsters(ctx.me).iter().any(|c| ctx.can_attack(c));
                if done || ctx.incoming_attack().is_some() { Response::new(85.0) } else { Response::no() }
            }
            // In their turn only for what it answers: our own card is broken
            // in our turn, when the Tuner it brings is a Synchro Monster.
            DOUBLE_CYCLONE => Response::no(),
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let subject = t.ctx.canonical(t.decision.subject?);
        match subject {
            VYLON_STELLA | VYLON_PRISM | VYLON_TETRA => Some(t.ctx.my_lp() > 1000),
            VYLON_CUBE | VYLON_DELTA | VYLON_ELEMENT | VYLON_MATERIAL | VYLON_COMPONENT | TRIDENT_WARRIOR => Some(true),
            _ => None,
        }
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(m.code?);
        let source = t.memory.last_activated.map(|code| ctx.canonical(code)).unwrap_or(0);
        let mine = m.at.controller == ctx.me;
        match t.decision.hint {
            Hint::SynchroMaterial if mine => {
                let data = ctx.data(code);
                let first = match code {
                    VYLON_CUBE => 2000.0,
                    VYLON_STELLA | VYLON_PRISM => 500.0,
                    GENEX_NEUTRON | TRIDENT_WARRIOR => 300.0,
                    _ => 0.0,
                };
                Some(first - data.attack.max(data.defense) as f64 / 10.0 - if data.is(types::SYNCHRO) { 3000.0 } else { 0.0 })
            }
            // Epsilon's cost.
            Hint::ToGraveyard if mine && m.at.location == Location::SpellTrapZone => Some(-price(code) as f64),
            _ if mine && source == SEVEN_SWORDS_WARRIOR && m.at.location == Location::SpellTrapZone => Some(5000.0 - price(code) as f64),
            // A Tuner that dresses the Synchro Monster it made.
            _ if mine && m.at.location == Location::MonsterZone && matches!(source, VYLON_STELLA | VYLON_PRISM | VYLON_TETRA) => {
                Some(match code {
                    VYLON_EPSILON => 5000.0,
                    SEVEN_SWORDS_WARRIOR => 4800.0,
                    _ => ctx.data(code).attack as f64,
                })
            }
            Hint::SpecialSummon if mine && matches!(source, VYLON_ELEMENT | TRIDENT_WARRIOR) => {
                Some(with_body(&ctx, ctx.data(code).level) as f64 + wanted(t, code) / 10.0)
            }
            Hint::Equip if mine && source == VYLON_SIGMA => {
                let cards = ctx.spell_traps(ctx.me).len();
                Some(boost(&ctx, code, ctx.data(VYLON_SIGMA), cards, 1) as f64 + if code == VYLON_MATERIAL { 150.0 } else { 0.0 })
            }
            _ if m.at.location == Location::Deck && mine && matches!(source, VYLON_SIGMA) => {
                let cards = ctx.spell_traps(ctx.me).len();
                Some(boost(&ctx, code, ctx.data(VYLON_SIGMA), cards, 1) as f64)
            }
            Hint::AddToHand | Hint::Confirm if mine && m.at.location == Location::Deck => Some(wanted(t, code)),
            _ => None,
        }
    }
}
