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

#[derive(Clone, Default)]
pub struct Machina;

impl Machina {
    fn is_machine(ctx: &Ctx, card: &CardView) -> bool {
        let d = ctx.view_data(card);
        d.is_monster() && d.race & races::MACHINE != 0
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
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(CYBER_DRAGON), Some(Location::Hand)) { return t.pick(i); }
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
            if doubled >= ctx.opp_lp() {
                if let Some(i) = t.activate(LIMITER_REMOVAL) {
                    return t.pick(i);
                }
            }
        }
        // A Union rides a better Machine when the attacks are done: it falls
        // in its place, and is no target of its own.
        // (A window of a chain in Main Phase 1 offers no Battle Phase either.)
        let attacks_done = t.decision.kind == DecisionKind::Idle && (!ctx.main1() || !t.has(ChoiceKind::EnterBattle));
        if crate::trial::on("gearframe-equips") && attacks_done {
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
        if crate::trial::on("gearframe-returns") && ctx.main1() && t.has(ChoiceKind::EnterBattle) {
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
        if crate::trial::on("limiter-through") && ctx.main1() && t.has(ChoiceKind::EnterBattle) && !ctx.monsters(ctx.opp).is_empty() {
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
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        Some(match ctx.canonical(choice.code().unwrap_or(0)) {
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
            // Equipped, the unions' other effect would unequip them.
            MACHINA_GEARFRAME | MACHINA_PEACEKEEPER if choice.at().map_or(false, |a| a.location == Location::SpellTrapZone) => Response::no(),
            // Our only Machine, about to be lost in battle, takes its attacker
            // with it: doubled it would be gone at the end of the turn as well.
            LIMITER_REMOVAL if crate::trial::on("limiter-doomed") => match ctx.incoming_attack() {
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
            LIMITER_REMOVAL => Response::no(),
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
                code.map(|c| if c == MACHINA_FORTRESS { 5000.0 } else { value(self, &ctx, Some(c), None) as f64 })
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
