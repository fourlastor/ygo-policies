//! What a monster of ours is worth on the field.
use ygo_policies::agent::{Outcome, Turn};
use ygo_policies::cards::attributes;
use ygo_policies::ctx::Ctx;
use ygo_policies::model::{CardRef, CardView, Location, Position};
use ygo_policies::{staples, tactics};
use super::battle::before_battle;
use super::cards::{BLACK_ROSE, CATASTOR, GOYO_GUARDIAN, NATURIA_BARKION, NATURIA_BEAST, NATURIA_LANDOISE, STARDUST};

/// What a big monster is worth on our field now: its ATK, what it can take of theirs, and what it stops.
pub fn boss(ctx: &Ctx, code: u32) -> f64 {
    let attack = ctx.data(code).attack as f64;
    let theirs = ctx.monsters(ctx.opp);
    let threat = ctx.opp_best_attack();
    let wall = theirs.iter().filter(|c| c.position.face_up).map(|c| ctx.battle_stat(c)).max().unwrap_or(0);
    let mut worth = attack;
    if !theirs.is_empty() && attack > wall as f64 {
        worth += 400.0;
    }
    if threat as f64 >= attack {
        worth -= 700.0;
    }
    let strongest = theirs.iter().filter(|c| c.position.face_up).max_by_key(|c| ctx.threat(c));
    worth
        + match ctx.canonical(code) {
            GOYO_GUARDIAN => {
                if theirs.iter().any(|c| c.position.face_up && ctx.battle_stat(c) < 2800 && !ctx.battle_proof(c)) { 900.0 } else { 400.0 }
            }
            staples::BRIONAC => {
                let spare = ctx.hand().len() as f64;
                if spare > 0.0 && strongest.is_some_and(|c| ctx.threat(c) >= 2300) { 1300.0 } else { 200.0 }
            }
            CATASTOR => {
                let dark = |c: &&CardView| ctx.view_data(c).attribute & attributes::DARK != 0;
                if strongest.is_some_and(|c| !dark(&c) && ctx.battle_stat(c) >= 2200) { 1700.0 } else if strongest.is_some_and(|c| !dark(&c)) { 400.0 } else { 0.0 }
            }
            NATURIA_BEAST => 700.0,
            NATURIA_BARKION => if ctx.set_backrow(ctx.opp).is_empty() { 300.0 } else { 600.0 },
            NATURIA_LANDOISE => 300.0 * ctx.hand().iter().filter(|c| ctx.view_data(c).is_spell()).count().min(2) as f64,
            BLACK_ROSE => {
                let net = ctx.field_strength(ctx.opp) - ctx.field_strength(ctx.me) + 500 * ctx.spell_traps(ctx.opp).len() as i32 - 700 * ctx.spell_traps(ctx.me).len() as i32;
                if net >= 2500 { 1500.0 } else { -2600.0 }
            }
            STARDUST => 500.0,
            staples::SCRAP_DRAGON => 700.0,
            _ => 0.0,
        }
}

/// What a monster of ours that stands there is worth as a body: half of what it can hit for, no more once it is outgrown.
pub fn spent(ctx: &Ctx, card: &CardView) -> f64 {
    let stat = if card.position.attack { card.attack } else { card.attack.max(card.defense / 2) }.max(0) as f64;
    let outgrown = card.position.face_up && card.attack < ctx.opp_best_attack() && card.defense < ctx.opp_best_attack();
    let boss = if ctx.view_data(card).is_extra() { 1600.0 } else { 0.0 };
    boss + if outgrown { stat * 0.25 } else { stat * 0.5 }
}

/// How a monster with nothing to do but fight does on our field: the battle it wins this turn, and whether it is still there
/// after their next one. `more`: ATK it gets besides its own; `falls_well`: what its fall brings us.
pub fn stands(t: &Turn, code: u32, up: bool, more: i32, falls_well: f64) -> f64 {
    let ctx = t.ctx;
    stands_by(t, code, up, more, falls_well, &|a, target| matches!(tactics::default_outcome(&ctx, a, target, 0), Outcome::Win { trick: false }))
}

/// [`stands`] where the deck knows better which battles its monsters win.
pub fn stands_by(t: &Turn, code: u32, up: bool, more: i32, falls_well: f64, wins: &dyn Fn(&CardView, &CardView) -> bool) -> f64 {
    let ctx = t.ctx;
    let data = ctx.data(code);
    let attack = ctx.attack_once_up(code) + more;
    let theirs = ctx.monsters(ctx.opp);
    let threat = ctx.opp_best_attack();
    let alone = ctx.monsters(ctx.me).is_empty();
    if !up {
        let holds = data.defense >= threat;
        let base = if threat == 0 && theirs.is_empty() { 700.0 } else if holds { 1300.0 } else { 500.0 + if alone { threat as f64 * 0.2 } else { 0.0 } };
        return base + data.defense as f64 * 0.4 + falls_well * 0.8;
    }
    let mut score = attack as f64;
    let mut left = threat;
    if before_battle(t) && ctx.attack_locks().is_empty() {
        if theirs.is_empty() {
            score += 500.0;
        } else {
            let mock = CardView {
                at: CardRef { controller: ctx.me, location: Location::MonsterZone, sequence: 0 },
                code: Some(code),
                position: Position::FACE_UP_ATTACK,
                attack,
                defense: data.defense,
                level: data.level,
                can_attack: true,
                battles: 0,
                counters: 0,
                coin_effect: None,
                negated: false,
            };
            let ours: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).collect();
            // One that no attacker of ours takes, else any while they are more than our attackers.
            let prey = theirs
                .iter()
                .filter(|c| wins(&mock, c) && (theirs.len() > ours.len() || !ours.iter().any(|a| wins(a, c))))
                .max_by_key(|c| ctx.threat(c));
            if let Some(prey) = prey {
                score += 500.0 + ctx.threat(prey) as f64 * 0.4;
                left = theirs.iter().filter(|c| c.at != prey.at && c.position.face_up).map(|c| c.attack).max().unwrap_or(0);
            }
        }
    }
    if left > attack {
        score += falls_well - 400.0 - (left - attack) as f64 * 0.5;
    } else if theirs.is_empty() && attack < 1700 {
        // Something bigger comes more often than not.
        score += falls_well * 0.5 - 500.0;
    }
    score
}
