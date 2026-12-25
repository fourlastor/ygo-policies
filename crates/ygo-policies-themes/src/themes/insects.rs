//! The `insects` theme: small Insects that replace themselves and a Graveyard that pays for the big ones.
//!
//! What the deck wants: Howling Insect run into something bigger, on purpose, for each crash is an Insect in the Graveyard
//! and the next one on the field; Doom Dozer for two of them, Aztekipede and Lair Wire for one; Pinch Hopper destroyed
//! with a giant in the hand. Around it, by the list: Underground Arachnid wearing their best monster, their whole field
//! turned to Defense and eaten there by Tragedy, Armored Bee halving what it attacks, or Skill Drain under the biggest.
//!
//! How the pilot goes about it: Verdant Sanctuary before the crash, the crash while the damage is small, the banished ones
//! those that did their work, and two kept for a Dozer in the hand; a Tuner is Summoned when its partner stands or comes
//! free. Pinch Hopper answers when he is destroyed or paid for Insect Queen's attack, never when he is Tributed otherwise.
use ygo_policies::agent::{Hostile, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};

const HOWLING: u32 = 93107608;
const KAMAKIRI: u32 = 84834865;
const HOPPER: u32 = 26185991;
const GOKIPON: u32 = 14472500;
const DANIPON: u32 = 48588176;
const DOZER: u32 = 76039636;
const AZTEKIPEDE: u32 = 75081613;
const CHAINSAW: u32 = 77252217;
const CROSS_SWORD: u32 = 74976215;
const ARSENAL_BUG: u32 = 42364374;
const POSEIDON: u32 = 75292259;
const QUEEN: u32 = 91512835;
const SABER_BEETLE: u32 = 49645921;
const GRASSCHOPPER: u32 = 95166228;
const TROOPER: u32 = 85087012;
const MERCHANT: u32 = 32362575;
const BEETLE: u32 = 49080532;
const SCRAP_WORM: u32 = 32761286;
const ASCATOR: u32 = 78275321;
const SPYDER: u32 = 80637190;
const GROUND_SPIDER: u32 = 17243896;
const MOTHER_SPIDER: u32 = 17021204;
const RELINQUISHED: u32 = 54248491;
const ARMORED_BEE: u32 = 86915847;
const LV3: u32 = 34088136;
const LV5: u32 = 34830502;
const LV7: u32 = 19877898;
const BLADEFLY: u32 = 28470714;
const SCARY_MOTH: u32 = 68087897;
const GARUDA: u32 = 12800777;

const SANCTUARY: u32 = 80402389;
const NEGLECT: u32 = 22991179;
const ANTS: u32 = 22493811;
const DOUBLE_SUMMON: u32 = 43422537;
const URGENT_TUNING: u32 = 94634433;
const STUMBLING: u32 = 34646691;
const LEVEL_LIMIT: u32 = 3136426;
const RISING_AIR: u32 = 45778932;
const TERRAFORMING: u32 = 73628505;
const LEVEL_UP: u32 = 25290459;
const LAIR_WIRE: u32 = 81128478;

const ARACHNID: u32 = 63465535;
const INTI: u32 = 39823987;
const NATURIA_BEAST: u32 = 33198837;
const BARKION: u32 = 2956282;
const LANDOISE: u32 = 43932460;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

type Play = Option<(i32, Vec<CardRef>)>;

fn can_battle(t: &Turn) -> bool {
    t.ctx.main1() && t.has(ChoiceKind::EnterBattle)
}

fn insect(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).race == races::INSECT
}

fn corpses(ctx: &Ctx) -> usize {
    ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).race == races::INSECT).count()
}

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code) || ctx.face_up_on_field(ctx.opp, code)
}

/// Whatever is Summoned lies down at once.
fn lies_down(ctx: &Ctx) -> bool {
    up(ctx, STUMBLING) || up(ctx, LEVEL_LIMIT)
}

/// ATK of the biggest Insect Pinch Hopper would bring from the hand.
fn hopped(ctx: &Ctx) -> Option<i32> {
    ctx.hand()
        .into_iter()
        .filter_map(|c| c.code)
        .map(|k| ctx.canonical(k))
        .filter(|k| insect(ctx, *k) && !matches!(*k, DOZER | AZTEKIPEDE | LV5 | LV7) && ctx.data(*k).attack >= 1900)
        .map(|k| ctx.data(k).attack)
        .max()
}

/// ATK a monster of ours has once it stands on the field.
fn body(ctx: &Ctx, code: u32) -> i32 {
    let data = ctx.data(code);
    let mut attack = data.attack.max(0);
    if data.attribute & attributes::WIND != 0 {
        attack += if up(ctx, RISING_AIR) { 500 } else { 0 };
        attack += 500 * ctx.count_in(ctx.me, Location::MonsterZone, BLADEFLY) as i32;
    }
    if code == ARSENAL_BUG && !ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).race == races::INSECT) {
        attack = 1000;
    }
    attack
}

fn beats_something(ctx: &Ctx, attack: i32) -> bool {
    let theirs = ctx.monsters(ctx.opp);
    theirs.is_empty() || theirs.iter().any(|c| !c.position.face_up || (ctx.battle_stat(c) < attack && !ctx.battle_proof(c)))
}

/// What one of our monsters is still good for: the least is the Tribute.
fn spent(t: &Turn, c: &CardView) -> i32 {
    let ctx = t.ctx;
    let data = ctx.view_data(c);
    let code = c.code.map_or(0, |k| ctx.canonical(k));
    let done = c.battles > 0 || (ctx.my_turn() && !can_battle(t));
    if data.is(types::TOKEN) {
        return 10;
    }
    match code {
        // Destroyed he brings a giant; Tributed he does not.
        HOPPER => if hopped(&ctx).is_some() { 1500 } else { 500 },
        MERCHANT => if c.position.face_up { 50 } else { 700 },
        GOKIPON | DANIPON | SCRAP_WORM => 400,
        HOWLING | KAMAKIRI => 600,
        BEETLE | ASCATOR => 700,
        GROUND_SPIDER => if c.position.attack { 400 } else { 1200 },
        LV3 | LV5 => 1900,
        _ => c.attack.max(data.attack) - if done { 400 } else { 0 },
    }
}

/// Does our field make a Synchro Monster with this Tuner once it stands there?
fn tunes(ctx: &Ctx, code: u32) -> bool {
    let extra = |k: u32| ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, k));
    let mut levels: Vec<(u32, bool)> = ctx
        .monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up && !ctx.view_data(c).is_tuner())
        .map(|c| (c.level, ctx.view_data(c).race == races::INSECT))
        .collect();
    if ctx.in_hand(AZTEKIPEDE) && corpses(ctx) > 0 {
        levels.push((4, true));
    }
    levels.into_iter().any(|(other, bug)| match code {
        BEETLE => other == 4 && bug && extra(ARACHNID),
        SCRAP_WORM => (other == 3 && extra(NATURIA_BEAST)) || (other == 4 && extra(BARKION)),
        ASCATOR => (other == 5 && extra(INTI)) || (other == 4 && extra(LANDOISE)) || (other == 3 && extra(BARKION)),
        _ => false,
    })
}

impl Pilot {
    fn plan(&self, t: &Turn, choice: &Choice) -> Option<Play> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let threat = ctx.opp_best_attack();
        if choice.kind == ChoiceKind::ChangePosition {
            let card = ctx.card(at)?;
            // Only in Defense does he turn what they Summon.
            if code == GROUND_SPIDER {
                return Some((card.position.face_up && card.position.attack).then(|| (30, Vec::new())));
            }
            return (code == MERCHANT && !card.position.face_up).then(|| Some((960, Vec::new())));
        }
        if choice.kind != ChoiceKind::Activate {
            return None;
        }
        match code {
            RISING_AIR if at.location == Location::Hand => Some((!ctx.face_up_on_field(ctx.me, RISING_AIR)).then(|| (1000, Vec::new()))),
            TERRAFORMING => Some((!ctx.face_up_on_field(ctx.me, RISING_AIR) && !ctx.in_hand(RISING_AIR)).then(|| (990, Vec::new()))),
            SANCTUARY if at.location == Location::Hand => Some((!ctx.face_up_on_field(ctx.me, SANCTUARY)).then(|| (950, Vec::new()))),
            STUMBLING if up(&ctx, STUMBLING) => Some(None),
            TROOPER => Some((ctx.deck_size(ctx.me) > 8 && (can_battle(t) || corpses(&ctx) < 3)).then(|| (970, Vec::new()))),
            NEGLECT if at.location == Location::Hand => Some((!ctx.face_up_on_field(ctx.me, NEGLECT)).then(|| (300, Vec::new()))),
            ARACHNID => {
                let worn = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, ARACHNID, true, false)).max_by_key(|c| ctx.threat(c));
                Some(worn.map(|c| (900, vec![c.at])))
            }
            ARMORED_BEE => {
                let best = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c) && c.position.attack).map(|c| c.attack).max().unwrap_or(0);
                let halved = ctx
                    .monsters(ctx.opp)
                    .into_iter()
                    .filter(|c| c.position.face_up && c.position.attack && ctx.reaches(c, ARMORED_BEE, true, false) && !ctx.battle_proof(c) && c.attack / 2 < best)
                    .max_by_key(|c| c.attack);
                Some(halved.filter(|_| can_battle(t)).map(|c| (600, vec![c.at])))
            }
            // Two bodies of Level 4 for one Tuner.
            ANTS => {
                let tuner = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner()) || (!ctx.obs.summon_used && [BEETLE, SCRAP_WORM].iter().any(|k| ctx.in_hand(*k)));
                let paid = ctx
                    .monsters(ctx.me)
                    .into_iter()
                    .filter(|c| ctx.view_data(c).race == races::INSECT && !ctx.view_data(c).is_tuner())
                    .map(|c| (spent(t, c), c.at))
                    .min_by_key(|(cost, _)| *cost);
                Some(paid.filter(|(cost, _)| tuner && *cost <= 700).map(|(_, paid)| (630, vec![paid])))
            }
            DOUBLE_SUMMON => {
                let next = ctx.hand().into_iter().filter_map(|c| c.code).map(|k| ctx.canonical(k)).any(|k| {
                    let data = ctx.data(k);
                    let normal = data.is_monster() && data.level <= 4 && !matches!(k, AZTEKIPEDE | GARUDA);
                    normal && if data.is_tuner() { tunes(&ctx, k) } else { body(&ctx, k) >= 1700 }
                });
                Some((ctx.obs.summon_used && next).then(|| (620, Vec::new())))
            }
            // With an empty hand one becomes two.
            BEETLE => Some(Some((690, Vec::new()))),
            LEVEL_UP => {
                let grown = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && (ctx.is(c, LV3) || ctx.is(c, LV5))).max_by_key(|c| c.level);
                Some(grown.filter(|c| can_battle(t) && (threat >= c.attack || ctx.monsters(ctx.opp).is_empty())).map(|c| (610, vec![c.at])))
            }
            RELINQUISHED => {
                let worth: i32 = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up && !c.position.attack).map(|c| ctx.threat(c)).sum();
                Some((worth >= 1500).then(|| (680, vec![at])))
            }
            _ => None,
        }
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            ARACHNID => 3700,
            NATURIA_BEAST => 2900,
            BARKION => 3000,
            HOWLING => 1600,
            HOPPER => if hopped(ctx).is_some() { 2000 } else { 1300 },
            DOZER => 2900,
            AZTEKIPEDE => 1950,
            BEETLE => 1500,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let ours = ctx.my_turn() && matches!(ctx.phase(), Some(Phase::Main1 | Phase::Main2)) && ctx.obs.chain.is_empty();
        ours && matches!(self.plan(t, choice), Some(None))
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let mut best: Option<(i32, usize, Vec<CardRef>)> = None;
        for (i, choice) in t.choices() {
            let Some(Some((order, targets))) = self.plan(t, choice) else { continue };
            if t.fresh(i) && best.as_ref().map_or(true, |b| order > b.0) {
                best = Some((order, i, targets));
            }
        }
        let (_, i, targets) = best?;
        t.pick_targeting(i, targets)
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        if !insect(&ctx, code) && code != TROOPER {
            return None;
        }
        let summon = choice.kind == ChoiceKind::NormalSummon;
        let theirs = ctx.monsters(ctx.opp);
        let threat = ctx.opp_best_attack();
        let stands = body(&ctx, code);
        let attacks = can_battle(t) && !lies_down(&ctx);
        // One of theirs in Attack Position to run into.
        let bigger = attacks && theirs.iter().any(|c| c.position.face_up && c.position.attack && c.attack >= stands && c.attack - stands <= 1300);
        let hungry = corpses(&ctx) < 2 && (ctx.in_hand(DOZER) || ctx.in_hand(AZTEKIPEDE) || ctx.count_in(ctx.me, Location::SpellTrapZone, LAIR_WIRE) > 0);
        let sanctuary = ctx.face_up_on_field(ctx.me, SANCTUARY);
        // Somebody in the hand has a battle to win: nothing is Set in his place.
        let strikes = attacks
            && ctx.hand().into_iter().filter_map(|c| c.code).map(|k| ctx.canonical(k)).any(|k| {
                let stands = if k == TROOPER { 1900 } else { body(&ctx, k) };
                ctx.data(k).is_monster() && ctx.data(k).level <= 4 && !matches!(k, AZTEKIPEDE | GARUDA) && stands >= 1000 && beats_something(&ctx, stands)
            });
        Some(match (summon, code) {
            (true, HOWLING | KAMAKIRI) if bigger => Some(1950.0 + if hungry { 500.0 } else { 0.0 } + if sanctuary { 150.0 } else { 0.0 }),
            (true, HOWLING | KAMAKIRI) if theirs.is_empty() || threat <= stands => Some(stands as f64),
            (false, HOWLING | KAMAKIRI) => Some(if strikes { 400.0 } else { 1250.0 }),
            (true, HOPPER) if bigger && hopped(&ctx).is_some() => Some(2500.0),
            (true, HOPPER) => None,
            (false, HOPPER) => Some(if hopped(&ctx).is_some() { 1700.0 } else if strikes { 400.0 } else { 900.0 }),
            (true, BEETLE | SCRAP_WORM | ASCATOR) if tunes(&ctx, code) => Some(2700.0),
            (true, BEETLE) if ctx.hand_size(ctx.me) == 1 && ctx.free_monster_zones(ctx.me) >= 2 => Some(2000.0),
            (true, SCRAP_WORM) if attacks && ctx.opp_lp() <= 500 => Some(5000.0),
            (true, GROUND_SPIDER) => lies_down(&ctx).then_some(1800.0),
            (false, GROUND_SPIDER) => Some(if lies_down(&ctx) { 1200.0 } else { 1550.0 }),
            (true, GOKIPON | DANIPON | MERCHANT | RELINQUISHED) => None,
            (false, MERCHANT) => Some(1750.0),
            (false, GOKIPON | DANIPON) => Some(if strikes { 450.0 } else { 1300.0 }),
            // Three cards to the Graveyard and 1900 to attack with.
            (true, TROOPER) if attacks && beats_something(&ctx, 1900) => Some(if corpses(&ctx) < 2 { 2300.0 } else { 1900.0 }),
            (true, TROOPER) if !can_battle(t) && theirs.is_empty() => Some(1400.0),
            (false, RELINQUISHED) => Some(400.0),
            (true, ARMORED_BEE) if can_battle(t) && theirs.iter().any(|c| c.position.face_up && c.position.attack && c.attack / 2 < stands) => Some(2300.0),
            (true, ARSENAL_BUG) if stands < 2000 && !theirs.is_empty() => None,
            (true, LV3) => Some(if threat <= stands { 1850.0 } else { 700.0 }),
            (true, BLADEFLY) => (attacks && ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c) && ctx.view_data(c).attribute & attributes::WIND != 0).count() >= 2).then_some(1500.0),
            (true, QUEEN | POSEIDON | SABER_BEETLE | GRASSCHOPPER | LV5 | LV7 | SCARY_MOTH | MOTHER_SPIDER) => {
                let count = if ctx.data(code).level >= 7 { 2 } else { 1 };
                let mut costs: Vec<i32> = ctx.monsters(ctx.me).iter().map(|c| spent(t, c)).collect();
                costs.sort_unstable();
                let cost: i32 = costs.iter().take(count).sum();
                (costs.len() >= count && cost + 1100 <= stands).then_some(1800.0 + stands as f64 - cost as f64)
            }
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(choice.code()?) {
            DOZER | MOTHER_SPIDER | GARUDA => Some(true),
            // Two are kept for the Dozer that waits.
            AZTEKIPEDE => Some(!(ctx.in_hand(DOZER) && corpses(&ctx) == 2)),
            _ => None,
        }
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let code = ctx.canonical(attacker.code?);
        let damage = target.attack - attacker.attack;
        if attacker.at.controller != ctx.me || !target.position.face_up || !target.position.attack || damage < 0 || damage * 4 > ctx.my_lp() {
            return None;
        }
        match code {
            // Each crash is the next one on the field and an Insect in the Graveyard.
            HOWLING | KAMAKIRI if damage <= 1300 => {
                let hungry = corpses(ctx) < 2 && (ctx.in_hand(DOZER) || ctx.in_hand(AZTEKIPEDE));
                (hungry || ctx.face_up_on_field(ctx.me, SANCTUARY)).then_some(Outcome::Trade)
            }
            HOPPER if hopped(ctx).is_some() => Some(Outcome::Win { trick: true }),
            GOKIPON | DANIPON if damage <= 800 => Some(Outcome::Trade),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        Some(match code {
            HOPPER => {
                let worth = ctx.hand().iter().any(|c| ctx.view_data(c).race == races::INSECT && ctx.view_data(c).attack >= 1500);
                if worth { Response::new(125.0) } else { Response::no() }
            }
            HOWLING | KAMAKIRI | GOKIPON | DANIPON | SANCTUARY | SPYDER | MERCHANT | GROUND_SPIDER | LV3 | LV5 => Response::new(125.0),
            ASCATOR => Response::new(120.0),
            NATURIA_BEAST | BARKION | LANDOISE => if matches!(t.hostile_top(), Hostile::No) { Response::no() } else { Response::new(115.0) },
            URGENT_TUNING => if ctx.obs.chain.is_empty() { Response::new(94.0) } else { Response::no() },
            NEGLECT => {
                let (attacker, target) = ctx.incoming_attack()?;
                let kept = ctx.in_hand(DOZER) && corpses(&ctx) <= 2;
                let useful = |c: &CardView| c.code.map_or(false, |k| matches!(ctx.canonical(k), HOWLING | HOPPER | KAMAKIRI | GOKIPON));
                let loses = target.map_or(false, |c| attacker.attack >= ctx.battle_stat(c) && !useful(c));
                let hurts = ctx.attack_hurts(attacker, target) || loses;
                if hurts && (!kept || attacker.attack >= ctx.my_lp()) { Response::new(96.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let source = t.memory.last_activated.map(|k| ctx.canonical(k));
        let ours = ctx.my_turn();
        match t.decision.hint {
            Hint::Tribute | Hint::Release if m.at.location == Location::MonsterZone => {
                // Paid for the attack of Insect Queen he brings the next one.
                let attack = ours && !matches!(ctx.phase(), Some(Phase::Main1 | Phase::Main2));
                Some(5000.0 - if attack && code == HOPPER { 0.0 } else { spent(t, ctx.card(m.at)?) as f64 })
            }
            Hint::Banish if m.at.location == Location::Graveyard => Some(match code {
                DOZER | AZTEKIPEDE => 4000.0,
                HOWLING => 3500.0,
                GOKIPON | DANIPON | GROUND_SPIDER => 3400.0,
                HOPPER | KAMAKIRI => 3300.0,
                _ => 2500.0 - ctx.data(code).attack as f64 / 10.0,
            }),
            Hint::SpecialSummon if m.at.location == Location::Hand => Some(ctx.data(code).attack as f64),
            Hint::SpecialSummon if m.at.location == Location::Deck && matches!(source, Some(HOWLING | KAMAKIRI)) => {
                // Somebody will still run into it, theirs or ours.
                let coming = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.position.attack && (ours || (c.battles == 0 && ctx.obs.battle_attacker != Some(c.at))));
                Some(match code {
                    HOPPER if hopped(&ctx).is_some() && coming => 5000.0,
                    BEETLE if ours && tunes(&ctx, BEETLE) => 4600.0,
                    HOWLING if coming && corpses(&ctx) < 3 => 4000.0,
                    KAMAKIRI if coming && !ours => 3900.0,
                    LV3 => 3700.0,
                    SPYDER => 3000.0,
                    _ => 1000.0 + ctx.data(code).attack as f64,
                })
            }
            Hint::AddToHand if m.at.location == Location::Deck && source == Some(SANCTUARY) => Some(match code {
                DOZER => 5000.0,
                CHAINSAW => 3000.0,
                AZTEKIPEDE => 2950.0,
                CROSS_SWORD => 2900.0,
                ARSENAL_BUG => 2800.0,
                LV3 => 2600.0,
                HOWLING => 2500.0,
                _ => ctx.data(code).attack as f64,
            }),
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        match code {
            GROUND_SPIDER => Some(Position::FACE_UP_DEFENSE),
            HOWLING | KAMAKIRI | HOPPER if t.ctx.my_turn() && can_battle(t) => Some(Position::FACE_UP_ATTACK),
            _ if t.ctx.data(code).is(types::TOKEN) => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        // She takes one of theirs at once.
        let ctx = t.ctx;
        (ctx.canonical(choice.code()?) == ARACHNID && !ctx.monsters(ctx.opp).is_empty()).then_some(Some(4000.0))
    }
}
