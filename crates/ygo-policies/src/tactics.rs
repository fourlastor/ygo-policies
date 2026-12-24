//! Deck-independent play: summons, attacks, positions, setting backrow.

use crate::agent::{value, Outcome, Strategy, Turn};
use crate::cards::types;
use crate::ctx::Ctx;
use crate::knowledge::{Burn, Fate, ALWAYS};
use crate::model::{CardRef, CardView, ChoiceKind, Location};

/// Our monsters that can still attack take the opponent's last Life Points
/// on an open field (no monsters, no attack lock): attack before anything
/// that would spend them (Synchro or Fusion materials, Tributes).
pub fn lethal_on_board(t: &Turn) -> bool {
    let ctx = t.ctx;
    if !ctx.main1() || !t.has(ChoiceKind::EnterBattle) || !ctx.monsters(ctx.opp).is_empty() || !ctx.attack_locks().is_empty() {
        return false;
    }
    let damage: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack.max(0)).sum();
    damage >= ctx.opp_lp()
}

/// Best Normal Summon / Set, or `None` to keep the summon.
pub fn normal_summon<S: Strategy + ?Sized>(s: &S, t: &Turn) -> Option<usize> {
    let ctx = t.ctx;
    let threat = ctx.opp_best_attack();
    let opp_empty = ctx.monsters(ctx.opp).is_empty();
    let mut own: Vec<i32> = ctx
        .monsters(ctx.me)
        .iter()
        .map(|c| value(s, &ctx, None, Some(c)))
        .collect();
    own.sort_unstable();
    let mut best: Option<(f64, usize)> = None;
    for (i, choice) in t.choices() {
        if !matches!(choice.kind, ChoiceKind::NormalSummon | ChoiceKind::SetMonster) || !t.fresh(i) {
            continue;
        }
        let Some(code) = choice.code() else { continue };
        if choice.kind == ChoiceKind::NormalSummon && enough(s, t, code) {
            continue;
        }
        let score = match s.summon_score(t, choice) {
            Some(None) => continue,
            Some(Some(score)) => score,
            None => {
                let data = ctx.data(code);
                let worth = value(s, &ctx, Some(code), None);
                let tributes = data.tributes() as usize;
                if tributes > 0 {
                    // Only tribute when the new monster is clearly better.
                    if own.len() < tributes {
                        continue;
                    }
                    let cost: i32 = own.iter().take(tributes).sum();
                    if worth <= cost + 300 {
                        continue;
                    }
                }
                // An attacker (1600 ATK and more, 1200 DEF and less) is not
                // Set: face-down it holds nothing.
                let attacker = data.attack >= 1600 && data.defense <= 1200;
                let flip = data.is(types::FLIP);
                let face_up_ok = data.attack >= threat || opp_empty || attacker;
                if choice.kind == ChoiceKind::SetMonster {
                    if face_up_ok && !flip {
                        continue;
                    }
                    if !flip && crate::trial::on("hold-back") && idle_body(&ctx, data.defense) {
                        continue;
                    }
                    data.defense as f64 - 500.0 + if flip { 900.0 } else { 0.0 }
                } else {
                    if !face_up_ok || flip {
                        continue;
                    }
                    worth as f64
                }
            }
        };
        if best.map_or(true, |b| score > b.0) {
            best = Some((score, i));
        }
    }
    best.map(|b| b.1)
}

/// A Set monster of ours that, turned up, makes a Synchro Monster with
/// another: one face-up, one that turns up too, or this turn's Normal Summon.
/// Alone, a small Tuner stays Set for the rest of the duel.
pub fn flip_for_synchro<S: Strategy + ?Sized>(s: &S, t: &Turn) -> Option<usize> {
    let ctx = t.ctx;
    let turned = |c: &CardView| t.choices().any(|(_, choice)| choice.kind == ChoiceKind::ChangePosition && choice.at() == Some(c.at));
    let best = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).map(|c| c.attack).max().unwrap_or(0);
    let open = ctx.monsters(ctx.opp).is_empty();
    t.find_where(|choice| {
        if choice.kind != ChoiceKind::ChangePosition {
            return false;
        }
        let Some(card) = t.view(choice).filter(|c| !c.position.face_up) else { return false };
        let data = ctx.view_data(card);
        if !s.allow_reposition(t, card) || data.level == 0 || (open && data.attack >= 500) {
            return false;
        }
        let field = ctx
            .monsters(ctx.me)
            .into_iter()
            .filter(|c| c.at != card.at && (c.position.face_up || turned(c)))
            .map(|c| (ctx.view_data(c).is_tuner(), if c.level > 0 { c.level } else { ctx.view_data(c).level }));
        let hand = t
            .choices()
            .filter(|(_, c)| c.kind == ChoiceKind::NormalSummon)
            .filter_map(|(_, c)| c.code())
            .map(|code| ctx.data(ctx.canonical(code)))
            .filter(|d| d.tributes() == 0)
            .map(|d| (d.is_tuner(), d.level));
        let worth = field
            .chain(hand)
            .filter(|(tuner, _)| *tuner != data.is_tuner())
            .filter_map(|(_, level)| synchro_worth(s, &ctx, level + data.level))
            .max()
            .unwrap_or(0);
        worth >= 2200 && worth > best
    })
}

/// A free body from the hand on the first turn, when nothing can attack yet,
/// is only one more to lose: it comes with the attack.  And see [`enough`].
pub fn body_waits<S: Strategy + ?Sized>(s: &S, t: &Turn, code: u32) -> bool {
    let first = s.holds_back() && t.ctx.obs.turn == 1 && !s.brings(&t.ctx, t.ctx.canonical(code));
    first || enough(s, t, code)
}

/// Beside two attackers of ours that need as many turns without it, and with
/// Set cards of theirs that may take all of them at once, a monster stays in
/// the hand: it follows when they are gone.
pub fn enough<S: Strategy + ?Sized>(s: &S, t: &Turn, code: u32) -> bool {
    let ctx = t.ctx;
    if !s.holds_back() || s.brings(&ctx, ctx.canonical(code)) || ctx.set_backrow(ctx.opp).is_empty() {
        return false;
    }
    let mut ours: Vec<i32> = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && c.position.attack).map(|c| c.attack.max(0)).collect();
    let now: i32 = ours.iter().sum();
    let mut theirs: Vec<i32> = ctx.monsters(ctx.opp).iter().map(|c| if c.known() { ctx.battle_stat(c) } else { 1500 }).collect();
    if !theirs.is_empty() {
        // Each of theirs falls to one of ours: what comes on top would only
        // stand beside them when Mirror Force or Torrential Tribute is there.
        ours.sort_unstable_by(|a, b| b.cmp(a));
        theirs.sort_unstable_by(|a, b| b.cmp(a));
        return crate::trial::on("enough-fights")
            && ctx.main1()
            && ours.len() >= theirs.len()
            && ours.iter().zip(&theirs).all(|(a, b)| a > b)
            && now + ctx.data(code).attack - theirs.iter().sum::<i32>() < ctx.opp_lp();
    }
    let turns = |attack: i32| (ctx.opp_lp() + attack - 1) / attack.max(1);
    let next = ctx.data(code).attack;
    if crate::trial::on("two-enough") && ours.len() >= 2 && now >= 3000 && now + next < ctx.opp_lp() {
        return true;
    }
    ours.len() >= 2 && now >= 2000 && turns(now) == turns(now + next)
}

/// A small body beside a monster of ours that stands holds nothing: it stays
/// in the hand, for a Tribute, a cost or a Synchro.
pub fn idle_body(ctx: &Ctx, defense: i32) -> bool {
    let best = ctx.opp_best_attack();
    let stands = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.attack.max(c.defense) >= best.max(1500));
    stands && defense < 1500
}

/// Their one monster is smaller than the monster this turn's Normal Summon
/// brings: it is left to that monster, a board wipe is kept for more.
pub fn outgrown<S: Strategy + ?Sized>(s: &S, t: &Turn) -> bool {
    let ctx = t.ctx;
    let theirs = ctx.monsters(ctx.opp);
    theirs.len() == 1
        && normal_summon(s, t)
            .map(|i| t.choice(i))
            .filter(|c| c.kind == ChoiceKind::NormalSummon)
            .and_then(|c| c.code())
            .map_or(false, |code| ctx.data(code).attack > ctx.battle_stat(theirs[0]))
}

/// Each of theirs falls to one of ours this turn: the bodies attack first, and
/// are one monster after the battle.
pub fn fights_first(t: &Turn) -> bool {
    crate::trial::on("fuse-after") && each_falls(t)
}

/// In Main Phase 1, with the attack ahead: their monsters fall one by one to
/// those of ours that stand.
pub fn each_falls(t: &Turn) -> bool {
    let ctx = t.ctx;
    if !ctx.main1() || !t.has(ChoiceKind::EnterBattle) || !ctx.attack_locks().is_empty() {
        return false;
    }
    let mut ours: Vec<i32> = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).collect();
    let mut theirs: Vec<i32> = ctx.monsters(ctx.opp).iter().map(|c| if c.known() { ctx.battle_stat(c) } else { 1500 }).collect();
    ours.sort_unstable_by(|a, b| b.cmp(a));
    theirs.sort_unstable_by(|a, b| b.cmp(a));
    !theirs.is_empty() && ours.len() >= theirs.len() && ours.iter().zip(&theirs).all(|(a, b)| a > b)
}

/// Does it do its work when it comes, or before the battle: Brionac, Trishula,
/// Black Rose Dragon, Scrap Dragon, Hyunlei, Shi En?
fn works_before_battle(code: u32) -> bool {
    matches!(code, 50321796 | 52687916 | 73580471 | 76774528 | 2203790 | 29981921)
}

/// What a Synchro of this Level takes from our field at the least: the attack
/// of the cheapest Tuner and others of ours that make it, a body counting for
/// 500 however small.
fn synchro_cost(ctx: &Ctx, level: u32) -> Option<i32> {
    let ours: Vec<(u32, bool, i32)> = ctx
        .monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up)
        .map(|c| {
            let data = ctx.view_data(c);
            (data.level, data.is(types::TUNER), c.attack.max(500))
        })
        .collect();
    (1usize..1 << ours.len())
        .map(|set| ours.iter().enumerate().filter(|(i, _)| set >> i & 1 == 1).map(|(_, m)| *m).collect::<Vec<_>>())
        .filter(|of| of.iter().filter(|m| m.1).count() == 1 && of.iter().map(|m| m.0).sum::<u32>() == level)
        .map(|of| of.iter().map(|m| m.2).sum())
        .min()
}

/// Generic Extra Deck summon: take the strongest one when it helps.
pub fn extra_deck_summon<S: Strategy + ?Sized>(s: &S, t: &Turn) -> Option<usize> {
    let ctx = t.ctx;
    let options: Vec<usize> = t
        .choices()
        .filter(|(i, c)| {
            c.kind == ChoiceKind::SpecialSummon
                && c.at().map(|a| a.location) == Some(Location::Extra)
                && t.fresh(*i)
        })
        .map(|(i, _)| i)
        .collect();
    let mut allowed = Vec::new();
    for i in options {
        let choice = t.choice(i);
        let permission = s.special_summon(t, choice);
        if permission == Some(false) { continue; }
        if permission != Some(true) && fights_first(t) && !works_before_battle(ctx.canonical(choice.code().unwrap_or(0))) { continue; }
        let score = match s.extra_summon_score(t, choice) {
            Some(None) => continue,
            Some(Some(score)) => Some(score),
            None => {
                if permission != Some(true) && ctx.main1() && ctx.monsters(ctx.opp).is_empty() {
                    // Open field: several direct attackers beat one big one.
                    let attack: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
                    if attack >= ctx.data(choice.code().unwrap_or(0)).attack {
                        continue;
                    }
                }
                None
            }
        };
        allowed.push((i, score));
    }
    // What it is worth beyond the bodies it takes: they attack too, and bring
    // more than one Synchro does.
    let worth = |index: usize| {
        let code = t.choice(index).code();
        let worth = value(s, &ctx, code, None);
        let cost = code.filter(|_| crate::trial::on("rank-by-cost")).and_then(|c| synchro_cost(&ctx, ctx.data(c).level));
        worth - cost.unwrap_or(0)
    };
    if crate::trial::on("cost-too-much") && ctx.main1() {
        let theirs = ctx.monsters(ctx.opp).iter().filter(|c| c.known()).map(|c| ctx.battle_stat(c)).max().unwrap_or(0);
        let ours = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).map(|c| c.attack).max().unwrap_or(0);
        allowed.retain(|&(index, score)| {
            let code = t.choice(index).code().unwrap_or(0);
            let cost = synchro_cost(&ctx, ctx.data(code).level).unwrap_or(0);
            score.is_some() || theirs >= ours || value(s, &ctx, Some(code), None) + 300 > cost
        });
    }
    allowed
        .into_iter()
        .map(|(index, score)| (index, score.unwrap_or_else(|| worth(index) as f64)))
        // Like max_by_key, max_by retains the last equally ranked option.
        .max_by(|(_, left), (_, right)| left.total_cmp(right))
        .map(|(index, _)| index)
}

pub fn reposition<S: Strategy + ?Sized>(s: &S, t: &Turn) -> Option<usize> {
    let ctx = t.ctx;
    let threat = ctx.opp_best_attack();
    let opp_empty = ctx.monsters(ctx.opp).is_empty();
    let can_battle = t.has(ChoiceKind::EnterBattle);
    t.find_where(|c| {
        if c.kind != ChoiceKind::ChangePosition {
            return false;
        }
        let Some(card) = c.at().and_then(|at| ctx.card(at)) else { return false };
        if !s.allow_reposition(t, card) { return false; }
        let data = ctx.view_data(card);
        if ctx.main1() && can_battle && !card.position.attack {
            // Face-down Flip monsters flip up on their own terms.
            // Swing when it clears the board's biggest threat, or at least
            // wins some battle on public numbers.
            let wins_something = ctx.monsters(ctx.opp).iter().any(|target| {
                target.known()
                    && matches!(
                        s.attack_outcome(&ctx, card, target)
                            .unwrap_or_else(|| default_outcome(&ctx, card, target, 0)),
                        Outcome::Win { trick: false }
                    )
            });
            let worth_swinging = card.attack >= 500 && (card.attack > threat || opp_empty || wins_something);
            (worth_swinging && card.position.face_up)
                || (!card.position.face_up && data.attack > threat.max(499) && !data.is(types::FLIP) && data.attack > data.defense)
        } else if !ctx.main1() && card.position.attack && card.position.face_up {
            card.attack < threat && card.defense >= card.attack
        } else {
            false
        }
    })
}

pub fn set_spell_trap<S: Strategy + ?Sized>(s: &S, t: &Turn) -> Option<usize> {
    let ctx = t.ctx;
    let answers = t.find_where(|c| {
        if c.kind != ChoiceKind::SetSpellTrap {
            return false;
        }
        let Some(code) = c.code() else { return false };
        let data = ctx.data(code);
        s.set_spell_trap(t, code)
            .unwrap_or(data.is_trap() || data.is(types::QUICKPLAY))
    });
    if answers.is_some() || !crate::trial::on("bluff-sets") {
        return answers;
    }
    // A Spell that waits does so Set: it can be played from there, and until
    // then it is one more card they must fear and one more their removal may
    // hit.  A zone stays free for what is drawn.
    let taken = ctx.spell_traps(ctx.me).iter().filter(|c| c.at.sequence < 5).count();
    if taken >= 4 {
        return None;
    }
    t.find_where(|c| {
        c.kind == ChoiceKind::SetSpellTrap
            && c.code().map_or(false, |code| {
                let data = ctx.data(code);
                data.is_spell() && !data.is(types::FIELD) && s.set_spell_trap(t, code) != Some(false)
            })
    })
}

/// Default battle resolution on public numbers, with an optional hand trick.
/// Card facts adjust it ([`crate::knowledge`]): monsters battle does not
/// destroy, monsters that take their attacker with them, Damage Step ATK
/// changes, monsters that switch position when attacked.
pub fn default_outcome(ctx: &Ctx, attacker: &CardView, target: &CardView, trick: i32) -> Outcome {
    if !target.position.face_up && !target.known() {
        // Unknown face-down monster: what it shows is worth the battle, for
        // all but the weakest attackers.  Waiting for a strong one lets a Set
        // board stall most of a Deck.
        let striking = ctx.facts(attacker).striking;
        let atk = attacker.attack + striking.bonus;
        if atk >= 600 {
            return Outcome::Win { trick: false };
        }
        if trick > 0 && atk + trick >= 600 {
            return Outcome::Win { trick: true };
        }
        return Outcome::Lose;
    }
    let met = ctx.attack_meets(Some(attacker), target);
    default_outcome_with_meets(ctx, attacker, target, trick, met)
}

/// Resolve a known target with explicitly supplied battle facts. Exact
/// transaction forecasts can remove a hypothetical stat-change prior before
/// comparing the actual offered change, without losing shared battle rules.
pub(crate) fn default_outcome_with_meets(
    ctx: &Ctx,
    attacker: &CardView,
    target: &CardView,
    trick: i32,
    met: crate::ctx::Meets,
) -> Outcome {
    let striking = ctx.facts(attacker).striking;
    let removes = ctx.strike_removes(attacker, target);
    // No battle: one of the two is gone before damage calculation.
    if met.facts.attacker != Fate::Unharmed && met.facts.before_damage {
        return if met.facts.leaves { Outcome::Trade } else { Outcome::Lose };
    }
    if removes == Some(true) {
        return if striking.leaves { Outcome::Trade } else { Outcome::Win { trick: false } };
    }
    let atk = met.facts.attacker_atk.apply(attacker.attack + striking.bonus);
    let (stat, defending) = (met.stat, met.defending);
    let outcome = if met.survives {
        // Nothing of theirs is destroyed; an Attack Position wall at least as
        // strong still destroys our attacker.
        if !defending && atk <= stat { Outcome::Lose } else { Outcome::Bounce }
    } else if atk > stat {
        Outcome::Win { trick: false }
    } else if atk == stat && !defending {
        // Two monsters with 0 ATK destroy nothing.
        if atk > 0 { Outcome::Trade } else { Outcome::Bounce }
    } else if trick > 0 && atk + trick > stat {
        Outcome::Win { trick: true }
    } else if defending {
        Outcome::Bounce
    } else {
        Outcome::Lose
    };
    // After the battle, their monster takes ours with it (and may go too):
    // whenever it battles, or only when the battle destroys it...
    let takes = met.facts.attacker != Fate::Unharmed;
    let outcome = match outcome {
        Outcome::Win { .. } if takes => Outcome::Trade,
        Outcome::Bounce if takes && !met.facts.when_destroyed => {
            if met.facts.leaves { Outcome::Trade } else { Outcome::Lose }
        }
        other => other,
    };
    // ...or ours takes theirs (D.D. Warrior Lady), when the battle did not.
    match outcome {
        Outcome::Lose | Outcome::Bounce if removes.is_some() => {
            if striking.leaves || outcome == Outcome::Lose { Outcome::Trade } else { Outcome::Win { trick: false } }
        }
        other => other,
    }
}

/// Battle damage an attack on a monster battle does not destroy still deals:
/// worth swinging at an Attack Position wall with less ATK.
fn damage_through_wall(ctx: &Ctx, attacker: &CardView, target: &CardView) -> i32 {
    let met = ctx.attack_meets(Some(attacker), target);
    if !met.survives || met.defending || met.facts.no_damage {
        return 0;
    }
    (met.facts.attacker_atk.apply(attacker.attack + ctx.facts(attacker).striking.bonus) - met.stat).max(0)
}

/// Life Points an attack on this monster costs us on top of the battle's
/// own damage (Reflect Bounder, Amazoness Swords Woman).
fn attack_burn(ctx: &Ctx, attacker: &CardView, target: &CardView) -> i32 {
    let met = ctx.attack_meets(Some(attacker), target);
    let atk = attacker.attack + ctx.facts(attacker).striking.bonus;
    match met.facts.burn {
        Burn::None => 0,
        Burn::Fixed(n) => n,
        Burn::AttackerAtk => atk,
        Burn::Reflected => {
            if met.defending && !ctx.facts(attacker).striking.piercing { 0 } else { (atk - met.stat).max(0) }
        }
    }
}

/// What destroying this monster by battle costs us and gives them back: the
/// cards its controller gets, and the other cards of ours it takes along.
fn battle_price<S: Strategy + ?Sized>(s: &S, ctx: &Ctx, attacker: &CardView, target: &CardView) -> i32 {
    let met = ctx.attack_meets(Some(attacker), target).facts;
    let others = || ctx.monsters(ctx.me).into_iter().filter(|c| c.at != attacker.at).map(|c| value(s, ctx, None, Some(c)));
    let collateral = match met.collateral {
        0 => 0,
        ALWAYS => others().sum(),
        n => {
            let mut values: Vec<i32> = others().collect();
            values.sort_unstable_by(|a, b| b.cmp(a));
            values.into_iter().take(n as usize).sum::<i32>().max(n as i32 * 500)
        }
    };
    met.payoff + collateral
}

/// Worth of the best Synchro Monster of this Level in our Extra Deck.
/// Material restrictions are left to the engine: it only offers legal ones.
pub fn synchro_worth<S: Strategy + ?Sized>(s: &S, ctx: &Ctx, level: u32) -> Option<i32> {
    ctx.pile(ctx.me, Location::Extra)
        .into_iter()
        .filter_map(|c| c.code)
        .filter(|code| ctx.data(*code).is(types::SYNCHRO) && ctx.data(*code).level == level)
        .map(|code| value(s, ctx, Some(code), None))
        .max()
}

/// The best Synchro a Tuner of `tuner_level` would make with one of our
/// face-up non-Tuner monsters.
pub fn synchro_with_tuner<S: Strategy + ?Sized>(s: &S, ctx: &Ctx, tuner_level: u32) -> Option<i32> {
    ctx.monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up && !ctx.view_data(c).is_tuner() && c.level > 0)
        .filter_map(|c| synchro_worth(s, ctx, c.level + tuner_level))
        .max()
}

/// OCGCore's "Attack directly?" prompt, for an attacker that may attack
/// directly while the opponent has monsters.
pub const ATTACK_DIRECTLY: u64 = 31;

/// Our answer to "Attack directly?": yes unless the attack was planned
/// against a monster (its target is then the intent).  `None` for other prompts.
pub fn attack_directly(t: &Turn) -> Option<bool> {
    t.decision
        .choices
        .iter()
        .any(|c| c.description == ATTACK_DIRECTLY && c.card.is_none())
        .then(|| t.memory.intent.is_empty())
}

/// A direct attack past the opponent's monsters: the strongest attacker the
/// engine lets attack directly.  (On an empty field `plan_attack` already
/// attacks directly.)
pub fn direct_attack(t: &Turn) -> Option<usize> {
    let ctx = t.ctx;
    if ctx.monsters(ctx.opp).is_empty() {
        return None;
    }
    t.choices()
        .filter(|(i, c)| c.kind == ChoiceKind::Attack && t.fresh(*i) && c.card.map_or(false, |m| m.value == 1))
        .filter_map(|(i, c)| c.at().and_then(|at| ctx.card(at)).map(|v| (i, v.attack)))
        .filter(|(_, attack)| *attack > 0)
        .max_by_key(|(_, attack)| *attack)
        .map(|(i, _)| i)
}

/// An attack we cannot decline (a monster that must attack if able): the
/// attacker and target that lose least.  Attacks already declined three
/// times are still allowed, the engine offers nothing else.
pub fn forced_attack<S: Strategy + ?Sized>(s: &S, t: &Turn) -> Option<(usize, Option<CardRef>)> {
    let ctx = t.ctx;
    let targets = ctx.monsters(ctx.opp);
    let mut best: Option<(f64, (usize, Option<CardRef>))> = None;
    for (i, choice) in t.choices().filter(|(_, c)| c.kind == ChoiceKind::Attack) {
        let Some(attacker) = choice.at().and_then(|at| ctx.card(at)) else { continue };
        let direct = targets.is_empty() || choice.card.map_or(false, |m| m.value == 1);
        let mut options: Vec<(f64, Option<CardRef>)> = Vec::new();
        if direct {
            options.push((attacker.attack as f64, None));
        }
        for target in &targets {
            let outcome = s
                .attack_outcome(&ctx, attacker, target)
                .unwrap_or_else(|| default_outcome(&ctx, attacker, target, s.attack_trick(&ctx, attacker)));
            let mine = value(s, &ctx, None, Some(attacker)) as f64;
            let score = match outcome {
                Outcome::Win { .. } => 1000.0 + ctx.threat(target) as f64,
                Outcome::Trade => ctx.threat(target) as f64 - mine,
                Outcome::Bounce => -(ctx.battle_stat(target) - attacker.attack).max(0) as f64 / 10.0,
                Outcome::Lose => -mine - (ctx.battle_stat(target) - attacker.attack) as f64 / 10.0,
            };
            options.push((score, Some(target.at)));
        }
        for (score, target) in options {
            if best.as_ref().map_or(true, |b| score > b.0) {
                best = Some((score, (i, target)));
            }
        }
    }
    best.map(|(_, choice)| choice)
}

/// Pick the next attack: (attack choice, target or `None` for direct).
pub fn plan_attack<S: Strategy + ?Sized>(s: &S, t: &Turn) -> Option<(usize, Option<CardRef>)> {
    let ctx = t.ctx;
    let attackers: Vec<(usize, &CardView)> = t
        .choices()
        .filter(|(i, c)| c.kind == ChoiceKind::Attack && t.fresh(*i))
        .filter_map(|(i, c)| c.at().and_then(|at| ctx.card(at)).map(|v| (i, v)))
        .collect();
    if attackers.is_empty() {
        return None;
    }
    let targets = ctx.monsters(ctx.opp);
    if targets.is_empty() {
        // An attack that ends the duel goes first.  Otherwise the weakest:
        // what the first hit brings out or sets off (a monster from their
        // hand, a Trap), the stronger attackers are still there to meet.
        let live = || attackers.iter().filter(|(_, v)| v.attack > 0);
        let (i, _) = live()
            .filter(|(_, v)| v.attack >= ctx.opp_lp())
            .min_by_key(|(_, v)| v.attack)
            .or_else(|| live().min_by_key(|(_, v)| v.attack))?;
        return Some((*i, None));
    }
    let mut scored: Vec<(f64, (usize, CardRef))> = Vec::new();
    for (i, attacker) in &attackers {
        let trick = s.attack_trick(&ctx, attacker);
        for target in &targets {
            let outcome = s
                .attack_outcome(&ctx, attacker, target)
                .unwrap_or_else(|| default_outcome(&ctx, attacker, target, trick));
            // A monster that pays its controller back when battle destroys it
            // is worth less to kill; one whose controller can negate the
            // attack is still worth a try, after the others.
            let negatable = if ctx.attack_negatable(target) { 600 } else { 0 };
            let burn = attack_burn(&ctx, attacker, target);
            if burn > 0 && burn >= ctx.my_lp() {
                continue;
            }
            let gain = (ctx.threat(target) - battle_price(s, &ctx, attacker, target) - negatable - burn / 2) as f64;
            let score = match outcome {
                // Prefer the weakest attacker that still wins; keep tricks.
                Outcome::Win { trick } => {
                    1000.0 + gain - attacker.attack as f64 / 10.0 - if trick { 600.0 } else { 0.0 }
                }
                Outcome::Trade => {
                    let (mine, gain) = trade(s, &ctx, attacker, target, gain);
                    // Equal ATK: only for a target worth our attacker.  A
                    // monster that takes its attacker with it: one for one
                    // beats waiting behind it (measured), unless it takes
                    // more than the attacker.
                    let met = ctx.attack_meets(Some(attacker), target).facts;
                    let by_effect = met.attacker != Fate::Unharmed || ctx.strike_removes(attacker, target).is_some();
                    if gain < mine && (!by_effect || met.collateral > 0) {
                        continue;
                    }
                    200.0 + gain - mine
                }
                // A wall battle cannot destroy still takes damage in Attack Position.
                Outcome::Bounce if damage_through_wall(&ctx, attacker, target) > 0 => {
                    100.0 + damage_through_wall(&ctx, attacker, target) as f64 / 10.0
                }
                // It survives a battle or two a turn: spend our weakest
                // attacker that beats it, when another can finish the job.
                Outcome::Bounce if breaks_shield(&ctx, attacker, target, &attackers) => 150.0 - attacker.attack as f64 / 10.0,
                _ => continue,
            };
            scored.push((score, (*i, target.at)));
        }
    }
    // Equal targets (two face-down monsters) are chosen at random, not by zone.
    t.memory.ties.best(scored).map(|(_, (i, at))| (i, Some(at)))
}

/// What a battle that takes both monsters off the field costs us and them:
/// (our loss, our gain), `gain` being what removing the target is worth.  A
/// monster that only returns to the hand is a Summon to make again, not a
/// card lost; one that returns to the Extra Deck is lost.
fn trade<S: Strategy + ?Sized>(s: &S, ctx: &Ctx, attacker: &CardView, target: &CardView, gain: f64) -> (f64, f64) {
    const SUMMON_AGAIN: f64 = 400.0;
    let met = ctx.attack_meets(Some(attacker), target).facts;
    let striking = ctx.facts(attacker).striking;
    let ours_bounces = ctx.strike_removes(attacker, target).is_some() && striking.target == Fate::Returned;
    if met.attacker != Fate::Returned && !ours_bounces {
        return (value(s, ctx, None, Some(attacker)) as f64, gain);
    }
    let mine = if ctx.view_data(attacker).is_extra() { value(s, ctx, None, Some(attacker)) as f64 } else { SUMMON_AGAIN };
    // Theirs goes back too (Grand Mole), unless the battle destroyed it.
    let theirs_returns = ours_bounces || met.leaves;
    let gain = if theirs_returns && !ctx.view_data(target).is_extra() { SUMMON_AGAIN } else { gain };
    (mine, gain)
}

/// The target survives only so many battles a turn, this attacker beats it
/// on the numbers, and enough of our other attackers do too to get through.
fn breaks_shield(ctx: &Ctx, attacker: &CardView, target: &CardView, attackers: &[(usize, &CardView)]) -> bool {
    let met = ctx.attack_meets(Some(attacker), target);
    if !met.survives || met.facts.survives == ALWAYS || met.facts.survives == 0 {
        return false;
    }
    let beats = |a: &CardView| {
        let m = ctx.attack_meets(Some(a), target);
        m.facts.attacker == Fate::Unharmed && m.facts.attacker_atk.apply(a.attack + ctx.facts(a).striking.bonus) > m.stat
    };
    let left = (met.facts.survives as u32).saturating_sub(target.battles) as usize;
    beats(attacker) && attackers.iter().filter(|(_, a)| a.at != attacker.at && beats(a)).count() >= left
}

#[cfg(test)]
mod extra_summon_tests {
    use super::*;
    use crate::agent::Memory;
    use crate::cards::{CardData, MemoryCards};
    use crate::model::{Choice, Decision, DecisionKind, Hint, Member, Observation, Phase, Position};

    #[derive(Default)]
    struct Rules {
        code: u32,
        permission: Option<bool>,
        score: Option<Option<f64>>,
    }
    impl Strategy for Rules {
        fn special_summon(&self, _: &Turn, choice: &Choice) -> Option<bool> {
            if choice.code() == Some(self.code) { self.permission } else { None }
        }
        fn extra_summon_score(&self, _: &Turn, choice: &Choice) -> Option<Option<f64>> {
            if choice.code() == Some(self.code) { self.score } else { None }
        }
    }

    fn fixture(open_field: bool, available_attack: i32) -> (Observation, MemoryCards, Decision) {
        let body = |controller, attack| CardView {
            at: CardRef { controller, location: Location::MonsterZone, sequence: 0 },
            code: Some(900008103 + u32::from(controller)), position: Position::FACE_UP_ATTACK,
            attack, defense: 0, level: 4, can_attack: true, battles: 0, counters: 0, coin_effect: None, negated: false,
        };
        let mut cards = vec![body(0, available_attack)];
        if !open_field { cards.push(body(1, 1000)); }
        let obs = Observation { me: 0, turn: 2, turn_player: Some(0), phase: Some(Phase::Main1),
            life_points: [8000; 2], cards, pile_sizes: vec![], chain: vec![],
            battle_attacker: None, battle_target: None, event_cards: vec![], summon_used: true,
            chain_known: true, can_attack_known: true, coin_toss: None };
        let database = MemoryCards([(900008100, 2000), (900008101, 3000), (900008102, 3000)]
            .into_iter().map(|(code, attack)| (code, CardData { code, attack,
                kind: types::MONSTER | types::SYNCHRO, ..CardData::default() })).collect());
        let choices = (0..3).map(|sequence| Choice { kind: ChoiceKind::SpecialSummon,
            card: Some(Member { at: CardRef { controller: 0, location: Location::Extra, sequence },
                code: Some(900008100 + sequence), value: 0, required: false }),
            members: vec![], description: 0, place: None }).collect();
        let prompt = Decision { kind: DecisionKind::Idle, hint: Hint::None, minimum: 0,
            maximum: 0, selected: vec![], subject: None, choices };
        (obs, database, prompt)
    }

    #[test]
    fn default_extra_ranking_keeps_open_field_permissions_and_last_equal_choice() {
        for (open_field, attack, rules, expected) in [
            (true, 1000, Rules::default(), Some(2)),
            (true, 4000, Rules::default(), None),
            (false, 4000, Rules::default(), Some(2)),
            (true, 4000, Rules { code: 900008100, permission: Some(true), score: None }, Some(0)),
            (false, 4000, Rules { code: 900008102, permission: Some(false), score: None }, Some(1)),
        ] {
            let (obs, database, prompt) = fixture(open_field, attack);
            let mut memory = Memory::default();
            let turn = Turn { ctx: Ctx::new(&obs, &database), decision: &prompt, memory: &mut memory };
            assert_eq!(extra_deck_summon(&rules, &turn), expected);
        }
    }

    #[test]
    fn explicit_extra_score_owns_ranking_and_timing_but_not_an_existing_veto() {
        for (open_field, rules, expected) in [
            (false, Rules { code: 900008100, permission: None, score: Some(Some(4000.0)) }, Some(0)),
            (true, Rules { code: 900008100, permission: None, score: Some(Some(4000.0)) }, Some(0)),
            (false, Rules { code: 900008102, permission: Some(true), score: Some(None) }, Some(1)),
            (true, Rules { code: 900008100, permission: Some(false), score: Some(Some(4000.0)) }, None),
        ] {
            let (obs, database, prompt) = fixture(open_field, 4000);
            let mut memory = Memory::default();
            let turn = Turn { ctx: Ctx::new(&obs, &database), decision: &prompt, memory: &mut memory };
            assert_eq!(extra_deck_summon(&rules, &turn), expected);
        }
    }

    #[test]
    fn explicit_extra_score_does_not_bypass_the_action_loop_guard() {
        let (obs, database, mut prompt) = fixture(true, 4000);
        prompt.choices.truncate(1);
        let rules = Rules { code: 900008100, permission: None, score: Some(Some(4000.0)) };
        let mut memory = Memory::default();
        let mut turn = Turn { ctx: Ctx::new(&obs, &database), decision: &prompt, memory: &mut memory };
        assert_eq!(extra_deck_summon(&rules, &turn), Some(0));
        for _ in 0..3 { turn.pick(0); }
        assert_eq!(extra_deck_summon(&rules, &turn), None);
    }
}
