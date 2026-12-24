//! "Blackwing Assassin": beatdown.
//!
//! Normal Summon a Blackwing, swarm with the free Special Summons (Bora the
//! Spear, Gale the Whirlwind), Blizzard's revive and Black Whirlwind's search,
//! and Synchro into 2300-2800 ATK bosses when the opponent has blockers.
//! Kalut the Moon Shadow is the Damage Step trick; Icarus Attack, Book of Moon
//! and Threatening Roar protect the board on the opponent's turn.

use crate::agent::{value, Hostile, Outcome, Response, Strategy, Turn};
use crate::cards::races;
use crate::ctx::Ctx;
use crate::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Position};
use crate::staples::{self, BOOK_OF_MOON, DARK_HOLE, MONSTER_REBORN, MYSTICAL_SPACE_TYPHOON};

pub const DECK: &str = "Blackwing Assassin";

const SIROCCO: u32 = 75498415;
const SHURA: u32 = 58820853;
const BORA: u32 = 49003716;
const KALUT: u32 = 85215458;
const BLIZZARD: u32 = 22835145;
const JIN: u32 = 38562933;
const GALE: u32 = 2009101;
const ZEPHYROS: u32 = 14785765;
const BLACK_WHIRLWIND: u32 = 91351370;
const ICARUS_ATTACK: u32 = 53567095;
const ARMOR_MASTER: u32 = 69031175;
const ARMED_WING: u32 = 76913983;
const SILVERWIND: u32 = 33236860;
const BLACK_WINGED_DRAGON: u32 = 9012916;
const SET_BLACKWING: u16 = 0x33;
const KALUT_BONUS: i32 = 1400;

#[derive(Clone, Default)]
pub struct Blackwing;

impl Blackwing {
    fn is_blackwing(ctx: &Ctx, card: &CardView) -> bool {
        ctx.view_data(card).in_set(SET_BLACKWING)
    }

    fn has_blackwing(ctx: &Ctx) -> bool {
        ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && Self::is_blackwing(ctx, c))
    }

    /// Pump one Blackwing only when nobody can get through the wall alone.
    fn sirocco_target(ctx: &Ctx) -> Option<crate::model::CardRef> {
        let opp = ctx.monsters(ctx.opp);
        if opp.is_empty() || !ctx.main1() || !ctx.my_turn() {
            return None;
        }
        let blackwings: Vec<_> =
            ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && Self::is_blackwing(ctx, c)).collect();
        let ours: Vec<_> = blackwings.iter().copied().filter(|c| ctx.can_attack(c)).collect();
        let wall = opp.iter().map(|c| ctx.battle_stat(c)).max()?;
        // The ATK of every other Blackwing counts, whatever its position.
        let total: i32 = blackwings.iter().map(|c| c.attack).sum();
        if !ours.is_empty() && ours.iter().all(|c| c.attack <= wall) && total > wall {
            ours.iter().max_by_key(|c| c.attack).map(|c| c.at)
        } else {
            None
        }
    }

    /// Kalut is only ever offered in the Damage Step (engines that report no
    /// Damage Step phase are covered by that gate).
    fn kalut(ctx: &Ctx) -> f64 {
        if ctx.phase().map_or(false, |p| !p.is_battle()) {
            return 0.0;
        }
        let Some(attacker) = ctx.battle_attacker() else { return 0.0 };
        let target = ctx.battle_target();
        let (ours, theirs) = if attacker.at.controller == ctx.me {
            (Some(attacker), target)
        } else {
            (target, Some(attacker))
        };
        let Some(ours) = ours else { return 0.0 };
        if !Self::is_blackwing(ctx, ours) || !ours.position.attack {
            return 0.0;
        }
        match theirs {
            None => {
                let lethal = ours.attack < ctx.opp_lp() && ctx.opp_lp() <= ours.attack + KALUT_BONUS;
                if lethal { 60.0 } else { 0.0 }
            }
            Some(theirs) => {
                let stat = ctx.battle_stat(theirs);
                if ours.attack <= stat && stat < ours.attack + KALUT_BONUS { 60.0 } else { 0.0 }
            }
        }
    }

    fn cheap_bounce(&self, ctx: &Ctx) -> Option<crate::model::CardRef> {
        ctx.monsters(ctx.me)
            .into_iter()
            .chain(ctx.spell_traps(ctx.me))
            .filter(|c| c.position.face_up)
            .map(|c| (value(self, ctx, None, Some(c)), c.at))
            .filter(|(v, _)| *v < 1500)
            .min_by_key(|(v, _)| *v)
            .map(|(_, at)| at)
    }

    fn icarus_targets<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
        let mut targets: Vec<_> = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).collect();
        targets.sort_by_key(|c| -ctx.threat(c));
        targets
    }

    /// Icarus Attack (tribute our cheapest Winged Beast, destroy two of their
    /// cards) when clearing their monsters lets the rest of our attackers
    /// deal lethal damage this turn.
    fn icarus_for_lethal(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !ctx.main1() || !t.has(ChoiceKind::EnterBattle) {
            return None;
        }
        let i = t.activate(ICARUS_ATTACK)?;
        let blockers = ctx.monsters(ctx.opp);
        if blockers.is_empty() || blockers.len() > 2 {
            return None;
        }
        let ours = ctx.monsters(ctx.me);
        let tribute = ours
            .iter()
            .filter(|c| ctx.view_data(c).race & races::WINGED_BEAST != 0)
            .min_by_key(|c| (ctx.can_attack(c) as i32, c.attack))?;
        let damage: i32 = ours
            .iter()
            .filter(|c| c.at != tribute.at && ctx.can_attack(c))
            .map(|c| c.attack)
            .sum();
        if damage < ctx.opp_lp() {
            return None;
        }
        let mut targets: Vec<_> = blockers.iter().map(|c| c.at).collect();
        if targets.len() < 2 {
            targets.extend(ctx.set_backrow(ctx.opp).first().map(|c| c.at));
        }
        t.pick_targeting(i, targets)
    }

    fn choose_synchro(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Sirocco has given one of ours the ATK of all: it attacks first.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) && t.memory.activated.iter().any(|c| ctx.canonical(*c) == SIROCCO) {
            return None;
        }
        let options: Vec<usize> = t
            .choices()
            .filter(|(i, c)| {
                c.kind == ChoiceKind::SpecialSummon
                    && c.at().map(|a| a.location) == Some(Location::Extra)
                    && t.fresh(*i)
            })
            .map(|(i, _)| i)
            .collect();
        if options.is_empty() {
            return None;
        }
        // The bodies attack one by one, and are one monster after the battle.
        if crate::tactics::fights_first(t) {
            return None;
        }
        let opp = ctx.monsters(ctx.opp);
        if ctx.main1() && opp.is_empty() {
            let attack: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
            if attack >= 2300 {
                return None;
            }
        }
        let rank = |i: &usize| -> i32 {
            let code = t.choice(*i).code().unwrap_or(0);
            let mut score = ctx.data(code).attack;
            if code == SILVERWIND {
                let breakable = opp.iter().filter(|c| c.position.face_up && c.defense < 2800).count();
                score += 400 * breakable.min(2) as i32;
            }
            if code == ARMOR_MASTER && ctx.opp_best_attack() >= 2500 {
                score += 600;
            }
            score
        };
        options.into_iter().max_by_key(rank)
    }

    fn search_bonus(ctx: &Ctx, code: u32) -> i32 {
        let has_tuner = ctx.monsters(ctx.me).iter().any(|c| ctx.view_data(c).is_tuner());
        let mut bonus = 0;
        if code == GALE && !has_tuner {
            bonus += 600;
        }
        if (code == BORA || code == GALE) && Self::has_blackwing(ctx) {
            bonus += 300;
        }
        let hand_has_monster = ctx.hand().iter().any(|c| ctx.view_data(c).is_monster());
        if ctx.data(code).is_monster() && !hand_has_monster {
            bonus += 300;
        }
        bonus
    }
}

impl Strategy for Blackwing {
    fn value(&self, _ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            SILVERWIND => 3200,
            BLACK_WINGED_DRAGON => 3000,
            ARMOR_MASTER => 2900,
            ARMED_WING => 2500,
            SIROCCO => 2000,
            SHURA => 1850,
            BORA => 1750,
            GALE => 1700,
            ICARUS_ATTACK => 1650,
            ZEPHYROS => 1600,
            BLACK_WHIRLWIND | KALUT => 1500,
            BLIZZARD => 1400,
            JIN => 800,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = self.icarus_for_lethal(t) {
            return Some(i);
        }
        if ctx.main1() {
            if let Some(i) = t.activate(ICARUS_ATTACK) {
                let targets = Self::icarus_targets(&ctx);
                let cheap = ctx.monsters(ctx.me).iter().any(|c| {
                    ctx.view_data(c).race & races::WINGED_BEAST != 0 && value(self, &ctx, None, Some(c)) <= 1500
                });
                let pressure: i32 = targets.iter().take(2).map(|c| ctx.threat(c)).sum();
                // Before the battle it is for a monster none of ours beats:
                // the rest can go on their turn, when it is worth more.
                let wall = targets.iter().take(2).any(|c| c.at.location == Location::MonsterZone && ctx.threat(c) >= 1800 && !staples::battle_takes(t, c));
                if crate::trial::on("icarus-waits") && !wall {
                    // nothing: it waits
                } else if targets.len() >= 2 && cheap && pressure >= 2500 {
                    let intent = targets.iter().take(2).map(|c| c.at).collect();
                    return t.pick_targeting(i, intent);
                }
            }
        }
        // A monster none of ours beats, and a Tuner in the hand: Monster
        // Reborn brings the Blackwing that makes the Synchro over it.
        if crate::trial::on("reborn-partner") && !ctx.valley() && !ctx.wasted(MONSTER_REBORN) {
            if let (Some(i), Some(wall)) = (t.activate(MONSTER_REBORN), outclassed(&ctx)) {
                let tuners: Vec<u32> = t
                    .choices()
                    .filter(|(_, c)| c.kind == ChoiceKind::NormalSummon)
                    .filter_map(|(_, c)| c.code())
                    .map(|code| ctx.data(ctx.canonical(code)))
                    .filter(|d| d.is_tuner() && d.tributes() == 0 && d.in_set(SET_BLACKWING))
                    .map(|d| d.level)
                    .collect();
                let bodies = ctx.graveyard(ctx.me).into_iter().chain(ctx.graveyard(ctx.opp)).filter(|c| {
                    let d = ctx.view_data(c);
                    d.is_monster() && !d.is_tuner() && d.in_set(SET_BLACKWING)
                });
                let best = bodies
                    .filter_map(|c| tuners.iter().filter_map(|l| synchro_attack(&ctx, ctx.view_data(c).level + l)).max().map(|a| (a, c.at)))
                    .filter(|(a, _)| *a > wall)
                    .max_by_key(|(a, _)| *a);
                if let Some((_, at)) = best {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        let whirlwind_up = ctx.face_up_on_field(ctx.me, BLACK_WHIRLWIND);
        if !whirlwind_up && t.has(ChoiceKind::NormalSummon) {
            if let Some(i) = t.activate_from(BLACK_WHIRLWIND, Location::Hand) {
                return t.pick(i);
            }
        }
        // Two cards of the Deck before anything is Summoned: one of them may
        // be Black Whirlwind.
        if crate::trial::on("draws-first") && ctx.main1() && t.has(ChoiceKind::NormalSummon) {
            let spare = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).attribute & crate::cards::attributes::DARK != 0).count();
            if spare >= 2 {
                if let Some(i) = t.activate(staples::ALLURE_OF_DARKNESS) {
                    return t.pick(i);
                }
            }
        }
        // Sirocco comes down without a Tribute only while we control no
        // monster and they control one: before a Spell changes either.
        if ctx.monsters(ctx.me).is_empty() && !ctx.monsters(ctx.opp).is_empty() {
            let planned = crate::tactics::normal_summon(self, t).filter(|i| {
                let choice = t.choice(*i);
                choice.kind == ChoiceKind::NormalSummon && choice.code() == Some(SIROCCO)
            });
            if let Some(i) = planned {
                return t.pick(i);
            }
        }
        None
    }

    /// Dark Hole is not for one monster this turn's Normal Summon beats.
    fn allow_staple(&self, t: &Turn, code: u32) -> bool {
        let ctx = t.ctx;
        // Nor for two that ours beat one by one, Set ones among them.
        let beaten = |t: &Turn| {
            let mut ours: Vec<i32> = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).collect();
            ours.extend(t.choices().filter(|(_, c)| c.kind == ChoiceKind::NormalSummon).filter_map(|(_, c)| c.code()).map(|c| ctx.data(c).attack).max());
            let mut theirs: Vec<i32> = ctx.monsters(ctx.opp).iter().map(|c| if c.known() { ctx.battle_stat(c) } else { 1500 }).collect();
            ours.sort_unstable_by(|a, b| b.cmp(a));
            theirs.sort_unstable_by(|a, b| b.cmp(a));
            ctx.main1() && t.has(ChoiceKind::EnterBattle) && ours.len() >= theirs.len() && ours.iter().zip(&theirs).all(|(a, b)| a > b)
        };
        !(code == DARK_HOLE && (crate::tactics::outgrown(self, t) || crate::trial::on("hole-beaten") && beaten(t)))
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = choice.code()?;
        let data = ctx.data(code);
        let mine = ctx.monsters(ctx.me);
        if data.level >= 5 && !mine.is_empty() {
            // Sirocco for a Tribute (our cheapest monster) only when its
            // effect then takes one attacker over a wall nobody gets through.
            if choice.kind != ChoiceKind::NormalSummon || !ctx.main1() {
                return Some(None);
            }
            let cheapest = mine.iter().min_by_key(|c| value(self, &ctx, None, Some(c)))?;
            let rest: i32 = mine
                .iter()
                .filter(|c| c.at != cheapest.at && c.position.face_up && Self::is_blackwing(&ctx, c))
                .map(|c| c.attack)
                .sum();
            let wall = ctx.monsters(ctx.opp).iter().map(|c| ctx.battle_stat(c)).max().unwrap_or(0);
            let over = wall >= ctx.my_best_attack() && data.attack + rest > wall;
            return Some(over.then_some(3000.0));
        }
        if code == JIN {
            let theirs = ctx.monsters(ctx.opp);
            // It destroys what it battles face-up with a DEF of 600 or less.
            let prey = theirs.iter().filter(|c| c.position.face_up && c.defense <= data.attack).map(|c| c.attack).max();
            let ours = ctx
                .hand()
                .iter()
                .filter(|c| ctx.view_data(c).is_monster() && (ctx.view_data(c).level <= 4 || (mine.is_empty() && !theirs.is_empty())))
                .map(|c| ctx.view_data(c).attack)
                .max()
                .unwrap_or(0)
                .max(ctx.my_best_attack());
            // With a Blackwing of ours it is a Synchro of 2,300 ATK or more.
            let partner = mine.iter().any(|c| c.position.face_up && !ctx.view_data(c).is_tuner() && Self::is_blackwing(&ctx, c) && (3..=5).contains(&c.level));
            // Set it holds nothing, but it pays for Icarus Attack.
            let pays = ctx.in_hand(ICARUS_ATTACK) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, ICARUS_ATTACK));
            match choice.kind {
                ChoiceKind::NormalSummon if ctx.main1() && t.has(ChoiceKind::EnterBattle) && prey.map_or(false, |p| p >= 1500 && ours <= p) => return Some(Some(2350.0)),
                ChoiceKind::NormalSummon if partner && ctx.opp_best_attack() >= ctx.my_best_attack() && ctx.opp_best_attack() > 0 => return Some(Some(2250.0)),
                ChoiceKind::SetMonster if !pays && (crate::tactics::idle_body(&ctx, data.defense) || crate::trial::on("jin-held") && afford(&ctx, 3000)) => return Some(None),
                _ => {}
            }
        }
        let revive = code == BLIZZARD
            && !ctx.valley()
            && ctx.graveyard(ctx.me).iter().any(|c| {
                let d = ctx.view_data(c);
                d.is_monster() && d.in_set(SET_BLACKWING) && d.level <= 4
            });
        let follow_up = data.in_set(SET_BLACKWING) && (ctx.in_hand(BORA) || ctx.in_hand(GALE));
        // Blizzard with nobody to bring back is a body of 1,300 ATK now and a
        // Synchro Monster later: it waits while anything else stands for us.
        if code == BLIZZARD && !revive && !ctx.valley() {
            let other = ctx.hand().iter().any(|c| {
                let d = ctx.view_data(c);
                d.is_monster() && !ctx.is(c, BLIZZARD) && !ctx.is(c, KALUT) && (d.level <= 4 || mine.is_empty() && !ctx.monsters(ctx.opp).is_empty())
            });
            // Unless he makes the Synchro over a monster none of ours beats.
            let over = crate::trial::on("blizzard-partner") && choice.kind == ChoiceKind::NormalSummon && outclassed(&ctx).map_or(false, |wall| {
                mine.iter().any(|c| {
                    let d = ctx.view_data(c);
                    c.position.face_up && !d.is_tuner() && d.in_set(SET_BLACKWING) && synchro_attack(&ctx, c.level + data.level).map_or(false, |a| a > wall)
                })
            });
            if over {
                return Some(Some(2400.0));
            }
            if !mine.is_empty() || other {
                return Some(None);
            }
        }
        let mut score = data.attack as f64;
        if code == KALUT {
            score -= 700.0; // worth more as the Damage Step trick
        }
        if revive {
            score += 1500.0;
        }
        if code == SIROCCO {
            score += 300.0;
            // He comes without a Tribute only while we have no monster and
            // they do; Blizzard can bring one back in any other turn.
            let strongest = ctx.monsters(ctx.opp).iter().map(|c| if c.known() { ctx.battle_stat(c) } else { 1500 }).max();
            if strongest.map_or(false, |s| data.attack > s) {
                score += 600.0;
            }
        }
        if follow_up {
            score += 300.0;
        }
        // Sirocco, Shura, Bora and Zephyros (1600 ATK and more, 1200 DEF
        // and less) are attackers: face-down they hold nothing, and Black
        // Whirlwind searches nothing.
        let attacker = data.attack >= 1600;
        let face_up_ok =
            attacker || data.attack >= ctx.opp_best_attack() || follow_up || revive || ctx.monsters(ctx.opp).is_empty();
        Some(match choice.kind {
            // Kalut is a Damage Step trick from the hand, not a wall.
            ChoiceKind::SetMonster if code == KALUT => None,
            ChoiceKind::SetMonster if face_up_ok => None,
            ChoiceKind::SetMonster => Some(data.defense as f64 - 500.0),
            _ if !face_up_ok => None,
            _ => Some(score),
        })
    }

    fn holds_back(&self) -> bool {
        true
    }

    fn flips_for_synchro(&self) -> bool {
        true
    }

    fn duality_by_need(&self) -> bool {
        true
    }

    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        // Gale halves a monster, and with a Blackwing beside it is a Synchro.
        // Black Whirlwind finds one for every one Normal Summoned.
        code == GALE && !ctx.monsters(ctx.opp).is_empty() || ctx.face_up_on_field(ctx.me, BLACK_WHIRLWIND) && !ctx.obs.summon_used
    }

    fn special_summon(&self, _t: &Turn, choice: &Choice) -> Option<bool> {
        // Extra Deck summons are chosen in `main_phase_late`.
        Some(choice.at().map(|a| a.location) != Some(Location::Extra))
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let opp = ctx.monsters(ctx.opp);
        if crate::trial::on("zephyros-more") && ctx.my_lp() > 1200 {
            if let Some(i) = t.activate_from(ZEPHYROS, Location::Graveyard) {
                // A Blackwing that has attacked, or that can be Summoned
                // again, goes back to the hand and Zephyros stands in its
                // place: a card gained, once a duel.
                let done = !ctx.main1() || !t.has(ChoiceKind::EnterBattle);
                let again = !ctx.obs.summon_used;
                let back = ctx
                    .monsters(ctx.me)
                    .into_iter()
                    .filter(|c| c.position.face_up && Self::is_blackwing(&ctx, c) && c.at.location == Location::MonsterZone)
                    .filter(|c| {
                        let code = ctx.canonical(c.code.unwrap_or(0));
                        let once_more = matches!(code, GALE | BLIZZARD | JIN | KALUT);
                        ctx.view_data(c).level <= 4 && (once_more || done || again)
                    })
                    .min_by_key(|c| (match ctx.canonical(c.code.unwrap_or(0)) { BLIZZARD => 0, GALE => 1, KALUT => 2, JIN => 3, _ => 4 }, c.attack));
                if let Some(back) = back {
                    return t.pick_targeting(i, vec![back.at]);
                }
            }
        }
        if let Some(i) = t.activate_from(ZEPHYROS, Location::Graveyard) {
            if let Some(at) = self.cheap_bounce(&ctx) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if !opp.is_empty() {
            if let Some(i) = t.activate_from(GALE, Location::MonsterZone) {
                let big = opp.iter().filter(|c| c.position.face_up && c.attack >= 1000).max_by_key(|c| c.attack);
                if let Some(big) = big {
                    return t.pick_targeting(i, vec![big.at]);
                }
            }
        }
        if let Some(i) = t.activate_from(BLACK_WINGED_DRAGON, Location::MonsterZone) {
            if let Some(big) = opp.iter().filter(|c| c.position.face_up).max_by_key(|c| c.attack) {
                return t.pick_targeting(i, vec![big.at]);
            }
        }
        if !opp.is_empty() {
            if let Some(i) = t.activate_from(ARMOR_MASTER, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = self.choose_synchro(t) {
            return t.pick(i);
        }
        if t.has(ChoiceKind::EnterBattle) {
            if let Some(i) = t.activate_from(SIROCCO, Location::MonsterZone) {
                if let Some(at) = Self::sirocco_target(&ctx) {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        None
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        if t.ctx.monsters(t.ctx.opp).is_empty() {
            return None;
        }
        let i = t.activate(ARMOR_MASTER)?;
        t.pick(i)
    }

    fn attack_trick(&self, ctx: &Ctx, attacker: &CardView) -> i32 {
        if ctx.in_hand(KALUT) && Self::is_blackwing(ctx, attacker) {
            KALUT_BONUS
        } else {
            0
        }
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let stat = ctx.battle_stat(target);
        match attacker.code {
            Some(JIN) if target.position.face_up && target.defense <= attacker.attack => {
                Some(Outcome::Win { trick: false })
            }
            Some(ARMOR_MASTER) => Some(if attacker.attack > stat { Outcome::Win { trick: false } } else { Outcome::Bounce }),
            Some(ARMED_WING) if target.position.face_up && !target.position.attack => {
                Some(if attacker.attack + 500 > stat { Outcome::Win { trick: false } } else { Outcome::Bounce })
            }
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let code = t.choice(index).code()?;
        // Icarus Attack, about to be destroyed by their Spell or Trap, goes
        // now, at two of their other cards (the staples do the same).
        if code == ICARUS_ATTACK {
            if let Hostile::Link(link) = t.hostile_top() {
                if t.choice(index).at().map_or(false, |at| staples::destroys(&ctx, link, at)) {
                    let targets: Vec<_> = Self::icarus_targets(&ctx).into_iter().filter(|c| c.at != link.source).take(2).collect();
                    if targets.len() == 2 {
                        return Some(Response::targeting(60.0, targets.iter().map(|c| c.at).collect()));
                    }
                }
            }
        }
        // A Winged Beast of ours they are about to take pays for it: two of
        // their cards for one that was gone anyway.
        if code == ICARUS_ATTACK {
            if let Hostile::Link(link) = t.hostile_top() {
                let doomed = ctx
                    .monsters(ctx.me)
                    .into_iter()
                    .filter(|c| ctx.view_data(c).race & races::WINGED_BEAST != 0 && staples::doomed(&ctx, link, c.at))
                    .max_by_key(|c| value(self, &ctx, None, Some(c)));
                let targets: Vec<_> = Self::icarus_targets(&ctx).into_iter().filter(|c| c.at != link.source || link.source.location == Location::MonsterZone).take(2).collect();
                if let (Some(doomed), 2) = (doomed, targets.len()) {
                    return Some(Response::targeting(72.0, vec![doomed.at, targets[0].at, targets[1].at]));
                }
            }
        }
        // On their turn, at the monster that has just arrived, before it does
        // its work: when the two best of theirs are worth more than the card
        // and its Tribute.
        if code == ICARUS_ATTACK && !ctx.my_turn() && matches!(t.hostile_top(), Hostile::No) {
            if let Some((summoned, _)) = staples::opponent_summoning(&ctx) {
                let targets = Self::icarus_targets(&ctx);
                let cheapest = ctx
                    .monsters(ctx.me)
                    .into_iter()
                    .filter(|c| ctx.view_data(c).race & races::WINGED_BEAST != 0)
                    .map(|c| value(self, &ctx, None, Some(c)))
                    .min();
                let pressure: i32 = targets.iter().take(2).map(|c| ctx.threat(c)).sum();
                if let Some(cheapest) = cheapest {
                    if targets.len() >= 2 && ctx.threat(summoned) >= 2400 && pressure >= cheapest + 1650 {
                        return Some(Response::targeting(68.0, targets.iter().take(2).map(|c| c.at).collect()));
                    }
                }
            }
        }
        Some(match code {
            ICARUS_ATTACK => {
                let targets = Self::icarus_targets(&ctx);
                if targets.len() < 2 {
                    return Some(Response::no());
                }
                if let Some((attacker, target)) = ctx.incoming_attack() {
                    if ctx.attack_hurts(attacker, target) {
                        let other = targets.iter().find(|c| c.at != attacker.at).map(|c| c.at);
                        return Some(Response::targeting(70.0, std::iter::once(attacker.at).chain(other).collect()));
                    }
                }
                let pressure: i32 = targets.iter().take(2).map(|c| ctx.threat(c)).sum();
                let wall = targets.iter().take(2).any(|c| c.at.location == Location::MonsterZone && ctx.threat(c) >= 1800 && !staples::battle_takes(t, c));
                if ctx.my_turn() && ctx.main1() && pressure >= 3000 && (wall || !crate::trial::on("icarus-waits")) {
                    Response::targeting(40.0, targets.iter().take(2).map(|c| c.at).collect())
                } else {
                    Response::no()
                }
            }
            // After every Summon of the turn, not in the first window after his.
            SIROCCO => Response::no(),
            GALE | BLACK_WINGED_DRAGON | ZEPHYROS | ARMOR_MASTER => Response::no(),
            KALUT => Response::new(Self::kalut(&ctx)),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let mine = member.at.controller == ctx.me;
        let code = member.code?;
        let view = ctx.card(member.at).filter(|v| v.known());
        let worth = value(self, &ctx, Some(code), view) as f64;
        if mine && t.decision.hint.is_gain() {
            return Some(worth + Self::search_bonus(&ctx, code) as f64);
        }
        // Allure of Darkness takes a second Sirocco, whom only a Tribute would
        // bring; Kalut turns a battle from the hand, and Gale any other.
        if crate::trial::on("allure-spares") && mine && member.at.location == Location::Hand && t.memory.last_activated == Some(staples::ALLURE_OF_DARKNESS) {
            let siroccos = ctx.count_in(ctx.me, Location::Hand, SIROCCO);
            return Some(-match code {
                SIROCCO if siroccos >= 2 => 600.0,
                KALUT | GALE => 2100.0,
                ZEPHYROS => 1300.0,
                _ => worth,
            });
        }
        match t.memory.last_activated {
            Some(SIROCCO) | Some(BLIZZARD) if mine && t.decision.hint != Hint::Release => Some(worth),
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        (t.decision.subject == Some(KALUT)).then(|| Self::kalut(&t.ctx) > 0.0)
    }

    /// A Blackwing Special Summoned before the Battle Phase stands in Attack
    /// Position: it attacks, Kalut covers it, and Sirocco adds its ATK to
    /// one attacker.
    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        (ctx.my_turn() && ctx.main1() && ctx.data(code).in_set(SET_BLACKWING)).then_some(Position::FACE_UP_ATTACK)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let data = t.ctx.data(code);
        Some(data.is_trap() || code == BOOK_OF_MOON || code == MYSTICAL_SPACE_TYPHOON)
    }
}

/// The battle worth of their best monster, where none of ours beats it.
fn outclassed(ctx: &Ctx) -> Option<i32> {
    let wall = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).map(|c| ctx.battle_stat(c)).max()?;
    (wall >= ctx.my_best_attack()).then_some(wall)
}

/// The largest ATK a Synchro Monster of this Level has in our Extra Deck.
fn synchro_attack(ctx: &Ctx, level: u32) -> Option<i32> {
    ctx.pile(ctx.me, Location::Extra)
        .into_iter()
        .filter_map(|c| c.code)
        .map(|code| ctx.data(code))
        .filter(|d| d.is(crate::cards::types::SYNCHRO) && d.level == level)
        .map(|d| d.attack)
        .max()
}

/// Do their attacks leave us this many Life Points with nobody before us?
fn afford(ctx: &Ctx, left: i32) -> bool {
    let coming: i32 = ctx.monsters(ctx.opp).iter().map(|c| if c.position.face_up { c.attack.max(0) } else { 1000 }).sum();
    ctx.my_lp() - coming >= left
}
