//! Does this turn's battle end the duel?  The best use of our attackers
//! against what stands before them, on the numbers everyone sees.
//!
//! Nothing is kept for later when it does, and nothing else is done first.

use crate::agent::{Outcome, Strategy, Turn};
use crate::ctx::Ctx;
use crate::model::{CardRef, CardView, ChoiceKind, Location, Position};
use crate::staples::{COMPULSORY_EVACUATION_DEVICE, RAIGEKI_BREAK, SMASHING_GROUND};
use crate::tactics::default_outcome;

/// An attacker and the monster it strikes, or the player (`None`).
pub type Blow = (CardRef, Option<CardRef>);

/// A face-down monster nobody has seen.
fn unseen(card: &CardView) -> bool {
    !card.position.face_up && !card.known()
}

/// The damage of an attack that destroys its target; `None`: it does not.
fn strike(ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<i32> {
    // Whether it beats an unseen one shows only then: the weakest tries.
    if unseen(target) {
        return Some(0);
    }
    if !matches!(default_outcome(ctx, attacker, target, 0), Outcome::Win { trick: false }) || ctx.attack_negatable(target) {
        return None;
    }
    let exposed = target.position.face_up && target.position.attack;
    Some(if exposed { (attacker.attack - target.attack).max(0) } else { 0 })
}

/// The blows that take the opponent's last Life Points this turn, those at
/// monsters first; `gone`: monsters of theirs that would not be there.
pub fn blows(ctx: &Ctx, attackers: &[CardView], gone: &[CardRef]) -> Option<Vec<Blow>> {
    let life = ctx.opp_lp();
    // The weakest that beats a monster strikes it, the others the player.
    let mut attackers = attackers.to_vec();
    attackers.sort_by_key(|a| a.attack);
    let attackers = &attackers[..];
    if attackers.iter().map(|a| a.attack.max(0)).sum::<i32>() < life || !ctx.attack_locks().is_empty() {
        return None;
    }
    let theirs: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| !gone.contains(&c.at)).collect();
    let strikes: Vec<Vec<Option<i32>>> = attackers.iter().map(|a| theirs.iter().map(|b| strike(ctx, a, b)).collect()).collect();

    fn search(at: usize, damage: i32, life: i32, attackers: &[CardView], strikes: &[Vec<Option<i32>>], taken: &mut Vec<Option<usize>>, direct: &mut Vec<usize>) -> bool {
        // Only with nothing left before them do attackers reach the player.
        let open = taken.iter().all(|t| t.is_some());
        if damage >= life && (direct.is_empty() || open) {
            return true;
        }
        if at == attackers.len() {
            return false;
        }
        for target in 0..taken.len() {
            if taken[target].is_none() {
                if let Some(hit) = strikes[at][target] {
                    taken[target] = Some(at);
                    if search(at + 1, damage + hit, life, attackers, strikes, taken, direct) {
                        return true;
                    }
                    taken[target] = None;
                }
            }
        }
        direct.push(at);
        if search(at + 1, damage + attackers[at].attack.max(0), life, attackers, strikes, taken, direct) {
            return true;
        }
        direct.pop();
        search(at + 1, damage, life, attackers, strikes, taken, direct)
    }

    let (mut taken, mut direct) = (vec![None; theirs.len()], Vec::new());
    if !search(0, 0, life, attackers, &strikes, &mut taken, &mut direct) {
        return None;
    }
    let mut plan: Vec<Blow> = taken.iter().zip(&theirs).filter_map(|(by, target)| by.map(|a| (attackers[a].at, Some(target.at)))).collect();
    plan.extend(direct.into_iter().map(|a| (attackers[a].at, None)));
    Some(plan)
}

/// Our monsters that can attack this turn.
pub fn attackers(ctx: &Ctx) -> Vec<CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).cloned().collect()
}

/// The next step of a turn that ends the duel in battle: a removal or a
/// Summon that makes it so, or the Battle Phase itself.
pub fn idle<S: Strategy + ?Sized>(s: &S, t: &mut Turn) -> Option<usize> {
    let ctx = t.ctx;
    let enter = t.find(ChoiceKind::EnterBattle, None, None)?;
    // On an open field the shared rule goes to battle by itself.
    if !ctx.main1() || ctx.monsters(ctx.opp).is_empty() {
        return None;
    }
    // With a monster unseen the win is a hope: the turn is played as ever.
    let sure = |gone: &[CardRef]| ctx.monsters(ctx.opp).iter().all(|c| gone.contains(&c.at) || !unseen(c));
    let ours = attackers(&ctx);
    if sure(&[]) && blows(&ctx, &ours, &[]).is_some() {
        if let Some(i) = crate::staples::clear_backrow(s, t) {
            return Some(i);
        }
        // Their Set cards may stop it: first all that stands behind it.
        let answered = ctx.spell_traps(ctx.opp).iter().any(|c| !c.position.face_up);
        return if answered { None } else { t.pick(enter) };
    }
    // One monster of theirs less.
    for code in [SMASHING_GROUND, COMPULSORY_EVACUATION_DEVICE, RAIGEKI_BREAK] {
        let Some(i) = t.activate(code).filter(|_| s.allow_staple(t, code) && !ctx.wasted(code)) else { continue };
        let theirs = ctx.monsters(ctx.opp);
        let candidates: Vec<&CardView> = if code == SMASHING_GROUND {
            theirs.into_iter().filter(|c| c.position.face_up).max_by_key(|c| c.defense).into_iter().collect()
        } else {
            theirs
        };
        let aimed = code != SMASHING_GROUND;
        let opens = candidates
            .into_iter()
            .filter(|c| ctx.reaches(c, code, aimed, code != COMPULSORY_EVACUATION_DEVICE))
            .find(|c| sure(&[c.at]) && blows(&ctx, &ours, &[c.at]).is_some());
        if let Some(target) = opens {
            return t.pick_targeting(i, vec![target.at]);
        }
    }
    // One attacker of ours more.
    let mut summons: Vec<(i32, usize)> = t
        .choices()
        .filter(|(_, c)| c.kind == ChoiceKind::NormalSummon)
        .filter_map(|(i, c)| c.code().map(|code| (i, code)))
        .filter(|(_, code)| ctx.data(*code).tributes() == 0)
        .map(|(i, code)| (ctx.data(code).attack, i))
        .collect();
    summons.sort_unstable_by(|a, b| b.cmp(a));
    for (attack, i) in summons.into_iter().take(1) {
        let Some(card) = t.view(t.choice(i)) else { continue };
        let at = CardRef { location: Location::MonsterZone, sequence: 100, ..card.at };
        let fresh = CardView { at, position: Position::FACE_UP_ATTACK, attack, defense: ctx.view_data(card).defense, ..card.clone() };
        let mut with: Vec<CardView> = ours.clone();
        with.push(fresh);
        if sure(&[]) && blows(&ctx, &with, &[]).is_some() {
            return t.pick(i);
        }
    }
    None
}

/// The next attack of a battle that ends the duel.
pub fn battle(t: &mut Turn) -> Option<usize> {
    let ctx = t.ctx;
    if ctx.monsters(ctx.opp).is_empty() {
        return None;
    }
    let ours: Vec<CardView> = t
        .choices()
        .filter(|(i, c)| c.kind == ChoiceKind::Attack && t.fresh(*i))
        .filter_map(|(_, c)| c.at().and_then(|at| ctx.card(at)).cloned())
        .collect();
    let (attacker, target) = *blows(&ctx, &ours, &[])?.first()?;
    let i = t.find_where(|c| c.kind == ChoiceKind::Attack && c.at() == Some(attacker))?;
    t.pick_targeting(i, target.into_iter().collect())
}
