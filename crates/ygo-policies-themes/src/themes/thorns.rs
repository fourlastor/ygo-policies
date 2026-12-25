//! The opponent's hand as the battlefield: cards taken from it, or cards
//! forced into it.
//!
//! Taking: small attackers that cost a card with every hit (White Magical
//! Hat, Don Zaloog, Mefist, Spirit Reaper, Airbellum) want an open field, so
//! a removal is spent on the last blocker before the attack ([`Pilot::opens`]),
//! and Magical Thorn lies face-up before the first card falls. Giving: nothing
//! feeds the opponent without a Greed on the field, and the cards that do are
//! counted together, as one blow ([`feast`]): Greed first, then The Gift of
//! Greed, Disturbance Strategy on the fuller hand, Secret Barrel last. Until
//! that blow kills, only Disturbance Strategy on a full hand is worth its card.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;
use crate::common::battle::wall;

const BELL: u32 = 20228463;
const KOALA: u32 = 69579761;
const ZALOOG: u32 = 76922029;
const HELPOEMER: u32 = 76052811;
const HIRO: u32 = 81863068;
const KYCOO: u32 = 88240808;
const MARSHMALLON: u32 = 31305911;
const MEFIST: u32 = 46820049;
const MIND_ON_AIR: u32 = 66690411;
const MORPHING_JAR: u32 = 33508719;
const TOMATO: u32 = 83011277;
const HUMMINGBIRD: u32 = 54959865;
const SANGAN: u32 = 26202165;
const SASUKE: u32 = 77379481;
const REAPER: u32 = 23205979;
const BUTCHER: u32 = 71107816;
const TRAGOEDIA: u32 = 98777036;
const HAT: u32 = 15150365;
const AIRBELLUM: u32 = 90508760;
const ORC: u32 = 73698349;

const ANTE: u32 = 34236961;
const CARD_DESTRUCTION: u32 = 72892473;
const EXCHANGE: u32 = 5556668;
const FISSURE: u32 = 66788016;
const SMASHING: u32 = 97169186;
const NOBLEMAN: u32 = 71044499;
const BUBBLE_CRASH: u32 = 61622107;
const CHAIN_DESTRUCTION: u32 = 1248895;
const DISTURBANCE: u32 = 77561728;
const DROP_OFF: u32 = 55773067;
const ENERGY_DRAIN: u32 = 56916805;
const GREED: u32 = 89405199;
const HEAVY_SLUMP: u32 = 52417194;
const GALLANTRY: u32 = 69091732;
const MAGIC_DRAIN: u32 = 59344077;
const THORN: u32 = 53119267;
const PENALTY_GAME: u32 = 967928;
const RESPECT_PLAY: u32 = 8951260;
const ROBBIN_GOBLIN: u32 = 88279736;
const SECRET_BARREL: u32 = 27053506;
const TERRIBLE_DEAL: u32 = 69724380;
const GIFT: u32 = 5915629;

fn name(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

/// Copies of a card of ours that lie face-up.
fn shown(ctx: &Ctx, code: u32) -> i32 {
    ctx.spell_traps(ctx.me).into_iter().chain(ctx.monsters(ctx.me)).filter(|c| c.position.face_up && ctx.is(c, code)).count() as i32
}

fn lies(ctx: &Ctx, code: u32) -> bool {
    ctx.set_backrow(ctx.me).iter().any(|c| ctx.is(c, code))
}

fn their_hand(ctx: &Ctx) -> i32 {
    ctx.hand_size(ctx.opp) as i32
}

fn their_field(ctx: &Ctx) -> i32 {
    (ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len()) as i32
}

/// How often this decision offers a card.
fn offered(t: &Turn, code: u32) -> i32 {
    t.choices().filter(|(_, c)| c.kind == ChoiceKind::Activate && c.code().map(|k| t.ctx.canonical(k)) == Some(code)).filter(|(_, c)| t.view(c).map_or(true, |v| !v.position.face_up || v.at.location == Location::Hand)).count() as i32
}

/// What the cards offered now burn this turn, played in the right order.
fn feast(t: &Turn) -> i32 {
    let ctx = &t.ctx;
    let greeds = shown(ctx, GREED) + offered(t, GREED);
    let gifts = offered(t, GIFT);
    let full = their_hand(ctx) + 2 * gifts;
    let drawn = 2 * gifts + offered(t, DISTURBANCE) * full;
    500 * greeds * drawn + 200 * offered(t, SECRET_BARREL) * (full + their_field(ctx))
}

/// A card of their hand for every hit: what one more is worth to us.
fn hit_gain(ctx: &Ctx) -> f64 {
    if their_hand(ctx) == 0 { 0.0 } else { 700.0 + 500.0 * shown(ctx, THORN) as f64 + 600.0 * shown(ctx, ROBBIN_GOBLIN) as f64 }
}

/// What we lose with a body that is Tributed.
fn body(ctx: &Ctx, card: &CardView) -> f64 {
    match name(ctx, card) {
        HELPOEMER => 5000.0,
        SANGAN => -200.0,
        BELL | HAT | REAPER | HUMMINGBIRD => 300.0,
        TOMATO => 500.0,
        SASUKE => 200.0,
        ORC if !card.position.attack => 500.0,
        _ if ctx.view_data(card).level >= 5 => card.attack as f64 * 1.3,
        _ => card.attack as f64 * 0.65,
    }
}

#[derive(Clone, Default)]
pub struct Pilot {
    /// The turn, and the damage that Greed will do in its End Phase.
    fed: (u32, i32),
    /// Penalty Game!: no Spell or Trap this turn, instead of no draw.
    silence: bool,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

impl Pilot {
    fn their_end(ctx: &Ctx) -> bool {
        !ctx.my_turn() && ctx.phase() == Some(Phase::End)
    }

    fn pending(&self, ctx: &Ctx) -> i32 {
        if self.fed.0 == ctx.obs.turn { self.fed.1 } else { 0 }
    }

    fn feed(&mut self, ctx: &Ctx, cards: i32) {
        self.fed = (ctx.obs.turn, self.pending(ctx) + 500 * cards * shown(ctx, GREED));
    }

    /// The next card of the feast, when it is worth beginning one.
    fn course(&self, t: &Turn) -> Option<u32> {
        let ctx = &t.ctx;
        let due = self.pending(ctx);
        let left = ctx.opp_lp() - due;
        if left <= 0 {
            return None;
        }
        let greeds = shown(ctx, GREED);
        if feast(t) >= left {
            return [GREED, GIFT, DISTURBANCE, SECRET_BARREL].into_iter().find(|c| offered(t, *c) > 0);
        }
        let hand = their_hand(ctx);
        // Not the end yet: a full hand drawn anew, and the largest barrels.
        if offered(t, DISTURBANCE) > 0 && greeds > 0 && hand >= 4 && 500 * greeds * hand >= 2000 {
            return Some(DISTURBANCE);
        }
        if offered(t, GIFT) > 0 && greeds >= 2 && left <= 1000 * greeds + 2500 {
            return Some(GIFT);
        }
        if offered(t, SECRET_BARREL) > 0 && (hand + their_field(ctx) >= 9 || left <= 200 * (hand + their_field(ctx)) + 1000) {
            return Some(SECRET_BARREL);
        }
        None
    }

    /// The last blocker falls to a removal, and everybody hits.
    fn opens(t: &Turn) -> Option<usize> {
        let ctx = &t.ctx;
        let theirs = ctx.monsters(ctx.opp);
        let hits: f64 = ctx
            .monsters(ctx.me)
            .into_iter()
            .filter(|c| ctx.can_attack(c) && c.position.face_up && !matches!(name(ctx, c), BUTCHER | SASUKE))
            .map(|c| c.attack as f64 + if matches!(name(ctx, c), HAT | ZALOOG | MEFIST | REAPER | AIRBELLUM) { hit_gain(ctx) } else { 0.0 })
            .sum();
        if theirs.len() != 1 || !ctx.main1() || hits < 1400.0 || ctx.obs.turn == 1 {
            return None;
        }
        let last = theirs[0];
        // One that falls in battle needs no card.
        let beaten = last.position.face_up && ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c) && c.attack > ctx.battle_stat(last)).count() > 0;
        if beaten && hits < 3000.0 {
            return None;
        }
        let by = |code: u32| t.activate(code).filter(|_| ctx.reaches(last, code, code == NOBLEMAN, true));
        if last.position.face_up { by(FISSURE).or_else(|| by(SMASHING)) } else { by(NOBLEMAN) }
    }

    /// The highest Level we can show for Ante.
    fn high_card(ctx: &Ctx) -> u32 {
        ctx.hand().into_iter().map(|c| ctx.view_data(c)).filter(|d| d.is_monster()).map(|d| d.level).max().unwrap_or(0)
    }

    /// The monster of ours in battle that Energy Drain would save.
    fn drains(ctx: &Ctx) -> Option<CardRef> {
        let more = 200 * their_hand(ctx);
        let (attacker, target) = (ctx.battle_attacker()?, ctx.battle_target());
        let (ours, theirs) = if attacker.at.controller == ctx.me { (attacker, target) } else { (target?, Some(attacker)) };
        let good = ours.position.attack && match theirs {
            None => ours.attack + more >= ctx.opp_lp() || more >= 1200,
            Some(other) => ours.attack <= ctx.battle_stat(other) && ours.attack + more > ctx.battle_stat(other),
        };
        good.then_some(ours.at)
    }

    /// Flip monsters whose effect is worth turning them up now.
    fn unveils(&self, ctx: &Ctx, code: u32) -> bool {
        let (greeds, hand) = (shown(ctx, GREED), their_hand(ctx));
        let left = ctx.opp_lp() - self.pending(ctx);
        match code {
            KOALA => hand >= 3 || 400 * hand >= left,
            HIRO => greeds >= 1,
            MORPHING_JAR if greeds > 0 => 2500 * greeds >= left && ctx.my_lp() > 2500 * greeds,
            MORPHING_JAR => ctx.hand_size(ctx.me) <= 1,
            _ => true,
        }
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        match (choice.kind, code) {
            (ChoiceKind::Activate, GIFT | DISTURBANCE | SECRET_BARREL) if ctx.my_turn() && ctx.obs.chain.is_empty() => self.course(t) != Some(code),
            (ChoiceKind::Activate, CARD_DESTRUCTION) if shown(ctx, GREED) > 0 => {
                let (ours, theirs) = (ctx.hand_size(ctx.me) as i32 - 1, their_hand(ctx));
                !(theirs >= ours + 3 || 500 * shown(ctx, GREED) * theirs >= ctx.opp_lp() - self.pending(ctx) && ctx.my_lp() > 500 * shown(ctx, GREED) * ours)
            }
            (ChoiceKind::Activate, ANTE) => Self::high_card(ctx) < if their_hand(ctx) <= 2 { 6 } else { 7 },
            (ChoiceKind::Activate, EXCHANGE) => {
                let best = ctx.hand().into_iter().map(|c| name(ctx, c)).filter(|c| *c != EXCHANGE).map(|c| staples::value(c).unwrap_or(1000)).max().unwrap_or(9000);
                their_hand(ctx) < 2 || best > 1700
            }
            (ChoiceKind::ChangePosition, code) if matches!(code, KOALA | HIRO | MORPHING_JAR) => t.view(choice).map_or(false, |v| !v.position.face_up) && !self.unveils(ctx, code),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            GREED => if shown(ctx, GREED) + i32::from(lies(ctx, GREED)) == 0 { 2300 } else { 1500 },
            DISTURBANCE => 1600,
            GIFT => 1100,
            SECRET_BARREL => 1400,
            THORN => if shown(ctx, THORN) == 0 { 1900 } else { 1200 },
            ZALOOG => 2000,
            KYCOO => 1900,
            HAT | REAPER => 1600,
            MEFIST | HELPOEMER | AIRBELLUM => 1700,
            BUTCHER => 1700,
            SASUKE => if shown(ctx, GREED) > 0 { 1700 } else { 800 },
            HUMMINGBIRD => 700 + 200 * their_hand(ctx),
            KOALA | HIRO => 1400,
            BELL => 1200,
            MIND_ON_AIR => 500,
            ANTE => 1300,
            EXCHANGE | CHAIN_DESTRUCTION | RESPECT_PLAY => 900,
            DROP_OFF | TERRIBLE_DEAL | GALLANTRY | MAGIC_DRAIN => 1500,
            PENALTY_GAME | BUBBLE_CRASH | HEAVY_SLUMP | ENERGY_DRAIN => 1000,
            ROBBIN_GOBLIN => 1500,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate_from(HUMMINGBIRD, Location::MonsterZone) {
            return t.pick(i);
        }
        // The high card is shown before it is Summoned.
        if let Some(i) = t.activate(ANTE) {
            return t.pick(i);
        }
        for code in [THORN, GREED, ROBBIN_GOBLIN, GALLANTRY] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        // Whoever feeds or burns by being turned up.
        let turned = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && t.view(c).map_or(false, |v| !v.position.face_up && matches!(name(&ctx, v), KOALA | HIRO | MORPHING_JAR)));
        if let Some(i) = turned {
            if t.view(t.choice(i)).map_or(false, |v| name(&ctx, v) == HIRO) {
                self.feed(&ctx, 3);
            }
            return t.pick(i);
        }
        if let Some(code) = self.course(t) {
            if let Some(i) = t.activate(code) {
                match code {
                    GIFT => self.feed(&ctx, 2),
                    DISTURBANCE => self.feed(&ctx, their_hand(&ctx)),
                    _ => {}
                }
                return t.pick(i);
            }
        }
        if ctx.obs.summon_used || t.find(ChoiceKind::NormalSummon, None, None).is_none() {
            if let Some(i) = Self::opens(t) {
                return t.pick(i);
            }
            let attacks = ctx.main1() && ctx.monsters(ctx.me).iter().any(|c| ctx.can_attack(c));
            if attacks && !ctx.set_backrow(ctx.opp).is_empty() {
                if let Some(i) = t.activate(PENALTY_GAME) {
                    self.silence = true;
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = t.activate(EXCHANGE) {
            return t.pick(i);
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        let normal = choice.kind == ChoiceKind::NormalSummon;
        let data = ctx.data(code);
        let theirs = wall(ctx);
        let open = ctx.monsters(ctx.opp).is_empty();
        let hand = their_hand(ctx);
        // Battle damage: an open field, or somebody weaker in Attack Position.
        let hits = |attack: i32| open || ctx.monsters(ctx.opp).iter().any(|c| c.position.attack && c.attack < attack);
        let clears = ctx.monsters(ctx.opp).len() == 1 && [FISSURE, SMASHING].iter().any(|c| ctx.in_hand(*c) || lies(ctx, *c)) && ctx.monsters(ctx.opp)[0].position.face_up;
        // The first turn has no battle: a small hitter would only be hit.
        let first = ctx.obs.turn == 1;
        let stands = data.attack as f64 - if theirs > data.attack { (theirs - data.attack) as f64 * 1.5 } else { 0.0 };
        Some(match code {
            ZALOOG | HAT | MEFIST | HELPOEMER if data.tributes() > 0 => {
                if !normal {
                    return Some(None);
                }
                let cost = ctx.monsters(ctx.me).into_iter().map(|c| body(ctx, c)).min_by(f64::total_cmp)?;
                let more = if code == HELPOEMER { if ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, HELPOEMER)) { 300.0 } else { 1000.0 } } else if hits(data.attack) { hit_gain(ctx) + 300.0 } else { 0.0 };
                let score = data.attack as f64 + more - cost;
                (score > 900.0).then_some(score)
            }
            ZALOOG | HAT if normal && first => Some(data.attack as f64 - 600.0),
            ZALOOG | HAT if normal => Some(if hits(data.attack) || clears { data.attack as f64 + hit_gain(ctx) } else { stands }),
            ZALOOG => (!open && theirs > 1400 && !clears).then_some(800.0),
            HAT => (!open && theirs > 1000 && !clears).then_some(500.0),
            AIRBELLUM if normal => Some(if !first && (open || clears) { 1600.0 + hit_gain(ctx) } else { stands }),
            REAPER if normal => if (open || clears) && hand > 0 && ctx.obs.turn > 1 { Some(900.0 + hit_gain(ctx)) } else { None },
            REAPER => Some(if ctx.monsters(ctx.me).is_empty() { if first { 1700.0 } else { 1350.0 } } else { 800.0 }),
            KYCOO if normal => Some(stands + if hits(1800) { 150.0 } else { 0.0 }),
            BUTCHER if normal => Some(stands - if shown(ctx, GREED) == 0 && open { 300.0 } else { 0.0 }),
            SASUKE if normal => if hits(1000) && shown(ctx, GREED) > 0 && hand <= 5 { Some(1000.0 + 500.0 * (7 - hand) as f64 * shown(ctx, GREED) as f64) } else { None },
            SASUKE => Some(600.0),
            BELL if normal => None,
            BELL => Some(if theirs <= 1850 { 1500.0 } else { 900.0 }),
            MIND_ON_AIR => None,
            HUMMINGBIRD if normal => Some(400.0 + 350.0 * hand as f64),
            HUMMINGBIRD => Some(300.0),
            KOALA | HIRO | MORPHING_JAR | MARSHMALLON if normal => None,
            KOALA => Some(1600.0),
            HIRO => Some(if shown(ctx, GREED) > 0 || lies(ctx, GREED) { 1700.0 } else { 900.0 }),
            MARSHMALLON => Some(1500.0),
            MORPHING_JAR => Some(if ctx.hand_size(ctx.me) <= 3 { 1400.0 } else { 700.0 }),
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = &t.ctx;
        let hits = ctx.my_turn() && ctx.main1() && ctx.monsters(ctx.opp).is_empty();
        match ctx.canonical(code) {
            BELL | MARSHMALLON => Some(Position::FACE_UP_DEFENSE),
            REAPER if !hits => Some(Position::FACE_UP_DEFENSE),
            HAT | ZALOOG if !hits && !ctx.my_turn() && ctx.opp_best_attack() >= ctx.data(code).attack => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = &t.ctx;
        let code = name(ctx, card);
        if !card.position.face_up && matches!(code, KOALA | HIRO | MORPHING_JAR) {
            return self.unveils(ctx, code);
        }
        !matches!(code, BELL | MARSHMALLON)
    }

    /// Nobody feeds them for nothing: without a Greed the others hit, and the
    /// feeders only for the end of the duel.
    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let feeds = |c: &Choice| matches!(c.code().map(|k| ctx.canonical(k)), Some(SASUKE | BUTCHER));
        if shown(&ctx, GREED) > 0 || !ctx.monsters(ctx.opp).is_empty() || t.find_where(|c| c.kind == ChoiceKind::Attack && feeds(c)).is_none() {
            return None;
        }
        let sum: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
        if sum >= ctx.opp_lp() || ctx.opp_lp() <= 3600 || their_hand(&ctx) >= 7 {
            return None;
        }
        if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::Attack && !feeds(c)) {
            return t.pick(i);
        }
        let i = t.find(ChoiceKind::EnterMain2, None, None).or_else(|| t.find(ChoiceKind::EndTurn, None, None))?;
        t.pick(i)
    }

    /// Helpoemer is there to fall: from the Graveyard he takes a card a turn.
    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let more = target.attack - attacker.attack;
        let falls = ctx.is(attacker, HELPOEMER) && target.position.face_up && target.position.attack && more > 0 && more <= 1000 && ctx.my_lp() > more + 2000 && !ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, HELPOEMER));
        falls.then_some(Outcome::Trade)
    }

    fn attack_trick(&self, ctx: &Ctx, _: &CardView) -> i32 {
        if lies(ctx, ENERGY_DRAIN) && !ctx.wasted(ENERGY_DRAIN) && their_hand(ctx) >= 2 { 200 * their_hand(ctx) } else { 0 }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = &t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let hand = their_hand(ctx);
        let link = ctx.obs.chain.last().filter(|link| link.controller == ctx.opp);
        let doomed = link.map_or(false, |link| link.targets.contains(&at));
        let spell = link.map(|link| ctx.canonical(link.code)).filter(|c| ctx.data(*c).is_spell());
        Some(match code {
            GREED | THORN | ROBBIN_GOBLIN if ctx.card(at).map_or(false, |c| c.position.face_up) => return None,
            // Before they draw, or before our own turn begins.
            GREED => if Self::their_end(ctx) || self.course(t) == Some(GREED) || spell.is_some() && ctx.hand_size(ctx.me) > 0 || doomed { Response::new(94.0) } else { Response::no() },
            THORN => if Self::their_end(ctx) || !ctx.my_turn() && hand > 0 && spell.is_some() { Response::new(73.0) } else { Response::no() },
            GIFT | DISTURBANCE | SECRET_BARREL => {
                // In their turn once the draw is made; in answer to a
                // removal, what still counts.
                let hour = ctx.my_turn() || matches!(ctx.phase(), Some(Phase::Draw | Phase::Standby | Phase::Main1 | Phase::Main2));
                let last = doomed && (code == SECRET_BARREL || shown(ctx, GREED) > 0);
                if hour && self.course(t) == Some(code) || last {
                    match code {
                        GIFT => self.feed(ctx, 2),
                        DISTURBANCE => self.feed(ctx, hand),
                        _ => {}
                    }
                    Response::new(92.0)
                } else {
                    Response::no()
                }
            }
            ZALOOG | HAT | MEFIST | REAPER | AIRBELLUM | KYCOO | HELPOEMER | BUTCHER | SASUKE | KOALA | HIRO | MORPHING_JAR => Response::new(120.0),
            GALLANTRY => Response::new(78.0),
            DROP_OFF => Response::new(90.0),
            HEAVY_SLUMP => Response::new(95.0),
            BUBBLE_CRASH => {
                let ours = ctx.hand_size(ctx.me) as usize + ctx.monsters(ctx.me).len() + ctx.spell_traps(ctx.me).len();
                if hand + their_field(ctx) >= 8 && ours <= 6 { Response::new(85.0) } else { Response::no() }
            }
            TERRIBLE_DEAL => if ctx.my_lp() > 2500 && (hand >= 2 || hand == 1 && shown(ctx, THORN) > 0) { Response::new(76.0) } else { Response::no() },
            MAGIC_DRAIN => match spell {
                Some(c) => Response::new(if staples::value(c).unwrap_or(1000) >= 1800 { 88.0 } else { 75.0 }),
                None => Response::no(),
            },
            PENALTY_GAME => {
                self.silence = false;
                if Self::their_end(ctx) || doomed { Response::new(58.0) } else { Response::no() }
            }
            RESPECT_PLAY => if Self::their_end(ctx) && (ctx.in_hand(ANTE) || ctx.in_hand(EXCHANGE)) { Response::new(30.0) } else { Response::no() },
            CHAIN_DESTRUCTION => {
                let prey = ctx.obs.event_cards.iter().find(|(r, c)| r.controller == ctx.opp && c.map_or(false, |c| ctx.data(c).level <= 4 && !ctx.data(c).is_extra() && !ctx.data(c).is(types::TOKEN)));
                prey.map_or_else(Response::no, |(r, _)| Response::targeting(45.0, vec![*r]))
            }
            ENERGY_DRAIN => Self::drains(ctx).map_or_else(Response::no, |ours| Response::targeting(80.0, vec![ours])),
            _ => return None,
        })
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = &t.ctx;
        let mine = |code: u32| t.choices().any(|(_, c)| c.description >> 20 == code as u64);
        if mine(PENALTY_GAME) {
            return Some(usize::from(self.silence));
        }
        // The card in the hand, and the Deck only when there is none.
        mine(ZALOOG).then(|| usize::from(their_hand(ctx) == 0)).filter(|i| *i < t.decision.choices.len())
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = &t.ctx;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let hint = t.decision.hint;
        let code = member.code.map(|c| ctx.canonical(c));
        if member.at.controller != ctx.me {
            return None;
        }
        let code = code?;
        match (source, member.at.location) {
            (Some(ANTE), Location::Hand) => Some(if ctx.data(code).is_monster() { 100.0 * ctx.data(code).level as f64 } else { 0.0 }),
            (_, Location::MonsterZone) if matches!(hint, Hint::Tribute | Hint::Release) => Some(-body(ctx, ctx.card(member.at)?)),
            (Some(TOMATO), Location::Deck) => {
                let open = ctx.monsters(ctx.opp).is_empty() || ctx.my_turn() && ctx.opp_best_attack() < 1400;
                Some(match code {
                    ZALOOG => if open { 3000.0 } else { 2000.0 },
                    REAPER => if open { 2400.0 } else { 2800.0 },
                    TOMATO => 2300.0,
                    SANGAN => 1900.0,
                    _ => return None,
                })
            }
            (Some(SANGAN), Location::Deck) => Some(match code {
                TRAGOEDIA => 2900.0,
                ZALOOG => 2600.0,
                REAPER => if ctx.opp_best_attack() > 1500 { 2700.0 } else { 2200.0 },
                HAT => 2000.0,
                _ => return None,
            }),
            _ => None,
        }
    }

    fn set_spell_trap(&self, _: &Turn, code: u32) -> Option<bool> {
        matches!(code, GREED | GIFT | DISTURBANCE | SECRET_BARREL | THORN | DROP_OFF | TERRIBLE_DEAL | GALLANTRY | MAGIC_DRAIN | PENALTY_GAME | HEAVY_SLUMP | BUBBLE_CRASH | ENERGY_DRAIN | ROBBIN_GOBLIN | CHAIN_DESTRUCTION).then_some(true)
    }
}

