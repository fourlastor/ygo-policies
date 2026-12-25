//! The `umi` theme: WATER monsters under A Legendary Ocean.
//!
//! What the deck wants: the Ocean first, for under it a Level 5 monster needs no Tribute, a Level 7 one needs one, every
//! WATER monster hits 200 harder and lies below Gravity Bind. Then, by what the hand holds: Levia-Dragon - Daedalus or
//! Codarus send the Ocean away and their cards with it; Coelacanth fills the field with Fish, each of them a destroyed
//! card for Golden Flying Fish or Fish Depth Charge; the raiders attack past whatever stands there.
//!
//! How the pilot goes about it: the field Spell before the Summon, found with Terraforming before Warrior of Atlantis is
//! discarded for it; a second Ocean kept as ammunition where a dragon wants it, and paid as a cost where none does; the
//! flood only when it takes clearly more than it costs; Tributes are the tokens, the negated Fish and those that fought.
use ygo_policies::agent::{Hostile, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;

const OCEAN: u32 = 295517;
const UMI: u32 = 22702055;
const TEMPLE: u32 = 43889633;
const TERRAFORMING: u32 = 73628505;
const WARRIOR: u32 = 43797906;
const CODARUS: u32 = 65496056;
const DAEDALUS: u32 = 37721209;
const NEO_DAEDALUS: u32 = 10485110;
const AQUABIZARRE: u32 = 67964209;
const ABYSS_SOLDIER: u32 = 18318842;
const GRIZZLY: u32 = 57839750;
const STAR_BOY: u32 = 8201910;
const GILLMAN: u32 = 42463414;
const YOMI_SHIP: u32 = 51534754;
const CYBER_SHARK: u32 = 32393580;
const MOBIUS: u32 = 4929256;
const SUIJIN: u32 = 98434877;
const SUBMARINEROID: u32 = 99861526;
const BUGROTH: u32 = 64342551;
const MERMAID_KNIGHT: u32 = 24435369;
const ORCA: u32 = 63120904;
const TORPEDO: u32 = 90337190;
const SHELLFISH: u32 = 95614612;
const COELACANTH: u32 = 88307361;
const GOLDEN: u32 = 76203291;
const DEPTH_CHARGE: u32 = 58873391;
const KEEPER: u32 = 45045866;
const CRANIUM: u32 = 18828179;
const OYSTER: u32 = 83239739;
const METABO: u32 = 37792478;
const RAINBOW_FISH: u32 = 23771716;
const DOUBLE_SUMMON: u32 = 43422537;
const SALVAGE: u32 = 96947648;
const TORNADO_WALL: u32 = 18605135;
const AEGIS: u32 = 7935043;
const STARDUST: u32 = 44508094;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

type Play = Option<(i32, Vec<CardRef>)>;

fn is_umi(ctx: &Ctx, c: &CardView) -> bool {
    c.position.face_up && c.at.location == Location::SpellTrapZone && c.code.map_or(false, |k| matches!(ctx.canonical(k), OCEAN | UMI | TEMPLE))
}

/// Our own face-up Umi: what the dragons send away.
fn own_umi<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.spell_traps(ctx.me).into_iter().filter(|c| is_umi(ctx, c)).collect()
}

fn umi_up(ctx: &Ctx) -> bool {
    !own_umi(ctx).is_empty() || ctx.spell_traps(ctx.opp).iter().any(|c| is_umi(ctx, c))
}

fn ocean_up(ctx: &Ctx) -> bool {
    [ctx.me, ctx.opp].iter().any(|p| ctx.face_up_on_field(*p, OCEAN))
}

/// Another Umi comes when this one is gone.
fn spare(ctx: &Ctx) -> bool {
    ctx.in_hand(OCEAN) || own_umi(ctx).len() > 1 || ctx.count_in(ctx.me, Location::SpellTrapZone, TEMPLE) > own_umi(ctx).iter().filter(|c| ctx.is(c, TEMPLE)).count()
}

fn water(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).attribute & attributes::WATER != 0
}

fn can_battle(t: &Turn) -> bool {
    t.ctx.main1() && t.has(ChoiceKind::EnterBattle)
}

/// ATK a monster of the hand has once it is out.
fn body(ctx: &Ctx, code: u32) -> i32 {
    let data = ctx.data(code);
    let sea = data.race & (races::FISH | races::SEA_SERPENT | races::AQUA) != 0;
    let mut attack = data.attack.max(0);
    if water(ctx, code) {
        attack += if ocean_up(ctx) { 200 } else { 0 };
        attack += 500 * ctx.count_in(ctx.me, Location::MonsterZone, STAR_BOY) as i32;
    }
    if sea {
        attack += 400 * ctx.count_in(ctx.me, Location::MonsterZone, GILLMAN) as i32;
    }
    attack
}

/// Tributes this monster of our hand takes as things stand.
fn needs(ctx: &Ctx, code: u32) -> u32 {
    if code == CYBER_SHARK && ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.code.map_or(false, |k| water(ctx, k))) {
        return 0;
    }
    let level = ctx.data(code).level.saturating_sub((ocean_up(ctx) && water(ctx, code)) as u32);
    match level {
        0..=4 => 0,
        5 | 6 => 1,
        _ => 2,
    }
}

fn beats_something(ctx: &Ctx, attack: i32) -> bool {
    let theirs = ctx.monsters(ctx.opp);
    theirs.is_empty() || theirs.iter().any(|c| !c.position.face_up || (ctx.battle_stat(c) < attack && !ctx.battle_proof(c)))
}

/// What one of our monsters on the field is still good for.
fn spent(t: &Turn, c: &CardView) -> i32 {
    let ctx = t.ctx;
    let data = ctx.view_data(c);
    let code = c.code.map_or(0, |k| ctx.canonical(k));
    let fought = c.battles > 0 || (ctx.my_turn() && !can_battle(t));
    if data.is(types::TOKEN) {
        return 10;
    }
    match code {
        // He leaves a token when he goes.
        OYSTER => if c.negated { 5 } else { 100 },
        _ if c.negated && data.level <= 4 => 60,
        STAR_BOY => 500,
        YOMI_SHIP => 550,
        GILLMAN => 650,
        TORPEDO | SHELLFISH => if ctx.face_up_on_field(ctx.me, ORCA) { 1200 } else { 450 },
        GRIZZLY => 850,
        KEEPER => if ctx.in_hand(CRANIUM) { 1400 } else { 750 },
        CODARUS => if umi_up(&ctx) && !fought { 1300 } else { 800 },
        SUBMARINEROID => 1300,
        DAEDALUS => 2900,
        COELACANTH => 3600,
        _ => c.attack.max(data.attack) - if fought { 500 } else { 0 },
    }
}

fn cheapest(t: &Turn, but: Option<CardRef>, fits: impl Fn(&CardView) -> bool) -> Option<(i32, CardRef)> {
    let ctx = t.ctx;
    ctx.monsters(ctx.me).into_iter().filter(|c| Some(c.at) != but && fits(c)).map(|c| (spent(t, c), c.at)).min_by_key(|(cost, _)| *cost)
}

fn fish(ctx: &Ctx, c: &CardView) -> bool {
    ctx.view_data(c).race == races::FISH || (ctx.view_data(c).is(types::TOKEN) && c.code == Some(83239740))
}

/// What a card of the hand costs us when it is discarded.
fn hand_cost(ctx: &Ctx, code: u32) -> Option<i32> {
    let twin = ctx.count_in(ctx.me, Location::Hand, code) > 1;
    let near = |k: u32| ctx.in_hand(k) || ctx.face_up_on_field(ctx.me, k);
    let ammunition = near(DAEDALUS) || near(CODARUS);
    let cost = match code {
        OCEAN if twin => 80,
        OCEAN if ocean_up(ctx) => if ammunition { 1500 } else { 150 },
        OCEAN => 3000,
        TERRAFORMING if ocean_up(ctx) || ctx.in_hand(OCEAN) => if ammunition { 900 } else { 120 },
        TERRAFORMING => 2500,
        NEO_DAEDALUS => if near(DAEDALUS) { 1700 } else { 200 },
        DAEDALUS | COELACANTH => if twin { 400 } else { 2800 },
        CRANIUM => if near(KEEPER) { 2000 } else { 600 },
        TORPEDO | SHELLFISH => if near(ORCA) { 1300 } else { 500 },
        CODARUS => 1100,
        GRIZZLY => 900,
        YOMI_SHIP | STAR_BOY => 600,
        KEEPER => 900,
        OYSTER => 1000,
        SUIJIN => 1100,
        MOBIUS => 1200,
        SUBMARINEROID => 1300,
        _ if ctx.data(code).is_monster() && needs(ctx, code) > 0 => 1000,
        _ => return None,
    };
    let back = ctx.in_hand(SALVAGE) && water(ctx, code) && ctx.data(code).is_monster() && ctx.data(code).attack <= 1500;
    Some(if back { cost / 3 } else { cost })
}

/// The flood of Daedalus: what it takes of theirs less what it takes of ours, and their cards less ours.
fn flood(t: &Turn, dragon: Option<CardRef>, paid: Option<CardRef>) -> (i32, i32) {
    let ctx = t.ctx;
    let theirs: Vec<i32> = ctx
        .monsters(ctx.opp)
        .into_iter()
        .map(|c| if c.position.face_up { ctx.sweep_worth(c) } else { 1200 })
        .chain(ctx.spell_traps(ctx.opp).iter().map(|_| 1000))
        .collect();
    let ours: Vec<i32> = ctx
        .monsters(ctx.me)
        .into_iter()
        .filter(|c| Some(c.at) != dragon && Some(c.at) != paid)
        .map(|c| spent(t, c))
        .chain(ctx.spell_traps(ctx.me).iter().filter(|c| !is_umi(&ctx, c)).map(|_| 900))
        .collect();
    (theirs.iter().sum::<i32>() - ours.iter().sum::<i32>(), theirs.len() as i32 - ours.len() as i32)
}

fn floods(t: &Turn, dragon: Option<CardRef>, paid: Option<CardRef>) -> bool {
    let ctx = t.ctx;
    let shielded = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.is(c, STARDUST) && !c.negated);
    if own_umi(&ctx).is_empty() || shielded {
        return false;
    }
    let (worth, cards) = flood(t, dragon, paid);
    let ends = can_battle(t) && ctx.opp_lp() <= 2600 && !ctx.monsters(ctx.opp).is_empty();
    // The Ocean is a card too, unless another waits.
    ends || (worth >= 1600 && cards >= 1 + !spare(&ctx) as i32) || worth >= 4000
}

/// The two cards Codarus sends away, when they are worth an Umi.
fn drowned<'a>(ctx: &Ctx<'a>) -> Option<Vec<&'a CardView>> {
    let mut theirs: Vec<&CardView> = ctx
        .monsters(ctx.opp)
        .into_iter()
        .chain(ctx.spell_traps(ctx.opp))
        .filter(|c| ctx.reaches(c, CODARUS, true, false))
        .collect();
    theirs.sort_by_key(|c| -ctx.threat(c));
    theirs.truncate(2);
    let worth: i32 = theirs.iter().map(|c| ctx.threat(c)).sum();
    (!theirs.is_empty() && worth >= if spare(ctx) { 1800 } else { 2900 }).then_some(theirs)
}

/// Their card an effect that destroys should take.
fn prey<'a>(ctx: &Ctx<'a>, by: u32, fits: impl Fn(&CardView) -> bool) -> Option<&'a CardView> {
    let best = ctx.my_best_attack();
    ctx.monsters(ctx.opp)
        .into_iter()
        .chain(ctx.spell_traps(ctx.opp))
        .filter(|c| fits(c) && ctx.reaches(c, by, true, true))
        .max_by_key(|c| {
            let beaten = c.at.location == Location::MonsterZone && c.position.face_up && ctx.battle_stat(c) < best;
            ctx.threat(c) - if beaten { 900 } else { 0 }
        })
}

impl Pilot {
    /// Is the Tribute Summon of this monster worth its Tribute, and how much?
    fn rises(&self, t: &Turn, code: u32) -> Option<f64> {
        let ctx = t.ctx;
        let (cost, paid) = cheapest(t, None, |_| true)?;
        let score = match code {
            DAEDALUS if floods(t, None, Some(paid)) && cost <= 2300 => 6000,
            DAEDALUS | SUIJIN if cost <= 1000 => 2700,
            MOBIUS if !ctx.spell_traps(ctx.opp).is_empty() && cost <= 1500 => 3400 + 300 * ctx.spell_traps(ctx.opp).len().min(2) as i32,
            // He is worth any other body: the field he fills guards him and pays for what destroys theirs.
            COELACANTH if ctx.hand().len() >= 2 && cost <= 2500 => 5400,
            COELACANTH if cost <= 1900 => 3000,
            DAEDALUS | SUIJIN | COELACANTH | MOBIUS => return None,
            _ if cost <= 700 && (beats_something(&ctx, body(&ctx, code)) || ctx.monsters(ctx.opp).is_empty()) => 2000,
            _ => return None,
        };
        Some(score as f64 - cost as f64 / 5.0)
    }

    /// Cards in both hands and on the field: does Neo-Daedalus leave us better off?
    fn empties(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let theirs = ctx.hand_size(ctx.opp) as i32 + ctx.monsters(ctx.opp).len() as i32 + ctx.spell_traps(ctx.opp).len() as i32;
        let neo = ctx.face_up_on_field(ctx.me, NEO_DAEDALUS);
        let ours = ctx.hand_size(ctx.me) as i32 + ctx.monsters(ctx.me).len() as i32 + ctx.spell_traps(ctx.me).len() as i32 - if neo { 2 } else { 3 };
        !own_umi(&ctx).is_empty() && (theirs >= ours + 2 || (theirs > ours && ctx.opp_best_attack() > 2900))
    }

    fn plan(&self, t: &Turn, choice: &Choice) -> Option<Play> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let card = ctx.card(at);
        let plain = |order: i32| Some(Some((order, Vec::new())));
        let aimed = |order: i32, targets: Vec<CardRef>| Some(Some((order, targets)));
        if choice.kind == ChoiceKind::ChangePosition {
            // They attack past everything: turn them up for it, they lie down again.
            let turned = card.map_or(false, |c| !c.position.attack);
            let past = code == SUBMARINEROID || (code == BUGROTH && umi_up(&ctx));
            return (past && turned && can_battle(t)).then_some(Some((600, Vec::new())));
        }
        if choice.kind == ChoiceKind::SetSpellTrap && code == OCEAN {
            return Some(None);
        }
        if choice.kind != ChoiceKind::Activate {
            return None;
        }
        let ammunition = [DAEDALUS, CODARUS].iter().any(|k| ctx.in_hand(*k) || ctx.face_up_on_field(ctx.me, *k));
        match code {
            OCEAN if at.location == Location::Hand => Some((!ctx.face_up_on_field(ctx.me, OCEAN)).then(|| (1000, Vec::new()))),
            TERRAFORMING => {
                let wanted = !ctx.in_hand(OCEAN) && (!ctx.face_up_on_field(ctx.me, OCEAN) || ammunition);
                Some(wanted.then(|| (990, Vec::new())))
            }
            WARRIOR => {
                let found = ctx.in_hand(OCEAN) || ctx.in_hand(TERRAFORMING) || ctx.face_up_on_field(ctx.me, OCEAN);
                // The only monster of the hand attacks for 1900.
                let alone = !ctx.hand().iter().any(|c| c.at != at && ctx.view_data(c).is_monster()) && ctx.monsters(ctx.me).is_empty();
                Some((!found && !alone).then(|| (980, Vec::new())))
            }
            TEMPLE if card.map_or(false, |c| !c.position.face_up) => {
                let wanted = own_umi(&ctx).is_empty() && (ammunition || ctx.monsters(ctx.me).iter().any(|c| matches!(c.code, Some(BUGROTH | MERMAID_KNIGHT))));
                Some(wanted.then(|| (985, Vec::new())))
            }
            TEMPLE | UMI => Some(None),
            NEO_DAEDALUS => Some(self.empties(t).then(|| (900, Vec::new()))),
            DAEDALUS => Some(floods(t, Some(at), None).then(|| (890, Vec::new()))),
            CODARUS => match drowned(&ctx) {
                Some(targets) if !own_umi(&ctx).is_empty() => aimed(880, targets.iter().map(|c| c.at).collect()),
                _ => Some(None),
            },
            COELACANTH => Some((ctx.free_monster_zones(ctx.me) >= 2).then(|| (870, Vec::new()))),
            GOLDEN => {
                let paid = cheapest(t, Some(at), |c| fish(&ctx, c));
                let target = prey(&ctx, GOLDEN, |_| true);
                let guard = ctx.face_up_on_field(ctx.me, COELACANTH) && ctx.monsters(ctx.me).iter().filter(|c| fish(&ctx, c)).count() <= 3;
                match (paid, target) {
                    (Some((cost, paid)), Some(target)) if cost <= 800 && ctx.threat(target) >= cost + if guard { 1300 } else { 500 } => aimed(860, vec![paid, target.at]),
                    _ => Some(None),
                }
            }
            ORCA => {
                let bait = |k: u32| ctx.monsters(ctx.me).into_iter().find(|c| ctx.is(c, k)).map(|c| c.at);
                let monster = prey(&ctx, ORCA, |c| c.at.location == Location::MonsterZone);
                let trap = prey(&ctx, ORCA, |c| c.at.location == Location::SpellTrapZone);
                match (bait(TORPEDO), monster, bait(SHELLFISH), trap) {
                    (Some(bait), Some(target), _, _) => aimed(850, vec![bait, target.at]),
                    (_, _, Some(bait), Some(target)) => aimed(849, vec![bait, target.at]),
                    _ => Some(None),
                }
            }
            AQUABIZARRE => {
                let paid = cheapest(t, Some(at), |c| c.code.map_or(false, |k| water(&ctx, k)));
                Some(paid.filter(|(cost, _)| *cost <= 100 && !umi_up(&ctx) && !ctx.in_hand(OCEAN)).map(|(_, paid)| (300, vec![paid])))
            }
            DOUBLE_SUMMON => {
                let next = ctx.hand().into_iter().filter_map(|c| c.code).any(|k| {
                    ctx.data(k).is_monster() && if needs(&ctx, k) == 0 { body(&ctx, k) >= 1700 } else { needs(&ctx, k) == 1 && self.rises(t, ctx.canonical(k)).is_some() }
                });
                Some((ctx.obs.summon_used && next).then(|| (840, Vec::new())))
            }
            SALVAGE => plain(700),
            // From the field it would only turn our own Tributes into draws.
            DEPTH_CHARGE => self.charge(t).map_or(Some(None), |(paid, target)| aimed(500, vec![paid, target])),
            CRANIUM => match prey(&ctx, CRANIUM, |c| !c.position.face_up) {
                Some(c) if ctx.hand().iter().any(|h| h.code.map_or(false, |k| water(&ctx, k) && hand_cost(&ctx, ctx.canonical(k)).map_or(false, |v| v <= 700))) => aimed(400, vec![c.at]),
                _ => Some(None),
            },
            _ => None,
        }
    }

    /// Fish Depth Charge: a Fish that is worth little for a card of theirs, and a draw.
    fn charge(&self, t: &Turn) -> Option<(CardRef, CardRef)> {
        let ctx = t.ctx;
        let target = prey(&ctx, DEPTH_CHARGE, |_| true)?;
        let (cost, paid) = cheapest(t, None, |c| fish(&ctx, c))?;
        (cost <= 800 && ctx.threat(target) >= 1000.max(cost + 300)).then_some((paid, target.at))
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            OCEAN => if ocean_up(ctx) { 900 } else { 2600 },
            TERRAFORMING => if ocean_up(ctx) || ctx.in_hand(OCEAN) { 700 } else { 2300 },
            WARRIOR => 2100,
            COELACANTH => 3400,
            DAEDALUS => 2900,
            GOLDEN => 2100,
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
        let summon = choice.kind == ChoiceKind::NormalSummon;
        if !water(&ctx, code) && code != GOLDEN {
            return None;
        }
        let stands = body(&ctx, code);
        let fits = stands >= ctx.opp_best_attack() || beats_something(&ctx, stands);
        let attacks = can_battle(t);
        if needs(&ctx, code) > 0 {
            return Some(if summon && needs(&ctx, code) == 1 { self.rises(t, code) } else { None });
        }
        let theirs = ctx.monsters(ctx.opp);
        let friends = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c) && c.code.map_or(false, |k| water(&ctx, k))).count();
        Some(match (summon, code) {
            (true, CODARUS) if drowned(&ctx).is_some() && !own_umi(&ctx).is_empty() => Some(4200.0),
            (true, TORPEDO) if ctx.face_up_on_field(ctx.me, ORCA) && !theirs.is_empty() => Some(4000.0),
            (true, SHELLFISH) if ctx.face_up_on_field(ctx.me, ORCA) && !ctx.spell_traps(ctx.opp).is_empty() => Some(3900.0),
            (true, KEEPER) if ctx.in_hand(CRANIUM) => Some(3000.0),
            (true, GOLDEN) => fits.then_some(1700.0 + if ctx.in_hand(COELACANTH) || ctx.monsters(ctx.me).iter().any(|c| fish(&ctx, c) && spent(t, c) <= 500) { 900.0 } else { 0.0 }),
            (true, BUGROTH) if umi_up(&ctx) => Some(1200.0 + stands as f64),
            (true, SUBMARINEROID) if attacks => Some(2150.0),
            (false, SUBMARINEROID) => Some(1500.0),
            (true, STAR_BOY | GILLMAN) if attacks && friends >= 1 => Some(1100.0 + 700.0 * friends as f64),
            (true, STAR_BOY | GILLMAN | TORPEDO | SHELLFISH | YOMI_SHIP | SUBMARINEROID) => None,
            (true, CODARUS | GRIZZLY) => (theirs.is_empty() || ctx.opp_best_attack() <= stands).then_some(stands as f64 - 500.0),
            (false, STAR_BOY | GILLMAN | BUGROTH | MERMAID_KNIGHT) => ctx.monsters(ctx.me).is_empty().then_some(300.0),
            (true, _) if fits => Some(stands as f64 + if code == ABYSS_SOLDIER { 150.0 } else { 0.0 }),
            (true, _) => None,
            (false, _) if fits && ctx.data(code).attack >= 1500 => None,
            (false, _) => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        match t.ctx.canonical(choice.code()?) {
            NEO_DAEDALUS => Some(self.empties(t)),
            CRANIUM => Some(true),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let up = t.view(choice).map_or(false, |c| c.position.face_up);
        let small = |c: &CardView| c.position.face_up && c.level <= 4 && ctx.view_data(c).race & (races::FISH | races::SEA_SERPENT | races::AQUA) != 0;
        // Our monster that is about to be lost, in battle or to their card.
        let lost = || -> Option<CardRef> {
            if let Hostile::Link(link) = t.hostile_top() {
                return ctx.monsters(ctx.me).into_iter().find(|c| staples::doomed(&ctx, link, c.at)).map(|c| c.at);
            }
            let (attacker, target) = ctx.incoming_attack()?;
            target.filter(|c| c.known() && attacker.attack >= ctx.battle_stat(c) && (attacker.attack > ctx.battle_stat(c) || c.position.attack)).map(|c| c.at)
        };
        Some(match code {
            TORNADO_WALL if !up => {
                let hurts = ctx.incoming_attack().map_or(false, |(a, target)| ctx.attack_hurts(a, target));
                if hurts && umi_up(&ctx) { Response::new(95.0) } else { Response::no() }
            }
            TEMPLE | UMI if !up => {
                if !ctx.my_turn() && ctx.phase() == Some(Phase::End) && own_umi(&ctx).is_empty() { Response::new(50.0) } else { Response::no() }
            }
            TEMPLE | UMI => match lost().and_then(|at| ctx.card(at)).filter(|c| small(c) && ctx.view_data(c).attack >= 1000) {
                Some(c) => Response::targeting(85.0, vec![c.at]),
                None => Response::no(),
            },
            COELACANTH => if !matches!(t.hostile_top(), Hostile::No) { Response::new(105.0) } else { Response::no() },
            DEPTH_CHARGE => {
                if let (Some(at), Some(target)) = (lost(), prey(&ctx, DEPTH_CHARGE, |_| true)) {
                    if ctx.card(at).map_or(false, |c| fish(&ctx, c)) {
                        return Some(Response::targeting(108.0, vec![at, target.at]));
                    }
                }
                match self.charge(t) {
                    Some((paid, target)) if ctx.obs.chain.is_empty() => Response::targeting(75.0, vec![paid, target]),
                    _ => Response::no(),
                }
            }
            AEGIS => {
                let saved = lost().and_then(|at| ctx.card(at)).map_or(false, |c| c.level <= 3 && c.code.map_or(false, |k| water(&ctx, k)) && c.attack >= 1000);
                if saved { Response::new(95.0) } else { Response::no() }
            }
            GRIZZLY | KEEPER | OYSTER | METABO | MOBIUS => Response::new(125.0),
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
        match t.decision.hint {
            Hint::Tribute | Hint::Release if m.at.location == Location::MonsterZone => Some(5000.0 - spent(t, ctx.card(m.at)?) as f64),
            // The Umi that is sent: the one another replaces.
            Hint::ToGraveyard if m.at.location == Location::SpellTrapZone => {
                Some(if code == OCEAN && !ctx.in_hand(OCEAN) { 1000.0 } else { 2000.0 })
            }
            Hint::Discard | Hint::ToDeck if m.at.location == Location::Hand => hand_cost(&ctx, code).map(|cost| 3000.0 - cost as f64).or_else(|| {
                let data = ctx.data(code);
                Some(if data.is_monster() { 3000.0 - body(&ctx, code) as f64 } else { 1200.0 })
            }),
            Hint::SpecialSummon if source == Some(COELACANTH) => Some(match code {
                OYSTER => 6000.0,
                KEEPER if ctx.in_hand(CRANIUM) => 6500.0,
                KEEPER => 4000.0,
                RAINBOW_FISH => 3500.0,
                METABO => 3400.0,
                GOLDEN => 500.0,
                _ => 3000.0,
            }),
            Hint::SpecialSummon if m.at.location == Location::Deck => {
                // Mother Grizzly's: in our own turn an attacker, in theirs one that holds or takes the attacker with it.
                let ours = ctx.my_turn();
                Some(match code {
                    BUGROTH if umi_up(&ctx) => 5000.0,
                    SUBMARINEROID => if ours { 4500.0 } else { 3000.0 },
                    CODARUS if drowned(&ctx).is_some() && !own_umi(&ctx).is_empty() => 4800.0,
                    MERMAID_KNIGHT if umi_up(&ctx) && ours => 4400.0,
                    YOMI_SHIP if !ours => 4000.0,
                    GRIZZLY => if ours { 2000.0 } else { 3800.0 },
                    STAR_BOY => if ours && ctx.monsters(ctx.me).iter().any(|c| ctx.can_attack(c)) { 4200.0 } else { 800.0 },
                    _ => 1000.0 + ctx.data(code).attack as f64,
                })
            }
            Hint::AddToHand | Hint::ReturnToHand | Hint::Target if m.at.location == Location::Graveyard && source == Some(SALVAGE) => Some(match code {
                CODARUS if umi_up(&ctx) || ctx.in_hand(OCEAN) => 4000.0,
                SUBMARINEROID => 3500.0,
                TORPEDO if ctx.face_up_on_field(ctx.me, ORCA) || ctx.in_hand(ORCA) => 3800.0,
                BUGROTH | MERMAID_KNIGHT => 3600.0,
                GRIZZLY => 3000.0,
                STAR_BOY => 2500.0,
                _ => ctx.data(code).attack as f64,
            }),
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        // They cannot attack: they are there to be paid.
        let fodder = t.memory.last_activated == Some(COELACANTH) || ctx.data(code).is(types::TOKEN);
        fodder.then_some(Position::FACE_UP_DEFENSE)
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        // Submarineroid lies down after its attack.
        (t.decision.subject == Some(SUBMARINEROID)).then_some(true)
    }
}

