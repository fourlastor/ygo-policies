//! The `storm-cells` theme: LIGHT Thunder monsters, nothing alone and
//! everything in threes.
//!
//! What the pilot does, a list at a time; the cards say which one it holds.
//!
//! * Batterymen: what the turn can put on the field is counted first
//!   ([`cells`], [`reach`]). Charger or Battery Charger brings Batteryman AA
//!   when Inferno Reckless Summon can follow, else the 2100 of Fuel Cell;
//!   Short Circuit waits for three, and AAA for whatever she makes possible.
//! * Machines: the shared rules play the Gadgets, and Ultimate Offering more
//!   of them. Batteryman C comes only in the turn he wins ([`surge`]).
//! * Watts: Messenger of Peace, then those who attack directly; the second
//!   Watthopper closes the lock, and Inferno brings it at once.
//! * Thunderheads: bodies of 1900 behind Judgment of Thunder, Zaborg over
//!   what is spent, Rai-Jin only for the last attack.
//! * The Creator: by his Incarnate in one turn, or over Kaiser Sea Horse;
//!   then each turn the worst card of the hand for the best monster of the
//!   Graveyard ([`called`]). Thunder Dragon pays, The Creator never does.
//!
//! Below stand two hand-made strategies and the Synchro pilot of [`chaos`].
use ygo_policies::agent::{Response, Turn};
use ygo_policies::cards::{attributes, races};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::{batteryman::Batteryman, watt::Watt};
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{lethal, staples, Strategy};
use crate::common::battle::before_battle;
use crate::common::chaos;
use crate::common::copies::left;

const AA: u32 = 63142001;
const AAA: u32 = 47346845;
const BATTERY_CHARGER: u32 = 61181383;
const BATTLE_OF_THE_ELEMENTS: u32 = 60530944;
const CALCULATOR: u32 = 51196174;
const CELL_C: u32 = 19733961;
const CELL_D: u32 = 55401221;
const CHARGER: u32 = 83446909;
const CREATOR: u32 = 61505339;
const FUEL_CELL: u32 = 74730899;
const GOZEN_MATCH: u32 = 53334471;
const GREEN_GADGET: u32 = 41172955;
const HONEST: u32 = 37742478;
const INCARNATE: u32 = 97093037;
const INDUSTRIAL: u32 = 19441018;
const INFERNO: u32 = 12247206;
const JUDGMENT_OF_THUNDER: u32 = 85080048;
const KAISER_SEA_HORSE: u32 = 17444133;
const KURAZ: u32 = 57666212;
const LUMINOUS_SPARK: u32 = 81777047;
const MESSENGER: u32 = staples::MESSENGER_OF_PEACE;
const MICRO_CELL: u32 = 56839613;
const NYAN_NYAN: u32 = 70797118;
const ONE_FOR_ONE: u32 = 2295440;
const PACK: u32 = 61840587;
const POLYMERIZATION: u32 = 24094653;
const QUICK_CHARGER: u32 = 49479374;
const RAI_JIN: u32 = 37829468;
const RECYCLING_BATTERIES: u32 = 99995595;
const RED_GADGET: u32 = 86445415;
const SACRED_CRANE: u32 = 30914564;
const SANGA: u32 = 25955164;
const SANGAN: u32 = 26202165;
const SHINING_ANGEL: u32 = 95956346;
const SHORT_CIRCUIT: u32 = 75967082;
const SWORDS_OF_REVEALING_LIGHT: u32 = 72302403;
const THUNDER_DRAGON: u32 = 31786629;
const TWIN_HEADED: u32 = 54752875;
const ULTIMATE_OFFERING: u32 = 80604091;
const VOLTECH: u32 = 20529766;
const VYLON_CUBE: u32 = 41431329;
const VYLON_PRISM: u32 = 74064212;
const WATTBETTA: u32 = 18407024;
const WATTCHIMERA: u32 = 2772236;
const WATTDRAGONFLY: u32 = 97885363;
const WATTGIRAFFE: u32 = 402568;
const WATTHOPPER: u32 = 61380658;
const WATTKEEPER: u32 = 32061744;
const WATTKEY: u32 = 53193261;
const WATTPHEASANT: u32 = 81896771;
const YELLOW_GADGET: u32 = 13839120;
const ZABORG: u32 = 51945556;

const BATTERYMAN: u16 = 0x28;
const WATT: u16 = 0xe;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Batteryman>::default(), Box::<Watt>::default(), Box::<chaos::Pilot>::default()]))
}

fn name(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn battery(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).is_monster() && ctx.view_data(card).in_set(BATTERYMAN)
}

/// Face-up monsters of ours by this name.
fn up(ctx: &Ctx, code: u32) -> usize {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, code)).count()
}

/// Face-up Batterymen of ours.
fn cells(ctx: &Ctx) -> usize {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && battery(ctx, c)).count()
}

fn buried(ctx: &Ctx, code: u32) -> usize {
    ctx.count_in(ctx.me, Location::Graveyard, code)
}

fn held(ctx: &Ctx, code: u32) -> usize {
    ctx.count_in(ctx.me, Location::Hand, code)
}

fn is_set(ctx: &Ctx, code: u32) -> bool {
    ctx.spell_traps(ctx.me).into_iter().any(|c| !c.position.face_up && ctx.is(c, code))
}

/// Inferno Reckless Summon is at hand and has a monster of theirs to copy.
fn inferno(ctx: &Ctx) -> bool {
    let there = if ctx.my_turn() { ctx.in_hand(INFERNO) || is_set(ctx, INFERNO) } else { is_set(ctx, INFERNO) };
    there && ctx.monsters(ctx.opp).into_iter().any(|c| c.position.face_up)
}

/// Behind Messenger of Peace or the Swords their monsters do not attack.
fn walled(ctx: &Ctx) -> bool {
    ctx.face_up_on_field(ctx.me, MESSENGER) || ctx.face_up_on_field(ctx.me, SWORDS_OF_REVEALING_LIGHT) || up(ctx, WATTHOPPER) >= 2
}

/// Short Circuit would take two cards for one, or one that matters.
fn crowded(ctx: &Ctx) -> bool {
    let all = dearest(ctx);
    all.len() >= 2 || all.iter().map(|c| ctx.threat(c)).sum::<i32>() >= 1500
}

/// Their cards, dearest first.
fn dearest<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    let mut all: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).collect();
    all.sort_by_key(|c| -ctx.threat(c));
    all
}

/// Batterymen that can stand face-up on our field this turn.
fn reach(t: &Turn) -> usize {
    let ctx = t.ctx;
    let mut count = cells(&ctx);
    if t.has(ChoiceKind::NormalSummon) {
        let twin = held(&ctx, AAA) >= 1 && held(&ctx, AAA) + buried(&ctx, AAA) >= 2;
        let ours = ctx.monsters(ctx.me);
        let spare = ours.iter().any(|c| !(c.position.face_up && battery(&ctx, c)));
        let over = ctx.in_hand(CHARGER) && !ours.is_empty();
        let small = ctx.hand().into_iter().any(|c| battery(&ctx, c) && ctx.view_data(c).level <= 4);
        // Inferno finds the third of them.
        let third = inferno(&ctx) && held(&ctx, AAA) + buried(&ctx, AAA) + left(&ctx, AAA, 3) >= 3;
        count += if twin && third { 3 } else if twin || over && spare { 2 } else if over || small { 1 } else { 0 };
    }
    if t.activate(BATTERY_CHARGER).is_some() {
        count += 1;
    }
    if t.activate(PACK).is_some() {
        count += 2;
    }
    if count >= 2 {
        count += held(&ctx, FUEL_CELL);
    }
    count
}

/// Short Circuit is at hand, worth it, and three Batterymen can stand there.
fn circuit(t: &Turn) -> bool {
    let ctx = t.ctx;
    let there = ctx.in_hand(SHORT_CIRCUIT) || is_set(&ctx, SHORT_CIRCUIT);
    there && crowded(&ctx) && reach(t) >= 3
}

/// With `more` for each monster of ours that `helped` names, our attacks end
/// the duel; the one at `spent` attacks no more.
fn surge(ctx: &Ctx, more: i32, spent: Option<CardRef>, helped: impl Fn(&CardView) -> bool) -> bool {
    let attackers: Vec<CardView> = lethal::attackers(ctx).into_iter().filter(|c| Some(c.at) != spent).map(|c| if helped(&c) { CardView { attack: c.attack + more, ..c } } else { c }).collect();
    lethal::blows(ctx, &attackers, &[]).is_some()
}

fn machine(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).race & races::MACHINE != 0
}

/// The cheapest monster of ours to Tribute, and what it is worth.
fn cheapest<'a>(ctx: &Ctx<'a>) -> Option<(&'a CardView, i32)> {
    ctx.monsters(ctx.me).into_iter().map(|c| (c, spare(ctx, c))).min_by_key(|(_, w)| *w)
}

/// What one of ours is worth where it stands, as a Tribute or a cost.
fn spare(ctx: &Ctx, card: &CardView) -> i32 {
    match name(ctx, card) {
        MICRO_CELL => if card.position.face_up { 300 } else { 700 },
        AAA | CELL_C | WATTBETTA => 200,
        AA => if up(ctx, AA) >= 2 { 1000 * (2 * up(ctx, AA) as i32 - 1) } else { 500 },
        CELL_D => 900,
        KAISER_SEA_HORSE => 1100,
        INCARNATE => 1300,
        // They have found the next one.
        GREEN_GADGET | RED_GADGET | YELLOW_GADGET => 900,
        WATTHOPPER => if up(ctx, WATTHOPPER) >= 2 { 4000 } else { 300 },
        KURAZ => 1900,
        CREATOR => 5000,
        _ => card.attack.max(card.defense * 2 / 3).max(300),
    }
}

/// A discard: what lies better in the Graveyard goes first, The Creator last.
fn discard(ctx: &Ctx, code: u32) -> i32 {
    let more = held(ctx, code) > 1;
    let creates = up(ctx, CREATOR) > 0 || ctx.in_hand(CREATOR) || ctx.in_hand(staples::MONSTER_REBORN);
    match code {
        THUNDER_DRAGON => if more { 50 } else { 250 },
        KURAZ => if creates { -200 } else { 900 },
        SANGA => if creates { -100 } else { 600 },
        SACRED_CRANE => if creates { 100 } else { 900 },
        CREATOR => if more { 700 } else { 4000 },
        AA | AAA => if more { 700 } else { 1100 },
        CELL_C => 200,
        WATTHOPPER => 500,
        HONEST => 1700,
        INFERNO => if more { 500 } else { 1500 },
        LUMINOUS_SPARK | MESSENGER => if ctx.face_up_on_field(ctx.me, code) { 100 } else { 1300 },
        CALCULATOR => 600,
        _ => if more { 900 } else { 1200 },
    }
}

/// The monster that The Creator calls back, and what that is worth.
fn called<'a>(ctx: &Ctx<'a>) -> Option<(&'a CardView, i32)> {
    let ahead = ctx.main1();
    let theirs = dearest(ctx);
    let struck: i32 = theirs.iter().take(2).map(|c| ctx.threat(c)).sum();
    let worth = |c: &CardView| match name(ctx, c) {
        KURAZ => 1800 + struck,
        SACRED_CRANE => 2700,
        CREATOR => -1,
        INCARNATE => if ctx.in_hand(CREATOR) { 3500 } else { 1500 },
        TWIN_HEADED | SANGA => ctx.view_data(c).attack + if ahead { 300 } else { 0 },
        _ => ctx.view_data(c).attack.max(ctx.view_data(c).defense - 300),
    };
    ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).is_monster()).map(|c| (c, worth(c))).max_by_key(|(_, w)| *w)
}

/// What Kuraz destroys when he arrives: two of theirs.
fn struck(ctx: &Ctx) -> Vec<CardRef> {
    dearest(ctx).into_iter().filter(|c| ctx.threat(c) >= 600).take(2).map(|c| c.at).collect()
}

/// What would go if each of them kept monsters of one Attribute only.
fn divided(ctx: &Ctx) -> i32 {
    let theirs: Vec<_> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).collect();
    let all: i32 = theirs.iter().map(|c| ctx.threat(c)).sum();
    let kept = theirs.iter().map(|c| theirs.iter().filter(|o| ctx.view_data(o).attribute == ctx.view_data(c).attribute).map(|o| ctx.threat(o)).sum::<i32>()).max().unwrap_or(0);
    all - kept
}

impl Pilot {
    /// The small monster of ours that has just been Special Summoned. The
    /// Summon of an effect is forgotten with its chain: then it is the one we
    /// would have brought.
    fn arrived(t: &Turn) -> u32 {
        let ctx = t.ctx;
        let seen = ctx.obs.event_cards.iter().filter(|(at, _)| at.controller == ctx.me).find_map(|(at, _)| ctx.card(*at)).map(|c| name(&ctx, c));
        let brought = || {
            let mut small: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.attack <= 1500).collect();
            let rank = |c: &CardView| [AA, WATTHOPPER, CELL_C, WATTGIRAFFE, WATTPHEASANT, AAA].iter().position(|k| ctx.is(c, *k)).unwrap_or(9);
            small.sort_by_key(|c| rank(c));
            small.first().map_or(0, |c| name(&ctx, c))
        };
        seen.unwrap_or_else(brought)
    }

    /// The Batteryman that Battery Charger calls back, if that is worth 500.
    fn recharged(t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        let ahead = before_battle(t);
        let grave = |code: u32| ctx.graveyard(ctx.me).into_iter().find(|c| ctx.is(c, code)).map(|c| c.at);
        if ctx.my_lp() <= 700 {
            return None;
        }
        if inferno(&ctx) && ctx.free_monster_zones(ctx.me) >= 3 {
            if let Some(at) = grave(AA) {
                return Some(at);
            }
        }
        // Batteryman C ends the duel, alone or with two more.
        if let Some(at) = grave(CELL_C) {
            let count = if inferno(&ctx) && ctx.free_monster_zones(ctx.me) >= 3 { 3 } else { 1 };
            if ahead && surge(&ctx, 500 * count, None, |c| machine(&ctx, c)) {
                return Some(at);
            }
        }
        if circuit(t) {
            return grave(FUEL_CELL).or(grave(CHARGER)).or(grave(AA)).or(grave(AAA)).or(grave(MICRO_CELL));
        }
        let second = if up(&ctx, AA) > 0 { grave(AA) } else { None };
        let body = second.or(grave(FUEL_CELL)).or(grave(CHARGER));
        // The first of two that Fuel Cell asks for.
        let fuel = if ctx.in_hand(FUEL_CELL) && cells(&ctx) == 1 { grave(AA).or(grave(AAA)).or(grave(CELL_D)) } else { None };
        body.or(fuel)
    }

    /// The monster that The Creator calls, if it is worth the card it costs.
    fn call(t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        let price = ctx.hand_codes().into_iter().map(|c| discard(&ctx, c)).min()?;
        called(&ctx).filter(|(_, worth)| *worth >= price + 200).map(|(card, _)| card.at)
    }

    /// Batteryman Charger's guest: whoever makes the turn, else the best body.
    fn guest(t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        let ahead = ctx.my_turn() && ctx.main1() && ctx.obs.turn > 1;
        let threat = ctx.opp_best_attack();
        match code {
            AA if inferno(&ctx) && ctx.free_monster_zones(ctx.me) >= 2 => 9000.0,
            AA if up(&ctx, AA) > 0 && ahead => 5500.0,
            AA => if ctx.in_hand(VOLTECH) { 2600.0 } else { 1500.0 },
            CELL_C => if ahead && ctx.monsters(ctx.me).into_iter().any(|c| machine(&ctx, c)) { 6000.0 } else { 100.0 },
            FUEL_CELL => if ahead { 5000.0 } else { 3500.0 },
            // Nobody else can be attacked.
            CELL_D => if !ahead || threat >= 2400 { 4000.0 } else { 2500.0 },
            AAA => 1000.0,
            MICRO_CELL => 500.0,
            _ => ctx.data(code).attack as f64,
        }
    }

    /// Which Watt comes out of the Deck.
    fn watt(t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        let fighting = ctx.my_turn() && ctx.phase().map_or(false, |p| p.is_battle());
        let more = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.can_attack(c)).count();
        match code {
            WATTHOPPER if up(&ctx, WATTHOPPER) == 1 || inferno(&ctx) && !ctx.phase().map_or(false, |p| p.is_damage_step()) => 9000.0,
            // Nobody attacks him any more, and the second is in the hand.
            WATTHOPPER if held(&ctx, WATTHOPPER) >= 1 && more == 0 && !fighting => 8000.0,
            // They attack in this very Battle Phase.
            WATTGIRAFFE if fighting => 6000.0,
            WATTPHEASANT if fighting => 5500.0,
            WATTDRAGONFLY if !ctx.my_turn() && more >= 2 => 5000.0,
            SHINING_ANGEL if !ctx.my_turn() && more >= 2 => 5200.0,
            WATTGIRAFFE => 4500.0,
            WATTPHEASANT => 4200.0,
            WATTHOPPER => 300.0,
            _ => ctx.data(code).attack as f64,
        }
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            AA => if up(ctx, AA) >= 2 { 2600 } else { 900 },
            AAA | CELL_C => 500,
            CELL_D => 1200,
            MICRO_CELL => 1000,
            FUEL_CELL => 2200,
            VOLTECH => 2700,
            CREATOR => 3300,
            INCARNATE => if ctx.in_hand(CREATOR) { 2200 } else { 1500 },
            KURAZ => 2300,
            THUNDER_DRAGON => 700,
            WATTHOPPER => if up(ctx, WATTHOPPER) >= 2 { 2600 } else { 700 },
            MESSENGER => 2000,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if !ctx.my_turn() || choice.kind != ChoiceKind::Activate {
            return false;
        }
        let idle = t.decision.kind == DecisionKind::Idle;
        match code {
            SHORT_CIRCUIT => !crowded(&ctx),
            CREATOR => Self::call(t).is_none(),
            BATTERY_CHARGER => !idle || Self::recharged(t).is_none(),
            // The Normal Summon of the turn makes something of what it fetches.
            QUICK_CHARGER => !idle || !t.has(ChoiceKind::NormalSummon) || held(&ctx, AAA) + buried(&ctx, AAA) < 2 && !ctx.in_hand(FUEL_CELL),
            PACK => !idle || !before_battle(t),
            // Not for a small one, unless it is a Batteryman.
            staples::MONSTER_REBORN => {
                let best = [ctx.me, ctx.opp].into_iter().flat_map(|p| ctx.graveyard(p)).filter(|c| ctx.view_data(c).is_monster()).map(|c| ctx.view_data(c).attack).max().unwrap_or(0);
                best < 1500 && !ctx.graveyard(ctx.me).into_iter().any(|c| battery(&ctx, c))
            }
            INCARNATE => !ctx.in_hand(CREATOR),
            ONE_FOR_ONE => !idle || !(inferno(&ctx) && ctx.free_monster_zones(ctx.me) >= 3 || up(&ctx, WATTHOPPER) == 1 || ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && ctx.view_data(c).in_set(WATT))),
            THUNDER_DRAGON => left(&ctx, THUNDER_DRAGON, 3) == 0,
            MESSENGER | LUMINOUS_SPARK if choice.at().map_or(false, |at| at.location == Location::Hand) => ctx.face_up_on_field(ctx.me, code),
            POLYMERIZATION => held(&ctx, THUNDER_DRAGON) < 2,
            ULTIMATE_OFFERING if idle => {
                let more = ctx.hand().into_iter().any(|c| matches!(name(&ctx, c), GREEN_GADGET | RED_GADGET | YELLOW_GADGET) || ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4 && ctx.view_data(c).attack >= 1400);
                !more || t.has(ChoiceKind::NormalSummon) || ctx.my_lp() < 2500 || ctx.monsters(ctx.me).len() > ctx.monsters(ctx.opp).len() + 1
            }
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        if t.decision.kind != DecisionKind::Idle {
            return None;
        }
        let ctx = t.ctx;
        let theirs = dearest(&ctx);
        // What costs nothing or finds something comes first.
        for code in [THUNDER_DRAGON, MESSENGER, POLYMERIZATION] {
            let from = if code == THUNDER_DRAGON { t.activate_from(code, Location::Hand) } else { t.activate(code) };
            if let Some(i) = from.filter(|i| !self.leaves(t, t.choice(*i))) {
                return t.pick(i);
            }
        }
        if ctx.monsters(ctx.me).into_iter().any(|c| ctx.view_data(c).attribute & attributes::LIGHT != 0) {
            if let Some(i) = t.activate_from(LUMINOUS_SPARK, Location::Hand).filter(|_| !ctx.face_up_on_field(ctx.me, LUMINOUS_SPARK)) {
                return t.pick(i);
            }
        }
        // A Set Micro-Cell turned up brings a second Batteryman.
        if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.code().map(|k| ctx.canonical(k)) == Some(MICRO_CELL) && t.view(c).map_or(false, |v| !v.position.face_up)) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(SHORT_CIRCUIT).filter(|_| crowded(&ctx)) {
            return t.pick(i);
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(FUEL_CELL), Some(Location::Hand)) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(PACK).filter(|i| !self.leaves(t, t.choice(*i))) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(BATTERY_CHARGER) {
            if let Some(at) = Self::recharged(t) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate(QUICK_CHARGER).filter(|i| !self.leaves(t, t.choice(*i))) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(FUEL_CELL, Location::MonsterZone) {
            // Three of them still have Short Circuit to come.
            let waits = circuit(t);
            let cost = ctx.monsters(ctx.me).into_iter().filter(|c| battery(&ctx, c) && !ctx.is(c, FUEL_CELL)).min_by_key(|c| spare(&ctx, c));
            let best = theirs.iter().find(|c| ctx.targetable(c, false));
            if let (Some(cost), Some(best), false) = (cost, best, waits) {
                if ctx.threat(best) >= spare(&ctx, cost) + 300 {
                    return t.pick_targeting(i, vec![cost.at, best.at]);
                }
            }
        }
        // The Creator: out of the hand, then his call.
        if ctx.in_hand(CREATOR) {
            if let Some(i) = t.activate_from(INCARNATE, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(CREATOR, Location::MonsterZone) {
            if let Some(at) = Self::call(t) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate(ULTIMATE_OFFERING).filter(|i| !self.leaves(t, t.choice(*i))) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(ONE_FOR_ONE).filter(|i| !self.leaves(t, t.choice(*i))) {
            if ctx.data(ctx.hand_codes().first().copied().unwrap_or(0)).is_monster() || left(&ctx, WATTHOPPER, 3) > 0 {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let face_up = choice.kind == ChoiceKind::NormalSummon;
        let ahead = before_battle(t);
        let ours = ctx.monsters(ctx.me);
        let theirs = ctx.monsters(ctx.opp);
        let threat = ctx.opp_best_attack();
        let bare = ours.is_empty();
        let cost = cheapest(&ctx).map_or(9000, |(_, w)| w);
        let sea = ours.iter().any(|c| ctx.is(c, KAISER_SEA_HORSE));
        let holds = |attack: i32| theirs.is_empty() || attack >= threat;
        let machines = ours.iter().any(|c| machine(&ctx, c));
        Some(match code {
            CHARGER if face_up && machines => {
                // Batteryman C and Inferno beside Machines: the last turn.
                let spent = cheapest(&ctx).map(|(c, _)| c.at);
                let wins = ahead && surge(&ctx, 500 * if inferno(&ctx) { 3 } else { 1 }, spent, |c| machine(&ctx, c));
                return wins.then_some(Some(9000.0));
            }
            CHARGER if face_up => (cost <= 1300 || inferno(&ctx) && cost <= 2100).then_some(4000.0),
            CHARGER => None,
            AAA if face_up => {
                let twin = held(&ctx, AAA) + buried(&ctx, AAA) >= 2;
                let made = circuit(t) || ctx.in_hand(FUEL_CELL) && twin || ctx.in_hand(FUEL_CELL) && cells(&ctx) >= 1;
                made.then_some(3500.0)
            }
            AAA => (bare && threat >= 1500).then_some(300.0),
            AA if face_up => {
                let made = circuit(t) || ctx.in_hand(FUEL_CELL) && cells(&ctx) >= 1;
                if made { Some(3300.0) } else if up(&ctx, AA) > 0 { Some(3000.0) } else { (ahead && theirs.is_empty() && !bare).then_some(1200.0) }
            }
            AA => {
                // Fallen, he comes back by Battery Charger with Inferno behind him.
                let returns = ctx.in_hand(INFERNO) && (ctx.in_hand(BATTERY_CHARGER) || ctx.in_hand(staples::MONSTER_REBORN)) && buried(&ctx, AA) == 0;
                if returns { Some(3100.0) } else { bare.then_some(if ctx.in_hand(VOLTECH) || ctx.in_hand(CHARGER) { 900.0 } else { 350.0 }) }
            }
            MICRO_CELL => if face_up { None } else { Some(2900.0) },
            CELL_D => if face_up { None } else { Some(if bare && threat <= 1900 { 2300.0 } else { 1500.0 }) },
            CELL_C if face_up => (ahead && surge(&ctx, 500, None, |c| machine(&ctx, c))).then_some(9000.0),
            CELL_C => (bare && threat > 0 && ctx.hand().into_iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4).count() == 1).then_some(100.0),
            VOLTECH if face_up => {
                let cell = ours.iter().any(|c| ctx.is(c, AA));
                if cell { Some(3800.0) } else { (cost <= 1100).then_some(2500.0) }
            }
            FUEL_CELL | INDUSTRIAL | HONEST | THUNDER_DRAGON | VOLTECH => None,
            // The second closes the lock; the first waits behind a wall for it.
            WATTHOPPER if face_up => match up(&ctx, WATTHOPPER) {
                1 => Some(3500.0),
                0 if held(&ctx, WATTHOPPER) >= 2 && walled(&ctx) && threat >= 1500 => Some(1900.0),
                _ => None,
            },
            WATTHOPPER => None,
            RAI_JIN if face_up => {
                let light = |c: &CardView| ctx.view_data(c).attribute & attributes::LIGHT != 0;
                let more = 100 * ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).is_monster() && light(c)).count() as i32;
                (ahead && more > 0 && surge(&ctx, more, None, light)).then_some(9000.0)
            }
            RAI_JIN => None,
            // A Tuner without a partner still takes one attack.
            VYLON_CUBE | VYLON_PRISM if !face_up && bare && threat >= 1000 => Some(400.0),
            // She cannot stand beside a monster that is not LIGHT.
            NYAN_NYAN if face_up && ours.iter().any(|c| c.position.face_up && ctx.view_data(c).attribute & attributes::LIGHT == 0) => None,
            ZABORG if face_up => {
                let best = theirs.iter().filter(|c| ctx.targetable(c, false)).map(|c| ctx.threat(c)).max().unwrap_or(0);
                (best >= 1500 && best + 500 >= cost).then_some(1500.0 + best as f64 - cost as f64 / 2.0)
            }
            ZABORG => None,
            CREATOR if face_up => (sea || cost <= 1000).then_some(if sea { 3900.0 } else { 2300.0 }),
            CREATOR => None,
            KURAZ if face_up => {
                let gain: i32 = struck(&ctx).iter().filter_map(|at| ctx.card(*at)).map(|c| ctx.threat(c)).sum();
                (gain >= 1800 && cost <= 1700).then_some(2200.0 + gain as f64 / 2.0)
            }
            KURAZ => None,
            SANGA if face_up => sea.then_some(2700.0),
            SANGA => None,
            INCARNATE if face_up => if ctx.in_hand(CREATOR) { Some(3700.0) } else { holds(1600).then_some(1700.0) },
            KAISER_SEA_HORSE if face_up => {
                let next = ctx.in_hand(CREATOR) || ctx.in_hand(SANGA) || ctx.in_hand(KURAZ);
                if holds(1700) { Some(if next { 2600.0 } else { 1800.0 }) } else { None }
            }
            KAISER_SEA_HORSE => (threat > 1700 && threat <= 2500 && bare).then_some(1500.0),
            CALCULATOR if face_up => {
                let levels: i32 = ours.iter().filter(|c| c.position.face_up).map(|c| c.level as i32).sum::<i32>() + 2;
                (ahead && levels * 300 >= 2100).then_some(2500.0 + levels as f64)
            }
            _ => return None,
        })
    }

    fn wants_battle(&self, t: &Turn) -> Option<bool> {
        // With Wattkey every Watt attacks past their monsters.
        let ctx = t.ctx;
        let key = t.memory.activated.iter().any(|c| ctx.canonical(*c) == WATTKEY);
        (key && ctx.monsters(ctx.me).into_iter().any(|c| ctx.can_attack(c) && ctx.view_data(c).in_set(WATT))).then_some(true)
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(choice.code()?) {
            FUEL_CELL => Some(true),
            // Two of the fallen go for it: not the last ones that call each other back.
            INDUSTRIAL => Some(ctx.graveyard(ctx.me).into_iter().filter(|c| battery(&ctx, c)).count() >= if inferno(&ctx) || ctx.in_hand(BATTERY_CHARGER) { 3 } else { 2 }),
            _ => None,
        }
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        // A direct attacker who sends a card of their hand back to the Deck.
        (ctx.canonical(choice.code()?) == WATTCHIMERA).then(|| Some(if before_battle(t) { 2600.0 } else { 1800.0 }))
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        // They count each other only when all stand the same way.
        !(matches!(name(&t.ctx, card), AA | CELL_C) && card.position.face_up && card.position.attack && up(&t.ctx, AA) + up(&t.ctx, CELL_C) >= 2)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            AA | CELL_C | FUEL_CELL | WATTGIRAFFE | WATTPHEASANT => Some(Position::FACE_UP_ATTACK),
            CELL_D | AAA | MICRO_CELL => Some(Position::FACE_UP_DEFENSE),
            WATTHOPPER => Some(if inferno(&ctx) { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE }),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let chained = !ctx.obs.chain.is_empty();
        Some(match code {
            INFERNO => {
                let arrived = Self::arrived(t);
                let copies = left(&ctx, arrived, 3) + held(&ctx, arrived) + buried(&ctx, arrived);
                let good = match arrived {
                    AA | WATTHOPPER => true,
                    CELL_C => ctx.my_turn(),
                    WATTGIRAFFE | WATTPHEASANT => ctx.my_turn() && ctx.main1(),
                    AAA => ctx.in_hand(SHORT_CIRCUIT) || is_set(&ctx, SHORT_CIRCUIT) || ctx.in_hand(FUEL_CELL),
                    _ => false,
                };
                if good && copies >= 1 && !chained { Response::new(125.0) } else { Response::no() }
            }
            JUDGMENT_OF_THUNDER => {
                let best = dearest(&ctx).into_iter().find(|c| ctx.reaches(c, JUDGMENT_OF_THUNDER, true, true) && !ctx.obs.chain.iter().any(|l| l.source == c.at));
                match best {
                    Some(c) if ctx.threat(c) >= 900 => Response::targeting(if chained { 101.0 } else { 90.0 }, vec![c.at]),
                    _ => Response::no(),
                }
            }
            CHARGER | MICRO_CELL | AAA | SACRED_CRANE => Response::new(130.0),
            KURAZ => {
                let all = struck(&ctx);
                if all.is_empty() { Response::no() } else { Response::targeting(130.0, all) }
            }
            PACK => {
                // At the end of their turn: both attack in ours.
                let two = ctx.graveyard(ctx.me).into_iter().filter(|c| battery(&ctx, c)).count() >= 2;
                if !ctx.my_turn() && ctx.phase() == Some(Phase::End) && two && ctx.free_monster_zones(ctx.me) >= 2 { Response::new(50.0) } else { Response::no() }
            }
            WATTKEEPER => {
                // In their turn he brings the Hopper, and Inferno two more.
                let hopper = ctx.graveyard(ctx.me).into_iter().find(|c| ctx.is(c, WATTHOPPER));
                match hopper {
                    Some(c) if !ctx.my_turn() && !chained && inferno(&ctx) && ctx.free_monster_zones(ctx.me) >= 3 => Response::targeting(85.0, vec![c.at]),
                    _ => return None,
                }
            }
            BATTLE_OF_THE_ELEMENTS => if divided(&ctx) >= 1000 { Response::new(78.0) } else { Response::no() },
            GOZEN_MATCH => {
                if ctx.face_up_on_field(ctx.me, GOZEN_MATCH) || ctx.phase() == Some(Phase::Draw) {
                    Response::no()
                } else if divided(&ctx) >= 1000 {
                    Response::new(79.0)
                } else if !ctx.my_turn() && ctx.phase() == Some(Phase::End) {
                    Response::new(30.0)
                } else {
                    Response::no()
                }
            }
            SHORT_CIRCUIT | BATTERY_CHARGER | THUNDER_DRAGON => Response::no(),
            QUICK_CHARGER | FUEL_CELL | CREATOR | INCARNATE if !ctx.my_turn() => Response::no(),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let place = member.at.location;
        match t.decision.hint {
            Hint::Discard => Some(-discard(&ctx, code) as f64),
            Hint::ToGraveyard if place == Location::Hand => Some(-discard(&ctx, code) as f64),
            Hint::Release | Hint::Tribute => {
                let card = ctx.card(member.at)?;
                // Voltech Dragon asks for a Batteryman AA, a LIGHT Tribute Summon for the Sea Horse.
                let wanted = match code {
                    AA if ctx.in_hand(VOLTECH) && !ctx.in_hand(CHARGER) => 3000,
                    KAISER_SEA_HORSE if ctx.in_hand(CREATOR) || ctx.in_hand(SANGA) => 3000,
                    _ => 0,
                };
                Some((wanted - spare(&ctx, card)) as f64)
            }
            Hint::Banish if place == Location::Graveyard => Some(match code {
                AA | FUEL_CELL | CHARGER => 200.0,
                AAA => 400.0,
                _ => 1000.0,
            }),
            Hint::SpecialSummon if ctx.data(code).in_set(BATTERYMAN) => Some(Self::guest(t, code)),
            Hint::SpecialSummon if source == Some(WATTDRAGONFLY) || source == Some(SHINING_ANGEL) || source == Some(ONE_FOR_ONE) => Some(Self::watt(t, code)),
            Hint::AddToHand if source == Some(SANGAN) || source == Some(RECYCLING_BATTERIES) => match code {
                WATTHOPPER if up(&ctx, WATTHOPPER) == 1 => Some(9000.0),
                WATTGIRAFFE => Some(3000.0),
                WATTPHEASANT => Some(2800.0),
                WATTHOPPER => Some(if ctx.in_hand(ONE_FOR_ONE) { 2900.0 } else { 1200.0 }),
                _ => None,
            },
            Hint::AddToHand if source == Some(QUICK_CHARGER) => Some(match code {
                AAA => 3000.0,
                AA => 2500.0,
                MICRO_CELL => 2000.0,
                _ => 1000.0,
            }),
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(t.decision.subject?) {
            MESSENGER => Some(ctx.my_lp() > 300),
            CHARGER | AAA | MICRO_CELL | WATTDRAGONFLY | SHINING_ANGEL | THUNDER_DRAGON => Some(true),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            // In the hand it can follow a Summon of our own turn; Set, one of theirs.
            INFERNO => Some(is_set(&ctx, WATTKEEPER) && ctx.graveyard(ctx.me).into_iter().any(|c| ctx.is(c, WATTHOPPER))),
            QUICK_CHARGER => Some(false),
            _ => None,
        }
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        let source = t.memory.last_activated.map(|c| t.ctx.canonical(c));
        matches!(source, Some(THUNDER_DRAGON | QUICK_CHARGER | KURAZ))
    }
}
