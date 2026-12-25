//! The `scrap-emperors` theme: Scraps that pay for being destroyed by each
//! other, and Meklord Emperors who come from the hand when one is.
//!
//! The plan is a Scrap Dragon or Scrap Twin Dragon each turn: Scrap Chimera
//! revives a Tuner, so first a Tuner of Level 4 or 5 goes to the Graveyard
//! (Scrapstorm, Scrap Hunter, Scrap Shark, Foolish Burial), and what Scrap
//! Orthros, Scrapstorm or a dragon destroys of ours is the card that costs
//! least ([`price`]): Scrap Goblin or Scrap Beast, who bring Chimera back to
//! the hand. With an Emperor in the hand a monster of ours must fall to an
//! effect at once: Scrap Shark falls to any card at all, and Meklord Emperor
//! Granel then stands with half our Life Points as ATK.
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::scrap::Scrap;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Position};
use ygo_policies::staples;
use crate::common::battle::before_battle;
use crate::common::choices::{asker, can_summon, card_of};
use crate::common::copies::seen;
use crate::common::field::faces;

// CODES
const DOUBLE_CYCLONE: u32 = 75652080;
const FOOLISH_BURIAL: u32 = 81439173;
const MEKLORD_EMPEROR_GRANEL: u32 = 4545683;
const MEKLORD_EMPEROR_SKIEL: u32 = 31930787;
const MEKLORD_EMPEROR_WISEL: u32 = 68140974;
const MEKLORD_FORTRESS: u32 = 67328336;
const MONSTER_REBORN: u32 = 83764718;
const MYSTICAL_SPACE_TYPHOON: u32 = 5318639;
const RAIGEKI_BREAK: u32 = 4178474;
const SCRAPSTORM: u32 = 48445393;
const SCRAPYARD: u32 = 1050684;
const SCRAP_BEAST: u32 = 19139516;
const SCRAP_CHIMERA: u32 = 56746202;
const SCRAP_CRASH: u32 = 5577649;
const SCRAP_DRAGON: u32 = 76774528;
const SCRAP_GOBLIN: u32 = 83135907;
const SCRAP_GOLEM: u32 = 82012319;
const SCRAP_HUNTER: u32 = 55624610;
const SCRAP_LUBE: u32 = 22539270;
const SCRAP_ORTHROS: u32 = 64550682;
const SCRAP_RAGE: u32 = 59699355;
const SCRAP_SEARCHER: u32 = 92901944;
const SCRAP_SHARK: u32 = 69155991;
const SCRAP_SHEEN: u32 = 74439492;
const SCRAP_SOLDIER: u32 = 65503206;
const SCRAP_TWIN_DRAGON: u32 = 50278554;
const SCRAP_WORM: u32 = 32761286;
const STATUE_OF_THE_WICKED: u32 = 65810489;
const ULTIMATE_OFFERING: u32 = 80604091;
const WILD_TORNADO: u32 = 47766694;

const SCRAP: u16 = 0x24;
const EMPERORS: [u32; 3] = [MEKLORD_EMPEROR_GRANEL, MEKLORD_EMPEROR_WISEL, MEKLORD_EMPEROR_SKIEL];

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Scrap>::default()]))
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    ctx.canonical(card.code.unwrap_or(0))
}

fn is_scrap(ctx: &Ctx, card: &CardView) -> bool {
    let data = ctx.view_data(card);
    data.is_monster() && data.in_set(SCRAP)
}

/// Our face-up Scrap monsters.
fn scraps<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    faces(ctx, ctx.me).into_iter().filter(|c| is_scrap(ctx, c)).collect()
}

/// Makes a dragon with Scrap Chimera.
fn partner(code: u32) -> bool {
    matches!(code, SCRAP_BEAST | SCRAP_ORTHROS | SCRAP_SOLDIER)
}

/// A Tuner for Scrap Chimera lies in the Graveyard.
fn grave_tuner(ctx: &Ctx) -> bool {
    ctx.graveyard(ctx.me).iter().any(|c| partner(code_of(ctx, c)))
}

/// A Tuner for Scrap Chimera stands on the field.
fn field_tuner(ctx: &Ctx) -> bool {
    scraps(ctx).iter().any(|c| partner(code_of(ctx, c)))
}

fn emperor_stands(ctx: &Ctx) -> bool {
    faces(ctx, ctx.me).iter().any(|c| EMPERORS.contains(&code_of(ctx, c)))
}

/// An Emperor in the hand waits for a monster of ours to be destroyed.
fn waiting(ctx: &Ctx) -> bool {
    !emperor_stands(ctx) && !ctx.monsters_banished() && EMPERORS.iter().any(|e| ctx.in_hand(*e))
}

/// Destroyed by a Scrap card it returns another Scrap of the Graveyard.
fn returns(code: u32) -> bool {
    matches!(code, SCRAP_GOBLIN | SCRAP_BEAST | SCRAP_ORTHROS | SCRAP_SOLDIER | SCRAP_WORM)
}

/// What it costs us that this card of ours is destroyed by a Scrap card.
fn price(ctx: &Ctx, card: &CardView) -> i32 {
    let code = code_of(ctx, card);
    let back = ctx.graveyard(ctx.me).iter().any(|c| is_scrap(ctx, c) && code_of(ctx, c) != code);
    let chimera = ctx.in_hand(SCRAP_CHIMERA) && !ctx.obs.summon_used;
    let cost = match code {
        SCRAP_GOBLIN => if back { 100 } else { 350 },
        SCRAP_WORM => if back { 150 } else { 450 },
        SCRAP_BEAST | SCRAP_ORTHROS if chimera && !grave_tuner(ctx) => 250,
        SCRAP_BEAST => if back { 550 } else { 1100 },
        SCRAP_ORTHROS => if back { 650 } else { 1200 },
        SCRAP_SOLDIER => if back { 900 } else { 1500 },
        // He sends the Tuner that is missing.
        SCRAP_SHARK => if chimera && !grave_tuner(ctx) { 300 } else { 1100 },
        SCRAP_SEARCHER => 200,
        SCRAP_HUNTER => 1200,
        SCRAP_CHIMERA => 1700,
        SCRAP_GOLEM => 2600,
        MEKLORD_FORTRESS if card.position.face_up => 50,
        STATUE_OF_THE_WICKED if !card.position.face_up => 100,
        WILD_TORNADO if !card.position.face_up && !faces(ctx, ctx.opp).is_empty() => 50,
        SCRAP_LUBE | ULTIMATE_OFFERING if card.position.face_up => 300,
        SCRAP_RAGE | SCRAP_CRASH => 400,
        _ if EMPERORS.contains(&code) => 5000,
        _ if card.at.location == Location::MonsterZone => card.attack.max(ctx.data(code).attack) + 400,
        _ => staples::value(code).unwrap_or(1000),
    };
    // Its fall brings the Emperor.
    cost - if waiting(ctx) && card.at.location == Location::MonsterZone && card.position.face_up { 1000 } else { 0 }
}

/// The face-up Scrap of ours that costs least to destroy, `not` among them.
fn cheapest<'a>(ctx: &Ctx<'a>, not: Option<CardRef>) -> Option<(&'a CardView, i32)> {
    scraps(ctx).into_iter().filter(|c| Some(c.at) != not).map(|c| (c, price(ctx, c))).min_by_key(|(_, cost)| *cost)
}

/// A Scrap of ours that is lost anyway: to their card, or in their attack.
fn lost<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    if let Some(link) = ctx.obs.chain.last().filter(|link| link.controller == ctx.opp) {
        return scraps(ctx).into_iter().filter(|c| staples::doomed(ctx, link, c.at)).min_by_key(|c| price(ctx, c));
    }
    let (attacker, target) = ctx.incoming_attack()?;
    let target = target.filter(|c| c.position.face_up && is_scrap(ctx, c))?;
    (attacker.attack >= ctx.battle_stat(target) && code_of(ctx, target) != SCRAP_GOBLIN).then_some(target)
}

/// Scrapstorm's monster: one that costs little, or is lost anyway.
fn storm_target<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    lost(ctx).or_else(|| (ctx.my_turn() && ctx.obs.chain.is_empty()).then(|| cheapest(ctx, None)).flatten().filter(|(_, cost)| *cost <= 900).map(|(c, _)| c))
}

/// Scrap Sheen's monster: the others win 1000 ATK, or an Emperor comes.
fn sheen_target<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    if let Some(card) = lost(ctx) {
        return Some(card);
    }
    if !ctx.my_turn() || !ctx.obs.chain.is_empty() {
        return None;
    }
    let (card, cost) = cheapest(ctx, None)?;
    let best = ctx.opp_best_attack();
    let helps = scraps(ctx).iter().any(|c| c.at != card.at && ctx.can_attack(c) && (best >= c.attack && best < c.attack + 1000));
    (cost < 0 || (helps && cost <= 600)).then_some(card)
}

/// What Scrap Lube brings back to complete a dragon on the field.
fn lube_target<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    let field = scraps(ctx);
    let tuner = |c: &CardView| ctx.view_data(c).is_tuner();
    ctx.graveyard(ctx.me)
        .into_iter()
        .filter(|c| is_scrap(ctx, c) && ctx.view_data(c).level <= 5)
        .filter(|c| field.iter().any(|f| tuner(f) != tuner(c) && matches!(f.level + ctx.view_data(c).level, 8 | 9)))
        .max_by_key(|c| (ctx.view_data(c).level, tuner(c)))
}

/// Scrap Shark attacks before any card is played, for each of them destroys him.
fn shark_first(t: &Turn) -> bool {
    let ctx = t.ctx;
    t.decision.kind == DecisionKind::Idle
        && before_battle(t)
        && !waiting(&ctx)
        && !(ctx.in_hand(SCRAP_CHIMERA) && !ctx.obs.summon_used)
        && ctx.set_backrow(ctx.opp).len() < 3
        && scraps(&ctx).iter().any(|c| {
            ctx.is(c, SCRAP_SHARK) && ctx.can_attack(c) && (ctx.monsters(ctx.opp).is_empty() || ctx.monsters(ctx.opp).iter().any(|o| o.position.face_up && ctx.battle_stat(o) < c.attack))
        })
}

/// What to take back from the Graveyard.
fn returned(ctx: &Ctx, code: u32) -> f64 {
    let stands = !scraps(ctx).is_empty();
    let chimera = ctx.in_hand(SCRAP_CHIMERA);
    let tuners = ctx.graveyard(ctx.me).iter().filter(|c| partner(code_of(ctx, c))).count();
    match code {
        SCRAP_CHIMERA => if chimera { 1500.0 } else { 5000.0 },
        // The last Tuner stays for Chimera.
        _ if partner(code) && tuners <= 1 && chimera => 100.0,
        SCRAP_ORTHROS => if stands { 4000.0 } else { 2300.0 },
        SCRAP_SHARK => if waiting(ctx) { 3800.0 } else { 2600.0 },
        SCRAP_GOLEM => if stands && !ctx.obs.summon_used { 3000.0 } else { 1200.0 },
        SCRAP_BEAST => 2200.0,
        SCRAP_WORM => 2100.0,
        SCRAP_HUNTER => 2000.0,
        SCRAP_GOBLIN => 1800.0,
        SCRAP_SOLDIER => 300.0,
        _ => 0.0,
    }
}

/// What to send from the Deck to the Graveyard.
fn sent(ctx: &Ctx, by: Option<u32>, code: u32) -> f64 {
    let chimera = ctx.in_hand(SCRAP_CHIMERA) || ctx.count_in(ctx.me, Location::Graveyard, SCRAP_CHIMERA) > 0;
    // The Scrap that Scrapstorm destroys brings her to the hand.
    let fetched = by == Some(SCRAPSTORM) && scraps(ctx).iter().any(|c| returns(code_of(ctx, c)));
    match code {
        SCRAP_CHIMERA if !chimera && fetched => 6000.0,
        SCRAP_SOLDIER if !grave_tuner(ctx) && ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, SCRAP_TWIN_DRAGON)) => 5000.0,
        SCRAP_BEAST if !grave_tuner(ctx) => 4800.0,
        SCRAP_CHIMERA if !chimera => 3000.0,
        SCRAP_SOLDIER => 2500.0,
        SCRAP_SEARCHER if !emperor_stands(ctx) => 2200.0,
        SCRAP_BEAST => 2000.0,
        SCRAP_GOLEM => 1500.0,
        SCRAP_GOBLIN => 1200.0,
        _ => 500.0,
    }
}

/// What to bring back from the Graveyard to the field.
fn revived(ctx: &Ctx, by: Option<u32>, code: u32) -> f64 {
    let golem = by == Some(SCRAP_GOLEM);
    let standing = field_tuner(ctx);
    match code {
        // Chimera has her Tuner: he is there to be destroyed.
        SCRAP_GOBLIN if standing && !golem => 6000.0,
        SCRAP_CHIMERA if standing => 5500.0,
        SCRAP_SOLDIER => 5000.0,
        SCRAP_BEAST => 4700.0,
        SCRAP_ORTHROS => 4600.0,
        SCRAP_GOLEM => 4650.0,
        SCRAP_GOBLIN => 4000.0,
        SCRAP_CHIMERA => 3000.0,
        SCRAP_SHARK => 2500.0,
        SCRAP_WORM => 2000.0,
        _ => 1000.0,
    }
}

impl Pilot {
    /// A dragon's effect: the least of ours for the best of theirs.
    fn dragon(&self, t: &Turn) -> Option<(usize, Vec<CardRef>)> {
        let ctx = t.ctx;
        for (code, n) in [(SCRAP_TWIN_DRAGON, 2), (SCRAP_DRAGON, 1)] {
            let i = match t.activate_from(code, Location::MonsterZone) {
                Some(i) => i,
                None => continue,
            };
            let own = t.choice(i).at();
            let mut theirs: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, code, true, n == 1)).collect();
            theirs.sort_by_key(|c| -ctx.threat(c));
            let paid = ctx
                .monsters(ctx.me)
                .into_iter()
                .chain(ctx.spell_traps(ctx.me))
                // Granel is worth more than the dragon who falls for him.
                .filter(|c| Some(c.at) != own || (ctx.in_hand(MEKLORD_EMPEROR_GRANEL) && waiting(&ctx) && ctx.my_lp() >= 5600))
                .map(|c| (price(&ctx, c) - if Some(c.at) == own { 1200 } else { 0 }, c))
                .min_by_key(|(cost, _)| *cost);
            if let Some((cost, ours)) = paid.filter(|_| theirs.len() >= n) {
                if theirs.iter().take(n).map(|c| ctx.threat(c)).sum::<i32>() > cost + 300 {
                    let mut intent = vec![ours.at];
                    intent.extend(theirs.iter().take(n).map(|c| c.at));
                    return Some((i, intent));
                }
            }
        }
        None
    }

    /// Scrap Orthros comes for a Scrap whose fall pays, or for his own: he
    /// returns a Scrap and is the Tuner of the next Chimera.
    fn orthros(&self, t: &Turn) -> Option<(usize, Vec<CardRef>)> {
        let ctx = t.ctx;
        let i = t.find(ChoiceKind::SpecialSummon, Some(SCRAP_ORTHROS), Some(Location::Hand))?;
        let back = ctx.graveyard(ctx.me).iter().any(|c| returned(&ctx, code_of(&ctx, c)) >= 1500.0 && !ctx.is(c, SCRAP_ORTHROS));
        match cheapest(&ctx, None).filter(|(_, cost)| *cost <= 700) {
            Some((card, _)) => Some((i, vec![card.at])),
            None => (back && !grave_tuner(&ctx)).then(|| (i, Vec::new())),
        }
    }
}

impl Strategy for Pilot {
    fn value(&self, _ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            MEKLORD_EMPEROR_GRANEL => 4000,
            MEKLORD_EMPEROR_WISEL => 2700,
            MEKLORD_EMPEROR_SKIEL => 2500,
            SCRAP_SOLDIER => 1700,
            SCRAP_ORTHROS => 1650,
            SCRAP_SHARK => 1900,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let code = match card_of(t, c) {
            Some(code) => code,
            None => return false,
        };
        match (c.kind, code) {
            (ChoiceKind::Activate, SCRAPSTORM) => storm_target(&ctx).is_none() || shark_first(t),
            (ChoiceKind::Activate, SCRAP_SHEEN) => sheen_target(&ctx).is_none(),
            (ChoiceKind::Activate, SCRAP_LUBE) => lube_target(&ctx).is_none(),
            (ChoiceKind::Activate, SCRAP_HUNTER) => cheapest(&ctx, c.at()).map_or(true, |(_, cost)| cost > 900),
            (ChoiceKind::SpecialSummon, SCRAP_ORTHROS) => self.orthros(t).is_none() || shark_first(t),
            (ChoiceKind::Activate, SCRAP_DRAGON | SCRAP_TWIN_DRAGON) if c.at().map(|at| at.location) == Some(Location::MonsterZone) => self.dragon(t).is_none(),
            // Of ours it takes the Fortress, never a card that waits.
            (ChoiceKind::Activate, SCRAPYARD | MEKLORD_FORTRESS | DOUBLE_CYCLONE) => shark_first(t),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // The Emperors wear their Synchro Monsters.
        let synchro = faces(&ctx, ctx.opp).into_iter().filter(|c| ctx.view_data(c).is(types::SYNCHRO)).max_by_key(|c| c.attack);
        if let Some(target) = synchro {
            for emperor in EMPERORS {
                if let Some(i) = t.activate_from(emperor, Location::MonsterZone) {
                    return t.pick_targeting(i, vec![target.at]);
                }
            }
        }
        if shark_first(t) {
            return None;
        }
        if let Some((i, intent)) = self.dragon(t) {
            return t.pick_targeting(i, intent);
        }
        // Any card at all destroys Shark, and his fall brings the Emperor.
        if waiting(&ctx) && ctx.face_up_on_field(ctx.me, SCRAP_SHARK) {
            for code in [SCRAPYARD, MEKLORD_FORTRESS, SCRAPSTORM, MONSTER_REBORN, SCRAP_SHEEN, MYSTICAL_SPACE_TYPHOON, DOUBLE_CYCLONE, RAIGEKI_BREAK] {
                if let Some(i) = t.activate(code) {
                    return t.pick(i);
                }
            }
        }
        // A Set Scrap turns up for the card that destroys him.
        let wanted = t.find(ChoiceKind::Activate, Some(SCRAPSTORM), None).is_some() || ctx.in_hand(SCRAPSTORM) || ctx.in_hand(SCRAP_ORTHROS) || ctx.face_up_on_field(ctx.me, SCRAP_HUNTER);
        if wanted && cheapest(&ctx, None).map_or(true, |(_, cost)| cost > 700) {
            let flipped = t.choices().find(|(i, c)| {
                c.kind == ChoiceKind::ChangePosition && t.fresh(*i) && t.view(c).map_or(false, |v| !v.position.face_up && returns(code_of(&ctx, v)))
            });
            if let Some((i, _)) = flipped {
                return t.pick(i);
            }
        }
        if let (Some(i), Some(target)) = (t.activate(SCRAPSTORM), storm_target(&ctx)) {
            return t.pick_targeting(i, vec![target.at]);
        }
        if let Some((i, target)) = self.orthros(t) {
            return t.pick_targeting(i, target);
        }
        if let Some(i) = t.activate_from(SCRAP_HUNTER, Location::MonsterZone) {
            if let Some((target, _)) = cheapest(&ctx, t.choice(i).at()) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        if !grave_tuner(&ctx) {
            if let Some(i) = t.activate(FOOLISH_BURIAL) {
                return t.pick(i);
            }
        }
        if let (Some(i), Some(target)) = (t.activate(SCRAP_LUBE), lube_target(&ctx)) {
            return t.pick_targeting(i, vec![target.at]);
        }
        if let (Some(i), Some(target)) = (t.activate(SCRAP_SHEEN), sheen_target(&ctx)) {
            if before_battle(t) || waiting(&ctx) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        // The second Fortress destroys the first, who fetches an Emperor.
        t.activate(MEKLORD_FORTRESS).and_then(|i| t.pick(i))
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let summon = c.kind == ChoiceKind::NormalSummon;
        let others = scraps(&ctx);
        let spell = [SCRAPYARD, SCRAPSTORM, MEKLORD_FORTRESS, SCRAP_SHEEN, MONSTER_REBORN, DOUBLE_CYCLONE].iter().any(|s| ctx.in_hand(*s));
        Some(match code {
            SCRAP_CHIMERA if summon => Some(if grave_tuner(&ctx) || field_tuner(&ctx) {
                5000.0
            } else if can_summon(t, SCRAP_SHARK) || can_summon(t, SCRAP_GOBLIN) {
                // She waits a turn for her Tuner.
                800.0
            } else {
                1700.0
            }),
            SCRAP_SHARK if summon => Some(if waiting(&ctx) { if spell { 5200.0 } else { 3500.0 } } else { 2700.0 }),
            // His Tribute is the Tuner he brings back: 9 or 8 Levels.
            SCRAP_GOLEM if summon => {
                let paid = ctx.monsters(ctx.me).into_iter().filter(|c| !EMPERORS.contains(&code_of(&ctx, c))).map(|c| price(&ctx, c)).min()?;
                let tuner = others.iter().any(|c| ctx.view_data(c).is_tuner() && c.level <= 4) || ctx.graveyard(ctx.me).iter().any(|c| matches!(code_of(&ctx, c), SCRAP_BEAST | SCRAP_GOBLIN));
                if paid <= 1200 && tuner { Some(4300.0) } else { None }
            }
            SCRAP_SOLDIER if summon => {
                let paid = ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.is(c, SCRAP_CHIMERA)).map(|c| price(&ctx, c)).min()?;
                if paid <= 700 && ctx.face_up_on_field(ctx.me, SCRAP_CHIMERA) { Some(4200.0) } else { None }
            }
            SCRAP_HUNTER if summon => {
                let pays = cheapest(&ctx, None).map_or(false, |(_, cost)| cost <= 900);
                if pays { Some(3300.0) } else { return None }
            }
            SCRAP_WORM if summon && before_battle(t) => {
                let back = ctx.graveyard(ctx.me).iter().map(|c| returned(&ctx, code_of(&ctx, c)) as i32).max().unwrap_or(0);
                if back >= 2000 { Some(2900.0) } else { return None }
            }
            // Attacked, he falls to his own effect and pays.
            SCRAP_GOBLIN if !summon => Some(if waiting(&ctx) { 2900.0 } else { 2200.0 }),
            _ => return None,
        })
    }

    fn special_summon(&self, _t: &Turn, c: &Choice) -> Option<bool> {
        match c.code()? {
            SCRAP_DRAGON | SCRAP_TWIN_DRAGON => Some(true),
            _ => None,
        }
    }

    fn extra_summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let theirs = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
        Some(Some(match c.code()? {
            SCRAP_TWIN_DRAGON => if theirs >= 2 { 3800.0 } else { 3300.0 },
            SCRAP_DRAGON => 3500.0,
            _ => return None,
        }))
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        let code = card_of(t, c)?;
        let from = c.at().map(|at| at.location);
        let coming = ctx.obs.chain.iter().any(|link| link.controller == ctx.me && EMPERORS.contains(&ctx.canonical(link.code)));
        Some(match code {
            MEKLORD_EMPEROR_GRANEL if from == Some(Location::Hand) => Response::new(if coming { 0.0 } else { 130.0 }),
            // They hold the others back: not beside a stronger one.
            MEKLORD_EMPEROR_WISEL | MEKLORD_EMPEROR_SKIEL if from == Some(Location::Hand) => {
                let better = coming || emperor_stands(&ctx) || (ctx.my_turn() && ctx.my_best_attack() >= 2500);
                Response::new(if better { 0.0 } else { 125.0 })
            }
            _ if returns(code) && from == Some(Location::Graveyard) => {
                let best = ctx.graveyard(ctx.me).iter().filter(|c| is_scrap(&ctx, c) && code_of(&ctx, c) != code).map(|c| returned(&ctx, code_of(&ctx, c)) as i32).max().unwrap_or(0);
                Response::new(if best >= 1000 { 120.0 } else { 0.0 })
            }
            SCRAP_SHARK if from == Some(Location::Graveyard) => Response::new(120.0),
            // She destroys all that is no Scrap.
            SCRAP_SEARCHER => Response::new(if faces(&ctx, ctx.me).iter().any(|c| !is_scrap(&ctx, c)) { 0.0 } else { 110.0 }),
            SCRAPSTORM => Response::targeting(if lost(&ctx).is_some() { 88.0 } else { 0.0 }, storm_target(&ctx).map(|c| c.at).into_iter().collect()),
            SCRAP_SHEEN => Response::targeting(if lost(&ctx).is_some() { 80.0 } else { 0.0 }, sheen_target(&ctx).map(|c| c.at).into_iter().collect()),
            SCRAP_RAGE => Response::new(85.0),
            SCRAP_CRASH => {
                let up = |player: u8| ctx.spell_traps(player).iter().filter(|c| c.position.face_up).map(|c| if ctx.is(c, MEKLORD_FORTRESS) { -800 } else { 900 }).sum::<i32>();
                Response::new(if up(ctx.opp) > up(ctx.me) { 80.0 } else { 0.0 })
            }
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        match t.decision.subject.map(|c| ctx.canonical(c))? {
            SCRAP_SEARCHER => Some(!faces(&ctx, ctx.me).iter().any(|c| !is_scrap(&ctx, c))),
            MEKLORD_EMPEROR_WISEL | MEKLORD_EMPEROR_SKIEL if ctx.my_turn() => Some(!emperor_stands(&ctx) && ctx.my_best_attack() < 2500),
            _ => None,
        }
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let by = asker(t);
        match (t.decision.hint, m.at.location) {
            (Hint::SynchroMaterial, Location::MonsterZone) => {
                let view = ctx.card(m.at)?;
                // The Tuner that pays, and never an Emperor.
                Some(if EMPERORS.contains(&code) { -9000.0 } else if code == SCRAP_CHIMERA { -300.0 } else { -(price(&ctx, view).max(0) as f64) })
            }
            (Hint::Tribute | Hint::Release | Hint::Destroy | Hint::Target | Hint::Effect, Location::MonsterZone | Location::SpellTrapZone) => ctx.card(m.at).map(|card| -(price(&ctx, card) as f64)),
            (Hint::ToGraveyard, Location::Deck) => Some(sent(&ctx, by, code)),
            (Hint::AddToHand | Hint::ReturnToHand, Location::Graveyard) => Some(returned(&ctx, code)),
            (Hint::AddToHand, Location::Deck) => Some(match code {
                MEKLORD_EMPEROR_GRANEL => if ctx.in_hand(code) { 3500.0 } else { 5000.0 },
                MEKLORD_EMPEROR_WISEL => 4000.0,
                MEKLORD_EMPEROR_SKIEL => 3000.0,
                // Beside a Scrap he destroys, else the wall that pays.
                SCRAP_ORTHROS if !scraps(&ctx).is_empty() && !ctx.in_hand(SCRAP_ORTHROS) => 5000.0,
                SCRAP_BEAST if (ctx.in_hand(SCRAP_CHIMERA) && !grave_tuner(&ctx)) || ctx.in_hand(SCRAP_GOLEM) => 4500.0,
                SCRAP_GOBLIN => if seen(&ctx, SCRAP_GOBLIN) == 0 { 4000.0 } else { 3000.0 },
                SCRAP_BEAST => 3500.0,
                _ => 2000.0,
            }),
            (Hint::SpecialSummon, Location::Graveyard) if ctx.data(code).in_set(SCRAP) && ctx.data(code).level <= 5 => Some(revived(&ctx, by, code)),
            // What will not come out of the hand by itself.
            (Hint::Discard | Hint::ToGraveyard, Location::Hand) => Some(match code {
                _ if EMPERORS.contains(&code) => if EMPERORS.iter().map(|e| ctx.count_in(ctx.me, Location::Hand, *e)).sum::<usize>() > 1 { if code == MEKLORD_EMPEROR_GRANEL { -500.0 } else { -200.0 } } else { -2500.0 },
                SCRAP_SOLDIER => -100.0,
                SCRAP_BEAST if !grave_tuner(&ctx) => -150.0,
                SCRAP_GOLEM => -400.0,
                SCRAP_CHIMERA => if ctx.count_in(ctx.me, Location::Hand, SCRAP_CHIMERA) > 1 { -600.0 } else { -2600.0 },
                _ => return None,
            }),
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        // His ATK and DEF are half our Life Points, not the printed 0.
        (ctx.canonical(code) == MEKLORD_EMPEROR_GRANEL).then(|| if ctx.my_lp() / 2 >= ctx.opp_best_attack() { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE })
    }
}
