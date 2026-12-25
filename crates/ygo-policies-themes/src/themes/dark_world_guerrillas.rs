//! Dark World, played from the hand into the Graveyard.
//!
//! Every card of the archetype works on a discard by a card effect and does
//! nothing when it is discarded as a cost. So the turn is one question, asked
//! by [`thrown`]: what would each card of the hand do if an effect discarded
//! it now (a 2300 for nothing, a card drawn, a monster of theirs gone)? The
//! outlets are weighed by the best cards they would take ([`best_throw`]),
//! removal first, then the draws, then Fabled Raven with everything that is
//! left. Costs are paid with what the Graveyard wants or what is stuck in the
//! hand ([`price`]). Gateway to Dark World and Fine are for the opponent's
//! turn, where the bodies they bring are safe until ours. Where The Dark
//! Creator is played the Graveyard is filled first, and he comes before any
//! other monster of the turn.
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::{attributes, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase};

const BEIIGE: u32 = 33731070;
const BROWW: u32 = 79126789;
const BRRON: u32 = 6214884;
const GOLDD: u32 = 78004197;
const SILLVA: u32 = 32619583;
const REIGN_BEAUX: u32 = 99458769;
const KAHKKI: u32 = 25847467;
const GREN: u32 = 51232472;
const SCARR: u32 = 5498296;
const RAVEN: u32 = 47217354;
const LURRIE: u32 = 97651498;
const DIANAIRA: u32 = 53199020;
const MORPHING_JAR: u32 = 33508719;
const SNIPE_HUNTER: u32 = 84290642;
const DARK_GREPHER: u32 = 14536035;
const ARMAGEDDON_KNIGHT: u32 = 28985331;
const DARK_CREATOR: u32 = 92719314;
const DARK_ARMED: u32 = 65192027;
const PROMETHEUS: u32 = 82213171;

const DEALINGS: u32 = 74117290;
const LIGHTNING: u32 = 93554166;
const COFFIN: u32 = 41142615;
const CARD_DESTRUCTION: u32 = 72892473;
const INTO_THE_VOID: u32 = 93946239;
const DRAGGED_DOWN: u32 = 16435215;
const GATEWAY: u32 = 93431518;
const VEIL: u32 = 90434926;
const BEGINNING: u32 = 73680966;
const ALLURE: u32 = 1475311;
const FINE: u32 = 92595643;
const REQUISITION: u32 = 74923978;
const DARK_DEAL: u32 = 65824822;
const SKULL_LAIR: u32 = 6733059;
const FORCES: u32 = 29826127;
const THORN: u32 = 53119267;
const VIRUS: u32 = 35027493;
const REBORN: u32 = 83764718;
const CALL: u32 = 97077563;

const RAGIN: u32 = 47395382;
const VALKYRUS: u32 = 54048462;
const UNICORE: u32 = 44155002;
const LEVIATHAN: u32 = 39477584;
const HIGHLANDER: u32 = 75326861;
const CHAOS_KING: u32 = 36407615;
const DARK_END: u32 = 88643579;
const TRISHULA: u32 = 52687916;
const STARDUST: u32 = 44508094;
const SCRAP_DRAGON: u32 = 76774528;
const MIST_WURM: u32 = 27315304;
const BRIONAC: u32 = 50321796;
const CATASTOR: u32 = 26593852;
const BLACK_ROSE: u32 = 73580471;
const LIGHTNING_VORTEX: u32 = 69162969;

const SET_DARK_WORLD: u16 = 0x6;
const SET_FABLED: u16 = 0x35;

fn name(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn dark(ctx: &Ctx, card: &CardView) -> bool {
    let data = ctx.view_data(card);
    data.is_monster() && data.attribute & attributes::DARK != 0
}

fn darks_buried(ctx: &Ctx) -> usize {
    ctx.graveyard(ctx.me).into_iter().filter(|c| dark(ctx, c)).count()
}

/// Is there a card of ours, in the hand or Set, that brings a monster back?
fn reviver(ctx: &Ctx) -> bool {
    let brings = |c: &&CardView| matches!(name(ctx, c), GATEWAY | REBORN | CALL | FORCES | DARK_CREATOR);
    ctx.hand().iter().any(brings) || ctx.spell_traps(ctx.me).iter().any(brings) || ctx.monsters(ctx.me).iter().any(brings)
}

/// The best Dark World monster of our Graveyard, by ATK.
fn lord_buried<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.graveyard(ctx.me)
        .into_iter()
        .filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).in_set(SET_DARK_WORLD))
        .max_by_key(|c| ctx.view_data(c).attack)
}

/// What the opponent pays for a card of ours under Forced Requisition.
fn toll(ctx: &Ctx) -> f64 {
    if ctx.hand_size(ctx.opp) > 0 && ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, REQUISITION)) { 800.0 } else { 0.0 }
}

/// The best they have for an effect of ours that destroys.
fn prey<'a>(ctx: &Ctx<'a>, by: u32, monsters: bool) -> Option<&'a CardView> {
    let pile = if monsters { ctx.monsters(ctx.opp) } else { ctx.spell_traps(ctx.opp) };
    pile.into_iter().filter(|c| ctx.reaches(c, by, true, true)).max_by_key(|c| ctx.threat(c))
}

/// What a card of our hand does for us when a card effect discards it, less
/// what it was worth there; `them`: the effect is the opponent's.
fn thrown(ctx: &Ctx, code: u32, them: bool) -> f64 {
    if ctx.monsters_banished() {
        return -price(ctx, code);
    }
    let theirs = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
    match code {
        GOLDD => 2300.0 + if them { 900.0 * theirs.min(2) as f64 } else { 0.0 },
        SILLVA => 2290.0 + if them { 500.0 * ctx.hand_size(ctx.opp).min(2) as f64 } else { 0.0 },
        REIGN_BEAUX if them => 2500.0 + 900.0 * ctx.monsters(ctx.opp).len().max(ctx.spell_traps(ctx.opp).len()) as f64,
        BEIIGE => 1500.0,
        BROWW => if them { 1900.0 } else { 900.0 },
        LURRIE => {
            let queen = ctx.in_hand(DIANAIRA) && !ctx.obs.summon_used;
            if queen { 1900.0 } else { 250.0 }
        }
        KAHKKI => match prey(ctx, KAHKKI, true) {
            Some(c) => ctx.threat(c) as f64 - 300.0,
            None if ctx.monsters(ctx.me).is_empty() => -300.0,
            None => -2500.0,
        },
        GREN => match prey(ctx, GREN, false) {
            Some(c) => (ctx.threat(c) as f64 - 200.0).max(600.0),
            None if ctx.spell_traps(ctx.me).is_empty() => -300.0,
            None => -1500.0,
        },
        _ => -price(ctx, code),
    }
}

/// What we miss when a card leaves the hand for nothing.
fn price(ctx: &Ctx, code: u32) -> f64 {
    let data = ctx.data(code);
    let again = reviver(ctx);
    let held = ctx.hand().iter().filter(|c| ctx.is(c, code)).count();
    match code {
        REIGN_BEAUX => if again { 50.0 } else { 300.0 },
        GOLDD | SILLVA => if again { 500.0 } else { 900.0 },
        SCARR | KAHKKI | GREN => 450.0,
        LURRIE => 200.0,
        BROWW => 700.0,
        BEIIGE => 1000.0,
        VEIL if held > 1 || ctx.face_up_on_field(ctx.me, VEIL) => 60.0,
        VEIL => 700.0,
        GATEWAY => if lord_buried(ctx).map_or(false, |c| ctx.view_data(c).attack >= 2300) { 1700.0 } else { 700.0 },
        BEGINNING => if darks_buried(ctx) >= 5 { 1800.0 } else { 350.0 },
        DARK_CREATOR => if darks_buried(ctx) >= 3 { 2300.0 } else { 800.0 },
        DARK_ARMED => if darks_buried(ctx) <= 3 { 2600.0 } else { 600.0 },
        PROMETHEUS => 500.0,
        DIANAIRA => 500.0,
        INTO_THE_VOID => 500.0,
        RAVEN => 1500.0,
        BRRON => 1500.0,
        DEALINGS => 1600.0,
        LIGHTNING => 1300.0,
        REQUISITION if held > 1 => 300.0,
        _ if data.is_monster() => data.attack.max(500) as f64 * 0.8,
        _ => ygo_policies::staples::value(code).unwrap_or(1000) as f64,
    }
}

fn is_body(code: u32) -> bool {
    matches!(code, GOLDD | SILLVA | BEIIGE | LURRIE)
}

/// The cards an effect that discards should take from the hand, best first:
/// at least `least`, and more while they do something; no more bodies than
/// there is room for. With it, what the whole is worth.
fn best_throw(ctx: &Ctx, least: usize, most: usize, monsters: bool, except: Option<CardRef>) -> (f64, Vec<CardRef>) {
    let toll = toll(ctx);
    let mut hand: Vec<(f64, u32, CardRef)> = ctx
        .hand()
        .into_iter()
        .filter(|c| Some(c.at) != except && (!monsters || ctx.view_data(c).is_monster()))
        .map(|c| (thrown(ctx, name(ctx, c), false) + toll, name(ctx, c), c.at))
        .collect();
    hand.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut room = ctx.free_monster_zones(ctx.me);
    let (mut total, mut taken) = (0.0, Vec::new());
    let mut prey_left = ctx.monsters(ctx.opp).len();
    for (gain, code, at) in hand {
        if taken.len() >= most {
            break;
        }
        let mut gain = gain;
        if is_body(code) {
            if room == 0 { gain = -900.0 } else { room -= 1 }
        }
        if code == KAHKKI {
            if prey_left == 0 { gain = gain.min(-300.0) } else { prey_left -= 1 }
        }
        if taken.len() >= least && gain <= 0.0 {
            continue;
        }
        total += gain;
        taken.push(at);
    }
    if taken.len() < least { (-9000.0, taken) } else { (total, taken) }
}

/// Nothing of ours stands before theirs and nothing of the hand can: the hand
/// as it is loses, and any other is better.
fn stuck(t: &Turn) -> bool {
    let ctx = &t.ctx;
    let theirs = ctx.opp_best_attack();
    let stands = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.attack.max(c.defense) >= theirs);
    let comes = t.choices().any(|(_, c)| matches!(c.kind, ChoiceKind::NormalSummon | ChoiceKind::SpecialSummon) && c.code().map_or(false, |k| ctx.data(k).attack >= theirs.max(1300)));
    !stands && !comes && (theirs > 0 || ctx.my_lp() <= 4000)
}

/// Is there a way in the hand or on the field to discard by an effect soon?
fn outlet(ctx: &Ctx) -> bool {
    let is = |c: &&CardView| {
        matches!(name(ctx, c), DEALINGS | COFFIN | CARD_DESTRUCTION | FINE | RAVEN)
            || (ctx.is(c, LIGHTNING) && ctx.set_backrow(ctx.opp).len() + ctx.monsters(ctx.opp).iter().filter(|c| !c.position.face_up).count() > 0)
    };
    ctx.hand().iter().any(is) || ctx.spell_traps(ctx.me).iter().any(is) || ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && (ctx.is(c, RAVEN) || ctx.is(c, BRRON)))
}

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

impl Pilot {
    /// Is this outlet or this payment worth its card now? The same answer for
    /// the plan and for what the pilots below are shown.
    fn wants(t: &Turn, code: u32, at: Option<CardRef>) -> bool {
        let ctx = &t.ctx;
        let except = at.filter(|a| a.location == Location::Hand);
        match code {
            DEALINGS => {
                // For what it brings, or to change what is stuck for a new card.
                ctx.deck_size(ctx.me) > 3 && best_throw(ctx, 1, 1, false, except).0 >= if stuck(t) { -1500.0 } else { -500.0 }
            }
            LIGHTNING => Self::set_prey(ctx).is_some() && best_throw(ctx, 1, 1, false, except).0 >= -900.0,
            COFFIN => {
                let (gain, cards) = best_throw(ctx, 1, 3, true, except);
                gain >= if cards.len() >= 2 || ctx.monsters(ctx.me).is_empty() { 1700.0 } else { 2200.0 }
            }
            RAVEN => best_throw(ctx, 1, 60, false, except).0 >= 700.0,
            CARD_DESTRUCTION => {
                let hand: Vec<u32> = ctx.hand().into_iter().filter(|c| Some(c.at) != except).map(|c| name(ctx, c)).collect();
                let room = ctx.free_monster_zones(ctx.me) as f64;
                let bodies = hand.iter().filter(|c| is_body(**c)).count() as f64;
                let gain: f64 = hand.iter().map(|&c| { let g = thrown(ctx, c, false); if g > 0.0 { g } else { 0.4 * g + 300.0 } }).sum();
                let least = if stuck(t) { 300.0 } else { 1500.0 };
                let gain = gain + toll(ctx) * hand.len().min(ctx.hand_size(ctx.opp) as usize) as f64 * 0.3;
                ctx.deck_size(ctx.me) > hand.len() as u32 + 2 && hand.len() >= 1 && gain - 900.0 * (bodies - room).max(0.0) >= least - 150.0 * hand.len() as f64
            }
            INTO_THE_VOID => {
                let gain: f64 = ctx.hand().into_iter().filter(|c| Some(c.at) != except).map(|c| thrown(ctx, name(ctx, c), false) + toll(ctx)).sum();
                gain >= 1300.0
            }
            DRAGGED_DOWN => ctx.hand_size(ctx.opp) >= 1 && ctx.hand().into_iter().filter(|c| Some(c.at) != except).all(|c| thrown(ctx, name(ctx, c), true) > if stuck(t) { -2500.0 } else { -500.0 }),
            GATEWAY => {
                // Nothing else can be Summoned this turn: only where nothing else would be.
                let lord = lord_buried(ctx).map_or(0, |c| ctx.view_data(c).attack);
                let other = t.choices().any(|(_, c)| matches!(c.kind, ChoiceKind::NormalSummon | ChoiceKind::SpecialSummon) && c.code().map_or(false, |k| ctx.data(k).attack >= 1300 && ctx.data(k).tributes() == 0 || matches!(ctx.canonical(k), DARK_CREATOR | DARK_ARMED)));
                let fuel = outlet(ctx) && best_throw(ctx, 1, 3, false, None).0 >= 900.0;
                lord >= 2300 && !other && !fuel && ctx.main1() && t.has(ChoiceKind::EnterBattle) && lord > ctx.opp_best_attack()
            }
            DARK_GREPHER => {
                // His effect trades a card for one that lies where we want it.
                let creator = ctx.in_hand(DARK_CREATOR) && darks_buried(ctx) < 5;
                let armed = ctx.in_hand(DARK_ARMED) && darks_buried(ctx) == 1;
                let gate = lord_buried(ctx).map_or(true, |c| ctx.view_data(c).attack < 2300)
                    && (ctx.in_hand(GATEWAY) || ctx.in_hand(REBORN) || ctx.spell_traps(ctx.me).iter().any(|c| matches!(name(ctx, c), GATEWAY | CALL)));
                let cheap = ctx.hand().into_iter().filter(|c| dark(ctx, c)).map(|c| price(ctx, name(ctx, c))).fold(9000.0, f64::min);
                (creator || armed || gate) && cheap <= 1000.0 || cheap <= 300.0
            }
            _ => true,
        }
    }

    /// A Set card of theirs for Dark World Lightning.
    fn set_prey<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
        ctx.monsters(ctx.opp)
            .into_iter()
            .chain(ctx.spell_traps(ctx.opp))
            .filter(|c| !c.position.face_up && ctx.reaches(c, LIGHTNING, true, true))
            .max_by_key(|c| ctx.threat(c))
    }

    /// Grepher from the hand costs a big monster: one that is stuck there.
    fn grepher_comes(ctx: &Ctx) -> bool {
        let big: Vec<u32> = ctx.hand().into_iter().filter(|c| dark(ctx, c) && ctx.view_data(c).level >= 5).map(|c| name(ctx, c)).collect();
        let cheapest = big.iter().map(|&c| price(ctx, c)).fold(9000.0, f64::min);
        let stuck = !outlet(ctx) || big.len() >= 2 || big.contains(&REIGN_BEAUX);
        cheapest <= 1000.0 && stuck
    }

    /// Skull Lair: as many monsters of the Graveyard as the Level of theirs.
    fn lair_level(ctx: &Ctx) -> Option<(u32, i32)> {
        let buried = ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).is_monster()).count() as u32;
        let keep = if ctx.in_hand(DARK_CREATOR) { 5 } else { 0 };
        ctx.monsters(ctx.opp)
            .into_iter()
            .filter(|c| c.position.face_up && c.level >= 1 && c.level + keep <= buried && ctx.reaches(c, SKULL_LAIR, false, true))
            .map(|c| (c.level, ctx.threat(c)))
            .filter(|(level, threat)| *threat >= 1500 + 60 * *level as i32)
            .max_by_key(|(level, threat)| threat - 60 * *level as i32)
    }

    /// How many shadows Prometheus banishes: enough for what stands before
    /// him, all of them where the way is open.
    fn shadows(ctx: &Ctx) -> usize {
        let buried = darks_buried(ctx);
        let wall = ctx.monsters(ctx.opp).iter().map(|c| ctx.battle_stat(c)).max();
        match wall {
            None => buried,
            Some(wall) => ((((wall + 100 - 1200).max(0) + 399) / 400) as usize).clamp(1, buried.max(1)),
        }
    }

    /// Our turn and the ways out of it, for cards of ours that bring a body.
    fn their_end(ctx: &Ctx) -> bool {
        !ctx.my_turn() && ctx.phase() == Some(Phase::End)
    }

    /// The card is about to be destroyed or lost: use it or lose it.
    fn doomed(t: &Turn, at: CardRef) -> bool {
        t.ctx.obs.chain.last().map_or(false, |link| link.controller == t.ctx.opp && link.targets.contains(&at))
    }

    fn drawn(ctx: &Ctx) -> Option<u32> {
        ctx.obs.event_cards.iter().find(|(at, code)| at.controller == ctx.me && code.is_some()).and_then(|(_, code)| code.map(|c| ctx.canonical(c)))
    }

    /// Veil of Darkness: is the DARK monster just drawn wanted in the hand?
    fn keeps(ctx: &Ctx, code: u32) -> bool {
        let buried = darks_buried(ctx);
        let body = ctx.hand().into_iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0).count() >= 2;
        match code {
            GOLDD | SILLVA => outlet(ctx),
            DARK_CREATOR => buried >= 3,
            DARK_ARMED => buried <= 3,
            DARK_GREPHER => ctx.hand().iter().any(|c| dark(ctx, c) && ctx.view_data(c).level >= 5) || !body,
            BEIIGE | ARMAGEDDON_KNIGHT => !body,
            BROWW => outlet(ctx) && !body,
            _ => false,
        }
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        match choice.kind {
            ChoiceKind::Activate if ctx.my_turn() => match code {
                DEALINGS | LIGHTNING | COFFIN | CARD_DESTRUCTION | INTO_THE_VOID | DRAGGED_DOWN | GATEWAY => !Self::wants(t, code, choice.at()),
                RAVEN | DARK_GREPHER if choice.at().map_or(false, |at| at.location == Location::MonsterZone) => !Self::wants(t, code, None),
                _ => false,
            },
            ChoiceKind::SpecialSummon if code == DARK_GREPHER && choice.at().map_or(false, |at| at.location == Location::Hand) => !Self::grepher_comes(ctx),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            RAGIN if ctx.hand_size(ctx.me) == 0 => 3500,
            RAGIN if ctx.hand_size(ctx.me) == 1 => 2900,
            RAGIN | UNICORE => 2300,
            LEVIATHAN => 3100,
            VALKYRUS => 2900,
            HIGHLANDER => 2750,
            DARK_END => 2850,
            CHAOS_KING => 2650,
            GATEWAY | FINE => 1500,
            DEALINGS => 1700,
            LIGHTNING | COFFIN | CARD_DESTRUCTION => 1500,
            RAVEN => 1500,
            LURRIE => 300,
            SCARR | KAHKKI | GREN => 500,
            BROWW => 900,
            DARK_CREATOR => 3000,
            VEIL => 1600,
            TRISHULA => 3300,
            STARDUST | SCRAP_DRAGON => 2800,
            MIST_WURM => 2900,
            BRIONAC => 2700,
            CATASTOR => 2500,
            BLACK_ROSE => 2000,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !ctx.face_up_on_field(ctx.me, VEIL) {
            if let Some(i) = t.activate(VEIL) {
                return t.pick(i);
            }
        }
        // He comes only to an empty field: before anybody else.
        for code in [DARK_CREATOR, DARK_ARMED] {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(code), Some(Location::Hand)) {
                return t.pick(i);
            }
        }
        if ctx.free_monster_zones(ctx.me) > 0 {
            if let Some(i) = t.activate_from(DARK_CREATOR, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(DARK_ARMED, Location::MonsterZone) {
            let target = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, DARK_ARMED, true, true)).max_by_key(|c| ctx.threat(c));
            if let Some(target) = target.filter(|c| ctx.threat(c) >= 700) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        // Cards before decisions.
        if darks_buried(&ctx) >= 7 && !(ctx.in_hand(DARK_CREATOR) && darks_buried(&ctx) < 10) {
            if let Some(i) = t.activate(BEGINNING) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(ALLURE).filter(|_| ctx.hand().iter().any(|c| dark(&ctx, c)) || ctx.hand_size(ctx.me) <= 2) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(GATEWAY).filter(|i| Self::wants(t, GATEWAY, t.choice(*i).at())) {
            if let Some(lord) = lord_buried(&ctx) {
                return t.pick_targeting(i, vec![lord.at]);
            }
        }
        // A flipped Jar gives five new cards for a hand that comes to the field.
        if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.code() == Some(MORPHING_JAR) && t.view(c).map_or(false, |v| !v.position.face_up)) {
            if ctx.deck_size(ctx.me) >= 6 && best_throw(&ctx, 0, 60, false, None).0 + 300.0 * (ctx.hand_size(ctx.opp) as f64 - ctx.hand_size(ctx.me) as f64) >= -600.0 {
                if let Some(set) = t.find_where(|c| c.kind == ChoiceKind::SetSpellTrap && c.code().map_or(false, |k| ctx.data(k).is_trap() || ctx.canonical(k) == GATEWAY)) {
                    return t.pick(set);
                }
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(LIGHTNING).filter(|i| Self::wants(t, LIGHTNING, t.choice(*i).at())) {
            if let Some(target) = Self::set_prey(&ctx) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        if let Some(i) = t.activate(DEALINGS).filter(|i| Self::wants(t, DEALINGS, t.choice(*i).at())) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(RAVEN, Location::MonsterZone).filter(|_| Self::wants(t, RAVEN, None)) {
            return t.pick(i);
        }
        // Raven comes and takes what fuel there is, for no card.
        let raven = t.find(ChoiceKind::NormalSummon, Some(RAVEN), Some(Location::Hand));
        if let Some(i) = raven {
            let at = t.choice(i).at();
            if best_throw(&ctx, 1, 60, false, at).0 >= 1400.0 && ctx.free_monster_zones(ctx.me) >= 2 && !ctx.effects_drained() {
                return t.pick(i);
            }
        }
        for code in [DRAGGED_DOWN, COFFIN, CARD_DESTRUCTION] {
            if let Some(i) = t.activate(code).filter(|i| Self::wants(t, code, t.choice(*i).at())) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(DARK_GREPHER), Some(Location::Hand)).filter(|_| Self::grepher_comes(&ctx)) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(DARK_GREPHER, Location::MonsterZone).filter(|_| Self::wants(t, DARK_GREPHER, None)) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(VALKYRUS, Location::MonsterZone) {
            // A Fiend for a card; discarded as a cost, so what is stuck goes.
            let cheap = ctx.hand().into_iter().map(|c| price(&ctx, name(&ctx, c))).fold(9000.0, f64::min);
            if cheap <= 900.0 {
                return t.pick(i);
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // What can still be Set is Set first: the rest of the hand goes.
        if let Some(i) = t.activate(INTO_THE_VOID).filter(|i| (!ctx.main1() || !t.has(ChoiceKind::EnterBattle)) && Self::wants(t, INTO_THE_VOID, t.choice(*i).at())) {
            if let Some(set) = t.find_where(|c| c.kind == ChoiceKind::SetSpellTrap && c.code().map_or(false, |k| ctx.data(k).is_trap())) {
                return t.pick(set);
            }
            return t.pick(i);
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        let normal = choice.kind == ChoiceKind::NormalSummon;
        let fuel = best_throw(ctx, 1, 60, false, choice.at()).0;
        let open = ctx.monsters(ctx.opp).is_empty();
        let wall = ctx.monsters(ctx.opp).iter().map(|c| ctx.battle_stat(c)).max().unwrap_or(0);
        Some(match code {
            RAVEN if normal => {
                let partner = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && !ctx.view_data(c).is_tuner()).map(|c| c.level).max();
                if fuel >= 700.0 && !ctx.effects_drained() {
                    Some(2600.0 + fuel)
                } else if partner.map_or(false, |level| (3..=6).contains(&level)) && !ctx.pile(ctx.me, Location::Extra).is_empty() {
                    Some(2500.0)
                } else if open && ctx.obs.turn > 1 {
                    Some(1300.0)
                } else {
                    None
                }
            }
            RAVEN => if ctx.monsters(ctx.me).is_empty() && fuel < 700.0 { Some(400.0) } else { None },
            // His hit discards: the bodies come in the same Battle Phase.
            BRRON if normal && (open || wall < 1800) => Some(1900.0 + if fuel >= 900.0 { 900.0 } else { 0.0 }),
            BRRON if normal => return None,
            DIANAIRA if normal => Some(if ctx.monsters(ctx.me).iter().any(|c| ctx.view_data(c).in_set(SET_FABLED) && c.attack <= 1700) { 4000.0 } else { return None }),
            GOLDD | SILLVA | REIGN_BEAUX if outlet(ctx) => None,
            GOLDD | SILLVA | REIGN_BEAUX if normal => {
                // Out of the hand at last, for a body that has done its work.
                let need = ctx.data(code).tributes() as usize;
                let mut spare: Vec<i32> = ctx.monsters(ctx.me).iter().map(|c| if c.position.face_up { c.attack.max(300) } else { 500 }).collect();
                spare.sort_unstable();
                let cost: i32 = spare.iter().take(need).sum();
                if spare.len() >= need && cost + 500 < ctx.data(code).attack && ctx.data(code).attack >= ctx.opp_best_attack() { Some(2300.0) } else { None }
            }
            GOLDD | SILLVA | REIGN_BEAUX => None,
            MORPHING_JAR if !normal => Some(if ctx.hand_size(ctx.me) <= 4 || fuel >= 1500.0 { 2400.0 } else { 1200.0 }),
            SCARR if !normal => Some(1100.0),
            SCARR | KAHKKI | GREN if normal => None,
            KAHKKI | GREN => if ctx.monsters(ctx.me).is_empty() && !outlet(ctx) { Some(200.0) } else { None },
            LURRIE if ctx.in_hand(DIANAIRA) => Some(if normal { 700.0 } else { 900.0 }),
            LURRIE => if normal || !ctx.monsters(ctx.me).is_empty() { None } else { Some(300.0) },
            BROWW => if normal { if open && ctx.obs.turn > 1 { Some(1400.0) } else { None } } else if ctx.monsters(ctx.me).is_empty() { Some(700.0) } else { None },
            ARMAGEDDON_KNIGHT if normal => Some(if reviver(ctx) || ctx.in_hand(DARK_ARMED) && darks_buried(ctx) == 2 { 2400.0 } else { 1500.0 }),
            // Kept while an outlet waits for her and somebody else can come.
            BEIIGE if normal && (open || wall < 1600) => Some(if outlet(ctx) { 1500.0 } else { 1650.0 }),
            PROMETHEUS if normal => {
                let grown = 1200 + 400 * ctx.graveyard(ctx.me).iter().filter(|c| dark(ctx, c)).count() as i32;
                let strikes = ctx.main1() && t.has(ChoiceKind::EnterBattle);
                let creator = ctx.in_hand(DARK_CREATOR);
                if strikes && open && grown >= ctx.opp_lp() { Some(9000.0) } else if strikes && (open && grown >= 2400 || !open && grown > wall && wall >= 1600) && !creator { Some(1700.0) } else { None }
            }
            PROMETHEUS => None,
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = &t.ctx;
        (choice.code().map(|c| ctx.canonical(c)) == Some(BLACK_ROSE)).then(|| ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 1800)
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Brron hits first: what his damage discards attacks after him.
        let i = t.find(ChoiceKind::Attack, Some(BRRON), None)?;
        let brron = ctx.card(t.choice(i).at()?)?;
        if best_throw(&ctx, 1, 1, false, None).0 < 900.0 || ctx.effects_drained() {
            return None;
        }
        let theirs = ctx.monsters(ctx.opp);
        if theirs.is_empty() {
            return t.pick(i);
        }
        let hit = theirs.iter().filter(|c| c.position.face_up && c.position.attack && c.attack < brron.attack && !ctx.battle_proof(c)).max_by_key(|c| ctx.threat(c))?;
        t.pick_targeting(i, vec![hit.at])
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = &t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let set = at.location == Location::SpellTrapZone;
        let struck = ctx.incoming_attack().map_or(false, |(a, b)| b.is_none() && a.attack >= 1000 || b.is_some() && ctx.attack_hurts(a, b) && a.attack < 2300);
        Some(match code {
            BROWW | GOLDD | SILLVA | BEIIGE | LURRIE | REIGN_BEAUX | KAHKKI | GREN | SCARR | MORPHING_JAR | LEVIATHAN => Response::new(130.0),
            BRRON => if best_throw(ctx, 1, 1, false, None).0 > 0.0 { Response::new(120.0) } else { Response::no() },
            ARMAGEDDON_KNIGHT => Response::new(120.0),
            RAGIN if ctx.hand_size(ctx.me) < 2 => Response::new(120.0),
            REQUISITION => if ctx.hand_size(ctx.opp) > 0 && !ctx.face_up_on_field(ctx.me, REQUISITION) { Response::new(125.0) } else if set && ctx.face_up_on_field(ctx.me, REQUISITION) && ctx.card(at).map_or(false, |c| c.position.face_up) { Response::new(125.0) } else { Response::no() },
            // Two cards that do something: against an attack, or when their
            // turn is over and ours begins.
            FINE => {
                let (gain, _) = best_throw(ctx, 2, 2, false, None);
                let body = ctx.hand().into_iter().any(|c| matches!(name(ctx, c), GOLDD | SILLVA));
                let good = gain >= 1300.0;
                if good && (Self::their_end(ctx) || struck && body || Self::doomed(t, at)) { Response::new(90.0) } else if Self::doomed(t, at) && gain >= 0.0 { Response::new(90.0) } else { Response::no() }
            }
            GATEWAY if !ctx.my_turn() => match lord_buried(ctx) {
                Some(lord) if ctx.view_data(lord).attack >= 1600 && ctx.free_monster_zones(ctx.me) > 0 && (Self::their_end(ctx) || struck || Self::doomed(t, at)) => Response::targeting(92.0, vec![lord.at]),
                _ => Response::no(),
            },
            GATEWAY => return if Self::doomed(t, at) { lord_buried(ctx).map(|lord| Response::targeting(92.0, vec![lord.at])) } else { Some(Response::no()) },
            DARK_DEAL => {
                let hand: Vec<f64> = ctx.hand().into_iter().map(|c| thrown(ctx, name(ctx, c), true)).collect();
                let mean = hand.iter().sum::<f64>() / hand.len().max(1) as f64;
                if ctx.my_lp() > 1500 && mean + 900.0 > 0.0 { Response::new(110.0) } else { Response::no() }
            }
            FORCES => {
                let lords = ctx.graveyard(ctx.me).into_iter().filter(|c| matches!(name(ctx, c), GOLDD | SILLVA | BROWW | BEIIGE)).count();
                if lords >= 2 && (Self::their_end(ctx) || Self::doomed(t, at)) { Response::new(70.0) } else { Response::no() }
            }
            THORN if set && !ctx.card(at).map_or(false, |c| c.position.face_up) => {
                if !ctx.face_up_on_field(ctx.me, THORN) && ctx.hand_size(ctx.opp) >= 1 && (Self::their_end(ctx) || Self::doomed(t, at)) { Response::new(60.0) } else { Response::no() }
            }
            SKULL_LAIR => {
                let up = ctx.card(at).map_or(false, |c| c.position.face_up);
                match Self::lair_level(ctx) {
                    Some(_) if ctx.obs.chain.is_empty() => Response::new(if up { 80.0 } else { 70.0 }),
                    _ => Response::no(),
                }
            }
            VEIL => match Self::drawn(ctx) {
                Some(code) if Self::keeps(ctx, code) || ctx.deck_size(ctx.me) <= 12 => Response::no(),
                _ => Response::new(120.0),
            },
            DEALINGS | LIGHTNING | COFFIN | CARD_DESTRUCTION | RAVEN | DARK_GREPHER | VALKYRUS | DARK_CREATOR | DARK_ARMED => Response::no(),
            _ => return None,
        })
    }

    fn allow_repeated_chain(&self, t: &Turn, index: usize) -> bool {
        matches!(t.choice(index).code().map(|c| t.ctx.canonical(c)), Some(BROWW | GOLDD | SILLVA | BEIIGE | KAHKKI | GREN | LURRIE | REIGN_BEAUX | REQUISITION | VEIL))
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = &t.ctx;
        match t.decision.subject.or(t.memory.last_activated).map(|c| ctx.canonical(c)) {
            Some(VEIL) => Some(ctx.deck_size(ctx.me) > 10),
            Some(BRRON) => Some(best_throw(ctx, 1, 1, false, None).0 > 0.0),
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = &t.ctx;
        let by = t.decision.subject.or(t.memory.last_activated).map(|c| ctx.canonical(c));
        let mine = ctx.obs.chain.last().map(|l| ctx.canonical(l.code));
        if by == Some(REIGN_BEAUX) || mine == Some(REIGN_BEAUX) {
            // His monsters, or his back row where ours are the stronger.
            let monsters: i32 = ctx.monsters(ctx.opp).iter().map(|c| ctx.threat(c)).sum();
            let rest: i32 = ctx.spell_traps(ctx.opp).iter().map(|c| ctx.threat(c)).sum();
            return Some(if monsters >= rest || t.decision.choices.len() < 2 { 0 } else { 1 });
        }
        // Dianaira: for the one Fabled.
        if by == Some(DIANAIRA) || t.choices().any(|(_, c)| c.description >> 20 == DIANAIRA as u64) {
            return t.choices().find(|(_, c)| c.description >> 20 == DIANAIRA as u64).map(|(i, _)| i);
        }
        None
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        let ctx = &t.ctx;
        match t.memory.last_activated.map(|c| ctx.canonical(c)) {
            Some(SKULL_LAIR) => Self::lair_level(ctx).map_or(false, |(level, _)| (t.decision.selected.len() as u32) < level),
            Some(RAVEN | COFFIN | GOLDD) => true,
            Some(PROMETHEUS) => t.decision.selected.len() < Self::shadows(ctx),
            _ => false,
        }
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = &t.ctx;
        let hint = t.decision.hint;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let code = member.code.map(|c| ctx.canonical(c));
        if member.at.controller != ctx.me {
            return None;
        }
        let code = code?;
        let picked = t.decision.selected.len();
        if source == Some(SKULL_LAIR) && hint == Hint::Banish {
            let want = Self::lair_level(ctx).map_or(1, |(level, _)| level as usize);
            // The small ones first; a lord may still come back.
            let worth = match code {
                GOLDD | SILLVA | REIGN_BEAUX | DARK_CREATOR => 900.0,
                _ => 100.0,
            };
            return Some(if picked < want { 2000.0 - worth } else { -1000.0 });
        }
        match hint {
            Hint::Discard | Hint::ToGraveyard if member.at.location == Location::Hand => {
                let effect = !matches!(source, Some(SNIPE_HUNTER | DARK_GREPHER | VALKYRUS | STARDUST | BRIONAC | LIGHTNING_VORTEX));
                if !effect || hint == Hint::ToGraveyard {
                    return Some(-price(ctx, code));
                }
                let them = !ctx.my_turn() && !matches!(source, Some(FINE | BRRON | REQUISITION | MORPHING_JAR)) || matches!(source, Some(DRAGGED_DOWN | DARK_DEAL));
                let least = match source { Some(FINE) => 2, _ => 1 };
                let most = match source { Some(RAVEN) => 60, Some(COFFIN) => 3, Some(FINE) => 2, _ => 1 };
                if them {
                    return Some(thrown(ctx, code, true));
                }
                let (_, cards) = best_throw(ctx, least, most, source == Some(COFFIN), None);
                Some(match cards.iter().position(|at| *at == member.at) {
                    Some(rank) => 8000.0 - rank as f64,
                    None => (thrown(ctx, code, false) + toll(ctx)).min(-1.0),
                })
            }
            // Banished, not even the Graveyard has it.
            Hint::Banish if member.at.location == Location::Hand => Some(-match code {
                PROMETHEUS => 200.0,
                BROWW => 800.0,
                REIGN_BEAUX => 900.0,
                BEIIGE => 1000.0,
                DARK_CREATOR => if darks_buried(ctx) >= 2 { 2300.0 } else { 1050.0 },
                GOLDD | SILLVA => if outlet(ctx) { 2000.0 } else { 1200.0 },
                _ => price(ctx, code),
            }),
            // As many as it takes to win the battle.
            Hint::Banish if source == Some(PROMETHEUS) => {
                let need = Self::shadows(ctx);
                Some(if picked < need { if matches!(code, GOLDD | SILLVA | REIGN_BEAUX | DARK_CREATOR) { 500.0 } else { 1000.0 } } else { -1000.0 })
            }
            // The small ones pay from the Graveyard.
            Hint::Banish => Some(match code {
                REIGN_BEAUX | GOLDD | SILLVA => -2000.0,
                DARK_CREATOR | DARK_ARMED => -1500.0,
                BEIIGE => -700.0,
                BROWW => -500.0,
                _ => -300.0,
            }),
            // What lies in the Graveyard is waiting for Gateway or Creator.
            Hint::ToGraveyard if member.at.location == Location::Deck => {
                let lords = ctx.graveyard(ctx.me).iter().filter(|c| matches!(name(ctx, c), GOLDD | SILLVA | REIGN_BEAUX)).count();
                Some(match code {
                    REIGN_BEAUX => 3000.0,
                    GOLDD | SILLVA if lords < 2 => 2600.0,
                    BROWW => 1500.0,
                    DARK_CREATOR => 100.0,
                    GOLDD | SILLVA => 1200.0,
                    BEIIGE => 1300.0,
                    _ => 600.0,
                })
            }
            Hint::SpecialSummon if member.at.location == Location::Graveyard => Some(match code {
                DARK_CREATOR => 3100.0,
                _ => ctx.data(code).attack as f64,
            }),
            Hint::AddToHand if source == Some(SCARR) => Some(match code {
                KAHKKI if outlet(ctx) && ctx.opp_best_attack() >= 2000 => 3000.0,
                BRRON => 2500.0,
                BEIIGE => 2400.0,
                BROWW => 1800.0,
                _ => 500.0,
            }),
            Hint::AddToHand if source == Some(FORCES) => Some(match code {
                GOLDD | SILLVA => 3000.0,
                BROWW => 2000.0,
                BEIIGE => 1900.0,
                _ => 500.0,
            }),
            Hint::Tribute | Hint::Release if code == LURRIE => Some(-50.0),
            Hint::SynchroMaterial => {
                let data = ctx.data(code);
                Some(-(data.attack.max(data.defense) as f64) - if data.is(types::SYNCHRO) { 2000.0 } else { 0.0 })
            }
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = &t.ctx;
        Some(match ctx.canonical(code) {
            GATEWAY | FINE | DARK_DEAL | SKULL_LAIR | REQUISITION | FORCES | VIRUS => true,
            THORN => !ctx.face_up_on_field(ctx.me, THORN),
            _ => return None,
        })
    }
}
