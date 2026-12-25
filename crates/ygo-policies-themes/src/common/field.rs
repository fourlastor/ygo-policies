//! Who stands on the field.
use ygo_policies::ctx::Ctx;
use ygo_policies::model::{CardRef, CardView, Location};

const GALE: u32 = 2009101;

/// A player's face-up monsters.
pub fn faces<'a>(ctx: &Ctx<'a>, player: u8) -> Vec<&'a CardView> {
    ctx.monsters(player).into_iter().filter(|c| c.position.face_up).collect()
}

/// Ours that a card of theirs, last on the chain, is aimed at.
pub fn aimed(ctx: &Ctx) -> Option<CardRef> {
    // Gale halves, he takes nobody away.
    let link = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp && ctx.canonical(l.code) != GALE)?;
    link.targets.iter().copied().find(|at| at.controller == ctx.me && at.location == Location::MonsterZone && ctx.card(*at).is_some_and(|c| c.position.face_up))
}
