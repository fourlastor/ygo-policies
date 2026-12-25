//! Magical Dimension: whom it takes, and when it answers.
use ygo_policies::agent::{Response, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::model::{CardRef, CardView, Location};

/// A Spellcaster gives its place to a stronger one of the hand, and a
/// monster of theirs goes with it: the one of ours that Magical Dimension
/// takes.
pub fn dimension(ctx: &Ctx) -> Option<CardRef> {
    let comes = ctx.hand().into_iter().map(|c| ctx.view_data(c)).filter(|d| d.is_monster() && d.race & races::SPELLCASTER != 0).map(|d| d.attack).max()?;
    let price = |c: &CardView| if ctx.can_attack(c) || !ctx.view_data(c).is(types::FUSION) { c.attack.max(ctx.view_data(c).attack) } else { 0 };
    let goes = ctx.monsters(ctx.me).into_iter().min_by_key(|c| price(c))?;
    let hit = ctx.monsters(ctx.opp).iter().map(|c| ctx.sweep_worth(c)).max().unwrap_or(0);
    (hit >= 1500 && comes + hit > price(goes) + 900).then_some(goes.at)
}

/// The monster that would fall makes the place for Magical Dimension.
pub fn dimension_answers(t: &Turn) -> Response {
    let ctx = t.ctx;
    let struck = ctx.incoming_attack().filter(|(a, b)| b.is_some() && ctx.attack_hurts(a, *b)).and_then(|(_, b)| b.map(|b| b.at));
    let link = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp);
    let aimed = link.and_then(|l| l.targets.iter().find(|at| at.controller == ctx.me && at.location == Location::MonsterZone).copied());
    match struck.or(aimed) {
        Some(at) if ctx.card(at).map_or(false, |c| !ctx.view_data(c).is_extra()) => Response::targeting(88.0, vec![at]),
        _ => Response::no(),
    }
}
