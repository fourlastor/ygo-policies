//! Heaven's Dispatch: Earth/Venus into Synchros, Hyperion removal and Kristya.
use super::support;
use crate::agent::{value, Response, Strategy, Turn};
use crate::cards::{races, types};
use crate::ctx::Ctx;
use crate::model::{CardView, Choice, ChoiceKind, Hint, Location, Member};
use crate::{staples, tactics};
pub const DECK: &str = "Heaven's Dispatch";
const EARTH: u32 = 91188343;
const VENUS: u32 = 64734921;
const BALL: u32 = 39552864;
const HYPERION: u32 = 55794644;
const KRISTYA: u32 = 59509952;
const ORANGE: u32 = 17266660;
const HECATRICE: u32 = 74968065;
const VALHALLA: u32 = 1353770;
const SANCTUARY: u32 = 56433456;
const TRISHULA: u32 = 52687916;
#[derive(Clone, Default)]
pub struct Agents;

impl Agents {
    /// Venus, two Shine Balls and a Tuner of Level 2 (Earth, Orange Light) are
    /// Trishula, who takes a card of the hand, the field and the Graveyard:
    /// the deck's best turn. Is she in the Extra Deck, with enough to take?
    fn trishula_calls(ctx: &Ctx) -> bool {
        let field = !ctx.monsters(ctx.opp).is_empty() || !ctx.spell_traps(ctx.opp).is_empty();
        let takes = [ctx.hand_size(ctx.opp) > 0, field, !ctx.graveyard(ctx.opp).is_empty()].iter().filter(|x| **x).count();
        takes >= 2 && ctx.obs.pile(ctx.me, Location::Extra).any(|c| ctx.is(c, TRISHULA))
    }

    /// Hyperion is a target and no more on the first turn; and he does not
    /// take the Agent who is about to be Trishula's material.
    fn hyperion_waits(ctx: &Ctx) -> bool {
        let spent = ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, EARTH) || ctx.is(c, VENUS));
        let near = Self::standing(ctx, VENUS) >= 1 && Self::standing(ctx, BALL) >= 1
            && (Self::tuner_up(ctx) || ctx.in_hand(EARTH) || ctx.in_hand(ORANGE)) && Self::trishula_calls(ctx);
        // Nor the one of the field while the other half is in the hand: the
        // two are Trishula in the next turn, and he comes after them.
        let half = (Self::standing(ctx, EARTH) >= 1 && ctx.in_hand(VENUS)
                || Self::standing(ctx, VENUS) >= 1 && (ctx.in_hand(EARTH) || ctx.in_hand(ORANGE)))
            && ctx.my_lp() > 3000 && ctx.opp_best_attack() < 2100
            && ctx.obs.pile(ctx.me, Location::Extra).any(|c| ctx.is(c, TRISHULA));
        ctx.obs.turn == 1 || (near || half) && !spent
    }

    /// Two Shine Balls pay for Hyperion's Normal Summon: Venus stays, and the
    /// two lie in the Graveyard for his effect.
    fn balls_pay(t: &Turn) -> bool {
        Self::standing(&t.ctx, BALL) >= 2
            && t.choices().any(|(_, c)| c.kind == ChoiceKind::NormalSummon && c.code().map_or(false, |k| t.ctx.canonical(k) == HYPERION))
    }

    /// Venus gives her Shine Balls before Hyperion takes her.
    fn venus_gives(ctx: &Ctx) -> bool {
        Self::standing(ctx, VENUS) >= 1 && ctx.my_lp() > 2500 && ctx.free_monster_zones(ctx.me) > 1
    }

    fn standing(ctx: &Ctx, code: u32) -> usize {
        ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, code)).count()
    }

    fn tuner_up(ctx: &Ctx) -> bool {
        ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && c.level == 2 && ctx.view_data(c).is_tuner())
    }
}
impl Strategy for Agents {
    fn value(&self, _ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            HYPERION => 3100,
            KRISTYA => 3200,
            EARTH => 2000,
            VENUS => 2100,
            BALL => 500,
            ORANGE | support::HONEST => 1800,
            HECATRICE | VALHALLA => 1500,
            SANCTUARY => 1200,
            _ => return support::extra_value(code),
        })
    }
    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Trishula before anything that Special Summons or spends her
        // material; then Kristya, whom her four Fairies call: she comes by
        // herself and brings one back, before Hyperion takes one of the four.
        if Self::trishula_calls(&ctx) {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(TRISHULA), Some(Location::Extra)) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(KRISTYA), Some(Location::Hand)) {
            return t.pick(i);
        }
        // Only the Tuner is missing, and the Graveyard has one.
        if Self::trishula_calls(&ctx) && !ctx.valley() && !Self::tuner_up(&ctx)
            && Self::standing(&ctx, VENUS) >= 1 && Self::standing(&ctx, BALL) >= 2 && ctx.free_monster_zones(ctx.me) > 0
            && !(t.has(ChoiceKind::NormalSummon) && (ctx.in_hand(EARTH) || ctx.in_hand(ORANGE))) {
            let tuner = ctx.graveyard(ctx.me).into_iter().find(|c| ctx.is(c, EARTH) || ctx.is(c, ORANGE));
            if let Some(tuner) = tuner {
                for code in [staples::CALL_OF_THE_HAUNTED, staples::MONSTER_REBORN] {
                    if let Some(i) = t.activate(code) {
                        return t.pick_targeting(i, vec![tuner.at]);
                    }
                }
            }
        }
        if Self::venus_gives(&ctx) && t.find(ChoiceKind::SpecialSummon, Some(HYPERION), Some(Location::Hand)).is_some() {
            if let Some(i) = t.activate_from(VENUS, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        // Banishing an Agent from the hand gives up its Normal Summon: with
        // one still to be made, it is made first, and Hyperion comes after.
        let agent_first = t.choices().any(|(_, c)| {
            c.kind == ChoiceKind::NormalSummon && c.code().map_or(false, |k| matches!(ctx.canonical(k), EARTH | VENUS))
        });
        if let Some(i) = t.find(
            ChoiceKind::SpecialSummon,
            Some(HYPERION),
            Some(Location::Hand),
        ).filter(|_| !agent_first && !Self::hyperion_waits(&ctx) && !Self::balls_pay(t)) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(HYPERION, Location::MonsterZone) {
            if let Some(c) = support::target(&ctx, HYPERION, true) {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        if !ctx.face_up_on_field(ctx.me, SANCTUARY)
            && (ctx.in_hand(EARTH) || ctx.face_up_on_field(ctx.me, HYPERION))
        {
            if let Some(i) = t.activate(SANCTUARY) {
                return t.pick(i);
            }
        }
        if !ctx.in_hand(VALHALLA) && !ctx.face_up_on_field(ctx.me, VALHALLA) {
            if let Some(i) = t.activate_from(HECATRICE, Location::Hand) {
                return t.pick(i);
            }
        }
        // On the first turn a body for Valhalla is a target and no more.
        let valhalla_waits = crate::trial::on("valhalla-waits") && ctx.obs.turn == 1;
        if ctx.monsters(ctx.me).is_empty() && !valhalla_waits
            && (ctx.in_hand(HYPERION) || ctx.in_hand(KRISTYA) || ctx.in_hand(VENUS))
        {
            // Dark Hole goes first where a small body follows.
            if !ctx.in_hand(HYPERION) && !ctx.in_hand(KRISTYA) && ctx.in_hand(staples::DARK_HOLE)
                && (ctx.monsters(ctx.opp).len() >= 2 || ctx.opp_best_attack() > 1600) {
                return None;
            }
            if let Some(i) = t.activate(VALHALLA) {
                return t.pick(i);
            }
            if !ctx.in_hand(VALHALLA) && !ctx.face_up_on_field(ctx.me, VALHALLA) {
                if let Some(i) = t.activate_from(HECATRICE, Location::Hand) {
                    return t.pick(i);
                }
            }
        }
        if ctx.my_lp() > 1500 && ctx.free_monster_zones(ctx.me) > 0 {
            let tuner = ctx
                .monsters(ctx.me)
                .iter()
                .any(|c| c.position.face_up && ctx.view_data(c).is_tuner());
            let needs_tributes = ctx.in_hand(KRISTYA) && ctx.monsters(ctx.me).len() < 2;
            // Shine Balls stand before their attackers, and lie in the
            // Graveyard for Hyperion.
            let walls = crate::trial::on("venus-balls") && ctx.my_lp() >= 4000
                // All three of them, with a zone left for the Tuner: she and
                // two of them are Trishula beside Earth or Orange Light.
                || crate::trial::on("balls-out") && ctx.my_lp() > 2500 && (tuner || ctx.free_monster_zones(ctx.me) > 1);
            if tuner || needs_tributes || walls || ctx.monsters(ctx.opp).is_empty() {
                if let Some(i) = t.activate_from(VENUS, Location::MonsterZone) {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = t.activate_from(support::HONEST, Location::MonsterZone) {
            return t.pick(i);
        }
        None
    }
    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        // The Tuner that completes Trishula.
        if c.kind == ChoiceKind::NormalSummon && matches!(code, EARTH | ORANGE) && !Self::tuner_up(&ctx)
            && Self::standing(&ctx, VENUS) >= 1 && Self::standing(&ctx, BALL) >= 2 && Self::trishula_calls(&ctx) {
            return Some(Some(if code == EARTH { 3900.0 } else { 3800.0 }));
        }
        // Venus and her Shine Balls first, Earth in the next turn: Earth alone
        // is attacked and gone, and the four of them are Trishula.
        if crate::trial::on("venus-first") && c.kind == ChoiceKind::NormalSummon && code == VENUS && ctx.in_hand(EARTH)
            && ctx.my_lp() >= 4000 && ctx.opp_best_attack() <= 1600 && !Self::tuner_up(&ctx) {
            return Some(Some(3300.0));
        }
        Some(match (c.kind, code) {
            (ChoiceKind::NormalSummon, EARTH) => Some(3000.0),
            (ChoiceKind::NormalSummon, VENUS) => Some(
                if ctx
                    .monsters(ctx.me)
                    .iter()
                    .any(|c| ctx.view_data(c).is_tuner())
                {
                    3500.0
                } else {
                    2400.0
                },
            ),
            (ChoiceKind::NormalSummon, KRISTYA)
                if ctx
                    .monsters(ctx.me)
                    .iter()
                    .filter(|c| ctx.is(c, BALL))
                    .count()
                    >= 2 =>
            {
                Some(3100.0)
            }
            (ChoiceKind::NormalSummon, HYPERION) if Self::balls_pay(t) => Some(3050.0),
            // In the hand he wins a battle for any Fairy of ours: he is a wall
            // when there is no other, and only where he holds.
            (ChoiceKind::SetMonster, support::HONEST) => {
                (ctx.monsters(ctx.me).is_empty() && (ctx.my_lp() <= 3000 || (1..1900).contains(&ctx.opp_best_attack()))).then_some(300.0)
            }
            (_, HYPERION | KRISTYA | support::HONEST) => None,
            // Orange Light and a Fairy beside it stop a monster's effect from
            // the hand; and beside Kristya there is no Synchro.
            (ChoiceKind::NormalSummon | ChoiceKind::SetMonster, ORANGE | BALL)
                if (crate::trial::on("balls-kept") || crate::trial::on("kristya-alone")) && ctx.face_up_on_field(ctx.me, KRISTYA) => None,
            (ChoiceKind::NormalSummon, BALL)
                if crate::trial::on("balls-kept") && ctx.monsters(ctx.opp).is_empty() && ctx.in_hand(ORANGE) => None,
            (ChoiceKind::SetMonster, BALL)
                if crate::trial::on("balls-kept") && ctx.in_hand(ORANGE) && ctx.my_lp() > 4000 => None,
            (ChoiceKind::NormalSummon, ORANGE)
                if tactics::synchro_with_tuner(self, &ctx, 2).is_some() =>
            {
                Some(2100.0)
            }
            (ChoiceKind::NormalSummon, BALL)
                if ctx
                    .monsters(ctx.me)
                    .iter()
                    .any(|c| ctx.view_data(c).is_tuner()) =>
            {
                Some(1000.0)
            }
            (ChoiceKind::NormalSummon, BALL) if ctx.monsters(ctx.opp).is_empty() => Some(500.0),
            (ChoiceKind::SetMonster, BALL) if ctx.monsters(ctx.me).is_empty() => Some(800.0),
            (_, ORANGE | BALL) => None,
            _ => return None,
        })
    }
    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        // Earth a search, Venus her Shine Balls; Hyperion a card of theirs
        // for each Fairy of the Graveyard.
        let paid = ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).race & races::FAIRY != 0);
        matches!(code, EARTH | VENUS) || code == HYPERION && paid && ctx.obs.turn != 1
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        if t.ctx.canonical(c.code()?) == HYPERION && (Self::hyperion_waits(&t.ctx) || Self::balls_pay(t)) {
            return Some(false);
        }
        if t.ctx.canonical(c.code()?) == KRISTYA {
            return Some(!t.choices().any(|(_, c)| {
                c.kind == ChoiceKind::SpecialSummon
                    && c.at().map(|a| a.location) == Some(Location::Extra)
            }));
        }
        support::extra_allowed(t, c)
    }
    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let c = t.choice(i);
        Some(match t.ctx.canonical(c.code()?) {
            EARTH | KRISTYA => Response::new(120.0),
            ORANGE if t.hostile_top().matches(|l| t.ctx.data(l.code).is_monster()) => {
                Response::new(90.0)
            }
            ORANGE | VENUS | HYPERION | HECATRICE | VALHALLA | SANCTUARY => Response::no(),
            _ => return support::chain(t, i),
        })
    }
    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let source = t.memory.last_activated.map(|k| ctx.canonical(k));
        if t.decision.hint == Hint::AddToHand {
            return Some(match code {
                VENUS if !ctx.in_hand(VENUS) && !ctx.face_up_on_field(ctx.me, VENUS) => 5000.0,
                // Earth falls to what stands there; he takes her place at once.
                HYPERION if !ctx.in_hand(HYPERION) && !ctx.face_up_on_field(ctx.me, HYPERION)
                    && !Self::hyperion_waits(&ctx) && (1000..2700).contains(&ctx.opp_best_attack()) => 5500.0,
                HYPERION if !ctx.in_hand(HYPERION) => 4500.0,
                ORANGE => 2500.0,
                _ => value(self, &ctx, Some(code), None) as f64,
            });
        }
        // Valhalla brings the Tuner, the Normal Summon Venus: Trishula at once.
        if crate::trial::on("valhalla-tuner") && t.decision.hint == Hint::SpecialSummon && source == Some(VALHALLA)
            && matches!(code, ORANGE | EARTH) && ctx.in_hand(VENUS) && !ctx.obs.summon_used && ctx.my_lp() > 2500 && Self::trishula_calls(&ctx) {
            return Some(if code == ORANGE { 7000.0 } else { 6500.0 });
        }
        if t.decision.hint == Hint::SpecialSummon && source == Some(VALHALLA) {
            return Some(if code == HYPERION {
                6000.0
            } else if code == KRISTYA {
                5500.0
            } else if code == VENUS {
                // She gives her Shine Balls from there; Earth finds nothing
                // unless she is Normal Summoned.
                5000.0
            } else {
                ctx.data(code).attack as f64 - if code == EARTH { 1000.0 } else { 0.0 }
            });
        }
        if matches!(
            t.decision.hint,
            Hint::Banish | Hint::Tribute | Hint::Release | Hint::ToGraveyard
        ) {
            // Hyperion's own Summon: an Earth that has done its work goes
            // before a Fairy of the Graveyard that pays for a card of theirs.
            let ammunition = ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).race & races::FAIRY != 0).count();
            if crate::trial::on("agent-cost") && t.decision.hint == Hint::Banish && code == EARTH && m.at.location == Location::MonsterZone && ammunition <= 2 {
                return Some(3000.0);
            }
            return Some(if code == BALL {
                4000.0
            } else if m.at.location == Location::Graveyard {
                2000.0 - ctx.data(code).attack as f64 / 10.0
            } else {
                -value(self, &ctx, Some(code), None) as f64
            });
        }
        support::material_score(&ctx, m, t.decision.hint)
    }
    fn attack_trick(&self, ctx: &Ctx, c: &CardView) -> i32 {
        support::honest_trick(ctx, c)
    }
    fn allow_staple(&self, t: &Turn, code: u32) -> bool {
        code != staples::POT_OF_AVARICE
            || !t.ctx.in_hand(KRISTYA)
            || t.ctx
                .graveyard(t.ctx.me)
                .iter()
                .filter(|c| t.ctx.view_data(c).race & races::FAIRY != 0)
                .count()
                != 4
    }
    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        Some(t.ctx.data(code).is_trap() || t.ctx.data(code).is(types::QUICKPLAY))
    }
}
