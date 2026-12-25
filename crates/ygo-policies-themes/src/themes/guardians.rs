//! The `guardians` theme: Guardian Eatos for nothing while no monster lies in
//! our Graveyard, and the weapons she and the others wear.
//!
//! What the pilot does. Eatos comes before anything that could put a monster
//! into our Graveyard, and costs are paid with Spells and Traps while she is to
//! come. Bazoo and Soul Release banish what lies there and is in her way. She
//! sends a weapon away only for a blow that wins the battle or the duel.
//! Valhalla brings a great Fairy on an empty field before any Normal Summon.
//! Arsenal Summoner is Set and finds Eatos. Izanagi keeps the Spirits on the
//! field that stand there well; one still goes home for Spirit's Invitation.
use ygo_policies::agent::{Response, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member};
use ygo_policies::Strategy;
use crate::common::valhalla::{hall, hallowed};

const AIRKNIGHT_PARSHATH: u32 = 18036057;
const ARSENAL_SUMMONER: u32 = 85489096;
const ASURA_PRIEST: u32 = 2134346;
const BANISHER_OF_THE_RADIANCE: u32 = 94853057;
const BAZOO_THE_SOUL_EATER: u32 = 40133511;
const DARK_CORE: u32 = 70231910;
const DIMENSIONAL_FISSURE: u32 = 81674782;
const D_D_SURVIVOR: u32 = 48092532;
const GELLENDUO: u32 = 11662742;
const GRAVITY_AXE_GRARL: u32 = 32022366;
const GUARDIAN_ANGEL_JOAN: u32 = 68007326;
const GUARDIAN_EATOS: u32 = 34022290;
const GUARDIAN_OF_ORDER: u32 = 71799173;
const GUARDIAN_STATUE: u32 = 75209824;
const HECATRICE: u32 = 74968065;
const HIDDEN_ARMORY: u32 = 52105192;
const IMPERIAL_CUSTOM: u32 = 9995766;
const INABA_WHITE_RABBIT: u32 = 77084837;
const IZANAGI: u32 = 6544078;
const IZANAMI: u32 = 43543777;
const MACRO_COSMOS: u32 = 30241314;
const MAGIC_PLANTER: u32 = 1073952;
const MAJESTIC_MECH_GORYU: u32 = 95701283;
const MAJESTIC_MECH_OHKA: u32 = 69303178;
const OTOHIME: u32 = 39751093;
const RETURN_FROM_THE_DIFFERENT_DIMENSION: u32 = 27174286;
const SCRAP_IRON_SCARECROW: u32 = 98427577;
const SKULL_LAIR: u32 = 6733059;
const SOUL_RELEASE: u32 = 5758500;
const SPIRITS_INVITATION: u32 = 92394653;
const VALHALLA_HALL_OF_THE_FALLEN: u32 = 1353770;
const YAKSHA: u32 = 94215860;

/// Monsters in our Graveyard, each of them in Eatos' way.
fn buried(ctx: &Ctx) -> usize {
    ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).is_monster()).count()
}

fn stands(ctx: &Ctx, code: u32) -> bool {
    ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && ctx.is(c, code))
}

/// Nothing goes to the Graveyard.
fn gated(ctx: &Ctx) -> bool {
    ctx.monsters_banished() || stands(ctx, BANISHER_OF_THE_RADIANCE)
}

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Pilot)
}

impl Pilot {
    /// Bodies that win as they stand: another one is only another card for
    /// their Mirror Force or Dark Hole.
    fn enough(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let great: Vec<i32> = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.attack >= 2000).map(|c| c.attack).collect();
        let open = ctx.monsters(ctx.opp).is_empty();
        let kills = open && t.has(ChoiceKind::EnterBattle) && great.iter().sum::<i32>() + 2500 >= ctx.opp_lp();
        let first = ctx.obs.turn == 1;
        !kills && great.len() >= if first { 1 } else { 2 }
    }

    /// The banished come back for one attack that ends the duel.
    fn homecoming(&self, ctx: &Ctx) -> bool {
        let mut comes: Vec<i32> = ctx.banished(ctx.me).into_iter().filter(|c| ctx.view_data(c).is_monster()).map(|c| ctx.view_data(c).attack).collect();
        comes.sort_unstable_by(|a, b| b.cmp(a));
        comes.truncate(ctx.free_monster_zones(ctx.me));
        let ours: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
        let theirs = ctx.monsters(ctx.opp);
        let walls: i32 = theirs.iter().map(|c| ctx.battle_stat(c).max(1500)).sum();
        ctx.my_turn() && ctx.main1() && !comes.is_empty() && theirs.len() <= 2 && comes.iter().sum::<i32>() + ours - walls >= ctx.opp_lp()
    }

    /// Whom Skull Lair can take: its Level in monsters of our Graveyard.
    fn lair<'a>(&self, ctx: &Ctx<'a>) -> Option<&'a CardView> {
        let price = buried(ctx) as u32;
        ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && (1..=price).contains(&c.level) && ctx.threat(c) >= 1700).max_by_key(|c| ctx.threat(c))
    }

    /// Eatos sends a weapon, and takes up to three monsters from their
    /// Graveyard for 500 ATK each.
    fn strike(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !ctx.main1() || !t.has(ChoiceKind::EnterBattle) {
            return None;
        }
        let i = t.activate_from(GUARDIAN_EATOS, Location::MonsterZone)?;
        let eatos = ctx.card(t.choice(i).at()?)?;
        let taken = ctx.graveyard(ctx.opp).into_iter().filter(|c| ctx.view_data(c).is_monster()).count().min(3) as i32;
        // The weapon's own 500 go with it.
        let after = eatos.attack + 500 * taken - 500;
        let theirs = ctx.monsters(ctx.opp);
        let best = theirs.iter().map(|c| ctx.battle_stat(c)).max().unwrap_or(0);
        let wins = theirs.is_empty() && after >= ctx.opp_lp();
        if taken > 0 && (wins || best >= eatos.attack && after > best) {
            return t.pick(i);
        }
        None
    }
}

impl Strategy for Pilot {
    fn value(&self, _: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            GUARDIAN_EATOS => 3000,
            IZANAGI => 2500,
            GUARDIAN_ANGEL_JOAN => 2900,
            MAJESTIC_MECH_GORYU => 2900,
            MAJESTIC_MECH_OHKA => 2400,
            DIMENSIONAL_FISSURE | MACRO_COSMOS => 1900,
            VALHALLA_HALL_OF_THE_FALLEN => 1900,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|code| ctx.canonical(code)) else { return false };
        let hand = choice.at().map(|at| at.location) == Some(Location::Hand);
        let waits = ctx.in_hand(GUARDIAN_EATOS) && buried(&ctx) == 0;
        match (choice.kind, code) {
            (ChoiceKind::Activate, VALHALLA_HALL_OF_THE_FALLEN) => hand && ctx.face_up_on_field(ctx.me, VALHALLA_HALL_OF_THE_FALLEN),
            (ChoiceKind::Activate, HECATRICE) => {
                hand && (waits || ctx.in_hand(VALHALLA_HALL_OF_THE_FALLEN) || ctx.face_up_on_field(ctx.me, VALHALLA_HALL_OF_THE_FALLEN) || ctx.hand_codes().iter().all(|c| hallowed(&ctx, *c) < 2200))
            }
            // The top card of our Deck may be a monster.
            (ChoiceKind::Activate, HIDDEN_ARMORY) => waits && !gated(&ctx),
            // One gate is enough.
            (ChoiceKind::Activate, DIMENSIONAL_FISSURE) => hand && ctx.monsters_banished(),
            (ChoiceKind::Activate, SOUL_RELEASE) => {
                let ours = buried(&ctx);
                let clears = (1..=5).contains(&ours) && (ctx.in_hand(GUARDIAN_EATOS) || ours >= 3);
                !clears
            }
            (ChoiceKind::Activate, RETURN_FROM_THE_DIFFERENT_DIMENSION) => !self.homecoming(&ctx),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if t.decision.kind != DecisionKind::Idle {
            return None;
        }
        // On an empty field the hall first: Eatos does not mind who stands
        // there, and can be the one it brings when a monster lies in her way.
        if let Some(i) = hall(t) {
            return Some(i);
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(GUARDIAN_EATOS), Some(Location::Hand)).filter(|_| !self.enough(t)) {
            return t.pick(i);
        }
        // Gone from the Graveyard, they are out of her way and in Bazoo's fist.
        if ctx.in_hand(GUARDIAN_EATOS) && buried(&ctx) > 0 {
            if let Some(i) = t.activate_from(BAZOO_THE_SOUL_EATER, Location::MonsterZone).filter(|_| buried(&ctx) <= 3) {
                return t.pick(i);
            }
            if let Some(i) = t.activate(SOUL_RELEASE) {
                return t.pick(i);
            }
        }
        if buried(&ctx) > 0 && ctx.main1() && t.has(ChoiceKind::EnterBattle) {
            if let Some(i) = t.activate_from(BAZOO_THE_SOUL_EATER, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if !ctx.monsters_banished() {
            if let Some(i) = t.activate_from(DIMENSIONAL_FISSURE, Location::Hand) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(RETURN_FROM_THE_DIFFERENT_DIMENSION).filter(|_| t.has(ChoiceKind::EnterBattle)) {
            return t.pick(i);
        }
        if let Some(i) = self.strike(t) {
            return Some(i);
        }
        if ctx.hand_codes().len() >= 2 {
            if let Some(i) = t.activate(DARK_CORE) {
                let ours = ctx.my_best_attack();
                let worst = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, DARK_CORE, true, false)).max_by_key(|c| ctx.threat(c));
                if let Some(worst) = worst.filter(|c| ctx.threat(c) >= 1900 && ctx.battle_stat(c) >= ours) {
                    return t.pick_targeting(i, vec![worst.at]);
                }
            }
        }
        // An idol that has nothing to do is two cards.
        if let Some(i) = t.activate(MAGIC_PLANTER) {
            let idle = ctx
                .spell_traps(ctx.me)
                .into_iter()
                .chain(ctx.monsters(ctx.me))
                .filter(|c| c.position.face_up && ctx.view_data(c).is(types::TRAP) && c.attack <= 1000)
                .min_by_key(|c| c.attack);
            if let Some(idle) = idle {
                return t.pick_targeting(i, vec![idle.at]);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        let up = c.kind == ChoiceKind::NormalSummon;
        let theirs = ctx.monsters(ctx.opp);
        Some(match code {
            ARSENAL_SUMMONER => (!up).then_some(if theirs.is_empty() { 2600.0 } else { 2300.0 }),
            GUARDIAN_STATUE => (!up).then_some(1900.0),
            BANISHER_OF_THE_RADIANCE if up && !ctx.monsters_banished() => Some(2100.0),
            D_D_SURVIVOR if up => Some(if gated(&ctx) { 2300.0 } else { 1750.0 }),
            // A Set card of theirs goes back, and she comes again.
            YAKSHA if up => Some(2000.0 + if ctx.set_backrow(ctx.opp).is_empty() { 0.0 } else { 200.0 }),
            ASURA_PRIEST if up => Some(1700.0 + 250.0 * theirs.iter().filter(|c| c.known() && ctx.battle_stat(c) < 1700).count() as f64),
            INABA_WHITE_RABBIT if up => Some(if ctx.opp_lp() <= 1500 { 3000.0 } else { 1200.0 }),
            OTOHIME if up => (!theirs.is_empty()).then_some(1300.0),
            IZANAMI if up => (!ctx.graveyard(ctx.me).into_iter().any(|c| ctx.view_data(c).is(types::SPIRIT))).then_some(1000.0).or(Some(1900.0)),
            YAKSHA | ASURA_PRIEST | INABA_WHITE_RABBIT => None,
            BAZOO_THE_SOUL_EATER if up => Some(1600.0 + 300.0 * buried(&ctx).min(3) as f64),
            GELLENDUO if up => Some(2000.0),
            GELLENDUO => None,
            MAJESTIC_MECH_GORYU | GUARDIAN_ANGEL_JOAN | AIRKNIGHT_PARSHATH if up && stands(&ctx, GELLENDUO) => Some(3000.0),
            // Without the hall she is gone when the turn ends.
            MAJESTIC_MECH_OHKA if up => (theirs.is_empty() && ctx.opp_lp() <= 2400).then_some(3500.0),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(c.code()?) {
            GUARDIAN_EATOS | GUARDIAN_OF_ORDER => Some(!self.enough(t)),
            // The Spirit that goes is the one we can do without.
            IZANAGI => Some(!self.enough(t) && ctx.hand_codes().iter().filter(|c| ctx.data(**c).is(types::SPIRIT)).count() >= 2 || ctx.monsters(ctx.me).is_empty()),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let code = ctx.canonical(t.choice(index).code()?);
        Some(match code {
            // It is Set again each time, and stops one attack: the heaviest.
            SCRAP_IRON_SCARECROW => match ctx.incoming_attack() {
                Some((attacker, target)) if ctx.attack_hurts(attacker, target) => {
                    let later = ctx.monsters(ctx.opp).into_iter().filter(|c| c.at != attacker.at && c.position.face_up && c.position.attack && c.battles == 0).map(|c| c.attack).max().unwrap_or(0);
                    if later > attacker.attack + 300 && attacker.attack < ctx.my_lp() { Response::no() } else { Response::targeting(90.0, vec![attacker.at]) }
                }
                _ => Response::no(),
            },
            // Under it no idol falls, in battle or otherwise.
            IMPERIAL_CUSTOM => {
                let idols = ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && ctx.view_data(c).is(types::TRAP));
                if idols && !ctx.face_up_on_field(ctx.me, code) { Response::new(95.0) } else { Response::no() }
            }
            SKULL_LAIR => self.lair(&ctx).map_or(Response::no(), |c| Response::targeting(65.0, vec![c.at])),
            MACRO_COSMOS => if gated(&ctx) { Response::no() } else { Response::new(60.0) },
            SPIRITS_INVITATION => {
                // Before the Spirits of this turn go home.
                let spirit = ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && ctx.view_data(c).is(types::SPIRIT));
                if spirit && !ctx.monsters(ctx.opp).is_empty() && ctx.my_turn() && !ctx.face_up_on_field(ctx.me, code) { Response::new(75.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        let code = ctx.canonical(t.decision.subject?);
        if ctx.data(code).is(types::SPIRIT) && stands(&ctx, IZANAGI) {
            let theirs = ctx.monsters(ctx.opp);
            let invites = ctx.face_up_on_field(ctx.me, SPIRITS_INVITATION) && !theirs.is_empty();
            return Some(invites || ctx.data(code).attack < ctx.opp_best_attack());
        }
        None
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(member.code?);
        let data = ctx.data(code);
        let from = member.at.location;
        let mine = member.at.controller == ctx.me;
        let last = t.memory.last_activated.map(|c| ctx.canonical(c));
        match (t.decision.hint, from) {
            // Out of her way first, then what they would use again.
            (Hint::Banish | Hint::Target, Location::Graveyard) if last == Some(SOUL_RELEASE) || last == Some(GUARDIAN_EATOS) => Some(if mine { if data.is_monster() { 9000.0 } else { -5000.0 } } else if data.is_monster() { 4000.0 + data.attack as f64 } else { 100.0 }),
            (Hint::AddToHand, Location::Deck) if mine && last == Some(ARSENAL_SUMMONER) => Some(match code {
                GUARDIAN_EATOS if !ctx.in_hand(code) && buried(&ctx) <= 1 => 9000.0,
                GRAVITY_AXE_GRARL => 6000.0,
                GUARDIAN_EATOS => 5500.0,
                _ => 3000.0 + data.attack as f64 / 10.0,
            }),
            (Hint::SpecialSummon, Location::Hand) if mine && data.race & races::FAIRY != 0 => {
                // She comes for nothing afterwards, when nothing is in her way.
                let free = code == GUARDIAN_EATOS && buried(&ctx) == 0;
                Some(hallowed(&ctx, code) as f64 - if free { 1500.0 } else { 0.0 })
            }
            (Hint::Discard | Hint::ToGraveyard, Location::Hand) if mine && !gated(&ctx) => {
                let clear = buried(&ctx) == 0;
                let eatos = ctx.in_hand(GUARDIAN_EATOS);
                if clear && data.is_monster() { Some(if eatos { -6000.0 } else { -3000.0 }) } else { None }
            }
            (Hint::Banish, Location::Hand) if mine && data.is(types::SPIRIT) => Some(match code {
                INABA_WHITE_RABBIT | OTOHIME => -100.0,
                IZANAMI => -200.0,
                _ => -(data.attack as f64),
            }),
            (Hint::Banish, Location::Graveyard) if mine && data.attribute & attributes::EARTH != 0 => Some(-(data.attack as f64) / 100.0),
            _ => None,
        }
    }

    fn holds_back(&self) -> bool {
        true
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        // Bazoo and Soul Release take all they can.
        let ctx = t.ctx;
        if t.memory.last_activated.map(|c| ctx.canonical(c)) == Some(SKULL_LAIR) {
            return self.lair(&ctx).map_or(false, |c| (t.decision.selected.len() as u32) < c.level);
        }
        matches!(t.memory.last_activated.map(|c| ctx.canonical(c)), Some(BAZOO_THE_SOUL_EATER | SOUL_RELEASE | GUARDIAN_EATOS))
    }
}
