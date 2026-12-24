//! Does this turn's battle end the duel?  The best use of our attackers
//! against what stands before them, on the numbers everyone sees.
//!
//! Nothing is kept for later when it does, and nothing else is done first.

use crate::agent::{value, Outcome, Strategy, Turn};
use crate::ctx::Ctx;
use crate::model::{CardRef, CardView, ChoiceKind, Location, Position};
use crate::staples::{CALL_OF_THE_HAUNTED, COMPULSORY_EVACUATION_DEVICE, MONSTER_REBORN, PREMATURE_BURIAL, RAIGEKI_BREAK, SMASHING_GROUND};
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
    if !ctx.main1() {
        return None;
    }
    // On an open field the shared rule goes to battle by itself.
    if ctx.monsters(ctx.opp).is_empty() {
        let ours = attackers(&ctx);
        return if crate::trial::on("lethal-more") && blows(&ctx, &ours, &[]).is_none() { together(s, t, &ours) } else { None };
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
        .filter_map(|(i, c)| c.code().map(|code| (i, ctx.data(code))))
        .filter(|(_, d)| d.tributes() == 0)
        .map(|(i, d)| (d.attack, i))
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
    if crate::trial::on("lethal-more") { together(s, t, &ours) } else { None }
}

/// What one more answer adds to this turn's battle.
struct Help {
    index: usize,
    aimed: Vec<CardRef>,
    /// Attackers more, and a monster of theirs less.
    brings: Vec<CardView>,
    takes: Option<CardRef>,
    /// The order they are played in: bodies that come by themselves, the
    /// revived, the Normal Summon, a removal.
    step: u8,
    price: i32,
}

/// The first step of a turn that wins with two or three cards together: the
/// win is worth every one of them.  The cheapest that does it is played.
fn together<S: Strategy + ?Sized>(s: &S, t: &mut Turn, ours: &[CardView]) -> Option<usize> {
    let ctx = t.ctx;
    let theirs = ctx.monsters(ctx.opp);
    let free = ctx.free_monster_zones(ctx.me);
    let stands = |card: &CardView, slot: usize| {
        let data = ctx.view_data(card);
        let at = CardRef { controller: ctx.me, location: Location::MonsterZone, sequence: 100 + slot as u32 };
        CardView { at, position: Position::FACE_UP_ATTACK, attack: data.attack, defense: data.defense, ..card.clone() }
    };
    let mut helps: Vec<Help> = Vec::new();
    for (index, c) in t.choices().filter(|(i, _)| t.fresh(*i)) {
        let Some(code) = c.code().map(|k| ctx.canonical(k)) else { continue };
        let slot = 4 * index;
        match c.kind {
            ChoiceKind::NormalSummon if ctx.data(code).tributes() == 0 => {
                if let Some(card) = t.view(c) {
                    helps.push(Help { index, aimed: Vec::new(), brings: vec![stands(card, slot)], takes: None, step: 2, price: 100 });
                }
            }
            ChoiceKind::SpecialSummon if c.at().map_or(false, |at| at.location != Location::Extra) && s.special_summon(t, c) != Some(false) => {
                if let Some(card) = t.view(c) {
                    helps.push(Help { index, aimed: Vec::new(), brings: vec![stands(card, slot)], takes: None, step: 0, price: 300 });
                }
            }
            ChoiceKind::Activate if s.allow_staple(t, code) && !ctx.wasted(code) => {
                let price = value(s, &ctx, Some(code), None);
                if matches!(code, SMASHING_GROUND | COMPULSORY_EVACUATION_DEVICE | RAIGEKI_BREAK) {
                    let highest = theirs.iter().filter(|c| c.position.face_up).map(|c| c.defense).max();
                    for card in theirs.iter().filter(|c| ctx.reaches(c, code, code != SMASHING_GROUND, code != COMPULSORY_EVACUATION_DEVICE)) {
                        if code != SMASHING_GROUND || card.position.face_up && Some(card.defense) == highest {
                            helps.push(Help { index, aimed: vec![card.at], brings: Vec::new(), takes: Some(card.at), step: 3, price });
                        }
                    }
                } else if !ctx.valley() {
                    // The best it brings back; and the next, should another
                    // card bring that one.
                    let count = |card: &CardView| match code {
                        MONSTER_REBORN => ctx.view_data(card).is_monster().then_some(1),
                        CALL_OF_THE_HAUNTED | PREMATURE_BURIAL => (ctx.view_data(card).is_monster() && card.at.controller == ctx.me).then_some(1),
                        _ => s.brings_back(&ctx, code, card),
                    };
                    let mut dead: Vec<(usize, &CardView)> = ctx.graveyard(ctx.me).into_iter().chain(ctx.graveyard(ctx.opp)).filter_map(|c| count(c).map(|n| (n, c))).collect();
                    dead.sort_by_key(|(_, c)| std::cmp::Reverse(ctx.view_data(c).attack));
                    let Some(&(many, _)) = dead.first() else { continue };
                    for first in 0..if many == 1 { 2 } else { 1 } {
                        let of: Vec<&CardView> = dead.iter().skip(first).take(many).map(|(_, c)| *c).collect();
                        if of.len() == many {
                            helps.push(Help { index, aimed: of.iter().map(|c| c.at).collect(), brings: of.iter().enumerate().map(|(k, c)| stands(c, slot + k)).collect(), takes: None, step: 1, price });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    helps.truncate(14);
    let wins = |of: &[&Help]| {
        let apart = of.iter().enumerate().all(|(k, a)| of[..k].iter().all(|b| {
            a.index != b.index && !(a.step == 2 && b.step == 2) && a.aimed.iter().all(|x| !b.aimed.contains(x))
                // One card of the hand is one body.
                && !(a.step != 1 && b.step != 1 && a.takes.is_none() && b.takes.is_none() && t.choice(a.index).at() == t.choice(b.index).at())
        }));
        if !apart || of.iter().map(|h| h.brings.len()).sum::<usize>() > free {
            return false;
        }
        let gone: Vec<CardRef> = of.iter().filter_map(|h| h.takes).collect();
        let with: Vec<CardView> = ours.iter().chain(of.iter().flat_map(|h| h.brings.iter())).cloned().collect();
        theirs.iter().all(|c| gone.contains(&c.at) || !unseen(c)) && blows(&ctx, &with, &gone).is_some()
    };
    let n = helps.len();
    let mut best: Option<(i32, usize)> = None;
    let mut consider = |of: &[usize]| {
        let set: Vec<&Help> = of.iter().map(|k| &helps[*k]).collect();
        let price: i32 = set.iter().map(|h| h.price).sum();
        if best.map_or(true, |(least, _)| price < least) && wins(&set) {
            let first = *of.iter().min_by_key(|k| helps[**k].step).unwrap();
            best = Some((price, first));
        }
    };
    for a in 0..n {
        consider(&[a]);
        for b in a + 1..n {
            consider(&[a, b]);
            for c in b + 1..n {
                consider(&[a, b, c]);
            }
        }
    }
    let (_, first) = best?;
    let (index, aimed) = (helps[first].index, helps[first].aimed.clone());
    t.memory.winning = ctx.obs.turn;
    t.pick_targeting(index, aimed)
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
