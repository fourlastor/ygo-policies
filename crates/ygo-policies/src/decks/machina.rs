//! "Machina Gadgets": Machine card advantage with a trap wall.
//!
//! Each Gadget's summon searches the next (Red finds Yellow, Yellow Green,
//! Green Red), so every Normal Summon is also a card; Machina Gearframe finds
//! Machina Fortress, which Special Summons itself from the hand or the
//! Graveyard by discarding Machines with 8 or more Levels, and takes a card
//! with it when destroyed in battle.  The unions (Gearframe, Peacekeeper)
//! equip to a Machine and die in its place (measured: leaving them on the
//! field as attackers wins more).  Cyber Dragon comes out against
//! any board and turns into Chimeratech Fortress Dragon with Machines from
//! either field.  The rest is the era's best removal and traps.

use crate::agent::{value, Response, Strategy, Turn};
use crate::cards::races;
use crate::ctx::Ctx;
use crate::model::{CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member};
use crate::staples::EFFECT_VEILER;

pub const DECK: &str = "Machina Gadgets";

const MACHINA_FORTRESS: u32 = 5556499;
const MACHINA_GEARFRAME: u32 = 42940404;
const RED_GADGET: u32 = 86445415;
const GREEN_GADGET: u32 = 41172955;
const YELLOW_GADGET: u32 = 13839120;
const CYBER_DRAGON: u32 = 70095154;
const MACHINA_PEACEKEEPER: u32 = 78349103;
const CARD_TROOPER: u32 = 85087012;
const LIMITER_REMOVAL: u32 = 23171610;
const CHIMERATECH_FORTRESS_DRAGON: u32 = 79229522;
const CAIUS: u32 = 9748752;

#[derive(Clone, Default)]
pub struct Machina;

impl Machina {
    fn is_machine(ctx: &Ctx, card: &CardView) -> bool {
        let d = ctx.view_data(card);
        d.is_monster() && d.race & races::MACHINE != 0
    }

    /// Two attackers of ours before a field that holds one monster at most,
    /// and Set cards: Fortress pays two cards of the hand to be the third
    /// thing one Torrential Tribute or Mirror Force takes.
    fn fortress_waits(t: &Turn) -> bool {
        let ctx = t.ctx;
        let theirs = ctx.monsters(ctx.opp);
        let ours: Vec<i32> = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.position.attack).map(|c| c.attack).collect();
        let best = ours.iter().copied().max().unwrap_or(0);
        ours.len() >= 2
            && ours.iter().sum::<i32>() >= 2400
            && theirs.len() <= 1
            && theirs.iter().all(|c| !c.known() || ctx.battle_stat(c) < best)
            && ctx.spell_traps(ctx.opp).iter().filter(|c| !c.position.face_up).count() >= 2
            && ours.iter().sum::<i32>() < ctx.opp_lp()
    }

    /// Our copies of this card seen so far, wherever they are.
    fn seen(ctx: &Ctx, code: u32) -> usize {
        [Location::Hand, Location::Graveyard, Location::Banished, Location::MonsterZone, Location::SpellTrapZone]
            .into_iter()
            .map(|place| ctx.count_in(ctx.me, place, code))
            .sum()
    }

    /// The Gadget each Gadget searches.
    fn searches(code: u32) -> Option<u32> {
        match code {
            RED_GADGET => Some(YELLOW_GADGET),
            YELLOW_GADGET => Some(GREEN_GADGET),
            GREEN_GADGET => Some(RED_GADGET),
            _ => None,
        }
    }

    /// Those that stand attack first, when that attack goes through without
    /// Fortress and he does not end the duel: he costs cards of the hand, and
    /// after the battle he stands before their attackers just as well.
    fn attack_first(t: &Turn) -> bool {
        let ctx = t.ctx;
        let ours: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
        let theirs = ctx.monsters(ctx.opp);
        if theirs.is_empty() {
            return ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.attack_locks().is_empty() && ours >= 1200 && ours + 2500 < ctx.opp_lp();
        }
        crate::tactics::each_falls(t) && ours + 2500 < ctx.opp_lp()
    }
}

impl Strategy for Machina {
    fn value(&self, _ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            CHIMERATECH_FORTRESS_DRAGON => 3000,
            MACHINA_FORTRESS => 2500,
            CYBER_DRAGON => 2100,
            MACHINA_GEARFRAME => 1900,
            RED_GADGET | GREEN_GADGET | YELLOW_GADGET => 1700,
            CARD_TROOPER => 1300,
            MACHINA_PEACEKEEPER | LIMITER_REMOVAL => 1200,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(CYBER_DRAGON), Some(Location::Hand)).filter(|_| !crate::staples::hole_first(t, 2100)) { return t.pick(i); }
        // The shared summon order deploys a Gadget / Gearframe and resolves
        // its search before paying Fortress's discard cost.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.deck_size(ctx.me) > 6 {
            if let Some(i) = t.activate_from(CARD_TROOPER, Location::MonsterZone) { return t.pick(i); }
        }
        // Limiter Removal: doubled Machines on an open field.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.monsters(ctx.opp).is_empty() {
            let doubled: i32 = ctx
                .monsters(ctx.me)
                .iter()
                .filter(|c| ctx.can_attack(c))
                .map(|c| if Self::is_machine(&ctx, c) { 2 * c.attack } else { c.attack })
                .sum();
            // With Set cards of theirs in the way it waits for the Damage Step:
            // doubled Machines are all lost when the attack is stopped.
            let waits = crate::trial::on("limiter-late") && !ctx.set_backrow(ctx.opp).is_empty();
            if doubled >= ctx.opp_lp() && !waits {
                if let Some(i) = t.activate(LIMITER_REMOVAL) {
                    return t.pick(i);
                }
            }
        }
        // A Union rides a better Machine when the attacks are done: it falls
        // in its place, and is no target of its own.
        // (A window of a chain in Main Phase 1 offers no Battle Phase either.)
        let attacks_done = t.decision.kind == DecisionKind::Idle && (!ctx.main1() || !t.has(ChoiceKind::EnterBattle));
        if attacks_done {
            for union in [MACHINA_GEARFRAME, MACHINA_PEACEKEEPER] {
                let Some(i) = t.activate_from(union, Location::MonsterZone) else { continue };
                let rider = t.choice(i).at();
                let holder = ctx
                    .monsters(ctx.me)
                    .into_iter()
                    .filter(|c| c.position.face_up && Self::is_machine(&ctx, c) && Some(c.at) != rider)
                    .max_by_key(|c| (value(self, &ctx, None, Some(c)), c.attack));
                if let Some(holder) = holder {
                    return t.pick_targeting(i, vec![holder.at]);
                }
            }
        }
        // And gets off to attack when there is something to win.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) {
            let theirs = ctx.monsters(ctx.opp);
            let ours = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).count();
            let prey = theirs.iter().filter(|c| c.known() && ctx.battle_stat(c) < 1800).count();
            if ctx.attack_locks().is_empty() && (theirs.is_empty() || (prey > 0 && theirs.len() <= ours)) {
                if let Some(i) = t.activate_from(MACHINA_GEARFRAME, Location::SpellTrapZone) {
                    return t.pick(i);
                }
            }
        }
        // Or through what stands before them.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) && !ctx.monsters(ctx.opp).is_empty() {
            let doubled: Vec<CardView> = crate::lethal::attackers(&ctx)
                .into_iter()
                .map(|c| if Self::is_machine(&ctx, &c) { CardView { attack: 2 * c.attack, ..c } } else { c })
                .collect();
            if crate::lethal::blows(&ctx, &doubled, &[]).is_some() {
                if let Some(i) = t.activate(LIMITER_REMOVAL) {
                    return t.pick(i);
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let fortress_found = ctx.in_hand(MACHINA_FORTRESS);
        let battle = ctx.main1() && t.has(ChoiceKind::EnterBattle);
        // Card Trooper attacks with 1,900, puts Fortress into the Graveyard,
        // and is a card when he is destroyed.
        if crate::trial::on("trooper-first") && choice.kind == ChoiceKind::NormalSummon && code == CARD_TROOPER && battle
            && ctx.deck_size(ctx.me) > 8 && ctx.monsters(ctx.opp).iter().all(|c| c.known() && ctx.battle_stat(c) < 1900 || !c.known()) {
            return Some(Some(2250.0));
        }
        // Gearframe is the best body of the hand, and finds a second Fortress
        // or Peacekeeper as well.
        if crate::trial::on("gearframe-always") && choice.kind == ChoiceKind::NormalSummon && code == MACHINA_GEARFRAME
            && (Self::seen(&ctx, MACHINA_FORTRESS) < 3 || Self::seen(&ctx, MACHINA_PEACEKEEPER) < 1) {
            return Some(Some(2300.0));
        }
        // Caius takes a card of theirs: without one he takes ours, and a Set
        // card is not worth a good body.
        if crate::trial::on("caius-target") && choice.kind == ChoiceKind::NormalSummon && code == CAIUS {
            let prey = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).map(|c| ctx.threat(c)).max().unwrap_or(0);
            let any = !ctx.monsters(ctx.opp).is_empty() || !ctx.spell_traps(ctx.opp).is_empty();
            let small = ctx.monsters(ctx.me).iter().any(|c| c.attack < 1700);
            if !any || (prey < 1800 && !small) {
                return Some(None);
            }
        }
        Some(match (choice.kind, code) {
            (ChoiceKind::NormalSummon, MACHINA_GEARFRAME) if !fortress_found => Some(2300.0),
            // A Gadget whose search is still in the Deck is two cards.
            (ChoiceKind::NormalSummon, RED_GADGET | GREEN_GADGET | YELLOW_GADGET) => {
                let next = Self::searches(code).unwrap_or(0);
                let in_hand = ctx.in_hand(next);
                Some(2100.0 + ctx.data(code).attack as f64 / 10.0 - if in_hand { 200.0 } else { 0.0 })
            }
            (ChoiceKind::NormalSummon, MACHINA_GEARFRAME) => Some(1900.0),
            (ChoiceKind::NormalSummon, CARD_TROOPER) if ctx.graveyard(ctx.me).iter().all(|c| !ctx.is(c, MACHINA_FORTRESS)) => Some(1500.0),
            // Effect Veiler stops a monster's effect from the hand; on the field
            // it is nothing, but the last thing between us and their attacks.
            (_, EFFECT_VEILER) => {
                let coming: i32 = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).map(|c| c.attack.max(0)).sum();
                let needed = choice.kind == ChoiceKind::SetMonster && ctx.monsters(ctx.me).is_empty() && coming > 0 && ctx.my_lp() <= coming + 1000;
                needed.then_some(100.0)
            }
            _ => return None,
        })
    }

    fn holds_back(&self) -> bool {
        true
    }

    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        // Fortress takes a card of theirs when battle destroys him, and one of
        // their hand when he is targeted: he attacks at once.
        matches!(code, MACHINA_GEARFRAME | RED_GADGET | GREEN_GADGET | YELLOW_GADGET)
            || code == MACHINA_FORTRESS && crate::trial::on("fortress-always") && ctx.obs.turn != 1
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        Some(match ctx.canonical(choice.code().unwrap_or(0)) {
            MACHINA_FORTRESS if crate::trial::on("fortress-waits") && Self::fortress_waits(t) => false,
            MACHINA_FORTRESS if crate::trial::on("fortress-after") && Self::attack_first(t) => false,
            // Use contact Fusion to remove their Machines; keep our own
            // board when it would only trade several attackers for one.
            CHIMERATECH_FORTRESS_DRAGON => {
                let theirs = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up && Self::is_machine(&ctx, c)).count();
                theirs >= 1
            }
            _ => return None,
        })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        Some(match code {
            // Call of the Haunted about to be destroyed or returned: a Gadget
            // still finds the next one.
            crate::staples::CALL_OF_THE_HAUNTED if crate::trial::on("haunted-gadget") && !ctx.valley() => {
                let at = choice.at();
                let lost = t.hostile_top().matches(|l| ctx.canonical(l.code) == crate::staples::GIANT_TRUNADE || l.targets.iter().any(|x| Some(*x) == at));
                let gadget = ctx.graveyard(ctx.me).into_iter().find(|c| {
                    c.code.and_then(|k| Self::searches(ctx.canonical(k))).map_or(false, |next| Self::seen(&ctx, next) < 2)
                });
                match gadget {
                    Some(gadget) if lost => Response::targeting(70.0, vec![gadget.at]),
                    _ => return None,
                }
            }
            // Equipped, the unions' other effect would unequip them.
            MACHINA_GEARFRAME | MACHINA_PEACEKEEPER if choice.at().map_or(false, |a| a.location == Location::SpellTrapZone) => Response::no(),
            // Our only Machine, about to be lost in battle, takes its attacker
            // with it: doubled it would be gone at the end of the turn as well.
            // In the Damage Step of ours, once nothing can stop it: as late as
            // it still ends the duel.
            LIMITER_REMOVAL if ctx.my_turn() => {
                let Some(attacker) = ctx.battle_attacker().filter(|c| c.at.controller == ctx.me && ctx.phase().map_or(false, |p| p.is_damage_step())) else { return Some(Response::no()) };
                let twice = |c: &CardView| if Self::is_machine(&ctx, c) { 2 * c.attack } else { c.attack };
                let hit = |attack: i32| match ctx.battle_target() {
                    None => attack,
                    Some(target) if target.position.attack => (attack - target.attack).max(0),
                    Some(_) => 0,
                };
                let open = match ctx.battle_target() {
                    None => true,
                    Some(target) => ctx.monsters(ctx.opp).len() == 1 && twice(attacker) > ctx.battle_stat(target),
                };
                let rest: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| c.at != attacker.at && ctx.can_attack(c)).collect();
                let after = |f: &dyn Fn(&CardView) -> i32| if open { rest.iter().map(|c| f(c)).sum::<i32>() } else { 0 };
                let plain = hit(attacker.attack) + after(&|c| c.attack);
                let all = hit(twice(attacker)) + after(&twice);
                let later = !rest.is_empty() && hit(attacker.attack) + after(&twice) >= ctx.opp_lp();
                if crate::trial::on("limiter-late") && plain < ctx.opp_lp() && all >= ctx.opp_lp() && !later { Response::new(95.0) } else { Response::no() }
            }
            LIMITER_REMOVAL => match ctx.incoming_attack() {
                Some((attacker, Some(target)))
                    if Self::is_machine(&ctx, target)
                        && target.position.face_up
                        && target.position.attack
                        && ctx.attack_hurts(attacker, Some(target))
                        && 2 * target.attack > attacker.attack
                        && ctx.threat(attacker) >= 2000
                        && ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && Self::is_machine(&ctx, c)).count() == 1 =>
                {
                    Response::new(58.0)
                }
                _ => Response::no(),
            },
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let mine = member.at.controller == ctx.me;
        let code = member.code.map(|c| ctx.canonical(c));
        // Fortress can pay its own summon cost from the hand, then come
        // straight back. Preserve the smaller Machines and their searches.
        if mine && t.decision.hint == Hint::Discard && code == Some(MACHINA_FORTRESS) {
            return Some(-100.0);
        }
        match t.decision.hint {
            // Searches: Fortress for Gearframe.
            Hint::AddToHand if mine && member.at.location == Location::Deck => {
                // With two of them at hand or in the Graveyard, Peacekeeper: a
                // body that finds the next union when it is destroyed.
                let enough = crate::trial::on("peacekeeper-found")
                    && ctx.count_in(ctx.me, Location::Hand, MACHINA_FORTRESS) + ctx.count_in(ctx.me, Location::Graveyard, MACHINA_FORTRESS) >= 2;
                code.map(|c| if c == MACHINA_FORTRESS && !enough { 5000.0 } else if c == MACHINA_PEACEKEEPER && enough { 5200.0 } else { value(self, &ctx, Some(c), None) as f64 })
            }
            // Chimeratech materials: their Machines first.
            Hint::FusionMaterial | Hint::ToGraveyard if member.at.location == Location::MonsterZone => {
                let worth = value(self, &ctx, code, ctx.card(member.at).filter(|c| c.known())) as f64;
                Some(if mine { -worth } else { worth + 1000.0 })
            }
            _ => None,
        }
    }
}
