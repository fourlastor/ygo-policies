//! The `burning-phoenix` theme: monsters of ours that are worth more destroyed
//! than alive, and the cards of ours that destroy them.
//!
//! What the deck wants: Necro Fleur destroyed by a card effect is Sorciere de
//! Fleur, 2900, with a monster of theirs beside her; Babycerasaurus is a
//! Sabersaurus; the Sacred Phoenix of Nephthys returns in the next Standby Phase
//! and takes every Spell and Trap with him; Black Ptera comes back to the hand
//! and is the Tribute that costs nothing.
//!
//! How the pilot goes about it: `gift` says what each of ours brings when an
//! effect destroys it, and every destroyer of the deck (Generation Shift,
//! Destruct Potion, Tribute to The Doomed, Raigeki Break,
//! Dark Hole, Black Rose Dragon) is weighed with it against what it would take of
//! theirs. A monster with a gift comes face-up only when a destroyer is ready in
//! the same turn; in their turn a destroyer waits for the monster that falls
//! anyway. Hand of Nephthys goes with the cheapest body for the Phoenix,
//! Gilasaurus comes from the hand only as that body or a Monarch's, or while
//! their Graveyard holds nothing; Goka burns the Phoenix after he has attacked,
//! and nothing is Set in the turn before he returns. Sangan, Tomato and Kamakiri
//! fetch the half that is missing. The shared cards play the Monarchs.
use std::cell::Cell;

use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;
use crate::common::battle::before_battle;
use crate::common::choices::{asker, card_of};
use crate::common::copies::seen;
use crate::common::field::faces;

const BLACK_PTERA: u32 = 90654356;
const GILASAURUS: u32 = 45894482;
const BABYCERASAURUS: u32 = 36042004;
const HYPER_HAMMERHEAD: u32 = 2671330;
const SUPER_CONDUCTOR_TYRANNO: u32 = 85520851;
const BATTLE_FADER: u32 = 19665973;
const DANDYLION: u32 = 15341821;
const SANGAN: u32 = 26202165;
const RAIZA: u32 = 73125233;
const CAIUS: u32 = 9748752;
const THESTALOS: u32 = 26205777;
const ZABORG: u32 = 51945556;
const MOBIUS: u32 = 4929256;
const HAND_OF_NEPHTHYS: u32 = 98446407;
const PHOENIX: u32 = 61441708;
const FLYING_KAMAKIRI: u32 = 84834865;
const GOKA: u32 = 23116808;
const NECRO_FLEUR: u32 = 99000151;
const SORCIERE: u32 = 36405256;
const LONEFIRE_BLOSSOM: u32 = 48686504;
const DEBRIS_DRAGON: u32 = 14943837;
const GLOW_UP_BULB: u32 = 67441435;
const SPORE: u32 = 11747708;
const MYSTIC_TOMATO: u32 = 83011277;
const TYTANNIAL: u32 = 11819616;
const BOTANICAL_LION: u32 = 20546916;
const FOSSIL_DIG: u32 = 47325505;
const TRADE_IN: u32 = 38120068;
const FOOLISH_BURIAL: u32 = 81439173;
const TRIBUTE_TO_THE_DOOMED: u32 = 79759861;
const GENERATION_SHIFT: u32 = 34460239;
const DESTRUCT_POTION: u32 = 18739764;
const BOTTOMLESS_SHIFTING_SAND: u32 = 76532077;
const WILD_TORNADO: u32 = 47766694;
const CHAIN_WHIRLWIND: u32 = 22205600;
const REGRETFUL_REBIRTH: u32 = 79544790;
const BLACK_ROSE_DRAGON: u32 = 73580471;

const MONARCHS: [u32; 5] = [RAIZA, CAIUS, THESTALOS, ZABORG, MOBIUS];

#[derive(Clone, Default)]
pub struct Pilot {
    /// The turn after which the Phoenix returns and burns what is Set.
    returns: Cell<Option<u32>>,
    /// Theirs that Sorciere holds until the End Phase.
    borrowed: Cell<Option<u32>>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

/// Our cards lying Set, by name.
fn lies_set(ctx: &Ctx, code: u32) -> bool {
    ctx.set_backrow(ctx.me).iter().any(|c| ctx.is(c, code))
}

fn monarch_in_hand(ctx: &Ctx) -> bool {
    MONARCHS.iter().any(|k| ctx.in_hand(*k))
}

/// What the destruction of this one by a card effect brings us, less what it costs.
fn gift(ctx: &Ctx, c: &CardView) -> i32 {
    let code = c.code.map_or(0, |k| ctx.canonical(k));
    if c.negated {
        return -ctx.threat(c).max(200);
    }
    match code {
        NECRO_FLEUR if seen(ctx, SORCIERE) < 2 => 2600,
        BABYCERASAURUS => 1500,
        // He burns their Spells and Traps with ours, but is not there for a turn.
        PHOENIX => 700 * ctx.spell_traps(ctx.opp).len() as i32 - 500 * ctx.spell_traps(ctx.me).len() as i32 - 300,
        DANDYLION => 700,
        SANGAN => 500,
        BLACK_PTERA => 200,
        SORCIERE => -2900,
        _ if ctx.view_data(c).is(types::TOKEN) => -100,
        _ => -ctx.threat(c).max(300),
    }
}

/// Ours whose destruction brings most.
fn loaded<'a>(ctx: &Ctx<'a>) -> Option<(&'a CardView, i32)> {
    faces(ctx, ctx.me).into_iter().map(|c| (c, gift(ctx, c))).max_by_key(|x| x.1)
}

/// What clearing every monster brings.
fn clearing(ctx: &Ctx) -> i32 {
    let theirs: i32 = ctx.monsters(ctx.opp).into_iter().map(|c| ctx.threat(c)).sum();
    theirs + ctx.monsters(ctx.me).into_iter().map(|c| gift(ctx, c)).sum::<i32>()
}

/// What Black Rose Dragon brings, she herself left out.
fn rose(ctx: &Ctx) -> i32 {
    let theirs: i32 = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).map(|c| ctx.threat(c)).sum();
    let ours: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.is(c, BLACK_ROSE_DRAGON)).map(|c| gift(ctx, c)).sum::<i32>() - 700 * ctx.spell_traps(ctx.me).len() as i32;
    theirs + ours
}

/// Ours that is lost whatever we do: an attack or an effect takes it.
fn falling<'a>(t: &Turn<'a>) -> Option<&'a CardView> {
    let ctx = t.ctx;
    if let Some((a, Some(b))) = ctx.incoming_attack() {
        let stat = if b.position.attack { b.attack } else { b.defense };
        if a.attack > stat || a.attack == stat && b.position.attack {
            return Some(b);
        }
    }
    let link = ctx.obs.chain.last()?;
    ctx.monsters(ctx.me).into_iter().find(|c| staples::doomed(&ctx, link, c.at))
}

/// A destroyer that can be used on one of ours in this Main Phase.
fn ready(ctx: &Ctx) -> bool {
    [GENERATION_SHIFT, DESTRUCT_POTION].iter().any(|k| lies_set(ctx, *k))
        || lies_set(ctx, staples::RAIGEKI_BREAK) && ctx.hand_size(ctx.me) >= 2
        || ctx.in_hand(TRIBUTE_TO_THE_DOOMED) && ctx.hand_size(ctx.me) >= 3
        || ctx.in_hand(staples::DARK_HOLE) && !ctx.monsters(ctx.opp).is_empty()
}

/// A destroyer is there or will be.
fn destroyer(ctx: &Ctx) -> bool {
    [GENERATION_SHIFT, DESTRUCT_POTION].iter().any(|k| lies_set(ctx, *k) || ctx.in_hand(*k)) || ready(ctx)
}

/// What a body of ours costs as a Tribute.
fn price(ctx: &Ctx, c: &CardView) -> i32 {
    match c.code.map_or(0, |k| ctx.canonical(k)) {
        BLACK_PTERA => 0,
        DANDYLION => 50,
        _ if ctx.view_data(c).is(types::TOKEN) => 100,
        BATTLE_FADER => 150,
        SANGAN => 300,
        GILASAURUS => 400,
        HAND_OF_NEPHTHYS => 500,
        FLYING_KAMAKIRI | MYSTIC_TOMATO => 700,
        BABYCERASAURUS => 700,
        NECRO_FLEUR => 900,
        _ => 300 + c.attack.max(ctx.view_data(c).attack),
    }
}

fn cheapest<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.is(c, HAND_OF_NEPHTHYS)).min_by_key(|c| price(ctx, c))
}

/// Levels that add up to `sum`, one at least.
fn adds_up(levels: &[u32], sum: u32) -> bool {
    sum > 0 && (0..levels.len()).any(|i| levels[i] == sum || (levels[i] < sum && adds_up(&levels[i + 1..], sum - levels[i])))
}

impl Pilot {
    fn borrowed_at(&self, ctx: &Ctx, c: &CardView) -> bool {
        self.borrowed.get().is_some() && c.code.map(|k| ctx.canonical(k)) == self.borrowed.get() && faces(ctx, ctx.me).iter().any(|c| ctx.is(c, SORCIERE))
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let main = matches!(t.decision.kind, DecisionKind::Idle) || matches!(t.decision.kind, DecisionKind::Chain { triggers: false, .. }) && ctx.my_turn() && ctx.obs.chain.is_empty();
        if !main || c.kind != ChoiceKind::Activate {
            return false;
        }
        let from = c.at().map(|a| a.location);
        match card_of(t, c) {
            Some(HAND_OF_NEPHTHYS) => seen(&ctx, PHOENIX) >= 2 && !ctx.in_hand(PHOENIX) || cheapest(&ctx).map_or(true, |b| price(&ctx, b) > 1700),
            // For the damage only when it ends the duel, or once he has attacked.
            Some(SUPER_CONDUCTOR_TYRANNO) => ctx.opp_lp() > 1000 && (before_battle(t) || cheapest(&ctx).map_or(true, |b| price(&ctx, b) > 400)),
            Some(GOKA) if from == Some(Location::MonsterZone) => true,
            // Out of the Graveyard for a Synchro Summon only.
            Some(GLOW_UP_BULB | SPORE) if from == Some(Location::Graveyard) => {
                let level = 1 + if card_of(t, c) == Some(SPORE) { 3 } else { 0 };
                let levels: Vec<u32> = faces(&ctx, ctx.me).iter().filter(|c| !ctx.view_data(c).is_tuner() && c.attack < 2300).map(|c| c.level).collect();
                !ctx.pile(ctx.me, Location::Extra).into_iter().filter_map(|c| c.code).any(|k| ctx.data(k).is(types::SYNCHRO) && ctx.data(k).level > level && adds_up(&levels, ctx.data(k).level - level))
            }
            Some(GENERATION_SHIFT | DESTRUCT_POTION) => {
                // On ours only for what they give; `main_phase` says on which.
                loaded(&ctx).map_or(true, |x| x.1 < 1000)
            }
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let twice = ctx.count_in(ctx.me, Location::Hand, code) >= 2;
        Some(match code {
            BLACK_PTERA => if ctx.my_turn() { 500 } else { 700 },
            DANDYLION => 100,
            SORCIERE => if ctx.in_hand(SORCIERE) { 60 } else { 2900 },
            PHOENIX => if ctx.in_hand(PHOENIX) && !ctx.in_hand(HAND_OF_NEPHTHYS) { 200 } else { 2400 },
            GILASAURUS => 900,
            BABYCERASAURUS => if twice { 500 } else { 1100 },
            NECRO_FLEUR => if twice { 500 } else { 1300 },
            BATTLE_FADER => 1000,
            HAND_OF_NEPHTHYS => if twice { 500 } else { 1500 },
            GOKA => if faces(ctx, ctx.me).iter().any(|c| ctx.is(c, PHOENIX)) { 1700 } else { 500 },
            RAIZA | CAIUS | ZABORG => 1800,
            THESTALOS | MOBIUS => 1500,
            TYTANNIAL if ctx.in_hand(TYTANNIAL) => 150,
            SUPER_CONDUCTOR_TYRANNO if ctx.in_hand(SUPER_CONDUCTOR_TYRANNO) => 400,
            GLOW_UP_BULB | SPORE => 150,
            LONEFIRE_BLOSSOM => 1700,
            DEBRIS_DRAGON => 1600,
            WILD_TORNADO => 300,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !matches!(t.decision.kind, DecisionKind::Idle) {
            return None;
        }
        let fight = before_battle(t);
        let open = !ctx.obs.summon_used;
        if let Some(i) = t.activate(TRADE_IN).or_else(|| t.activate(FOSSIL_DIG)) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(HAND_OF_NEPHTHYS, Location::MonsterZone) {
            return t.pick(i);
        }
        // What brings something destroyed goes before the battle: what it brings attacks.
        if let Some((c, worth)) = loaded(&ctx) {
            let phoenix = ctx.is(c, PHOENIX);
            if worth >= 1000 && !(phoenix && fight) {
                for code in [GENERATION_SHIFT, DESTRUCT_POTION] {
                    if let Some(i) = t.activate(code) {
                        if phoenix {
                            self.returns.set(Some(ctx.obs.turn));
                        }
                        return t.pick_targeting(i, vec![c.at]);
                    }
                }
                let theirs = faces(&ctx, ctx.opp).into_iter().map(|c| ctx.threat(c)).max().unwrap_or(0);
                if worth >= 2000 && worth > theirs {
                    for code in [TRIBUTE_TO_THE_DOOMED, staples::RAIGEKI_BREAK] {
                        if let Some(i) = t.activate(code) {
                            return t.pick_targeting(i, vec![c.at]);
                        }
                    }
                }
            }
        }
        if clearing(&ctx) >= 1500 {
            if let Some(i) = t.activate(staples::DARK_HOLE) {
                return t.pick(i);
            }
        }
        // Gilasaurus: a body that is Tributed at once, or theirs has nobody to call back.
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(GILASAURUS), Some(Location::Hand)) {
            let theirs = ctx.graveyard(ctx.opp).iter().filter(|c| ctx.view_data(c).is_monster()).map(|c| ctx.view_data(c).attack).max();
            let used = open && ctx.monsters(ctx.me).is_empty() && (monarch_in_hand(&ctx) || ctx.in_hand(HAND_OF_NEPHTHYS) && seen(&ctx, PHOENIX) < 2);
            let strikes = theirs.is_none() && fight && ctx.monsters(ctx.opp).is_empty() && !monarch_in_hand(&ctx);
            if strikes || used && theirs.map_or(true, |a| a < 2400) {
                return t.pick(i);
            }
        }
        // Goka burns the Phoenix, who has attacked and comes back.
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(GOKA), Some(Location::Hand)) {
            let fire = faces(&ctx, ctx.me).into_iter().any(|c| ctx.is(c, PHOENIX));
            if fire && !fight {
                self.returns.set(Some(ctx.obs.turn));
                return t.pick(i);
            }
        }
        None
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match card_of(t, c)? {
            GILASAURUS | GOKA => Some(false),
            BLACK_ROSE_DRAGON => Some(rose(&ctx) >= 1500 || ctx.monsters(ctx.opp).iter().all(|c| ctx.battle_stat(c) < 2400)),
            _ => None,
        }
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let up = c.kind == ChoiceKind::NormalSummon;
        let bodies = ctx.monsters(ctx.me).len();
        let free = t.has(ChoiceKind::SpecialSummon) && t.find(ChoiceKind::SpecialSummon, Some(GILASAURUS), Some(Location::Hand)).is_some();
        let exposed = bodies == 0;
        Some(match code {
            HAND_OF_NEPHTHYS => (up && (seen(&ctx, PHOENIX) < 2 || ctx.in_hand(PHOENIX)) && (free || cheapest(&ctx).is_some_and(|b| price(&ctx, b) <= 1700))).then_some(2700.0),
            BABYCERASAURUS if !up || !ready(&ctx) => return None,
            NECRO_FLEUR | BABYCERASAURUS => {
                let turn = if code == NECRO_FLEUR { 2650.0 } else { 2050.0 };
                let stays = destroyer(&ctx) || lies_set(&ctx, REGRETFUL_REBIRTH) || ctx.in_hand(REGRETFUL_REBIRTH);
                if up {
                    (ready(&ctx) && (code == BABYCERASAURUS || seen(&ctx, SORCIERE) < 2)).then_some(turn)
                } else if stays && exposed {
                    Some(1500.0)
                } else {
                    exposed.then_some(if code == BABYCERASAURUS { 500.0 } else { 250.0 })
                }
            }
            // The next turn's Tribute.
            // A body for the next turn's Monarch: the shared rules choose among all of them.
            BLACK_PTERA if monarch_in_hand(&ctx) => return None,
            BLACK_PTERA => if up { None } else if exposed { Some(if monarch_in_hand(&ctx) || ctx.in_hand(HAND_OF_NEPHTHYS) { 950.0 } else { 500.0 }) } else { None },
            DANDYLION => (!up).then_some(1700.0),
            GILASAURUS => if !up { exposed.then_some(300.0) } else if ctx.monsters(ctx.opp).iter().all(|c| ctx.battle_stat(c) < 1400) { Some(1000.0) } else { None },
            GLOW_UP_BULB | SPORE => None,
            DEBRIS_DRAGON if up => {
                // With what he raises he is Black Rose Dragon.
                let raised = ctx.graveyard(ctx.me).into_iter().any(|c| ctx.view_data(c).level == 3 && ctx.view_data(c).is_monster() && ctx.view_data(c).attack <= 500) || faces(&ctx, ctx.me).iter().any(|c| c.level == 3);
                let has = ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, BLACK_ROSE_DRAGON));
                (raised && has && (rose(&ctx) >= 900 || ctx.monsters(ctx.opp).is_empty())).then_some(2750.0)
            }
            DEBRIS_DRAGON => exposed.then_some(1300.0),
            FLYING_KAMAKIRI | MYSTIC_TOMATO if up => {
                // Lost in battle they bring the next one: into a larger monster if need be.
                Some(1450.0)
            }
            HYPER_HAMMERHEAD if up => Some(if ctx.opp_best_attack() >= 1900 { 1950.0 } else { 1500.0 }),
            _ => return None,
        })
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let stat = ctx.battle_stat(target);
        match attacker.code.map(|k| ctx.canonical(k))? {
            // What he does not destroy goes back to the hand.
            HYPER_HAMMERHEAD if !attacker.negated && target.position.face_up && stat >= attacker.attack => {
                let large = ctx.view_data(target).is_extra() || ctx.view_data(target).tributes() > 0;
                Some(if large || !target.position.attack { Outcome::Trade } else { Outcome::Lose })
            }
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = card_of(t, choice)?;
        let falls = falling(t);
        let late = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
        Some(match code {
            GENERATION_SHIFT | DESTRUCT_POTION => {
                if ctx.my_turn() && ctx.obs.chain.is_empty() {
                    return Some(Response::no());
                }
                let fits = |c: &&CardView| c.position.face_up && (code == DESTRUCT_POTION || c.code.is_some_and(|k| seen(&ctx, ctx.canonical(k)) < 3 && !ctx.view_data(c).is_extra()));
                if let Some(c) = falls.filter(fits) {
                    return Some(Response::targeting(if gift(&ctx, c) > 0 { 76.0 } else { 58.0 }, vec![c.at]));
                }
                // The last moment of their turn: Sabersaurus stands there for ours.
                match loaded(&ctx).filter(|(c, w)| fits(c) && *w >= 1000 && !ctx.is(c, NECRO_FLEUR)) {
                    Some((c, _)) if late => Response::targeting(50.0, vec![c.at]),
                    _ => Response::no(),
                }
            }
            CHAIN_WHIRLWIND => if ctx.spell_traps(ctx.opp).len() >= 2 { Response::new(82.0) } else { Response::no() },
            REGRETFUL_REBIRTH => {
                // It falls again in our End Phase, by an effect: until then it stops an attack and is a Tribute.
                let back = ctx.obs.event_cards.iter().filter_map(|(at, k)| ctx.card(*at).and_then(|c| c.code).or(*k)).map(|k| ctx.canonical(k)).collect::<Vec<_>>();
                let gives = back.iter().any(|k| matches!(*k, NECRO_FLEUR | BABYCERASAURUS | PHOENIX | SANGAN | DANDYLION));
                let blocks = !ctx.my_turn() && (ctx.monsters(ctx.me).is_empty() || monarch_in_hand(&ctx));
                if gives { Response::new(70.0) } else if blocks { Response::new(52.0) } else { Response::no() }
            }
            BOTTOMLESS_SHIFTING_SAND => {
                let best = |p: u8| faces(&ctx, p).iter().map(|c| c.attack).max().unwrap_or(0);
                let phoenix = faces(&ctx, ctx.me).iter().any(|c| ctx.is(c, PHOENIX) && c.attack == best(ctx.me));
                if !ctx.my_turn() && best(ctx.opp) >= 1800 && (best(ctx.opp) > best(ctx.me) || phoenix) { Response::new(46.0) } else { Response::no() }
            }
            HAND_OF_NEPHTHYS => Response::no(),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let hint = t.decision.hint;
        let mine = m.at.controller == ctx.me;
        let from = m.at.location;
        let view = ctx.card(m.at);
        let code = m.code.map(|c| ctx.canonical(c));
        if matches!(hint, Hint::Release | Hint::Tribute) && mine {
            let c = view?;
            return Some(if self.borrowed_at(&ctx, c) { 9000.0 } else { -price(&ctx, c) as f64 });
        }
        match asker(t) {
            // Else the strongest: a body that lives through their turn does more than the one that costs nothing.
            Some(FOSSIL_DIG) if mine && from == Location::Deck && ctx.in_hand(HAND_OF_NEPHTHYS) && ctx.monsters(ctx.me).is_empty() && code == Some(GILASAURUS) => Some(9000.0),
            Some(SANGAN) if mine && from == Location::Deck => Some(match code? {
                HAND_OF_NEPHTHYS if !ctx.in_hand(HAND_OF_NEPHTHYS) && seen(&ctx, PHOENIX) < 2 => 3000.0,
                NECRO_FLEUR if destroyer(&ctx) && !ctx.in_hand(NECRO_FLEUR) => 2900.0,
                BLACK_PTERA if monarch_in_hand(&ctx) => 2700.0,
                BATTLE_FADER if !ctx.in_hand(BATTLE_FADER) => 2600.0,
                LONEFIRE_BLOSSOM => 2800.0,
                BABYCERASAURUS if destroyer(&ctx) => 2500.0,
                DEBRIS_DRAGON => 2000.0,
                NECRO_FLEUR => 1800.0,
                BLACK_PTERA => 1500.0,
                GILASAURUS => 1400.0,
                k => ctx.data(k).attack as f64,
            }),
            Some(FLYING_KAMAKIRI) if mine && from == Location::Deck => Some(match code? {
                HAND_OF_NEPHTHYS if !ctx.monsters(ctx.me).is_empty() => 3000.0,
                FLYING_KAMAKIRI => 2000.0,
                BLACK_PTERA => 1800.0,
                _ => 500.0,
            }),
            Some(MYSTIC_TOMATO) if mine && from == Location::Deck => Some(match code? {
                NECRO_FLEUR if destroyer(&ctx) => 3000.0,
                SANGAN => 2500.0,
                MYSTIC_TOMATO => 2000.0,
                NECRO_FLEUR => 1500.0,
                _ => 500.0,
            }),
            Some(LONEFIRE_BLOSSOM) if mine && from == Location::Deck => Some(match code? {
                NECRO_FLEUR if ready(&ctx) && seen(&ctx, SORCIERE) < 2 => 3500.0,
                TYTANNIAL => 3000.0,
                BOTANICAL_LION => 2000.0,
                NECRO_FLEUR => 1500.0,
                _ => 500.0,
            }),
            Some(BABYCERASAURUS) if mine && from == Location::Deck => {
                let tribute = monarch_in_hand(&ctx) && !ctx.obs.summon_used && ctx.my_turn() && !before_battle(t);
                Some(if code == Some(BLACK_PTERA) && tribute { 5000.0 } else { ctx.data(code?).attack as f64 })
            }
            Some(FOOLISH_BURIAL) if mine && from == Location::Deck => Some(match code? {
                DANDYLION => 3000.0,
                GLOW_UP_BULB => 2000.0,
                SPORE => 1500.0,
                _ => 100.0,
            }),
            Some(SORCIERE) if !mine => {
                let k = code?;
                self.borrowed.set(Some(k));
                Some(ctx.data(k).attack as f64)
            }
            Some(DEBRIS_DRAGON) if mine && from == Location::Graveyard => Some(match code? {
                DANDYLION => 3000.0,
                LONEFIRE_BLOSSOM => 2900.0,
                k => if ctx.data(k).level == 3 { 2000.0 } else { 100.0 },
            }),
            Some(SPORE) if mine && hint == Hint::Banish => Some(if ctx.data(code?).level == 3 { 1000.0 } else { 100.0 - ctx.data(code?).attack as f64 / 100.0 }),
            Some(CHAIN_WHIRLWIND | WILD_TORNADO) => {
                let c = view?;
                Some(if mine { if ctx.is(c, WILD_TORNADO) && !c.position.face_up { 300.0 } else { -5000.0 } } else { ctx.threat(c) as f64 })
            }
            Some(GOKA) if hint == Hint::Destroy => Some(if code == Some(PHOENIX) { 5000.0 } else { -(view?.attack as f64) }),
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        match t.decision.subject.map(|c| ctx.canonical(c)) {
            Some(BLACK_ROSE_DRAGON) => Some(rose(&ctx) >= 600),
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let up = |attack: bool| Some(Position { face_up: true, attack });
        match code {
            GILASAURUS | HAND_OF_NEPHTHYS | NECRO_FLEUR | BABYCERASAURUS | BLACK_PTERA | GLOW_UP_BULB | SPORE | DANDYLION | LONEFIRE_BLOSSOM => up(ctx.my_turn() && ctx.main1() && ctx.obs.turn > 1 && ctx.monsters(ctx.opp).is_empty()),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let data = t.ctx.data(code);
        // The Phoenix burns what lies there when he returns; the Tornado waits for that.
        if self.returns.get() == Some(t.ctx.obs.turn) && code != WILD_TORNADO {
            return Some(matches!(code, staples::THREATENING_ROAR | staples::MIRROR_FORCE));
        }
        data.is_trap().then_some(true)
    }
}
