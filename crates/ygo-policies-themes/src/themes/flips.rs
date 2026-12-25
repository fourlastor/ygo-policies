//! Flips: monsters that lie face-down and act when they are turned up.
//!
//! The wheel is the heart of three of the lists: Swarm of Scarabs, Swarm of Locusts, Stealth Bird, Des Lacooda, Golem
//! Sentry and Medusa Worm act each time they are Flip Summoned and turn themselves face-down again, every turn, and in
//! between they lie behind whatever keeps attacks away. The true Flip monsters are turned up when there is something for
//! them to take, by hand, by Book of Taiyou or by Desert Sunlight. The Clowns turn the other way: they act when their
//! battle position changes, which Stumbling, Zero Gravity and No Entry!! do for them.
use ygo_policies::agent::{value, Response, Strategy, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Phase};
use crate::common::battle::before_battle;

const BLADE_RABBIT: u32 = 58268433;
const BOOK_OF_TAIYOU: u32 = 38699854;
const BOWGANIAN: u32 = 52090844;
const BRAIN_JACKER: u32 = 40267580;
const CRASS_CLOWN: u32 = 93889755;
const CREATURE_SWAP: u32 = 31036355;
const DARK_ROOM_OF_NIGHTMARE: u32 = 85562745;
const DESERT_SUNLIGHT: u32 = 93747864;
const DES_KOALA: u32 = 69579761;
const DES_LACOODA: u32 = 2326738;
const DREAM_CLOWN: u32 = 13215230;
const GOLEM_SENTRY: u32 = 52323207;
const GRAVITY_BIND: u32 = 85742772;
const INVADER_OF_THE_THRONE: u32 = 3056267;
const JOWLS_OF_DARK_DEMISE: u32 = 5257687;
const LADY_ASSAILANT_OF_FLAMES: u32 = 90147755;
const LEVEL_LIMIT_AREA_B: u32 = 3136426;
const MAGICAL_MERCHANT: u32 = 32362575;
const MAN_EATER_BUG: u32 = 54652250;
const MEDUSA_WORM: u32 = 2694423;
const MORPHING_JAR: u32 = 33508719;
const NIGHTMARES_STEELCAGE: u32 = 58775978;
const NIGHT_ASSAILANT: u32 = 16226786;
const NO_ENTRY: u32 = 60306104;
const N_4_STARRED_LADYBUG_OF_DOOM: u32 = 83994646;
const PRINCESS_OF_TSURUGI: u32 = 51371017;
const SHADOW_SPELL: u32 = 29267084;
const SLATE_WARRIOR: u32 = 78636495;
const STEALTH_BIRD: u32 = 3510565;
const STUMBLING: u32 = 34646691;
const SWARM_OF_LOCUSTS: u32 = 41872150;
const SWARM_OF_SCARABS: u32 = 15383415;
const SWORDS_OF_CONCEALING_LIGHT: u32 = 12923641;
const SWORDS_OF_REVEALING_LIGHT: u32 = 72302403;
const THREATENING_ROAR: u32 = 36361633;
const WABOKU: u32 = 12607053;
const ZERO_GRAVITY: u32 = 83133491;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

const PATIENT: bool = false;
const SAVES_REBORN: bool = true;
/// What a Flip Summon must take to be made.
const ENOUGH: i32 = 900;

/// They turn themselves face-down again.
fn wheel(code: u32) -> bool {
    matches!(code, SWARM_OF_SCARABS | SWARM_OF_LOCUSTS | STEALTH_BIRD | DES_LACOODA | GOLEM_SENTRY | MEDUSA_WORM)
}

/// They act on a change of their battle position: to Defense, the last one to Attack.
fn clown(code: u32) -> bool {
    matches!(code, DREAM_CLOWN | BLADE_RABBIT | CRASS_CLOWN)
}

fn name(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |k| ctx.canonical(k))
}

/// The best target of theirs for an effect of this card.
fn prey<'a>(ctx: &Ctx<'a>, by: u32, destroys: bool, backrow: bool) -> Option<&'a CardView> {
    let cards = if backrow { ctx.spell_traps(ctx.opp) } else { ctx.monsters(ctx.opp) };
    cards.into_iter().filter(|c| ctx.reaches(c, by, true, destroys)).max_by_key(|c| ctx.threat(c))
}

/// What turning this monster face-up brings, where a card is some 1500; `None`: not one of those that act.
fn turned(t: &Turn, code: u32) -> Option<i32> {
    let ctx = t.ctx;
    let best = |destroys: bool, backrow: bool| prey(&ctx, code, destroys, backrow).map_or(0, |c| ctx.threat(c).max(1000));
    let extra = if ctx.face_up_on_field(ctx.me, DARK_ROOM_OF_NIGHTMARE) { 300 } else { 0 };
    let burn = |damage: i32| if damage + extra >= ctx.opp_lp() { 100_000 } else if damage == 0 { 0 } else { damage + extra + 200 };
    Some(match code {
        SWARM_OF_SCARABS | MEDUSA_WORM | MAN_EATER_BUG | NIGHT_ASSAILANT => best(true, false),
        GOLEM_SENTRY => best(false, false),
        SWARM_OF_LOCUSTS => best(true, true),
        STEALTH_BIRD => burn(1000),
        DES_LACOODA => 1300,
        DES_KOALA => burn(400 * ctx.hand_size(ctx.opp) as i32),
        PRINCESS_OF_TSURUGI => burn(500 * ctx.spell_traps(ctx.opp).len() as i32),
        LADY_ASSAILANT_OF_FLAMES => burn(800),
        BRAIN_JACKER => ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, code, true, false)).map(|c| ctx.threat(c) + 300).max().unwrap_or(0),
        // Theirs until the end of the turn: to attack with, or to pay with.
        JOWLS_OF_DARK_DEMISE => if before_battle(t) { best(false, false) } else { 0 },
        // She changes places with the monster she takes, and not during a battle.
        INVADER_OF_THE_THRONE => (best(false, false) - 700).max(0),
        N_4_STARRED_LADYBUG_OF_DOOM => ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.level == 4).map(|c| ctx.threat(c)).sum(),
        MORPHING_JAR => {
            let (ours, theirs) = (ctx.hand_size(ctx.me) as i32, ctx.hand_size(ctx.opp) as i32);
            (theirs - ours) * 500 + 900
        }
        MAGICAL_MERCHANT => 1000,
        SLATE_WARRIOR => if before_battle(t) { 1200 } else { 0 },
        _ => return None,
    })
}

/// Our face-down monsters that would act if a card of ours turned them up now, and what they would bring.
fn waiting<'a>(t: &Turn<'a>) -> Vec<(i32, &'a CardView)> {
    let ctx = t.ctx;
    ctx.monsters(ctx.me)
        .into_iter()
        .filter(|c| !c.position.face_up)
        .map(|c| (name(&ctx, c), c))
        // The wheel acts only when it is Flip Summoned.
        .filter(|(code, _)| !wheel(*code))
        .filter_map(|(code, c)| turned(t, code).map(|worth| (worth, c)))
        .filter(|(worth, _)| *worth >= ENOUGH)
        .collect()
}

/// What keeps their attacks away.
fn sheltered(ctx: &Ctx) -> bool {
    [GRAVITY_BIND, LEVEL_LIMIT_AREA_B, SWORDS_OF_REVEALING_LIGHT, SWORDS_OF_CONCEALING_LIGHT, NIGHTMARES_STEELCAGE].iter().any(|c| ctx.face_up_on_field(ctx.me, *c))
}

/// They do nothing when an attack turns them up and destroys them: something must stop the attack, or turn them up first.
fn covered(ctx: &Ctx) -> bool {
    sheltered(ctx) || ctx.monsters(ctx.opp).is_empty() && ctx.hand_size(ctx.opp) == 0
        || ctx.spell_traps(ctx.me).iter().any(|c| [DESERT_SUNLIGHT, WABOKU, THREATENING_ROAR, BOOK_OF_TAIYOU, SHADOW_SPELL].iter().any(|k| ctx.is(c, *k)))
}

/// Our Clowns that would act on a change of all battle positions.
fn clowns(ctx: &Ctx, both: bool) -> usize {
    ctx.monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up)
        .filter(|c| match name(ctx, c) {
            DREAM_CLOWN | BLADE_RABBIT => c.position.attack,
            CRASS_CLOWN => both && !c.position.attack,
            _ => false,
        })
        .count()
}

impl Pilot {
    /// A face-down monster worth a Flip Summon now.
    fn flip(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let best = t
            .choices()
            .filter(|(i, c)| c.kind == ChoiceKind::ChangePosition && t.fresh(*i))
            .filter_map(|(i, c)| t.view(c).filter(|v| !v.position.face_up).map(|v| (i, name(&ctx, v))))
            .filter_map(|(i, code)| turned(t, code).map(|worth| (worth, i)))
            .max()
            .filter(|(worth, _)| *worth >= ENOUGH);
        t.pick(best?.1)
    }

    /// The wheel turns itself down again once it has acted.
    fn hide(&self, t: &mut Turn) -> Option<usize> {
        let index = t.find_where(|c| {
            c.kind == ChoiceKind::Activate && c.code().is_some_and(|k| wheel(t.ctx.canonical(k))) && c.at().is_some_and(|at| at.location == Location::MonsterZone)
        })?;
        t.pick(index)
    }

    /// The Clowns act as their position is changed by hand, once a turn.
    fn tumble(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let index = t.find_where(|c| {
            c.kind == ChoiceKind::ChangePosition
                && t.view(c).is_some_and(|v| {
                    v.position.face_up
                        && match name(&ctx, v) {
                            code @ (DREAM_CLOWN | BLADE_RABBIT) => v.position.attack && prey(&ctx, code, true, false).is_some_and(|p| ctx.threat(p) >= 900),
                            CRASS_CLOWN => !v.position.attack && prey(&ctx, CRASS_CLOWN, false, false).is_some_and(|p| ctx.threat(p) >= 900),
                            _ => false,
                        }
                })
        })?;
        t.pick(index)
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|k| ctx.canonical(k)) else { return false };
        match choice.kind {
            // Nothing opposite: it waits.
            ChoiceKind::ChangePosition => {
                let Some(card) = t.view(choice) else { return false };
                let open = ctx.monsters(ctx.opp).is_empty() && before_battle(t);
                !card.position.face_up && turned(t, code).is_some_and(|worth| worth < ENOUGH) && !(open && card.attack >= 1000)
            }
            ChoiceKind::Activate => match code {
                BOOK_OF_TAIYOU => waiting(t).is_empty(),
                CREATURE_SWAP => {
                    let ours = ctx.monsters(ctx.me).into_iter().map(|c| value(self, &ctx, None, Some(c))).min().unwrap_or(5000);
                    let theirs = ctx.monsters(ctx.opp).into_iter().map(|c| ctx.threat(c)).min().unwrap_or(0);
                    theirs < ours + 700
                }
                _ => false,
            },
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            SWARM_OF_SCARABS | MEDUSA_WORM => 2300,
            STEALTH_BIRD => 2200,
            SWARM_OF_LOCUSTS | DES_LACOODA => 1900,
            GOLEM_SENTRY => 2000,
            BRAIN_JACKER => 2200,
            DES_KOALA => 1000 + 200 * ctx.hand_size(ctx.opp) as i32,
            NIGHT_ASSAILANT => 1500,
            DREAM_CLOWN | BLADE_RABBIT => 1900,
            STUMBLING => if ctx.face_up_on_field(ctx.me, STUMBLING) { 200 } else { 1800 },
            _ => return None,
        })
    }

    fn patient(&self) -> bool {
        PATIENT
    }
    fn saves_reborn(&self) -> bool {
        SAVES_REBORN
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [DARK_ROOM_OF_NIGHTMARE, STUMBLING] {
            if !ctx.face_up_on_field(ctx.me, code) {
                if let Some(i) = t.activate(code) {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = self.flip(t) {
            return Some(i);
        }
        if let Some(i) = self.tumble(t) {
            return Some(i);
        }
        if let Some(i) = self.hide(t) {
            return Some(i);
        }
        let best = waiting(t).into_iter().max_by_key(|(worth, _)| *worth).map(|(_, c)| c.at);
        if let (Some(i), Some(at)) = (t.activate(BOOK_OF_TAIYOU), best) {
            return t.pick_targeting(i, vec![at]);
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let theirs = ctx.monsters(ctx.opp);
        let threat = ctx.opp_best_attack();
        // The first to lie there is one that may be attacked.
        let first = ctx.monsters(ctx.me).is_empty() && !sheltered(&ctx) && threat > 0;
        let quiet = if first { 0.0 } else { 700.0 };
        let bait = if first { 700.0 } else { 0.0 };
        match code {
            _ if clown(code) => {
                let stumble = ctx.face_up_on_field(ctx.me, STUMBLING) && !ctx.effects_drained();
                let acts = stumble && code != CRASS_CLOWN && prey(&ctx, code, true, false).is_some();
                Some(if up { Some(if acts { 4000.0 } else if threat < ctx.data(code).attack { 1700.0 } else { 900.0 }) } else { Some(1000.0) })
            }
            SWARM_OF_SCARABS | MEDUSA_WORM => Some((!up).then_some(1900.0 + quiet + if theirs.is_empty() { 0.0 } else { 300.0 })),
            STEALTH_BIRD => Some((!up).then_some(1950.0 + quiet)),
            SWARM_OF_LOCUSTS => Some((!up).then_some(1700.0 + quiet)),
            DES_LACOODA => Some((!up).then_some(1650.0 + quiet)),
            GOLEM_SENTRY => Some((!up).then_some(1800.0 + quiet)),
            MAN_EATER_BUG | NIGHT_ASSAILANT => Some((!up).then_some(1700.0 + bait)),
            DES_KOALA => Some((!up).then_some(1300.0 + 250.0 * ctx.hand_size(ctx.opp) as f64)),
            PRINCESS_OF_TSURUGI => Some((!up).then_some(1200.0 + 300.0 * ctx.spell_traps(ctx.opp).len() as f64)),
            LADY_ASSAILANT_OF_FLAMES => Some((!up).then_some(1500.0)),
            BRAIN_JACKER => Some((!up).then_some(if covered(&ctx) { 2650.0 } else { 1500.0 })),
            JOWLS_OF_DARK_DEMISE | INVADER_OF_THE_THRONE => Some((!up).then_some(if covered(&ctx) { 2100.0 } else { 1400.0 })),
            N_4_STARRED_LADYBUG_OF_DOOM | MAGICAL_MERCHANT => Some((!up).then_some(1600.0 + bait / 2.0)),
            MORPHING_JAR => Some((!up).then_some((ctx.hand_size(ctx.me) <= 3).then_some(1900.0)).flatten()),
            SLATE_WARRIOR => Some(Some(if up { if threat < 1900 { 2000.0 } else { 800.0 } } else { 1900.0 })),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        // What turns up again next turn lies there; the Clowns have their own rule.
        let code = name(&t.ctx, card);
        !(wheel(code) || clown(code))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let on_field = choice.at().is_some_and(|at| at.location == Location::MonsterZone);
        let aim = |destroys: bool, backrow: bool| Response::targeting(120.0, prey(&ctx, code, destroys, backrow).map(|c| c.at).into_iter().collect());
        Some(match code {
            SWARM_OF_SCARABS | MEDUSA_WORM | MAN_EATER_BUG | NIGHT_ASSAILANT | DREAM_CLOWN | BLADE_RABBIT if on_field => aim(true, false),
            GOLEM_SENTRY | CRASS_CLOWN | BRAIN_JACKER | JOWLS_OF_DARK_DEMISE | INVADER_OF_THE_THRONE => aim(false, false),
            SWARM_OF_LOCUSTS => aim(true, true),
            STEALTH_BIRD | DES_LACOODA | DES_KOALA | NIGHT_ASSAILANT | BOWGANIAN | MAGICAL_MERCHANT => Response::new(120.0),
            // Turned up at the end of their turn, or before an attack that would only destroy them.
            DESERT_SUNLIGHT | BOOK_OF_TAIYOU => {
                let gain: i32 = waiting(t).into_iter().map(|(worth, _)| worth).sum();
                let when = !ctx.my_turn() && (ctx.phase() == Some(Phase::End) || ctx.battle_attacker().is_some());
                let need = if code == DESERT_SUNLIGHT { 1000 } else { 1300 };
                if gain >= need && (when || gain >= 100_000) && ctx.obs.chain.is_empty() {
                    let best = waiting(t).into_iter().max_by_key(|(worth, _)| *worth).map(|(_, c)| c.at);
                    if code == DESERT_SUNLIGHT { Response::new(80.0) } else { Response::targeting(70.0, best.into_iter().collect()) }
                } else {
                    Response::no()
                }
            }
            NO_ENTRY | ZERO_GRAVITY => {
                let acts = clowns(&ctx, code == ZERO_GRAVITY).min(ctx.monsters(ctx.opp).len());
                let theirs = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack && c.attack >= 1200).count();
                let attack = !ctx.my_turn() && ctx.battle_attacker().is_some_and(|a| a.at.controller == ctx.opp) && ctx.obs.chain.is_empty();
                let hurts = ctx.incoming_attack().is_some_and(|(a, target)| ctx.attack_hurts(a, target));
                if acts > 0 && ctx.obs.chain.is_empty() && (attack || ctx.my_turn() && ctx.phase() == Some(Phase::Main1)) || attack && hurts && theirs >= 1 { Response::new(85.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(member.code?);
        if member.at.controller != ctx.me {
            return None;
        }
        let card = ctx.card(member.at);
        match t.decision.hint {
            Hint::Discard => match code {
                NIGHT_ASSAILANT if ctx.graveyard(ctx.me).iter().any(|c| turned(t, name(&ctx, c)).is_some() && !wheel(name(&ctx, c)) && !ctx.is(c, NIGHT_ASSAILANT)) => Some(6000.0),
                STUMBLING if ctx.face_up_on_field(ctx.me, STUMBLING) => Some(3000.0),
                _ => None,
            },
            // A Flip monster that lies face-up has done its work.
            Hint::Release | Hint::Tribute if member.at.location == Location::MonsterZone => {
                let card = card?;
                let done = card.position.face_up && !wheel(code) && turned(t, code).is_some();
                Some(if done { 5000.0 - card.attack as f64 } else { -(value(self, &ctx, Some(code), Some(card)) as f64) })
            }
            Hint::Control if card.is_some() => {
                let card = card?;
                let done = card.position.face_up && !wheel(code) && turned(t, code).is_some();
                Some(if done { 5000.0 } else { -(value(self, &ctx, Some(code), Some(card)) as f64) })
            }
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        Some(match ctx.canonical(code) {
            STUMBLING | DARK_ROOM_OF_NIGHTMARE | SWORDS_OF_CONCEALING_LIGHT => false,
            BOOK_OF_TAIYOU => false,
            _ => return None,
        })
    }
}
