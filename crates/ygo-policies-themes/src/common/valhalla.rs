//! Valhalla, Hall of the Fallen, and the Fairies it brings.
use ygo_policies::agent::Turn;
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::model::Location;

const DARKLORD_ASMODEUS: u32 = 85771019;
const DARKLORD_DESIRE: u32 = 55690251;
const HECATRICE: u32 = 74968065;
const VALHALLA_HALL_OF_THE_FALLEN: u32 = 1353770;

/// A Fairy among the monsters.
pub fn is_fairy(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).is_monster() && ctx.data(code).race & races::FAIRY != 0
}

/// What a Fairy is worth that Valhalla brings from the hand.
pub fn hallowed(ctx: &Ctx, code: u32) -> i32 {
    let code = ctx.canonical(code);
    if !is_fairy(ctx, code) || code == DARKLORD_DESIRE || ctx.data(code).is(types::SPIRIT) {
        return 0;
    }
    ctx.data(code).attack + if code == DARKLORD_ASMODEUS { 400 } else { 0 }
}

/// Valhalla from the hand and its Summon, while our field is empty.
pub fn hall(t: &mut Turn) -> Option<usize> {
    let ctx = t.ctx;
    if !ctx.monsters(ctx.me).is_empty() {
        return None;
    }
    let best = ctx.hand_codes().into_iter().map(|code| hallowed(&ctx, code)).max().unwrap_or(0);
    if best < 1700 {
        return None;
    }
    if let Some(i) = t.activate_from(VALHALLA_HALL_OF_THE_FALLEN, Location::SpellTrapZone) {
        return t.pick(i);
    }
    if best < 2200 || ctx.face_up_on_field(ctx.me, VALHALLA_HALL_OF_THE_FALLEN) {
        return None;
    }
    if let Some(i) = t.activate_from(VALHALLA_HALL_OF_THE_FALLEN, Location::Hand) {
        return t.pick(i);
    }
    let i = t.activate_from(HECATRICE, Location::Hand)?;
    t.pick(i)
}
