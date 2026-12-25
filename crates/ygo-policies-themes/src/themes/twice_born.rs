//! Gemini monsters: Normal Monsters on the field and in the Graveyard until a
//! second Summon wakes their effect.
//!
//! Asleep they attack with 1800 and 1900 like any other, so the second
//! Summon is spent only where the effect decides something now
//! ([`Pilot::awakens`]); the same number says whom Supervise, Raptinus and
//! the others wake. As Normal Monsters they come back: the big ones are
//! buried ([`buried`]) and raised by Birthright, Swing of Memories and
//! Supervise. What Swing raises falls in the End Phase, so it attacks and is
//! then spent: Supervise raises it again for good, White Elephant's Gift
//! draws two for it, Gemini Spark or Man-Thro' Tro' throw it. Knight of the
//! Red Lotus comes the moment exactly three lie in the Graveyard.
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase};
use ygo_policies::staples;
use crate::common::battle::{before_battle, wall};
use crate::common::copies::count;
use crate::common::synchro::{best_synchro, bodies, synchro_value, Body, Synchro};

const ALIUS: u32 = 69884162;
const CRUSADER: u32 = 73853830;
const CHEVALIER: u32 = 96872283;
const VALKYRIA: u32 = 83269557;
const CHTHONIAN: u32 = 95888876;
const PHOENIX: u32 = 69488544;
const PYRON: u32 = 20438745;
const SHAMAN: u32 = 94944637;
const BLUD: u32 = 70595331;
const BUTTERFLY: u32 = 16984449;
const SOLDIER: u32 = 68366996;
const INFINITY_DARK: u32 = 76520646;
const PIPER: u32 = 68762510;
const ALESSA: u32 = 22377815;
const TUNED_MAGICIAN: u32 = 47459126;
const RAPTINUS: u32 = 64463828;
const BRUTDRAGO: u32 = 96029574;
const SCORPION: u32 = 91798373;
const SUMMONER: u32 = 19041767;
const FEATHERIZER: u32 = 32271987;
const ARCHER: u32 = 9848939;
const KNIGHT: u32 = 46237548;
const MAN_THRO: u32 = 43714890;
const SHUNOROS: u32 = 7634581;
const MEZUKI: u32 = 92826944;
const FUTURE_FUSION: u32 = 77565204;
const DRAGONS_MIRROR: u32 = 71490127;
const SUPERVISE: u32 = 95750695;
const SWING: u32 = 96765646;
const SPARK: u32 = 33846209;
const GIFT: u32 = 18756904;
const REINFORCEMENT: u32 = 32807846;
const FOOLISH_BURIAL: u32 = 81439173;
const SUPER_DOUBLE: u32 = 26120084;
const UNLEASH: u32 = 73567374;
const SEIZURE: u32 = 15305240;
const NO_SPELLS: u32 = 20065549;
const BIRTHRIGHT: u32 = 35539880;
const SOUL_RESURRECTION: u32 = 92924317;
const REINFORCE_TRUTH: u32 = 10118318;
const BACKUP: u32 = 36280194;
const OFFERING: u32 = 80604091;
const TRAP_HOLE: u32 = 67045174;
const GEMINI_COUNTER: u32 = 81601517;

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

fn gemini(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).is(types::GEMINI)
}

/// A Normal Monster while it lies in the Graveyard.
fn plain(ctx: &Ctx, card: &CardView) -> bool {
    let data = ctx.view_data(card);
    data.is_monster() && (data.is(types::GEMINI) || data.is(types::NORMAL))
}

fn plains<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.graveyard(ctx.me).into_iter().filter(|c| plain(ctx, c)).collect()
}

fn ours<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && gemini(ctx, c)).collect()
}

/// The strongest monster of this Type that Doom Shaman or Il Blud can call.
fn called(ctx: &Ctx, race: u32, not: u32) -> i32 {
    ctx.hand().into_iter().chain(ctx.graveyard(ctx.me)).chain(ctx.graveyard(ctx.opp)).filter(|c| !ctx.is(c, not) && ctx.view_data(c).is_monster() && ctx.view_data(c).race & race != 0).map(|c| ctx.view_data(c).attack).max().unwrap_or(0)
}

/// Their best monster or card, by what it is worth to us to be rid of it.
fn hit(ctx: &Ctx, all: bool) -> Option<(CardRef, i32)> {
    let monsters = ctx.monsters(ctx.opp).into_iter().map(|c| (c.at, ctx.sweep_worth(c)));
    let others = ctx.spell_traps(ctx.opp).into_iter().filter(|_| all).map(|c| (c.at, 900));
    monsters.chain(others).max_by_key(|(_, worth)| *worth)
}

/// How well a monster lies in the Graveyard, from where the others raise it.
fn buried(ctx: &Ctx, code: u32) -> f64 {
    let wakes = ctx.in_hand(SUPERVISE);
    match code {
        PHOENIX => 2800.0,
        CHTHONIAN => 2700.0 + if wakes { 300.0 } else { 0.0 },
        SHAMAN => 2600.0 + if wakes && called(ctx, races::FIEND, SHAMAN) >= 1500 { 600.0 } else { 0.0 },
        BLUD => 2300.0 + if wakes && called(ctx, races::ZOMBIE, BLUD) >= 1500 || count(ctx, Location::Graveyard, MEZUKI) > 0 { 700.0 } else { 0.0 },
        PYRON => 1700.0 + if wakes { 700.0 } else { 0.0 },
        MEZUKI => if count(ctx, Location::Graveyard, BLUD) > 0 { 2900.0 } else { 900.0 },
        _ => 0.5 * ctx.data(code).attack as f64,
    }
}

#[derive(Clone, Default)]
pub struct Pilot {
    /// Whom Swing of Memories raised, and in which turn: he falls at its end.
    swung: Option<(u32, u32)>,
    synchro: Option<Synchro>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

impl Pilot {
    /// The monster that falls tonight.
    fn falling<'a>(&self, ctx: &Ctx<'a>) -> Option<&'a CardView> {
        let (code, turn) = self.swung?;
        (turn == ctx.obs.turn as u32 && !up(ctx, SUPERVISE)).then(|| ctx.monsters(ctx.me).into_iter().filter(|c| ctx.is(c, code)).min_by_key(|c| c.attack)).flatten()
    }

    /// What this Gemini's effect does for us now, in ATK.
    fn awakens(ctx: &Ctx, ahead: bool, card: &CardView) -> f64 {
        let theirs = ctx.monsters(ctx.opp);
        let strikes = ahead && ctx.can_attack(card);
        let beats = |attack: i32| theirs.iter().filter(|c| ctx.battle_stat(c) < attack && !ctx.battle_proof(c)).count();
        let worth = hit(ctx, false).map_or(0, |h| h.1) as f64;
        match card.code.map_or(0, |c| ctx.canonical(c)) {
            SHAMAN => { let best = called(ctx, races::FIEND, SHAMAN); if best >= 1000 { 1500.0 + best as f64 } else { 0.0 } }
            BLUD => { let best = called(ctx, races::ZOMBIE, BLUD); if best >= 1000 { 1500.0 + best as f64 } else { 0.0 } }
            PYRON => if ctx.opp_lp() <= 1000 { 9000.0 } else { 1900.0 },
            CHTHONIAN if strikes => if theirs.is_empty() || theirs.len() == 1 && beats(card.attack) == 1 { 2800.0 } else if beats(card.attack) >= 2 { 2400.0 } else { 200.0 },
            VALKYRIA => if worth >= 1200.0 { 1000.0 + worth } else { 300.0 },
            CHEVALIER => match hit(ctx, true) {
                Some((_, worth)) if up(ctx, SUPERVISE) => 1000.0 + worth as f64,
                _ => 0.0,
            },
            // He is not destroyed, and every battle brings another one.
            SOLDIER => if strikes && theirs.iter().any(|c| c.position.face_up && c.attack <= 2000) || !ahead && !theirs.is_empty() { 2300.0 } else { 0.0 },
            TUNED_MAGICIAN => if ours(ctx).iter().any(|c| c.level == 4 && c.at != card.at) && ctx.count_in(ctx.me, Location::Extra, BRUTDRAGO) > 0 { 2600.0 } else { 0.0 },
            BUTTERFLY => {
                let best = plains(ctx).into_iter().filter(|c| gemini(ctx, c) && !ctx.is(c, BUTTERFLY)).map(|c| ctx.view_data(c).attack).max().unwrap_or(0);
                if best >= 2100 { 600.0 + best as f64 } else { 0.0 }
            }
            PHOENIX => 1500.0,
            PIPER | ALESSA => if strikes && beats(card.attack) > 0 { 1300.0 } else { 0.0 },
            INFINITY_DARK => if strikes && theirs.iter().any(|c| c.position.face_up && ctx.battle_stat(c) >= card.attack && if c.position.attack { c.defense < card.attack } else { c.attack < card.attack }) { 1700.0 } else { 0.0 },
            _ => 0.0,
        }
    }

    /// Whom to wake with a card, if it is worth one.
    fn woken(&self, t: &Turn, least: f64) -> Option<CardRef> {
        let ctx = &t.ctx;
        let ahead = before_battle(t);
        // With Supervise on him he comes back for good.
        if let Some(card) = self.falling(ctx).filter(|c| gemini(ctx, c) && !up(ctx, RAPTINUS)) {
            return Some(card.at);
        }
        if up(ctx, RAPTINUS) {
            return None;
        }
        let best = ours(ctx).into_iter().map(|c| {
            // Evocator Chevalier spends the very card that wakes him, and
            // another one comes back for it.
            let own = if ctx.is(c, CHEVALIER) { hit(ctx, true).map_or(0.0, |h| 1100.0 + h.1 as f64) } else { Self::awakens(ctx, ahead, c) };
            (own, c.at)
        }).max_by(|a, b| a.0.total_cmp(&b.0))?;
        (best.0 >= least).then_some(best.1)
    }

    /// Swing of Memories: an attack that does something, or a body for what
    /// spends it afterwards.
    fn swings(t: &Turn) -> Option<CardRef> {
        let ctx = &t.ctx;
        if ctx.free_monster_zones(ctx.me) == 0 {
            return None;
        }
        let best = plains(ctx).into_iter().max_by_key(|c| ctx.view_data(c).attack)?;
        let attack = ctx.view_data(best).attack;
        let attackers: Vec<i32> = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).collect();
        let theirs = ctx.monsters(ctx.opp);
        let spends = ctx.in_hand(SUPERVISE) || ctx.in_hand(GIFT) || up(ctx, MAN_THRO) || ctx.in_hand(MAN_THRO) && !ctx.obs.summon_used;
        if !before_battle(t) {
            return (ctx.in_hand(SUPERVISE) && attack >= 1900 && ctx.obs.turn == 1).then_some(best.at);
        }
        let kills = theirs.iter().any(|c| ctx.battle_stat(c) < attack && !ctx.battle_proof(c) && !attackers.iter().any(|a| *a > ctx.battle_stat(c)));
        let ends = theirs.is_empty() && attack + attackers.iter().sum::<i32>() >= ctx.opp_lp();
        (kills || ends || attack >= 1800 && (theirs.is_empty() || attack > wall(ctx)) && (spends || attack >= 2300)).then_some(best.at)
    }

    /// Dragon's Mirror: two that lie there for Raptinus, who wakes the rest.
    fn mirrors(ctx: &Ctx, ahead: bool) -> bool {
        let mut there: Vec<f64> = plains(ctx).into_iter().filter(|c| gemini(ctx, c)).filter_map(|c| c.code).map(|c| buried(ctx, ctx.canonical(c))).collect();
        there.sort_by(|a, b| a.total_cmp(b));
        let raises = [SWING, BIRTHRIGHT].iter().any(|c| ctx.in_hand(*c));
        if up(ctx, RAPTINUS) || there.len() < if raises { 3 } else { 2 } {
            return false;
        }
        let woken: f64 = ours(ctx).into_iter().map(|c| Self::awakens(ctx, ahead, c)).sum();
        let gain = 2200.0 + if wall(ctx) < 2200 { 600.0 } else { -500.0 } + 0.5 * woken - 0.15 * (there[0] + there[1]);
        gain > 1900.0
    }

    /// Gemini Spark: one that would fall anyway for the best of their cards,
    /// or one for what none of ours beats.
    fn spark(&self, t: &Turn) -> Option<Vec<CardRef>> {
        let ctx = t.ctx;
        let mut men: Vec<&CardView> = ours(&ctx).into_iter().filter(|c| c.level == 4).collect();
        men.sort_by_key(|c| c.attack);
        let struck = ctx.incoming_attack().and_then(|(a, b)| b.filter(|b| ctx.attack_hurts(a, Some(*b))).map(|b| (b.at, a.at)));
        let link = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp);
        let best = |least: i32| ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, SPARK, true, true) && ctx.threat(c) >= least).max_by_key(|c| ctx.threat(c)).map(|c| c.at);
        for man in &men {
            if let Some((_, by)) = struck.filter(|(at, _)| *at == man.at) {
                return Some(vec![man.at, by]);
            }
            if link.map_or(false, |l| l.targets.contains(&man.at) || staples::doomed(&ctx, l, man.at)) {
                return best(700).map(|at| vec![man.at, at]);
            }
        }
        if !ctx.my_turn() {
            return None;
        }
        if let Some(card) = self.falling(&ctx).filter(|c| c.level == 4 && !before_battle(t)) {
            return best(700).map(|at| vec![card.at, at]);
        }
        if ctx.in_hand(KNIGHT) && plains(&ctx).len() == 2 {
            if let (Some(man), Some(at)) = (men.first(), best(700)) {
                return Some(vec![man.at, at]);
            }
        }
        let strongest = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).map(|c| c.attack).max().unwrap_or(0);
        let wall = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.battle_stat(c) >= strongest && ctx.threat(c) >= 1900 && ctx.reaches(c, SPARK, true, true)).max_by_key(|c| ctx.threat(c))?;
        Some(vec![men.first()?.at, wall.at])
    }

    /// White Elephant's Gift: two cards for one that is lost, or for the
    /// third Normal Monster of the Graveyard.
    fn gives(&self, t: &Turn) -> Option<CardRef> {
        let ctx = &t.ctx;
        let ahead = before_battle(t);
        if let Some(card) = self.falling(ctx) {
            return (!ahead).then_some(card.at);
        }
        let n = plains(ctx).len();
        // The Knight comes at once, and raises one of them every turn.
        let third = ctx.in_hand(KNIGHT) && n == 2;
        let men = ours(ctx).len();
        let calls = third || ctx.in_hand(ARCHER) && n == 1 || n < 2 && men >= 2 && (ctx.in_hand(ARCHER) || ctx.in_hand(KNIGHT));
        let best = ctx.opp_best_attack();
        ours(ctx)
            .into_iter()
            .filter(|c| third || !(ahead && ctx.can_attack(c) && (ctx.monsters(ctx.opp).is_empty() || c.attack > wall(ctx))))
            .filter(|c| calls || c.attack < 1000 || c.attack < best)
            .min_by_key(|c| c.attack)
            .map(|c| c.at)
    }

    /// The Tribute for a big one of the hand: what falls tonight, or a
    /// monster that wins nothing any more. The number is what its Summon is
    /// worth.
    fn tribute(&self, t: &Turn, attack: i32) -> Option<f64> {
        let ctx = &t.ctx;
        let ahead = before_battle(t);
        if self.falling(ctx).is_some() {
            return (!ahead).then_some(3300.0);
        }
        let threat = ctx.opp_best_attack();
        let least = ctx.monsters(ctx.me).into_iter().min_by_key(|c| c.attack.max(0))?;
        let small = ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0);
        let wins = ahead && ctx.can_attack(least) && (ctx.monsters(ctx.opp).is_empty() || least.attack > wall(ctx));
        (attack > threat && least.attack + 400 <= attack && !(wins && least.attack >= 1500)).then_some(if small { 1700.0 } else { 2300.0 })
    }

    /// Everything Man-Thro' Tro' can throw this turn ends the duel.
    fn throws(ctx: &Ctx) -> bool {
        let there = ours(ctx).len() as i32;
        let small = ctx.hand().iter().filter(|c| gemini(ctx, c) && ctx.view_data(c).tributes() == 0).count() as i32;
        let more = if up(ctx, OFFERING) { small.min((ctx.my_lp() - 1) / 500) } else { 0 };
        800 * (there + more) >= ctx.opp_lp()
    }

    fn pair(ctx: &Ctx) -> Option<Synchro> {
        // Awake he is the Tuner; the engine knows, the printed card does not.
        let mut pool = bodies(ctx);
        for body in pool.iter_mut().filter(|b| b.code == TUNED_MAGICIAN).take(1) {
            body.tuner = true;
        }
        let ask = |chosen: &[Body]| chosen.iter().all(|b| b.level == 4);
        best_synchro(ctx, &pool, &ask, &|code, used| Some(synchro_value(ctx, code, used))).filter(|plan| plan.worth > 500.0)
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        let from = choice.at().map(|at| at.location);
        // Nothing wakes in them that is worth a Summon.
        if choice.kind == ChoiceKind::NormalSummon && from == Some(Location::MonsterZone) && matches!(code, ALIUS | CRUSADER) {
            return true;
        }
        if choice.kind != ChoiceKind::Activate || !ctx.my_turn() || !ctx.obs.chain.is_empty() {
            return false;
        }
        let ahead = before_battle(t);
        match code {
            VALKYRIA => choice.description & 0xf == 1 && hit(ctx, false).map_or(true, |h| h.1 < 1200),
            CHEVALIER => hit(ctx, true).map_or(true, |h| h.1 < 900),
            BUTTERFLY => !plains(ctx).iter().any(|c| gemini(ctx, c) && ctx.view_data(c).attack >= 2100),
            SUPERVISE if from == Some(Location::Hand) => self.woken(t, 1500.0).is_none(),
            SWING => Self::swings(t).is_none(),
            DRAGONS_MIRROR => !Self::mirrors(ctx, ahead),
            SPARK => self.spark(t).is_none(),
            GIFT => self.gives(t).is_none(),
            FUTURE_FUSION if from == Some(Location::Hand) => up(ctx, FUTURE_FUSION),
            MAN_THRO => !(Self::throws(ctx) || !ahead && self.falling(ctx).is_some()),
            SUPER_DOUBLE => !ours(ctx).iter().any(|c| ctx.is(c, VALKYRIA)) || hit(ctx, false).map_or(true, |h| h.1 < 1700),
            UNLEASH => ours(ctx).iter().map(|c| Self::awakens(ctx, ahead, c)).sum::<f64>() < 4000.0,
            SEIZURE => {
                let least = ours(ctx).iter().map(|c| c.attack).min().unwrap_or(9999);
                ctx.monsters(ctx.opp).iter().any(|c| ctx.threat(c) < least + 600)
            }
            ARCHER => !ctx.obs.summon_used && ctx.hand().iter().any(|c| gemini(ctx, c) && ctx.view_data(c).tributes() == 0) || ahead,
            MEZUKI => !ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, BLUD)),
            NO_SPELLS => up(ctx, NO_SPELLS),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let raises = [BIRTHRIGHT, SWING, SOUL_RESURRECTION, staples::MONSTER_REBORN].iter().any(|c| ctx.in_hand(*c)) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, BIRTHRIGHT) || ctx.is(c, SOUL_RESURRECTION));
        Some(match code {
            // They pay every cost gladly and come back.
            CHTHONIAN | PHOENIX | SHAMAN | BLUD | PYRON => if raises { 150 } else { 450 },
            MEZUKI => 300,
            KNIGHT => if plains(ctx).len() >= 2 { 2300 } else { 1100 },
            ARCHER => 1000,
            SHUNOROS => 900,
            FEATHERIZER => 1400,
            SOLDIER => 900,
            SCORPION => 1900,
            SUPERVISE => 1800,
            SPARK => 1900,
            FUTURE_FUSION => 2300,
            RAPTINUS => 2600,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let ahead = before_battle(t);
        self.synchro = Self::pair(&ctx);
        if let Some(i) = t.activate_from(FUTURE_FUSION, Location::Hand) {
            return t.pick(i);
        }
        // Three lie there now, and with the next one it is four.
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(KNIGHT), Some(Location::Hand)) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(REINFORCEMENT, Location::Hand) {
            return t.pick(i);
        }
        if up(&ctx, MAN_THRO) && Self::throws(&ctx) {
            for code in [MAN_THRO, OFFERING] {
                if let Some(i) = t.activate(code) {
                    return t.pick(i);
                }
            }
        }
        // Dark Valkyria: the counter first, then what it destroys.
        for part in [1, 0] {
            if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::Activate && c.code().map(|k| ctx.canonical(k)) == Some(VALKYRIA) && c.description & 0xf == part) {
                return match hit(&ctx, false) {
                    Some((at, _)) if part == 1 => t.pick_targeting(i, vec![at]),
                    _ => t.pick(i),
                };
            }
        }
        for code in [PYRON, SHAMAN, BLUD, MEZUKI, KNIGHT, BUTTERFLY] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(CHEVALIER, Location::MonsterZone) {
            if let Some((at, _)) = hit(&ctx, true) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate_from(SWING, Location::Hand) {
            if let Some(at) = Self::swings(t) {
                self.swung = ctx.card(at).and_then(|c| c.code).map(|c| (ctx.canonical(c), ctx.obs.turn as u32));
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate_from(SUPERVISE, Location::Hand) {
            if let Some(at) = self.woken(t, 1500.0) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate(DRAGONS_MIRROR) {
            if Self::mirrors(&ctx, ahead) {
                return t.pick(i);
            }
        }
        if let Some(plan) = &self.synchro {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(plan.code), Some(Location::Extra)) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(UNLEASH) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(SUPER_DOUBLE) {
            if let Some(card) = ours(&ctx).into_iter().find(|c| ctx.is(c, VALKYRIA)) {
                return t.pick_targeting(i, vec![card.at]);
            }
        }
        if let Some(i) = t.activate(SPARK) {
            if let Some(cards) = self.spark(t) {
                return t.pick_targeting(i, cards);
            }
        }
        if let Some(i) = t.activate(GIFT) {
            if let Some(at) = self.gives(t) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate_from(ARCHER, Location::MonsterZone) {
            return t.pick(i);
        }
        // Ultimate Offering wakes one for 500, or Summons a big one.
        if ctx.obs.summon_used && ctx.my_lp() > 2000 {
            if let Some(i) = t.activate_from(OFFERING, Location::SpellTrapZone) {
                let wakes = ours(&ctx).into_iter().any(|c| Self::awakens(&ctx, ahead, c) >= 1900.0 && t.memory.activated.iter().filter(|k| **k == OFFERING).count() < 2);
                let big = ctx.hand().iter().any(|c| c.code.map_or(false, |k| matches!(ctx.canonical(k), SHAMAN | BLUD | CHTHONIAN))) && self.tribute(t, 2100).is_some();
                if wakes || big {
                    return t.pick(i);
                }
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        for code in [NO_SPELLS, SEIZURE] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(MAN_THRO, Location::MonsterZone) {
            return t.pick(i);
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let normal = choice.kind == ChoiceKind::NormalSummon;
        let ahead = before_battle(t);
        let small = |c: &CardView| gemini(&ctx, c) && ctx.view_data(c).tributes() == 0;
        if let Some(card) = choice.at().filter(|at| at.location == Location::MonsterZone).and_then(|at| ctx.card(at)) {
            if normal && card.position.face_up {
                let worth = Self::awakens(&ctx, ahead, card);
                let bodies = ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0);
                return Some(if worth >= 1500.0 { Some(1200.0 + worth) } else if !bodies && worth >= 900.0 { Some(worth) } else { None });
            }
            return None;
        }
        let threat = ctx.opp_best_attack();
        let open = ctx.monsters(ctx.opp).is_empty();
        let others = || ctx.hand().into_iter().filter(|c| Some(c.at) != choice.at());
        Some(match code {
            SCORPION if normal => if others().any(|c| small(c)) { Some(3300.0) } else { return None },
            FEATHERIZER => (!normal).then_some(if threat > 0 || ctx.main1() { 2050.0 } else { 900.0 }),
            SOLDIER => if normal { (up(&ctx, RAPTINUS) && ahead).then_some(2400.0) } else { (ctx.monsters(ctx.me).is_empty()).then_some(700.0) },
            SUMMONER if normal => (open || threat <= 1900).then_some(if others().any(|c| small(c)) || !ours(&ctx).is_empty() { 2050.0 } else { 1400.0 }),
            MAN_THRO if normal => {
                let there = ours(&ctx).len() as i32;
                if 800 * there >= ctx.opp_lp() || up(&ctx, OFFERING) && Self::throws(&ctx) {
                    Some(9000.0)
                } else if !ahead && self.falling(&ctx).is_some() {
                    Some(2400.0)
                } else {
                    None
                }
            }
            MAN_THRO => ctx.monsters(ctx.me).is_empty().then_some(500.0),
            SHAMAN | BLUD | CHTHONIAN | PYRON if normal => self.tribute(t, ctx.data(code).attack).map(|worth| {
                let wakes = ctx.in_hand(SUPERVISE) && (code == PYRON || code == SHAMAN && called(&ctx, races::FIEND, SHAMAN) >= 1500 || code == BLUD && called(&ctx, races::ZOMBIE, BLUD) >= 1500);
                worth + 0.1 * ctx.data(code).attack as f64 + if wakes { 900.0 } else { 0.0 }
            }),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        matches!(t.ctx.canonical(choice.code()?), KNIGHT | ARCHER).then_some(true)
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        if !ctx.data(code).is(types::SYNCHRO) {
            return None;
        }
        Some(self.synchro.as_ref().filter(|plan| plan.code == code).map(|plan| plan.worth))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let from = choice.at().map(|at| at.location);
        let hostile = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp);
        let closing = !ctx.my_turn() && ctx.phase() == Some(Phase::End) && ctx.obs.chain.is_empty();
        let bare = ctx.incoming_attack().filter(|(_, b)| b.is_none()).map(|(a, _)| a);
        let theirs = ctx.monsters(ctx.opp).len();
        Some(match code {
            SUPERVISE if from == Some(Location::Graveyard) => Response::new(120.0),
            SCORPION | SOLDIER | FEATHERIZER | PHOENIX | BRUTDRAGO | PIPER | ALESSA | INFINITY_DARK | TRAP_HOLE => Response::new(120.0),
            // As strong as they are many.
            SHUNOROS => Response::new(if theirs >= 2 || theirs == 1 && ctx.opp_best_attack() < 1000 { 120.0 } else { 0.0 }),
            SUMMONER => {
                let one = ctx.hand().iter().any(|c| gemini(&ctx, c) && ctx.view_data(c).tributes() == 0) || ours(&ctx).iter().any(|c| Self::awakens(&ctx, false, c) >= 1500.0);
                Response::new(if one && ctx.my_lp() > 1000 { 75.0 } else { 0.0 })
            }
            BIRTHRIGHT | SOUL_RESURRECTION if !ctx.my_turn() => {
                // Exactly three are the Knight's.
                let kept = ctx.in_hand(KNIGHT) && plains(&ctx).len() == 3;
                let best = plains(&ctx).into_iter().max_by(|a, b| Self::raised(&ctx, a).total_cmp(&Self::raised(&ctx, b)));
                match best {
                    Some(card) if closing && !kept => Response::targeting(60.0, vec![card.at]),
                    Some(card) if bare.map_or(false, |a| ctx.view_data(card).attack.max(if code == SOUL_RESURRECTION { ctx.view_data(card).defense } else { 0 }) >= a.attack || staples::at_stake(&ctx, Some(a))) => Response::targeting(70.0, vec![card.at]),
                    _ => Response::no(),
                }
            }
            SPARK => match self.spark(t) {
                Some(cards) => Response::targeting(92.0, cards),
                None => Response::no(),
            },
            GIFT | SWING | SUPER_DOUBLE | UNLEASH if !ctx.my_turn() => Response::no(),
            BACKUP => {
                let back = plains(&ctx).into_iter().filter(|c| ctx.view_data(c).attack <= 1500).count();
                Response::new(if back >= 2 && (closing || ctx.my_turn()) { 80.0 } else { 0.0 })
            }
            REINFORCE_TRUTH => Response::new(if closing || bare.is_some() { 72.0 } else { 0.0 }),
            GEMINI_COUNTER => {
                let Some(link) = hostile else { return Some(Response::no()) };
                let ours = ctx.monsters(ctx.me);
                let aimed = link.targets.iter().any(|at| at.controller == ctx.me) || ours.iter().any(|c| staples::doomed(&ctx, link, c.at));
                Response::new(if aimed || matches!(ctx.canonical(link.code), staples::MONSTER_REBORN | staples::HEAVY_STORM | staples::BRAIN_CONTROL) { 95.0 } else { 0.0 })
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let mine = member.at.controller == ctx.me;
        let code = ctx.canonical(member.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let hint = t.decision.hint;
        let data = ctx.data(code);
        let attack = data.attack as f64;
        // Doom Shaman and Il Blud call out of either Graveyard.
        if matches!(source, Some(SHAMAN | BLUD)) && hint == Hint::SpecialSummon {
            return Some(attack);
        }
        if !mine {
            return None;
        }
        if hint == Hint::SynchroMaterial {
            let plan = self.synchro.as_ref()?;
            return Some(if plan.uses(member.at) { 20_000.0 } else { -attack - 500.0 });
        }
        let place = member.at.location;
        match source {
            // What lies in the Deck goes where it is wanted.
            Some(FUTURE_FUSION | FOOLISH_BURIAL | FEATHERIZER) if place == Location::Deck => Some(buried(&ctx, code)),
            Some(DRAGONS_MIRROR) => Some(match place {
                Location::Extra => attack,
                Location::Graveyard => 8000.0 - buried(&ctx, code),
                _ => -attack,
            }),
            Some(BIRTHRIGHT | SOUL_RESURRECTION | SUPERVISE | PHOENIX | BRUTDRAGO | BUTTERFLY | SWING) if place == Location::Graveyard => ctx.card(member.at).map(|c| Self::raised(&ctx, c)),
            Some(KNIGHT) if place == Location::Graveyard => Some(if hint == Hint::Banish { 4000.0 - attack } else { attack }),
            Some(MAN_THRO) if place == Location::MonsterZone => {
                let falls = self.falling(&ctx).map_or(false, |c| c.at == member.at);
                Some(if falls { 9000.0 } else { -attack })
            }
            Some(SUMMONER) => Some(match place {
                Location::MonsterZone => ctx.card(member.at).map_or(0.0, |c| 500.0 + Self::awakens(&ctx, false, c)),
                _ if data.tributes() == 0 => attack,
                _ => -1000.0,
            }),
            Some(OFFERING) if place == Location::MonsterZone && !matches!(hint, Hint::Tribute | Hint::Release) => ctx.card(member.at).map(|c| 500.0 + Self::awakens(&ctx, before_battle(t), c)),
            Some(OFFERING) if place == Location::Hand => Some(if data.tributes() == 0 { attack } else if self.tribute(t, data.attack).is_some() { attack + 200.0 } else { -1000.0 }),
            Some(SCORPION | SOLDIER) if hint == Hint::SpecialSummon => Some(attack),
            _ if place == Location::MonsterZone && matches!(hint, Hint::Tribute | Hint::Release) => {
                let falls = self.falling(&ctx).map_or(false, |c| c.at == member.at);
                Some(if falls { 9000.0 } else { -(ctx.card(member.at)?.attack as f64) })
            }
            Some(SEIZURE) if place == Location::MonsterZone => Some(-attack),
            Some(ARCHER | REINFORCEMENT) if hint == Hint::AddToHand => Some(match code {
                SCORPION if ctx.hand().iter().any(|c| gemini(&ctx, c) && ctx.view_data(c).tributes() == 0) => 2600.0,
                VALKYRIA if hit(&ctx, false).map_or(false, |h| h.1 >= 1900) => 2200.0,
                _ => attack - if ctx.in_hand(code) { 300.0 } else { 0.0 },
            }),
            _ => None,
        }
    }
}

impl Pilot {
    /// How much we want this one back on the field.
    fn raised(ctx: &Ctx, card: &CardView) -> f64 {
        let data = ctx.view_data(card);
        let wakes = ctx.in_hand(SUPERVISE) || up(ctx, RAPTINUS);
        data.attack as f64
            + match ctx.canonical(card.code.unwrap_or(0)) {
                SHAMAN if wakes && called(ctx, races::FIEND, SHAMAN) >= 1500 => 1500.0,
                BLUD if wakes && called(ctx, races::ZOMBIE, BLUD) >= 1500 => 1500.0,
                PYRON if wakes => 1200.0,
                VALKYRIA if wakes && hit(ctx, false).map_or(false, |h| h.1 >= 1700) => 1300.0,
                _ => 0.0,
            }
    }
}
