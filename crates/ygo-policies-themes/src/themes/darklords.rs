//! The `darklords` theme: great Fairies of the dark, by Valhalla on an empty
//! field, out of the Graveyard, or for a single Tribute.
//!
//! What the pilot does. Valhalla asks for an empty field, so it comes before
//! any other Summon, and Hecatrice goes for it when a great Fairy waits in the
//! hand. Asmodeus sends Superbia from the Deck, then whom she should bring
//! back; every revival is for Superbia, and Athena changes a small Fairy for
//! her. Trade-In and discards pay with Superbia while none lies in the
//! Graveyard. Desire takes a small Fairy as her one Tribute. Gifts of Life
//! Points wait for the Nurse or Bad Reaction to Simochi.
use ygo_policies::agent::{Response, Turn};
use ygo_policies::cards::{attributes, races};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member};
use ygo_policies::Strategy;
use crate::common::valhalla::{hall, hallowed, is_fairy};

const ARMAGEDDON_KNIGHT: u32 = 28985331;
const ATHENA: u32 = 48964966;
const BAD_REACTION_TO_SIMOCHI: u32 = 40633297;
const BOUNTIFUL_ARTEMIS: u32 = 32296881;
const CELESTIAL_TRANSFORMATION: u32 = 28890974;
const DARKLORD_ASMODEUS: u32 = 85771019;
const DARKLORD_DESIRE: u32 = 55690251;
const DARKLORD_EDEH_ARAE: u32 = 47664723;
const DARKLORD_NURSE_REFICULE: u32 = 67316075;
const DARKLORD_SUPERBIA: u32 = 11260714;
const DARKLORD_ZERATO: u32 = 40921744;
const DARK_CURE: u32 = 3701074;
const DARK_GREPHER: u32 = 14536035;
const DARK_VOLTANIS: u32 = 65282484;
const DOUBLE_COSTON: u32 = 44436472;
const FIRES_OF_DOOMSDAY: u32 = 46173679;
const GELLENDUO: u32 = 11662742;
const GIFT_CARD: u32 = 39526584;
const HECATRICE: u32 = 74968065;
const KURIBON: u32 = 47432275;
const MYSTIC_TOMATO: u32 = 83011277;
const PHANTOM_OF_CHAOS: u32 = 30312361;
const SOUL_TAKER: u32 = 81510157;
const SPLENDID_VENUS: u32 = 5645210;
const THE_PATHS_OF_DESTINY: u32 = 50470982;
const TRADE_IN: u32 = 38120068;
const UPSTART_GOBLIN: u32 = 70368879;
const VALHALLA_HALL_OF_THE_FALLEN: u32 = 1353770;
const VANDALGYON_THE_DARK_DRAGON_LORD: u32 = 24857466;

fn is_dark(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).is_monster() && ctx.data(code).attribute & attributes::DARK != 0
}

fn buried(ctx: &Ctx, code: u32) -> bool {
    ctx.graveyard(ctx.me).into_iter().any(|c| ctx.is(c, code))
}

fn stands(ctx: &Ctx, code: u32) -> bool {
    ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && ctx.is(c, code))
}

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Pilot)
}

/// Gifts turn into damage.
fn poisoned(ctx: &Ctx) -> bool {
    stands(ctx, DARKLORD_NURSE_REFICULE) && !ctx.effects_drained() || ctx.face_up_on_field(ctx.me, BAD_REACTION_TO_SIMOCHI)
}

/// A small body a great one may take the place of.
fn fodder<'a>(ctx: &Ctx<'a>, fairy: bool) -> Option<&'a CardView> {
    ctx.monsters(ctx.me)
        .into_iter()
        .filter(|c| c.attack <= 1900 && (!fairy || ctx.view_data(c).race & races::FAIRY != 0) && !(ctx.is(c, DARKLORD_NURSE_REFICULE) || ctx.is(c, BOUNTIFUL_ARTEMIS)))
        .min_by_key(|c| c.attack)
}

impl Pilot {
    /// Who should lie in the Graveyard next.
    fn sent(&self, ctx: &Ctx, code: u32) -> f64 {
        let code = ctx.canonical(code);
        match code {
            DARKLORD_SUPERBIA if !buried(ctx, code) => 9500.0,
            DARKLORD_ZERATO if ctx.in_hand(PHANTOM_OF_CHAOS) && !buried(ctx, code) => 9000.0,
            DARKLORD_ZERATO if !buried(ctx, code) => 8000.0,
            DARKLORD_EDEH_ARAE if !buried(ctx, code) => 7000.0,
            DARKLORD_DESIRE | DARKLORD_ASMODEUS => 1000.0,
            _ if buried(ctx, code) => 2000.0,
            _ => 4000.0 + ctx.data(code).attack as f64 / 10.0,
        }
    }

    /// Who comes back from there.
    fn raised(&self, ctx: &Ctx, card: &CardView) -> f64 {
        let code = ctx.canonical(card.code.unwrap_or(0));
        let friend = ctx.graveyard(ctx.me).into_iter().any(|c| !ctx.is(c, DARKLORD_SUPERBIA) && !ctx.is(c, DARKLORD_ASMODEUS) && !ctx.is(c, DARKLORD_DESIRE) && c.code.map_or(false, |c| is_fairy(ctx, c)));
        ctx.view_data(card).attack as f64 + if code == DARKLORD_SUPERBIA && friend { 3000.0 } else { 0.0 }
    }
}

impl Strategy for Pilot {
    fn value(&self, _: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            DARKLORD_ASMODEUS => 3300,
            DARKLORD_DESIRE => 3200,
            DARKLORD_SUPERBIA => 3000,
            ATHENA => 3000,
            DARKLORD_ZERATO => 2900,
            VALHALLA_HALL_OF_THE_FALLEN => 2000,
            DARKLORD_NURSE_REFICULE => 2100,
            BAD_REACTION_TO_SIMOCHI => 2000,
            BOUNTIFUL_ARTEMIS => 2200,
            HECATRICE => 1300,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|code| ctx.canonical(code)) else { return false };
        let hand = choice.at().map(|at| at.location) == Some(Location::Hand);
        match (choice.kind, code) {
            // A second Valhalla waits for the loss of the first.
            (ChoiceKind::Activate, VALHALLA_HALL_OF_THE_FALLEN) => hand && ctx.face_up_on_field(ctx.me, VALHALLA_HALL_OF_THE_FALLEN),
            (ChoiceKind::Activate, HECATRICE) => hand && (ctx.in_hand(VALHALLA_HALL_OF_THE_FALLEN) || ctx.face_up_on_field(ctx.me, VALHALLA_HALL_OF_THE_FALLEN) || ctx.hand_codes().iter().all(|c| hallowed(&ctx, *c) < 2200)),
            (ChoiceKind::Activate, GIFT_CARD | DARK_CURE) => !poisoned(&ctx),
            (ChoiceKind::Activate, THE_PATHS_OF_DESTINY) => !poisoned(&ctx) || ctx.my_lp() <= 2000 && ctx.opp_lp() > 2000,
            // The tokens forbid every other Summon of the turn.
            (ChoiceKind::Activate, FIRES_OF_DOOMSDAY) => ctx.my_turn() && !(ctx.monsters(ctx.me).is_empty() && ctx.my_lp() <= 2500),
            // Destroyed when the turn ends: one who leaves something behind.
            (ChoiceKind::Activate, CELESTIAL_TRANSFORMATION) => !ctx.my_turn() || !(ctx.in_hand(DARKLORD_ASMODEUS) || ctx.in_hand(DARKLORD_SUPERBIA)),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if t.decision.kind != DecisionKind::Idle {
            return None;
        }
        let theirs = ctx.monsters(ctx.opp);
        let great = ctx.hand_codes().into_iter().filter(|code| hallowed(&ctx, *code) >= 2200).count();
        // Cards first, as long as one is left for Valhalla.
        if great != 1 || !ctx.monsters(ctx.me).is_empty() || !ctx.in_hand(DARKLORD_SUPERBIA) && !ctx.in_hand(ATHENA) {
            if let Some(i) = t.activate(TRADE_IN) {
                return t.pick(i);
            }
        }
        if let Some(i) = hall(t) {
            return Some(i);
        }
        if let Some(i) = t.activate_from(DARKLORD_ASMODEUS, Location::MonsterZone).filter(|_| ctx.deck_size(ctx.me) > 6) {
            return t.pick(i);
        }
        // A small Fairy goes, Superbia comes, and brings it back.
        if let Some(i) = t.activate_from(ATHENA, Location::MonsterZone) {
            let small = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && !ctx.is(c, ATHENA) && ctx.view_data(c).race & races::FAIRY != 0).min_by_key(|c| c.attack);
            let best = ctx.graveyard(ctx.me).into_iter().filter(|c| !ctx.is(c, ATHENA) && !ctx.is(c, DARKLORD_ASMODEUS) && !ctx.is(c, DARKLORD_DESIRE) && c.code.map_or(false, |code| is_fairy(&ctx, code))).max_by_key(|c| (ctx.is(c, DARKLORD_SUPERBIA), ctx.view_data(c).attack));
            if let (Some(small), Some(best)) = (small, best) {
                if ctx.view_data(best).attack > small.attack + 300 {
                    return t.pick_targeting(i, vec![small.at, best.at]);
                }
            }
        }
        // Everything they have for one card, and Zerato himself.
        let darks = ctx.hand_codes().into_iter().filter(|code| is_dark(&ctx, *code)).count();
        let heavy = theirs.iter().filter(|c| ctx.threat(c) >= 1500).count();
        if darks > 0 && (heavy >= 2 || heavy == 1 && ctx.opp_best_attack() >= 2800) {
            if let Some(i) = t.activate_from(DARKLORD_ZERATO, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if darks > 1 && heavy > 0 && buried(&ctx, DARKLORD_ZERATO) {
            if let Some(i) = t.activate_from(PHANTOM_OF_CHAOS, Location::MonsterZone) {
                let zerato = ctx.graveyard(ctx.me).into_iter().find(|c| ctx.is(c, DARKLORD_ZERATO))?;
                return t.pick_targeting(i, vec![zerato.at]);
            }
        }
        if stands(&ctx, PHANTOM_OF_CHAOS) && heavy > 0 && darks > 0 {
            if let Some(i) = t.activate_from(DARKLORD_ZERATO, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(DARKLORD_DESIRE, Location::MonsterZone) {
            let target = theirs.iter().filter(|c| ctx.threat(c) >= 1500).max_by_key(|c| ctx.threat(c));
            if let Some(target) = target {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        // Half of her ATK is enough for Asmodeus' effect, and two tokens stay.
        if ctx.main1() && !ctx.effects_drained() {
            if let Some(i) = t.activate(CELESTIAL_TRANSFORMATION) {
                return t.pick(i);
            }
        }
        if poisoned(&ctx) {
            for code in [SOUL_TAKER, UPSTART_GOBLIN] {
                if let Some(i) = t.activate(code) {
                    return t.pick(i);
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        let up = c.kind == ChoiceKind::NormalSummon;
        let theirs = ctx.monsters(ctx.opp);
        // The hall asks for an empty field in our next turn as well.
        let hall = ctx.face_up_on_field(ctx.me, VALHALLA_HALL_OF_THE_FALLEN) && ctx.hand_codes().iter().any(|c| hallowed(&ctx, *c) >= 2200);
        Some(match code {
            DARKLORD_DESIRE if up => fodder(&ctx, true).map(|c| 3600.0 - c.attack as f64 / 10.0),
            DARKLORD_EDEH_ARAE if up => fodder(&ctx, false).filter(|c| c.attack <= 1600).map(|_| 2500.0),
            DARKLORD_ASMODEUS | DARKLORD_SUPERBIA | DARKLORD_ZERATO | DARK_VOLTANIS if up => {
                let tokens = ctx.monsters(ctx.me).into_iter().filter(|c| c.attack <= 1300).count();
                (stands(&ctx, DOUBLE_COSTON) || tokens >= 2).then_some(3300.0 + ctx.data(code).attack as f64 / 100.0)
            }
            ATHENA | SPLENDID_VENUS if up => stands(&ctx, GELLENDUO).then_some(3300.0),
            HECATRICE if !hall && !ctx.in_hand(VALHALLA_HALL_OF_THE_FALLEN) && ctx.hand_codes().iter().any(|c| hallowed(&ctx, *c) >= 2200) => None,
            // It counts twice next turn, and holds until then.
            DOUBLE_COSTON if up && ctx.hand_codes().iter().any(|c| is_dark(&ctx, *c) && ctx.data(*c).level >= 7) => Some(2000.0),
            GELLENDUO if up && (ctx.in_hand(ATHENA) || ctx.in_hand(SPLENDID_VENUS)) => Some(2100.0),
            DARKLORD_NURSE_REFICULE if up => {
                let gifts = ctx.hand_codes().into_iter().filter(|c| [GIFT_CARD, THE_PATHS_OF_DESTINY, SOUL_TAKER, UPSTART_GOBLIN].contains(&ctx.canonical(*c))).count()
                    + ctx.set_backrow(ctx.me).into_iter().filter(|c| ctx.is(c, GIFT_CARD) || ctx.is(c, THE_PATHS_OF_DESTINY)).count();
                let safe = theirs.iter().all(|c| c.attack < 1400);
                Some(if gifts > 0 { 2600.0 } else if safe { 1400.0 } else { 600.0 })
            }
            KURIBON if up => Some(if ctx.face_up_on_field(ctx.me, BAD_REACTION_TO_SIMOCHI) || stands(&ctx, DARKLORD_NURSE_REFICULE) { 2000.0 } else { 900.0 }),
            KURIBON => None,
            MYSTIC_TOMATO if up => Some(1700.0),
            ARMAGEDDON_KNIGHT if up => Some(if buried(&ctx, DARKLORD_SUPERBIA) { 1800.0 } else { 2200.0 }),
            DARK_GREPHER if up => Some(1950.0),
            PHANTOM_OF_CHAOS if up => {
                let hits = buried(&ctx, DARKLORD_ZERATO) && !theirs.is_empty() && ctx.hand_codes().iter().filter(|c| is_dark(&ctx, **c)).count() > 1;
                hits.then_some(2700.0)
            }
            BOUNTIFUL_ARTEMIS if up => Some(2100.0),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(c.code()?) {
            // His price is a Darklord for the Graveyard, where she is wanted.
            DARK_GREPHER => Some(ctx.in_hand(DARKLORD_SUPERBIA) && !buried(&ctx, DARKLORD_SUPERBIA) || ctx.hand_codes().iter().filter(|c| is_dark(&ctx, **c) && ctx.data(**c).level >= 5).count() >= 2),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let code = ctx.canonical(t.choice(index).code()?);
        Some(match code {
            GIFT_CARD => if poisoned(&ctx) { Response::new(300.0) } else { Response::no() },
            THE_PATHS_OF_DESTINY => if poisoned(&ctx) && (ctx.my_lp() > 2000 || ctx.opp_lp() <= 2000) { Response::new(280.0) } else { Response::no() },
            BAD_REACTION_TO_SIMOCHI => if !poisoned(&ctx) { Response::new(90.0) } else { Response::no() },
            DARK_CURE => if poisoned(&ctx) { Response::new(80.0) } else { Response::no() },
            DARK_VOLTANIS | VANDALGYON_THE_DARK_DRAGON_LORD | DARKLORD_SUPERBIA | ARMAGEDDON_KNIGHT => Response::new(120.0),
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let code = t.ctx.canonical(t.decision.subject?);
        matches!(code, DARKLORD_SUPERBIA | ARMAGEDDON_KNIGHT | HECATRICE | VANDALGYON_THE_DARK_DRAGON_LORD | DARK_VOLTANIS).then_some(true)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let from = member.at.location;
        let last = t.memory.last_activated.map(|c| ctx.canonical(c));
        match (t.decision.hint, from) {
            (Hint::SpecialSummon, Location::Hand) if is_fairy(&ctx, code) => Some(hallowed(&ctx, code) as f64),
            (Hint::ToGraveyard, Location::Deck) => Some(self.sent(&ctx, code)),
            (Hint::SpecialSummon | Hint::Target, Location::Graveyard) => Some(self.raised(&ctx, ctx.card(member.at)?)),
            (Hint::SpecialSummon, Location::Deck) if last == Some(MYSTIC_TOMATO) => Some(if code == DARKLORD_NURSE_REFICULE { 5000.0 } else { ctx.data(code).attack as f64 }),
            // What pays: Superbia while none lies there, a spare hall, then
            // whoever cannot come from the hand.
            (Hint::Discard | Hint::ToGraveyard, Location::Hand) => Some(match code {
                DARKLORD_SUPERBIA if !buried(&ctx, code) => -50.0,
                VALHALLA_HALL_OF_THE_FALLEN if ctx.face_up_on_field(ctx.me, code) || ctx.count_in(ctx.me, Location::Hand, code) > 1 => -100.0,
                DARKLORD_ZERATO if !buried(&ctx, code) => -400.0,
                DARKLORD_EDEH_ARAE => -500.0,
                DARKLORD_SUPERBIA | DARKLORD_ZERATO => -700.0,
                _ => return None,
            }),
            (Hint::Release | Hint::Tribute, Location::MonsterZone) => {
                let card = ctx.card(member.at)?;
                Some(-(card.attack.max(0) as f64))
            }
            _ => None,
        }
    }

    fn holds_back(&self) -> bool {
        true
    }
}
