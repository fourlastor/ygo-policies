//! The Naturia Synchro Monsters, who negate.
use ygo_policies::agent::{Response, Turn};
use super::cards::{NATURIA_BARKION, NATURIA_BEAST, NATURIA_LANDOISE};

const NATURIA_EXTERIO: u32 = 99916754;

/// The Naturia that negate, for a price that is nearly always worth it: two
/// cards of the Deck for a Spell, two of the Graveyard for a Trap, a Spell of
/// the hand for a monster's effect.
pub fn denies(t: &Turn, code: u32) -> Option<Response> {
    let ctx = t.ctx;
    if !matches!(code, NATURIA_BEAST | NATURIA_BARKION | NATURIA_LANDOISE | NATURIA_EXTERIO) {
        return None;
    }
    let Some(link) = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp) else { return Some(Response::no()) };
    let monster = ctx.data(link.code).is_monster();
    let aimed = link.targets.iter().any(|at| at.controller == ctx.me);
    let threat = ctx.card(link.source).map_or(0, |c| ctx.threat(c));
    let worth = match code {
        NATURIA_BEAST => ctx.deck_size(ctx.me) > 9 || aimed,
        NATURIA_LANDOISE => aimed || threat >= 1500 || ctx.data(link.code).attack >= 1800,
        _ => true,
    };
    Some(if worth && !(monster && code != NATURIA_LANDOISE) { Response::new(97.0) } else { Response::no() })
}
