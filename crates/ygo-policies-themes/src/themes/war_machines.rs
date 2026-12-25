//! The `war-machines` theme: Machina Gearframe, Machina Fortress and Cyber
//! Dragon, and around them five sets of parts.
//!
//! What wins is the same in every list: Cyber Dragon while our field is
//! empty, Gearframe who finds Fortress, and Fortress for the card of the hand
//! that is worth least there. [`Engine`] plays it, and stands under the
//! pilots of the other Machine themes too. Over it stand the parts: Photon
//! Generator Unit once both "Cyber Dragons" have attacked, Flint Missile on a
//! monster of theirs that wears Flint, KA-2 Des Scissors on the highest Level
//! he beats, Machina Soldier who brings Fortress for nothing. Fortress is
//! not paid with three other cards, a Union attacks before it rides, and
//! Machina Peacekeeper is Set: destroyed, she finds Gearframe.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::machina::Machina;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member};
use ygo_policies::{staples, tactics};
use crate::common::battle::{after_battle, before_battle, wall};
use crate::common::choices::{asker, card_of};
use crate::common::copies::seen;
use crate::common::field::faces;
use crate::common::machina::{machine, Engine};

// CODES
const CYBER_DINOSAUR: u32 = 39439590;
const CYBER_DRAGON: u32 = 70095154;
const CYBER_DRAGON_ZWEI: u32 = 5373478;
const CYBER_LASER_DRAGON: u32 = 4162088;
const DELTA_TRI: u32 = 12079734;
const EVOLUTION_BURST: u32 = 52875873;
const FLINT: u32 = 75560629;
const FLINT_LOCK: u32 = 83812099;
const FLINT_MISSILE: u32 = 16437822;
const HEAVY_MECH_SUPPORT_PLATFORM: u32 = 23265594;
const HIDDEN_ARMORY: u32 = 52105192;
const KA_2_DES_SCISSORS: u32 = 52768103;
const MACHINA_FORTRESS: u32 = 5556499;
const MACHINA_GEARFRAME: u32 = 42940404;
const MACHINA_PEACEKEEPER: u32 = 78349103;
const NEEDLE_BURROWER: u32 = 98162242;
const OVERLOAD_FUSION: u32 = 3659803;
const PHOTON_GENERATOR_UNIT: u32 = 66607691;
const PROTO_CYBER_DRAGON: u32 = 26439287;
const TIME_MACHINE: u32 = 80987696;
const TRIGON: u32 = 48568432;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Engine>::default(), Box::<Machina>::default(), Box::<ygo_policies::decks::cyber::Cyber>::default()]))
}

/// Goes by the name of Cyber Dragon as it stands on our field.
fn named_cyber_dragon(ctx: &Ctx, card: &CardView) -> bool {
    card.position.face_up && (ctx.is(card, CYBER_DRAGON) || ctx.is(card, PROTO_CYBER_DRAGON))
}

/// What Photon Generator Unit is paid with: two "Cyber Dragons" of ours, the
/// weakest first.
fn generator_cost<'a>(ctx: &Ctx<'a>, renamed: bool) -> Option<Vec<&'a CardView>> {
    let mut two: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| named_cyber_dragon(ctx, c) || (renamed && ctx.is(c, CYBER_DRAGON_ZWEI))).collect();
    two.sort_by_key(|c| c.attack);
    two.truncate(2);
    (two.len() == 2 && seen(ctx, CYBER_LASER_DRAGON) - ctx.count_in(ctx.me, Location::Hand, CYBER_LASER_DRAGON) - ctx.count_in(ctx.me, Location::Graveyard, CYBER_LASER_DRAGON) < 2).then_some(two)
}

/// A monster of theirs only Cyber Laser Dragon is sure to take.
fn laser_target<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    faces(ctx, ctx.opp).into_iter().filter(|c| c.attack.max(c.defense) >= 2400 && ctx.reaches(c, CYBER_LASER_DRAGON, true, true)).max_by_key(|c| ctx.threat(c))
}


impl Pilot {
    /// Photon Generator Unit, from the hand or Set.
    fn generator(&self, t: &Turn) -> Option<(usize, Vec<CardRef>)> {
        let ctx = t.ctx;
        let i = t.activate(PHOTON_GENERATOR_UNIT)?;
        let two = generator_cost(&ctx, true)?;
        Some((i, two.iter().map(|c| c.at).collect()))
    }

    /// The highest Level a monster that burns for Levels beats now.
    fn burned<'a>(&self, ctx: &Ctx<'a>, attacker: &CardView) -> Option<&'a CardView> {
        faces(ctx, ctx.opp)
            .into_iter()
            .filter(|target| target.level > 0 && matches!(tactics::default_outcome(ctx, attacker, target, 0), Outcome::Win { trick: false }))
            .max_by_key(|target| (target.level, ctx.threat(target)))
    }
}

/// Burn for the Level of what they destroy in battle.
fn burns(code: u32) -> bool {
    matches!(code, KA_2_DES_SCISSORS | NEEDLE_BURROWER)
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        match (c.kind, card_of(t, c)) {
            // Flint may have come to a monster of ours, who then cannot attack.
            (ChoiceKind::Activate, Some(FLINT_MISSILE)) => {
                faces(&ctx, ctx.opp).is_empty() || (before_battle(t) && ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.position.attack && c.attack > 0 && !ctx.can_attack(c)))
            }
            // Everything else we control goes with it, so it comes over a poor field.
            (ChoiceKind::Activate, Some(OVERLOAD_FUSION)) => {
                let lost: i32 = ctx.monsters(ctx.me).iter().map(|c| c.attack.max(0)).sum();
                let fuel = ctx.graveyard(ctx.me).iter().filter(|c| machine(&ctx, c)).count() as i32;
                let named = ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, CYBER_DRAGON) || ctx.is(c, CYBER_DRAGON_ZWEI));
                !named || !before_battle(t) || fuel * 800 < 3200 || fuel * 800 < lost + 1500
            }
            // Answered in `main_phase` and `battle`.
            (ChoiceKind::Activate, Some(PHOTON_GENERATOR_UNIT)) => t.decision.kind == DecisionKind::Idle && (generator_cost(&ctx, true).is_none() || (before_battle(t) && laser_target(&ctx).is_none())),
            (ChoiceKind::Activate, Some(CYBER_LASER_DRAGON)) => laser_target(&ctx).is_none(),
            // Its attackers stay at home for it.
            (ChoiceKind::Activate, Some(EVOLUTION_BURST)) => {
                let stopped = ctx.opp_best_attack() >= ctx.my_best_attack();
                before_battle(t) && !stopped
            }
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if laser_target(&ctx).is_some() || after_battle(t) {
            // One that stands before our attackers, or two that have attacked.
            let strong = ctx.opp_best_attack() >= ctx.my_best_attack();
            if let Some((i, two)) = self.generator(t).filter(|_| strong || after_battle(t)) {
                return t.pick_targeting(i, two);
            }
        }
        if let (Some(i), Some(target)) = (t.activate_from(CYBER_LASER_DRAGON, Location::MonsterZone), laser_target(&ctx)) {
            return t.pick_targeting(i, vec![target.at]);
        }
        // He takes the name for the turn: a Spell shown, the third "Cyber Dragon".
        if t.activate(PHOTON_GENERATOR_UNIT).is_some() && generator_cost(&ctx, false).is_none() && generator_cost(&ctx, true).is_some() {
            if let Some(i) = t.activate_from(CYBER_DRAGON_ZWEI, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        // Heavy Mech Support Platform: 500 ATK where they win a battle.
        if let Some(i) = t.activate_from(HEAVY_MECH_SUPPORT_PLATFORM, Location::MonsterZone) {
            let own = t.choice(i).at();
            let holders = faces(&ctx, ctx.me).into_iter().filter(|c| Some(c.at) != own && machine(&ctx, c));
            let wins = |c: &CardView, more: i32| {
                let stronger = CardView { attack: c.attack + more, ..c.clone() };
                faces(&ctx, ctx.opp).iter().filter(|target| matches!(tactics::default_outcome(&ctx, &stronger, target, 0), Outcome::Win { trick: false })).count()
            };
            let holder = if before_battle(t) {
                holders.filter(|c| ctx.can_attack(c) && wins(c, 500) > wins(c, 0)).max_by_key(|c| (burns(ctx.canonical(c.code.unwrap_or(0))), c.attack))
            } else {
                holders.max_by_key(|c| c.attack)
            };
            if let Some(holder) = holder {
                return t.pick_targeting(i, vec![holder.at]);
            }
        }
        None
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // KA-2 Des Scissors and Needle Burrower go for the highest Level.
        let blow = t
            .choices()
            .filter(|(i, c)| c.kind == ChoiceKind::Attack && t.fresh(*i) && card_of(t, c).map_or(false, burns))
            .filter_map(|(i, c)| t.view(c).and_then(|attacker| self.burned(&ctx, attacker)).map(|target| (target.level, i, target.at)))
            .max_by_key(|(level, _, _)| *level);
        if let Some((_, i, target)) = blow {
            return t.pick_targeting(i, vec![target]);
        }
        // Both have attacked: Cyber Laser Dragon attacks a third time.
        let waiting = t.choices().any(|(_, c)| c.kind == ChoiceKind::Attack && t.view(c).map_or(false, |v| named_cyber_dragon(&ctx, v) || ctx.is(v, CYBER_DRAGON_ZWEI)));
        let open = ctx.monsters(ctx.opp).iter().all(|c| ctx.battle_stat(c) < 2400);
        if open && (!waiting || tactics::plan_attack(self, t).is_none()) {
            if let Some((i, two)) = self.generator(t) {
                return t.pick_targeting(i, two);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        if c.kind != ChoiceKind::NormalSummon {
            let gearframe = ctx.left(MACHINA_GEARFRAME) > 0 && !ctx.in_hand(MACHINA_GEARFRAME);
            return match code {
                // A wall that pays for itself: destroyed, she finds Gearframe.
                MACHINA_PEACEKEEPER => Some(Some(if gearframe { 1900.0 } else { 700.0 })),
                // Face-down they do nothing.
                KA_2_DES_SCISSORS | FLINT_LOCK => Some(None),
                _ => None,
            };
        }
        Some(match code {
            // They come the turn they burn.
            KA_2_DES_SCISSORS if before_battle(t) => {
                let attack = ctx.attack_once_up(code);
                let level = faces(&ctx, ctx.opp).iter().filter(|c| ctx.battle_stat(c) < attack && !ctx.battle_proof(c)).map(|c| c.level).max().unwrap_or(0);
                if level > 0 { Some(2000.0 + 400.0 * level as f64) } else { return None }
            }
            // Destroyed she finds Gearframe.
            MACHINA_PEACEKEEPER => None,
            // He holds out under Flint and brings it to their best monster.
            FLINT_LOCK => {
                let flint = ctx.in_hand(FLINT) || ctx.spell_traps(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, FLINT));
                let wall = wall(&ctx);
                if wall < ctx.attack_once_up(code) || flint { Some(1700.0) } else { return None }
            }
            // On a Machine that attacks she is worth 500 ATK and a destruction.
            HEAVY_MECH_SUPPORT_PLATFORM if before_battle(t) && faces(&ctx, ctx.me).iter().any(|c| machine(&ctx, c) && c.attack >= 1800) => Some(1500.0),
            // Under Trigon he wins his battles, and each brings something back.
            DELTA_TRI if ctx.in_hand(TRIGON) || faces(&ctx, ctx.me).iter().any(|c| ctx.is(c, TRIGON)) => Some(2000.0),
            // The second "Cyber Dragon" beside the first.
            PROTO_CYBER_DRAGON | CYBER_DRAGON_ZWEI if ctx.in_hand(PHOTON_GENERATOR_UNIT) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, PHOTON_GENERATOR_UNIT)) => {
                if faces(&ctx, ctx.me).iter().any(|c| named_cyber_dragon(&ctx, c)) { Some(3000.0) } else { return None }
            }
            _ => return None,
        })
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        Some(match card_of(t, c)? {
            // In answer to what would take one of the two anyway.
            PHOTON_GENERATOR_UNIT => {
                let two = match generator_cost(&ctx, true) {
                    Some(two) => two.iter().map(|c| c.at).collect::<Vec<_>>(),
                    None => return Some(Response::no()),
                };
                let lost = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp).map_or(false, |link| two.iter().any(|at| staples::doomed(&ctx, link, *at)));
                Response::targeting(if lost { 90.0 } else { 0.0 }, two)
            }
            CYBER_DINOSAUR => Response::new(80.0),
            // Ours that fell in battle comes back at once: a body, and Fortress
            // takes another card with him the next time.
            TIME_MACHINE => {
                let fallen = |player: u8| ctx.obs.event_cards.iter().filter(|(at, _)| at.controller == player).filter_map(|(_, code)| *code).map(|code| ctx.canonical(code)).max_by_key(|code| ctx.data(*code).attack);
                match (fallen(ctx.me), fallen(ctx.opp)) {
                    (Some(ours), theirs) if (ctx.data(ours).attack >= 1400 || ours == MACHINA_FORTRESS) && theirs.map_or(true, |c| ctx.data(c).attack <= ctx.data(ours).attack) => Response::new(95.0),
                    (None, Some(_)) => Response::no(),
                    _ => return None,
                }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(m.code?);
        let ours = m.at.controller == ctx.me;
        match (asker(t), t.decision.hint) {
            // What we no longer need where theirs is not to be had.
            (Some(FLINT), _) if m.at.location == Location::MonsterZone => {
                let view = ctx.card(m.at)?;
                Some(if ours { -(view.attack as f64) } else { 1000.0 + view.attack as f64 })
            }
            (Some(CYBER_LASER_DRAGON | FLINT_MISSILE), _) if m.at.location == Location::MonsterZone => {
                let view = ctx.card(m.at)?;
                Some(if ours { -1000.0 - view.attack as f64 } else { ctx.threat(view) as f64 })
            }
            (Some(HIDDEN_ARMORY), Hint::AddToHand) => Some(if code == FLINT { 3000.0 } else { 1000.0 }),
            // All Machines of the Graveyard, none of the field.
            (Some(OVERLOAD_FUSION), Hint::FusionMaterial | Hint::Banish) => Some(if m.at.location == Location::Graveyard { 1000.0 } else { -1000.0 }),
            (Some(DELTA_TRI), _) if ctx.data(code).is(types::UNION) => Some(if code == TRIGON { 2000.0 } else { 1000.0 }),
            _ => None,
        }
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        asker(t) == Some(OVERLOAD_FUSION)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        // Set, it answers in their turn; a second one waits in the hand.
        (ctx.canonical(code) == PHOTON_GENERATOR_UNIT).then(|| !ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, PHOTON_GENERATOR_UNIT)))
    }
}
