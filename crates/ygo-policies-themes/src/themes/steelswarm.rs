//! Steelswarm: small Fiends are Tributed for large ones, whose effects come
//! as they arrive over a Steelswarm.
//!
//! The one Normal Summon of the turn is the engine, so a hand wants a body
//! and a large Fiend.  A body is best when it costs nothing: Caller (another
//! comes from the Deck for him), Scout out of the Graveyard, Cell out of the
//! hand; Genome alone is two Tributes.  What arrives is weighed by what it
//! takes from the other field, and a large Fiend in the hand replaces one
//! that has done its work.  Recurring Nightmare gives back the half the hand
//! lacks; First Step and Infestation Wave take a Fiend back that is about to
//! fall, for it to arrive again.  The bodies have no DEF: they come face-up
//! when they take a weaker monster this turn ([`forward`]), and Ultimate
//! Offering pays for one more of them.

use ygo_policies::agent::{value, Hostile, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;

const SWARM: u16 = 0x100a;

const CALLER: u32 = 53116300;
const CAUCASTAG: u32 = 84488827;
const CELL: u32 = 54338958;
const GATEKEEPER: u32 = 26722601;
const GENOME: u32 = 62729173;
const GIRASTAG: u32 = 58494728;
const HERCULES: u32 = 94092230;
const LONGHORN: u32 = 62007535;
const MANTIS: u32 = 85505315;
const MOTH: u32 = 22009013;
const SCOUT: u32 = 90727556;
const SENTINEL: u32 = 99214782;
const STING: u32 = 35618486;

const VANITYS_FIEND: u32 = 47084486;
const STATUE: u32 = 84478195;
const NEOSPHERE: u32 = 60417395;
const TOMATO: u32 = 83011277;
const PATROL: u32 = 13521194;
const DARK_ARMED: u32 = 65192027;
const GREPHER: u32 = 14536035;

const NIGHTMARE: u32 = 81191584;
const OFFERING: u32 = 80604091;
const DOUBLE_SUMMON: u32 = 43422537;
const FIRST_STEP: u32 = 19932396;
const WAVE: u32 = 18816758;
const RIPPLES: u32 = 81218874;
const TOOL: u32 = 27207573;
const OPPRESSION: u32 = 93016201;
const ORGANISM: u32 = 83266092;
const SNIPE_HUNTER: u32 = 84290642;
const NECROMANCER: u32 = 1434352;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

/// The Tributes a large Fiend asks for when they are Steelswarm.
fn price(code: u32) -> Option<i32> {
    match code {
        GIRASTAG | MOTH | MANTIS => Some(1),
        CAUCASTAG | LONGHORN => Some(2),
        HERCULES => Some(3),
        _ => None,
    }
}

fn small(code: u32) -> bool {
    matches!(code, CALLER | CELL | SCOUT | GATEKEEPER | GENOME | STING | SENTINEL)
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |code| ctx.canonical(code))
}

/// The card of theirs most worth taking that this effect can reach.
fn target<'a>(ctx: &Ctx<'a>, by: u32, destroys: bool) -> Option<&'a CardView> {
    let theirs = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp));
    theirs.filter(|c| ctx.reaches(c, by, true, destroys)).max_by_key(|c| ctx.threat(c))
}

/// Our Steelswarm monsters on the field.
fn field<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.code.is_some() && ctx.view_data(c).in_set(SWARM)).collect()
}

fn hand_has(ctx: &Ctx, pred: impl Fn(u32) -> bool) -> bool {
    ctx.hand().iter().any(|c| pred(code_of(ctx, c)))
}

/// Nobody forbids us the Special Summons of Caller, Cell and Scout.
fn special_allowed(ctx: &Ctx) -> bool {
    ![ctx.me, ctx.opp].iter().any(|&player| ctx.face_up_on_field(player, VANITYS_FIEND))
}

/// A Fusion, Ritual or Synchro Monster of theirs that Sting takes with him.
fn stung<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.monsters(ctx.opp)
        .into_iter()
        .filter(|c| c.position.face_up && ctx.view_data(c).is(types::SYNCHRO | types::FUSION | types::RITUAL))
        .filter(|c| ctx.reaches(c, STING, true, true))
        .max_by_key(|c| ctx.threat(c))
}

/// What a body is worth to us as a Tribute: what we lose with it.
fn body_cost(ctx: &Ctx, card: &CardView, scouted: bool) -> f64 {
    match code_of(ctx, card) {
        CALLER if special_allowed(ctx) && !scouted && !ctx.monsters_banished() => -1200.0,
        CALLER => 900.0,
        SCOUT => -100.0,
        CELL => 100.0,
        STING if stung(ctx).is_some() => -1500.0,
        STING => 1000.0,
        GENOME => 500.0,
        GATEKEEPER => 900.0,
        SENTINEL => 700.0,
        _ => card.attack.max(ctx.view_data(card).attack) as f64,
    }
}

/// The least we give for a Fiend that wants this many Tributes.
fn tributes(ctx: &Ctx, wanted: i32, scouted: bool) -> Option<f64> {
    let mut costs: Vec<(f64, i32)> =
        field(ctx).iter().map(|c| (body_cost(ctx, c, scouted), if code_of(ctx, c) == GENOME { 2 } else { 1 })).collect();
    costs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let alone = costs.iter().filter(|c| c.1 >= wanted).map(|c| c.0).reduce(f64::min);
    let (mut sum, mut have) = (0.0, 0);
    for (cost, worth) in costs {
        if have >= wanted {
            break;
        }
        sum += cost;
        have += worth;
    }
    let together = (have >= wanted).then_some(sum);
    match (alone, together) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// What the Fiend does to their field as it arrives.
fn arrival(ctx: &Ctx, code: u32) -> f64 {
    if ctx.effects_drained() {
        return 0.0;
    }
    let theirs = || ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp));
    let lost: i32 = ctx.monsters(ctx.me).iter().map(|c| c.attack.max(0)).sum();
    match code {
        GIRASTAG => target(ctx, code, false).map_or(0.0, |c| (ctx.threat(c).min(3000) + 300) as f64),
        MOTH if ctx.my_lp() > 1800 => {
            let mut back: Vec<f64> = theirs().filter(|c| ctx.reaches(c, code, true, false)).map(|c| returned(ctx, c)).collect();
            back.sort_by(|a, b| b.total_cmp(a));
            back.iter().take(2).sum::<f64>() - 300.0
        }
        MANTIS if ctx.my_lp() > 1800 && special_allowed(ctx) => ctx
            .graveyard(ctx.me)
            .iter()
            .filter(|c| ctx.view_data(c).in_set(SWARM) && ctx.view_data(c).is_monster() && code_of(ctx, c) != HERCULES)
            .map(|c| ctx.view_data(c).attack as f64 * 0.7)
            .fold(0.0, f64::max),
        CAUCASTAG => cleared(ctx).0.max(cleared(ctx).1).max(-1000.0),
        LONGHORN if ctx.my_lp() > 1800 => ctx.monsters(ctx.opp).iter().map(|c| ctx.threat(c) as f64).fold(0.0, f64::max),
        HERCULES if ctx.my_lp() >= 1500 => (theirs().map(|c| ctx.threat(c)).sum::<i32>() - lost) as f64,
        VANITYS_FIEND => 1100.0,
        _ => 0.0,
    }
}

/// A card returned to the hand is played again: all but one from the Extra
/// Deck, which is lost.
fn returned(ctx: &Ctx, card: &CardView) -> f64 {
    let threat = ctx.threat(card) as f64;
    if card.code.is_some() && ctx.view_data(card).is_extra() { threat } else { threat * 0.6 }
}

/// What Caucastag gains with their monsters, and with their Spells and Traps:
/// ours go as well.
fn cleared(ctx: &Ctx) -> (f64, f64) {
    let theirs: i32 = ctx.monsters(ctx.opp).iter().map(|c| ctx.threat(c)).sum();
    // The bodies paid for him are gone already when he arrives.
    let ours: i32 = field(ctx).iter().filter(|c| price(code_of(ctx, c)).is_some() && code_of(ctx, c) != CAUCASTAG).map(|c| c.attack).sum();
    let backrow: i32 = ctx.spell_traps(ctx.opp).iter().map(|c| ctx.threat(c)).sum();
    let mine = ctx.spell_traps(ctx.me).len() as i32 * 900;
    ((theirs - ours) as f64, (backrow - mine) as f64 * 0.8)
}

/// All in all, what Summoning this large Fiend now is worth, its Tributes
/// paid: `None` when they are not there.
fn worth_now(t: &Turn, code: u32) -> Option<f64> {
    let ctx = t.ctx;
    let scouted = t.memory.activated.contains(&SCOUT);
    let cost = if code == VANITYS_FIEND {
        // Any monster will do for him but Cell and Scout, who go for
        // Steelswarm only.
        ctx.monsters(ctx.me)
            .iter()
            .filter(|c| !matches!(code_of(&ctx, c), CELL | SCOUT))
            .map(|c| body_cost(&ctx, c, true))
            .reduce(f64::min)?
    } else {
        tributes(&ctx, price(code)?, scouted)?
    };
    Some(ctx.data(code).attack as f64 + arrival(&ctx, code) - cost)
}

/// The large Fiend of our hand worth most now, with one more body or without.
fn best_big(t: &Turn, one_more: bool) -> Option<f64> {
    let ctx = t.ctx;
    ctx.hand()
        .iter()
        .map(|c| code_of(&ctx, c))
        .filter_map(|code| {
            if one_more {
                let wanted = price(code)?;
                let rest = if wanted <= 1 { 0.0 } else { tributes(&ctx, wanted - 1, true)? };
                Some(ctx.data(code).attack as f64 + arrival(&ctx, code) - rest)
            } else {
                worth_now(t, code)
            }
        })
        .reduce(f64::max)
}

/// What a card back in the hand is worth, given the half that is missing.
fn need(ctx: &Ctx, code: u32) -> Option<f64> {
    let big = hand_has(ctx, |c| price(c) == Some(1));
    let heavy = hand_has(ctx, |c| matches!(c, CAUCASTAG | LONGHORN));
    let on_field = field(ctx).iter().any(|c| small(code_of(ctx, c)));
    let scout = ctx.count_in(ctx.me, Location::Graveyard, SCOUT) > 0 && ctx.spell_traps(ctx.me).is_empty();
    let body = on_field || scout || hand_has(ctx, |c| small(c) && c != SCOUT);
    let genome = hand_has(ctx, |c| c == GENOME) || field(ctx).iter().any(|c| code_of(ctx, c) == GENOME);
    let pick = |yes: bool, a: f64, b: f64| if yes { a } else { b };
    Some(match code {
        GIRASTAG => pick(big, 1500.0, 3200.0),
        MOTH => pick(big, 1300.0, 2800.0),
        MANTIS => pick(big, 900.0, 2200.0),
        CAUCASTAG => pick(genome && !heavy, 2600.0, 900.0),
        LONGHORN => pick(genome && !heavy, 2700.0, 800.0),
        HERCULES => 200.0,
        CALLER => pick(body, 1900.0, 3100.0),
        CELL => pick(body, 900.0, pick(ctx.monsters(ctx.me).is_empty(), 2600.0, 1100.0)),
        GENOME => pick(heavy && !genome, 2950.0, pick(body, 1000.0, 1700.0)),
        STING => pick(body, 1300.0, 2000.0),
        GATEKEEPER => pick(body, 1200.0, 1900.0),
        SENTINEL => 800.0,
        SCOUT => 100.0,
        _ => return None,
    })
}

/// What a card of our hand is worth keeping, when one must go.
fn keep(ctx: &Ctx, code: u32) -> Option<f64> {
    let copies = ctx.count_in(ctx.me, Location::Hand, code);
    let bigs = ctx.hand().iter().filter(|c| price(code_of(ctx, c)).is_some()).count();
    let nightmare = ctx.in_hand(NIGHTMARE);
    Some(match code {
        SCOUT => -2500.0,
        HERCULES => 200.0,
        GIRASTAG | MOTH if copies > 1 || bigs > 2 => 300.0,
        GIRASTAG => 2600.0,
        MOTH => 2300.0,
        MANTIS => if bigs > 1 { 200.0 } else { 1500.0 },
        CAUCASTAG | LONGHORN => if bigs > 1 && !hand_has(ctx, |c| c == GENOME) { 100.0 } else { 1700.0 },
        CALLER => if copies > 1 || nightmare { 900.0 } else { 2000.0 },
        CELL => 700.0,
        GENOME => 800.0,
        STING => 1200.0,
        GATEKEEPER => 1500.0,
        SENTINEL => 700.0,
        NIGHTMARE => 1900.0,
        _ => return None,
    })
}

/// Our Tribute Summoned Fiend that their link or their attack is about to
/// take: First Step and the Wave take it back first.
fn falling(t: &Turn) -> Option<CardRef> {
    let ctx = t.ctx;
    let large = |c: &&CardView| c.position.face_up && price(code_of(&ctx, c)).is_some();
    if let Hostile::Link(link) = t.hostile_top() {
        return field(&ctx).into_iter().filter(large).filter(|c| staples::doomed(&ctx, link, c.at)).max_by_key(|c| c.attack).map(|c| c.at);
    }
    let (attacker, target) = ctx.incoming_attack()?;
    let target = target.filter(large)?;
    let ours = if target.position.attack { target.attack } else { target.defense };
    (attacker.attack >= ours && !ctx.my_turn()).then_some(target.at)
}

impl Pilot {
    /// Scout, the first act of the Main Phase, forbids every other Special
    /// Summon of the turn: not when a Caller pays for the next one better.
    fn scout(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let caller = field(&ctx).iter().any(|c| code_of(&ctx, c) == CALLER);
        if caller && best_big(t, false).is_some() {
            return false;
        }
        let dark = ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).attribute & attributes::DARK != 0 && ctx.view_data(c).is_monster()).count();
        if ctx.in_hand(DARK_ARMED) && dark == 3 {
            return false;
        }
        best_big(t, true).is_some() || ctx.monsters(ctx.me).is_empty()
    }

    /// Cell comes only to be Tributed at once, or to stand before the blow
    /// that would end the duel.
    fn cell(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let turn_one = ctx.obs.turn == 1 && hand_has(&ctx, |c| matches!(c, CALLER | GATEKEEPER | STING | GREPHER));
        let tribute = t.choices().any(|(_, c)| c.kind == ChoiceKind::NormalSummon || c.kind == ChoiceKind::SetMonster)
            && best_big(t, true).is_some_and(|worth| worth >= 2000.0);
        (tribute && !turn_one) || (!ctx.my_turn() || ctx.opp_attack_potential() >= ctx.my_lp())
    }

    /// 500 Life Points for a body from the hand that attacks this turn too.
    fn another_body(&self, ctx: &Ctx) -> bool {
        let threat = ctx.opp_best_attack();
        let open = ctx.monsters(ctx.opp).is_empty();
        let stands = |attack: i32| open || threat < attack;
        ctx.my_lp() > 2500 && ctx.main1() && ctx.obs.turn > 1 && ctx.monsters(ctx.me).len() < 4
            && (ctx.in_hand(STING) && stands(1850) || ctx.in_hand(CALLER) && stands(1700))
    }

    /// Which Steelswarm of the Deck comes for a Tributed Caller.
    fn called(&self, t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        let gate = ctx.face_up_on_field(ctx.me, GATEKEEPER);
        let offering = ctx.count_in(ctx.me, Location::SpellTrapZone, OFFERING) > 0 && ctx.my_lp() > 1500;
        let again = gate || offering;
        let one = hand_has(&ctx, |c| price(c) == Some(1));
        let heavy = hand_has(&ctx, |c| matches!(c, CAUCASTAG | LONGHORN));
        let attacks = ctx.main1() && ctx.obs.turn > 1;
        match code {
            CALLER => 2400.0 + if one && again { 2000.0 } else if one { 500.0 } else { 0.0 },
            GENOME => if heavy && (again || !one) { 3600.0 } else { 1000.0 },
            STING => 2500.0 + if attacks { 300.0 } else { 0.0 } + if stung(&ctx).is_some() { 900.0 } else { 0.0 },
            GATEKEEPER => 2450.0 + if attacks { 0.0 } else { 300.0 } + if one && !gate { 100.0 } else { 0.0 },
            SENTINEL => 1500.0,
            _ => 100.0,
        }
    }
}

/// A weaker monster of theirs that an attacker of `attack` takes this turn,
/// when what is left of theirs costs us little.
fn prey(t: &Turn, attack: i32) -> bool {
    let ctx = t.ctx;
    let gap = ctx.opp_best_attack() - attack;
    ctx.main1() && ctx.obs.turn > 1 && gap <= 1000 && ctx.my_lp() - gap.max(0) >= 2500
        && ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.battle_stat(c) < attack && !ctx.battle_proof(c))
}

/// Face-up though something of theirs is bigger: he takes a weaker one this
/// turn, or he would fall face-down as well and costs little more.
fn forward(t: &Turn, choice: &Choice, code: u32) -> Option<Option<f64>> {
    let ctx = t.ctx;
    let data = ctx.data(code);
    if !data.is_monster() || data.tributes() > 0 || data.is(types::FLIP) {
        return None;
    }
    let attack = ctx.attack_once_up(code);
    let gap = ctx.opp_best_attack() - attack;
    if attack < 1400 || gap <= 0 || ctx.monsters(ctx.opp).is_empty() {
        return None;
    }
    let falls = data.defense < ctx.opp_best_attack() && gap <= 500 && ctx.my_lp() - gap >= 4000;
    (prey(t, attack) || falls).then(|| (choice.kind == ChoiceKind::NormalSummon).then_some(attack as f64))
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            GIRASTAG => 2700,
            LONGHORN => 3000,
            CAUCASTAG => 2600,
            MOTH => 2500,
            MANTIS => 2100,
            HERCULES => 1200,
            NEOSPHERE => 1800,
            CALLER => 1900,
            STING => 1850,
            GATEKEEPER => 1700,
            GENOME => 1000,
            CELL => 700,
            SCOUT => if ctx.in_hand(SCOUT) { 200 } else { 500 },
            NIGHTMARE => 1800,
            FIRST_STEP => 900,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        match (choice.kind, code) {
            (ChoiceKind::SpecialSummon, CELL) => !self.cell(t),
            (ChoiceKind::Activate, SCOUT) => !self.scout(t),
            (ChoiceKind::Activate, DOUBLE_SUMMON) => {
                !ctx.obs.summon_used || !best_big(t, false).is_some_and(|worth| worth >= 2000.0)
            }
            // Face-up it is ready in both turns; each use costs 500 and must
            // bring a Fiend or another attacker.
            (ChoiceKind::Activate, OFFERING) if ctx.my_turn() => {
                let set = t.view(choice).is_some_and(|c| !c.position.face_up);
                if set {
                    return !(ctx.my_lp() > 2500 && hand_has(&ctx, |c| small(c) || price(c).is_some()));
                }
                !(ctx.obs.summon_used && ctx.my_lp() > 1000 && (best_big(t, false).is_some_and(|worth| worth >= 2000.0) || self.another_body(&ctx)))
            }
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate_from(SCOUT, Location::Graveyard) {
            return t.pick(i);
        }
        // The half that is missing comes back first.
        if let Some(i) = t.activate(NIGHTMARE) {
            let mut found: Vec<(f64, CardRef)> = ctx
                .graveyard(ctx.me)
                .iter()
                .filter(|c| ctx.view_data(c).attribute & attributes::DARK != 0 && ctx.view_data(c).defense == 0 && ctx.view_data(c).is_monster())
                .filter_map(|c| Some((need(&ctx, code_of(&ctx, c))?, c.at)))
                .collect();
            found.sort_by(|a, b| b.0.total_cmp(&a.0));
            let worth: f64 = found.iter().take(2).map(|f| f.0).sum();
            if found.len() >= 2 && (worth >= 3000.0 || ctx.hand().len() <= 3) {
                return t.pick_targeting(i, found.iter().take(2).map(|f| f.1).collect());
            }
        }
        // Gatekeeper gives his second Summon face-up only.
        let other = field(&ctx).iter().any(|c| code_of(&ctx, c) != GATEKEEPER);
        if other && best_big(t, false).is_some() {
            let turned = t.find_where(|c| {
                c.kind == ChoiceKind::ChangePosition && t.view(c).is_some_and(|v| ctx.is(v, GATEKEEPER) && !v.position.face_up)
            });
            if let Some(i) = turned {
                return t.pick(i);
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(CELL), Some(Location::Hand)) {
            return t.pick(i);
        }
        // A body out of the hand for the Fiend that waits there.
        let summon = t.has(ChoiceKind::NormalSummon) || t.has(ChoiceKind::SetMonster);
        if summon && best_big(t, false).is_none() && best_big(t, true).is_some() && hand_has(&ctx, small) {
            if let Some(i) = t.activate_from(PATROL, Location::Graveyard).or_else(|| t.activate(RIPPLES)) {
                return t.pick(i);
            }
        }
        if summon && best_big(t, false).is_none() && best_big(t, true).is_some() {
            if let Some(i) = t.activate(RIPPLES) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(DOUBLE_SUMMON).or_else(|| t.activate(OFFERING)) {
            return t.pick(i);
        }
        // Longhorn's thousand Life Points for a monster our attacks leave.
        if ctx.my_lp() > 2000 {
            if let Some(i) = t.activate_from(LONGHORN, Location::MonsterZone) {
                let prey = ctx
                    .monsters(ctx.opp)
                    .into_iter()
                    .filter(|c| ctx.reaches(c, LONGHORN, true, true) && ctx.threat(c) >= 1500)
                    .max_by_key(|c| ctx.threat(c));
                if let Some(prey) = prey {
                    return t.pick_targeting(i, vec![prey.at]);
                }
            }
        }
        if let Some(i) = t.activate_from(HERCULES, Location::MonsterZone) {
            let theirs: i32 = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).map(|c| ctx.threat(c)).sum();
            let ours: i32 = ctx.monsters(ctx.me).iter().filter(|c| !ctx.is(c, HERCULES)).map(|c| c.attack).sum();
            if theirs >= ours + 2000 {
                return t.pick(i);
            }
        }
        // Infestation Wave on what he left standing: he comes back to the hand
        // and arrives again next turn, over the next body.
        if !ctx.main1() && hand_has(&ctx, small) {
            let spent = field(&ctx).into_iter().filter(|c| matches!(code_of(&ctx, c), GIRASTAG | MOTH) && !ctx.can_attack(c)).min_by_key(|c| c.attack);
            let prey = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, WAVE, true, true) && ctx.threat(c) >= 2000).max_by_key(|c| ctx.threat(c));
            if let (Some(spent), Some(prey)) = (spent, prey) {
                if let Some(i) = t.activate(WAVE) {
                    return t.pick_targeting(i, vec![spent.at, prey.at]);
                }
            }
        }
        // He has attacked, and a free body pays for him again next turn: a
        // card, and what he takes once more.
        let free = ctx.count_in(ctx.me, Location::Graveyard, SCOUT) > 0 && ctx.spell_traps(ctx.me).is_empty() || ctx.in_hand(CELL);
        if !ctx.main1() && free && ctx.my_lp() - ctx.opp_attack_potential() >= 3500 && ctx.monsters(ctx.me).len() == 1 {
            let spent = field(&ctx).iter().any(|c| matches!(code_of(&ctx, c), GIRASTAG | MOTH) && !ctx.can_attack(c));
            if spent {
                if let Some(i) = t.activate_from(FIRST_STEP, Location::Hand) {
                    return t.pick(i);
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let threat = ctx.opp_best_attack();
        let open = ctx.monsters(ctx.opp).is_empty();
        let stands = |attack: i32| open || threat <= attack;
        if price(code).is_some() || code == VANITYS_FIEND {
            let worth = worth_now(t, code).filter(|worth| *worth >= 2000.0);
            // Nothing to take on the first turn: the other body goes first.
            let early = ctx.obs.turn == 1 && hand_has(&ctx, |c| matches!(c, CALLER | GATEKEEPER | STING));
            return Some(worth.filter(|_| up && !early).map(|worth| 4000.0 + worth));
        }
        let waits = hand_has(&ctx, |c| price(c).is_some());
        let heavy = hand_has(&ctx, |c| matches!(c, CAUCASTAG | LONGHORN));
        Some(match code {
            CALLER if up => (stands(1700) || prey(t, 1700)).then_some(if waits { 3100.0 } else { 2700.0 }),
            CALLER => (!stands(1700) && !prey(t, 1700) && waits).then_some(1500.0),
            GATEKEEPER if up => (stands(1500) && !open && !waits).then_some(1500.0),
            GATEKEEPER => Some(if stands(1700) { 2650.0 } else { 2900.0 }),
            STING if up && stung(&ctx).is_some_and(|c| ctx.threat(c) >= 1800) && ctx.main1() && ctx.my_lp() > 2500 => Some(3500.0),
            STING if up => (stands(1850) || prey(t, 1850)).then_some(2850.0),
            STING => (!stands(1850) && !prey(t, 1850) && waits).then_some(1400.0),
            GENOME if up => (heavy && stands(1000)).then_some(1600.0),
            GENOME => Some(if heavy { 2700.0 } else { 900.0 }),
            // In the Graveyard Scout is worth more than here, and it stops
            // an attack on the way.
            SCOUT if !up && ctx.count_in(ctx.me, Location::Graveyard, SCOUT) == 0 && !ctx.monsters_banished() => Some(if open || stands(1700) && hand_has(&ctx, |c| matches!(c, CALLER | STING)) { 600.0 } else { 2720.0 }),
            SCOUT if !up => (!ctx.monsters(ctx.opp).is_empty() && ctx.monsters(ctx.me).is_empty()).then_some(600.0),
            SCOUT | CELL => None,
            SENTINEL if up => (open || threat <= 1100).then_some(1200.0),
            // A card for one of theirs, and the discards come back by Nightmare.
            SNIPE_HUNTER if up && ctx.hand().len() >= 3 && !open => Some(if threat >= 1600 || ctx.spell_traps(ctx.opp).len() >= 2 { 3200.0 } else { 2000.0 }),
            // 300 for each monster of our Graveyard.
            NECROMANCER if up => {
                let attack = 300 * ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).is_monster()).count() as i32;
                (attack >= 1200 && (stands(attack) || prey(t, attack))).then_some(attack as f64)
            }
            NECROMANCER => None,
            // Face-down she locks nothing.
            STATUE if up => Some(if open || stands(1000) || !ctx.set_backrow(ctx.me).is_empty() { 2100.0 } else { 900.0 }),
            STATUE => None,
            TOMATO if up && !open && threat > 1400 => (threat - 1400 <= 1200 && ctx.my_lp() - (threat - 1400) >= 4000 && ctx.main1() && ctx.obs.turn > 1).then_some(2300.0),
            _ => return forward(t, choice, code),
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        let attack = ctx.data(code).attack;
        // What our own effects on the chain are about to take stands no more.
        let aimed: Vec<CardRef> = ctx.obs.chain.iter().filter(|l| l.controller == ctx.me).flat_map(|l| l.targets.clone()).collect();
        let left: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| !aimed.contains(&c.at)).collect();
        let strongest = left.iter().map(|c| c.attack).max().unwrap_or(0);
        let fights = ctx.my_turn() && ctx.main1() && ctx.obs.turn > 1;
        match code {
            CELL | SCOUT => Some(Position::FACE_UP_DEFENSE),
            GATEKEEPER if fights && left.is_empty() => Some(Position::FACE_UP_ATTACK),
            GATEKEEPER => Some(Position::FACE_UP_DEFENSE),
            CALLER | STING | GENOME | SENTINEL => {
                let wins = left.is_empty() || left.iter().any(|c| ctx.battle_stat(c) < attack);
                Some(if (fights && wins) || strongest <= attack { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE })
            }
            _ => None,
        }
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // Sting falls and takes a Synchro Monster with him.
        let loses = target.position.face_up && attacker.attack < ctx.battle_stat(target) && target.position.attack;
        let price = ctx.battle_stat(target) - attacker.attack;
        let worth = stung(ctx).is_some_and(|c| ctx.threat(c) >= 1900);
        // Tomato falls and brings the body the next Tribute takes.
        if ctx.is(attacker, TOMATO) && loses && price <= 1200 && ctx.my_lp() - price >= 4000 && !ctx.monsters_banished() && ctx.left(GENOME) + ctx.left(TOMATO) > 0 {
            return Some(Outcome::Win { trick: false });
        }
        (ctx.is(attacker, STING) && loses && worth && ctx.my_lp() > price + 1500 && !ctx.effects_drained()).then_some(Outcome::Trade)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let doom = || falling(t);
        Some(match code {
            CALLER => Response::new(140.0),
            NEOSPHERE if choice.at().is_some_and(|at| at.location == Location::Hand) => Response::new(96.0),
            GIRASTAG => target(&ctx, code, false).map_or_else(Response::no, |c| Response::targeting(130.0, vec![c.at])),
            MOTH => {
                let mut back: Vec<(f64, CardRef)> = ctx
                    .monsters(ctx.opp)
                    .into_iter()
                    .chain(ctx.spell_traps(ctx.opp))
                    .filter(|c| ctx.reaches(c, code, true, false))
                    .map(|c| (returned(&ctx, c), c.at))
                    .collect();
                back.sort_by(|a, b| b.0.total_cmp(&a.0));
                if back.iter().take(2).map(|b| b.0).sum::<f64>() < 900.0 || ctx.my_lp() <= 1200 {
                    return Some(Response::no());
                }
                Response::targeting(130.0, back.iter().take(2).map(|b| b.1).collect())
            }
            MANTIS => if ctx.my_lp() > 1200 { Response::new(130.0) } else { Response::no() },
            FIRST_STEP => match doom() {
                Some(at) => Response::targeting(92.0, vec![at]),
                None => Response::no(),
            },
            WAVE => {
                let prey = |except: Option<CardRef>| {
                    ctx.monsters(ctx.opp)
                        .into_iter()
                        .chain(ctx.spell_traps(ctx.opp))
                        .filter(|c| Some(c.at) != except && ctx.reaches(c, WAVE, true, true))
                        .max_by_key(|c| ctx.threat(c))
                };
                let attacker = ctx.incoming_attack().map(|(a, _)| a.at);
                let source = if let Hostile::Link(link) = t.hostile_top() { Some(link.source) } else { None };
                match (doom(), attacker) {
                    (Some(at), Some(attacker)) => Response::targeting(93.0, vec![at, attacker]),
                    (Some(at), None) => prey(source).map_or_else(Response::no, |c| Response::targeting(93.0, vec![at, c.at])),
                    _ => Response::no(),
                }
            }
            // A body for our turn, at the end of theirs.
            RIPPLES if ctx.my_turn() => return None,
            RIPPLES if ctx.my_lp() <= 1000 => Response::no(),
            RIPPLES => {
                let last = ctx.incoming_attack().is_some_and(|(a, b)| b.is_none() && a.attack >= ctx.my_lp());
                let end = ctx.phase() == Some(Phase::End) && hand_has(&ctx, |c| price(c).is_some());
                if last || end { Response::new(60.0) } else { Response::no() }
            }
            TOOL => {
                let pair = ctx.battle_attacker().zip(ctx.battle_target());
                let turns = pair.is_some_and(|(a, b)| {
                    let (ours, theirs) = if a.at.controller == ctx.me { (a, b) } else { (b, a) };
                    let gap = ctx.battle_stat(theirs) - ours.attack;
                    ours.position.attack && ctx.view_data(ours).in_set(SWARM) && (0..800).contains(&gap)
                });
                // At the end of their turn it sends the free body of the next.
                let ends = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
                let sends = ctx.count_in(ctx.me, Location::Graveyard, SCOUT) == 0 && ctx.left(SCOUT) > 0
                    || ctx.in_hand(NIGHTMARE) && ctx.left(CALLER) + ctx.left(GIRASTAG) > 0;
                if turns { Response::new(80.0) } else if ends && sends { Response::new(50.0) } else { Response::no() }
            }
            OPPRESSION => {
                // The negation and the turning up are two effects of one card.
                if choice.description != (OPPRESSION as u64) << 20 {
                    return Some(if ctx.my_turn() { Response::no() } else { Response::new(20.0) });
                }
                let theirs = t.hostile_top().matches(|l| l.controller == ctx.opp) || ctx.obs.event_cards.iter().any(|(at, _)| at.controller == ctx.opp);
                if theirs && ctx.my_lp() > 1600 { Response::new(90.0) } else { Response::no() }
            }
            ORGANISM => {
                let large = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && (c.level >= 6 || ctx.view_data(c).is_extra()));
                if large && ctx.obs.chain.is_empty() { Response::new(60.0) } else { Response::no() }
            }
            // In their Battle Phase a Fiend that arrives takes the attacker.
            OFFERING if !ctx.my_turn() => {
                let useful = ctx.phase().is_some_and(|p| p.is_battle()) && ctx.my_lp() > 1000;
                if useful && best_big(t, false).is_some_and(|worth| worth >= 3500.0) { Response::new(85.0) } else { Response::no() }
            }
            PATROL => Response::no(),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let hint = t.decision.hint;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        if member.at.controller != ctx.me {
            if source == Some(MOTH) && hint == Hint::ReturnToHand {
                return Some(returned(&ctx, ctx.card(member.at)?) + 1.0);
            }
            return None;
        }
        let code = ctx.canonical(member.code?);
        match (hint, member.at.location) {
            (Hint::Tribute | Hint::Release, Location::MonsterZone) => {
                let card = ctx.card(member.at)?;
                if !ctx.view_data(card).in_set(SWARM) {
                    return Some(-value(self, &ctx, Some(code), Some(card)) as f64 - 1500.0);
                }
                Some(-body_cost(&ctx, card, t.memory.activated.contains(&SCOUT)) - 1300.0)
            }
            (Hint::SpecialSummon, Location::Deck) if source == Some(CALLER) => Some(self.called(t, code)),
            (Hint::SpecialSummon, Location::Deck) if source == Some(TOMATO) => match code {
                GENOME if hand_has(&ctx, |c| matches!(c, CAUCASTAG | LONGHORN)) => Some(2500.0),
                TOMATO => Some(2000.0),
                GENOME => Some(1500.0),
                CELL | SCOUT => Some(100.0),
                _ => None,
            },
            (Hint::Summon | Hint::Set, Location::Hand) if price(code).is_some() => Some(4000.0 + worth_now(t, code).unwrap_or(-9000.0)),
            (Hint::Summon | Hint::Set, Location::Hand) if small(code) => Some(match code { STING => 2800.0, CALLER => 2700.0, GATEKEEPER => 2600.0, GENOME => 1000.0, _ => 500.0 }),
            (Hint::AddToHand, _) => need(&ctx, code),
            (Hint::ToGraveyard, Location::Deck) => Some(match code {
                SCOUT if ctx.count_in(ctx.me, Location::Graveyard, SCOUT) == 0 => 5000.0,
                CALLER if ctx.in_hand(NIGHTMARE) => 2600.0,
                GIRASTAG if ctx.in_hand(NIGHTMARE) => 2700.0,
                PATROL if hand_has(&ctx, |c| matches!(c, CALLER | STING)) => 3000.0,
                SCOUT => 1500.0,
                CALLER | GIRASTAG => 1000.0,
                _ => return None,
            }),
            (Hint::ReturnToHand, Location::MonsterZone) if matches!(source, Some(FIRST_STEP | WAVE)) => {
                Some(match code { GIRASTAG => 3000.0, MOTH => 2800.0, MANTIS => 2400.0, _ => 1500.0 })
            }
            (Hint::ToGraveyard | Hint::Discard | Hint::Banish, Location::Hand) => keep(&ctx, code).map(|worth| -worth),
            _ => None,
        }
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        t.decision.hint == Hint::ReturnToHand && t.memory.last_activated.map(|c| t.ctx.canonical(c)) == Some(MOTH)
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let described = |code: u32, line: u64| (code as u64) << 20 | line;
        // One Steelswarm for Girastag, not two monsters.
        if let Some((i, _)) = t.choices().find(|(_, c)| c.description == described(GIRASTAG, 0)) {
            return Some(i);
        }
        let (monsters, backrow) = cleared(&t.ctx);
        let line = if monsters >= backrow { 1 } else { 2 };
        t.choices().find(|(_, c)| c.description == described(CAUCASTAG, line)).map(|(i, _)| i)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        // Scout comes back to a field without Spells and Traps only.
        let scout = ctx.count_in(ctx.me, Location::Graveyard, SCOUT) + ctx.count_in(ctx.me, Location::Hand, SCOUT) > 0;
        (matches!(ctx.canonical(code), FIRST_STEP | staples::MYSTICAL_SPACE_TYPHOON) && scout && ctx.spell_traps(ctx.me).is_empty()).then_some(false)
    }
}
