//! The battle of this turn: is it still to come, and what wins it?
use ygo_policies::agent::Turn;
use ygo_policies::ctx::Ctx;
use ygo_policies::model::{CardRef, CardView, ChoiceKind, DecisionKind};

/// Our Main Phase 1, with a Battle Phase to come.
pub fn before_battle(t: &Turn) -> bool {
    t.ctx.main1() && t.has(ChoiceKind::EnterBattle)
}

/// Our Main Phase with the attacks behind us, or none to come.
pub fn after_battle(t: &Turn) -> bool {
    t.decision.kind == DecisionKind::Idle && !before_battle(t)
}

/// The direct attacks of this turn, with `more` ATK beside what stands, end the duel.
pub fn wins_now(t: &Turn, more: i32) -> bool {
    let ctx = t.ctx;
    before_battle(t) && ctx.monsters(ctx.opp).is_empty() && ctx.attack_locks().is_empty()
        && more + ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack.max(0)).sum::<i32>() >= ctx.opp_lp()
}

/// The highest number an attack of ours has to get past.
pub fn wall(ctx: &Ctx) -> i32 {
    ctx.monsters(ctx.opp).iter().map(|c| ctx.battle_stat(c)).max().unwrap_or(0)
}

/// The attacker of ours this much more ATK does most for.
pub fn wearer(t: &Turn, more: i32, fits: &dyn Fn(&CardView) -> bool) -> Option<CardRef> {
    let ctx = t.ctx;
    let ours: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && fits(c)).collect();
    if before_battle(t) {
        let beaten = |attack: i32, c: &CardView| attack > ctx.battle_stat(c) && !ctx.battle_proof(c);
        let all: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).collect();
        let won = ctx.monsters(ctx.opp).into_iter().filter(|c| c.known() && !all.iter().any(|o| beaten(o.attack, c))).filter_map(|c| {
            ours.iter().filter(|o| ctx.can_attack(o) && beaten(o.attack + more, c)).max_by_key(|o| o.attack).map(|o| (ctx.threat(c), o.at))
        });
        if let Some((_, at)) = won.max_by_key(|(threat, _)| *threat) {
            return Some(at);
        }
    }
    // It stands up to what would run it over.
    let best = ctx.opp_best_attack();
    ours.iter().filter(|o| o.position.attack && (o.attack <= best && best < o.attack + more || best == 0 && ctx.can_attack(o))).max_by_key(|o| o.attack).map(|o| o.at)
}
