//! The `x-sabers` theme: two X-Sabers that stand bring Faultroll out of the
//! hand, and he brings back a fallen one every turn.
//!
//! The hand-made pilot of the archetype lies below; here is what it does not
//! know of these lists. The lines of a turn are the shared planner's, told what
//! Faultroll, Ragigura and Gottoms' Emergency Call bring ([`CARDS`],
//! [`Mine::steps`]). At One With the Sword goes on the X-Saber that stands
//! alone, before the others are Summoned, where 800 ATK turn a battle. Sword of
//! Sparkles goes on who surely wins, and stays in the Graveyard. The small
//! Tuners are Summoned for a line, or as Faultroll's second body; else the best
//! attacker that lives.
use crate::shared::planner::{self, Body, By, Card, Deck, Gain, State, Step, World};
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::CardData;
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::x_saber::XSaber;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardView, Choice, ChoiceKind, Location, Phase};
use ygo_policies::staples;

const FAULTROLL: u32 = 51808422;
const AIRBELLUM: u32 = 90508760;
const PASHUUL: u32 = 23093604;
const PALOMURO: u32 = 96099959;
const RAGIGURA: u32 = 87292536;
const FULHELMKNIGHT: u32 = 78422252;
const AXEL: u32 = 53100061;
const URUZ: u32 = 26993374;
const HYUNLEI: u32 = 2203790;
const CALL: u32 = 13504844;
const SLASH: u32 = 11052544;
const AT_ONE: u32 = 6112401;
const SPARKLES: u32 = 48447192;
const VEIL: u32 = 12735388;
const RIBBON: u32 = 37534148;

const SET_X_SABER: u16 = 0x100d;

fn saber(d: &CardData) -> bool {
    d.is_monster() && d.in_set(SET_X_SABER)
}

fn small(d: &CardData) -> bool {
    saber(d) && d.level <= 4
}

/// Our face-up X-Sabers.
fn sabers<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && saber(ctx.view_data(c))).collect()
}

/// What an attacker has to beat, best guess for one that lies face-down.
fn stat(ctx: &Ctx, card: &CardView) -> i32 {
    if card.known() { ctx.battle_stat(card) } else { 1500 }
}

/// An X-Saber of ours destroys something in battle this turn.
fn wins(ctx: &Ctx, more: i32) -> bool {
    let theirs = ctx.monsters(ctx.opp);
    sabers(ctx).iter().filter(|c| ctx.can_attack(c)).any(|c| theirs.iter().any(|v| stat(ctx, v) < c.attack + more && !ctx.battle_proof(v)))
}

const CARDS: &[Card] = &[
    Card::new(FAULTROLL, By::Hand).when(|w, s| s.field.iter().filter(|b| saber(w.ctx.data(b.code))).count() >= 2),
    Card::new(FAULTROLL, By::Field).gives(Gain::Calls(Location::Graveyard, small)),
    Card::new(RAGIGURA, By::Summon).when(|w, s| s.grave.iter().any(|c| saber(w.ctx.data(*c)))).gives(Gain::Worth(450)),
];

/// What the planner cannot know of this deck.
#[derive(Clone)]
struct Mine;

impl Deck for Mine {
    fn cards(&self) -> &'static [Card] {
        CARDS
    }

    /// The Trap that lies Set counts for a line: it is offered, or nobody
    /// stands yet for whom it could be.
    fn begins(&self, t: &Turn, _: &World, s: &mut State) {
        let ctx = t.ctx;
        let lies = ctx.set_backrow(ctx.me).iter().any(|c| ctx.is(c, CALL));
        if lies && (t.activate(CALL).is_some() || sabers(&ctx).is_empty() && ctx.obs.turn > 2) {
            s.spells.push(CALL);
        }
    }

    /// Gottoms' Emergency Call: two of the Graveyard.
    fn steps(&self, w: &World, s: &State, out: &mut Vec<(Step, State)>) {
        if !s.spells.contains(&CALL) || s.zones < 2 || !s.field.iter().any(|b| saber(w.ctx.data(b.code))) {
            return;
        }
        let dead: Vec<u32> = planner::distinct(&s.grave).into_iter().filter(|c| saber(w.ctx.data(*c))).collect();
        for (i, a) in dead.iter().enumerate() {
            for b in &dead[i..] {
                let mut next = s.clone();
                if !next.take_grave(*a) || !next.take_grave(*b) {
                    continue;
                }
                if let Some(k) = next.spells.iter().position(|c| *c == CALL) {
                    next.spells.remove(k);
                }
                w.enter(&mut next, *a, true);
                w.enter(&mut next, *b, true);
                out.push((Step::new(CALL, By::Spell).takes(*a).takes(*b), next));
            }
        }
    }

    fn held(&self, _: &World, s: &State, code: u32) -> Option<f64> {
        match code {
            // He is played as soon as two stand.
            FAULTROLL => Some(if s.field.len() + s.hand.len() >= 3 { 750.0 } else { 500.0 }),
            PALOMURO | AXEL | PASHUUL => Some(300.0),
            _ => None,
        }
    }

    fn made(&self, w: &World, s: &mut State, code: u32, _: &[Body]) {
        if code == HYUNLEI {
            s.bonus += 480.0 * w.theirs.saturating_sub(w.foes.len()).min(3) as f64;
        }
    }
}

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    planner::planned(Mine, Layers(vec![Box::<Pilot>::default(), Box::<XSaber>::default()]))
}

impl Pilot {
    /// X-Sabers of our Graveyard worth a zone.
    fn fallen(ctx: &Ctx) -> usize {
        ctx.graveyard(ctx.me).iter().filter(|c| saber(ctx.view_data(c)) && ctx.view_data(c).attack >= 1000).count()
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        let from = choice.at().map(|at| at.location);
        let fights = ctx.main1() && t.has(ChoiceKind::EnterBattle);
        match code {
            // Its price is a monster and the next draw.
            SPARKLES if from == Some(Location::Graveyard) => true,
            SPARKLES => !fights || !wins(&ctx, 0),
            VEIL if t.planning() => !fights,
            // It destroys one face-up card for each attacker, ours too.
            SLASH => {
                let slashers = sabers(&ctx).iter().filter(|c| c.position.attack).count();
                let theirs: Vec<i32> = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| c.position.face_up).map(|c| ctx.threat(c)).collect();
                slashers == 0 || theirs.len() < slashers || theirs.iter().max().map_or(true, |m| *m < 1000)
            }
            RIBBON if t.planning() => !fights || !sabers(&ctx).iter().any(|c| c.position.attack),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Before another stands beside him.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) {
            if let Some(i) = t.activate(AT_ONE) {
                let alone = sabers(&ctx).into_iter().find(|c| ctx.can_attack(c));
                if alone.is_some() && wins(&ctx, 800) {
                    return t.pick(i);
                }
            }
        }
        // Two more attackers, and Faultroll's key.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) && Self::fallen(&ctx) >= 2 && ctx.free_monster_zones(ctx.me) >= 2 {
            if let Some(i) = t.activate(CALL) {
                return t.pick(i);
            }
        }
        // It rises again on our side only.
        if let Some(i) = t.activate_from(RIBBON, Location::Hand) {
            let bearer = sabers(&ctx).into_iter().filter(|c| c.position.attack).max_by_key(|c| ctx.threat(c));
            if let Some(bearer) = bearer {
                return t.pick_targeting(i, vec![bearer.at]);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let data = ctx.data(code);
        if !saber(data) || data.tributes() > 0 {
            return None;
        }
        let up = sabers(&ctx).len();
        let key = ctx.in_hand(FAULTROLL) && up == 1 && ctx.free_monster_zones(ctx.me) >= 2;
        if choice.kind != ChoiceKind::NormalSummon {
            return None;
        }
        let theirs = ctx.monsters(ctx.opp);
        let best = theirs.iter().map(|c| stat(&ctx, c)).max().unwrap_or(0);
        let attack = data.attack as f64;
        if key {
            return Some(Some(2500.0 + attack / 10.0));
        }
        Some(match code {
            PALOMURO | AXEL | PASHUUL => None,
            RAGIGURA => ctx.graveyard(ctx.me).iter().any(|c| saber(ctx.view_data(c))).then_some(1900.0),
            // A direct hit costs them a card of the hand.
            AIRBELLUM if theirs.is_empty() && ctx.obs.turn > 1 => Some(2320.0),
            // An attack stopped, and a body brought back.
            FULHELMKNIGHT if best >= 1300 => Some(1500.0),
            _ if data.attack > best && ctx.obs.turn > 1 => Some(2100.0 + attack / 10.0),
            _ => return None,
        })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        match ctx.canonical(choice.code()?) {
            AT_ONE => {
                // 800 ATK for the one who stands alone, in the battle it turns.
                let turned = |ours: &CardView, his: &CardView| ours.attack <= his.attack && ours.attack + 800 > his.attack;
                let good = match ctx.incoming_attack() {
                    Some((a, Some(b))) => b.position.attack && turned(b, a),
                    _ => false,
                };
                Some(if good { Response::new(90.0) } else { Response::no() })
            }
            // Their turn: before the last X-Saber is gone, against an attack,
            // or as it ends, when the two can attack next.
            CALL if !ctx.my_turn() => {
                if Self::fallen(&ctx) < 2 || ctx.free_monster_zones(ctx.me) < 2 {
                    return None;
                }
                let ours = sabers(&ctx);
                let last = !ours.is_empty() && ours.iter().all(|c| t.hostile_top().matches(|link| staples::doomed(&ctx, link, c.at)));
                let struck = ctx.incoming_attack().is_some_and(|(a, b)| ours.len() == 1 && b.map_or(true, |b| saber(ctx.view_data(b)) && a.attack >= ctx.battle_stat(b)));
                Some(if last { Response::new(85.0) } else if struck { Response::new(70.0) } else if ctx.phase() == Some(Phase::End) { Response::new(60.0) } else { Response::no() })
            }
            // His kill goes on top of their Deck: a card for a card.
            URUZ => {
                let big = ctx.obs.event_cards.iter().filter(|(at, _)| at.controller == ctx.opp).filter_map(|(_, c)| *c).any(|c| ctx.data(ctx.canonical(c)).level >= 5 && !ctx.data(ctx.canonical(c)).is_extra());
                Some(if big { Response::new(100.0) } else { Response::no() })
            }
            _ => None,
        }
    }
}
