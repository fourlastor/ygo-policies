//! Offering to the Snake Deity.
use ygo_policies::cards::races;
use ygo_policies::ctx::Ctx;
use ygo_policies::model::{CardRef, CardView};
use super::worth::spent;

const OFFERING: u32 = 93217231;

/// Offering to the Snake Deity: a Reptile of ours, the `doomed` one if there
/// is one, and two cards of theirs, with what we gain by it.
pub fn offering(ctx: &Ctx, doomed: Option<CardRef>) -> Option<(i32, Vec<CardRef>)> {
    let mut prey: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, OFFERING, true, true)).collect();
    prey.sort_by_key(|c| -ctx.threat(c));
    let ours = match doomed {
        Some(at) => ctx.card(at)?,
        None => ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).race & races::REPTILE != 0).min_by(|a, b| spent(ctx, a).total_cmp(&spent(ctx, b)))?,
    };
    if prey.len() < 2 || !ours.position.face_up || ctx.view_data(ours).race & races::REPTILE == 0 {
        return None;
    }
    let gain = ctx.threat(prey[0]) + ctx.threat(prey[1]) - if doomed.is_some() { 0 } else { spent(ctx, ours) as i32 * 2 };
    Some((gain, vec![ours.at, prey[0].at, prey[1].at]))
}
