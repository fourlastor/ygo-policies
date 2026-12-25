//! Red Dragon Archfiend: a Level 5 monster that comes for nothing and a
//! Level 3 Tuner beside it.
//!
//! Vice Dragon, Oracle of the Sun and Cyber Dragon come only while the
//! opponent alone has a monster, so nothing else is Summoned before them, and
//! with a Tuner in the hand the field is left empty for them.  The Tricky
//! comes at any time and throws away what the Graveyard wants.  The Dragon
//! destroys our monsters that did not attack, so nothing is Summoned to wait
//! beside him; what lays their field in Defense Position is played before he
//! comes.  Two small Tuners make him Red Nova Dragon, Majestic Dragon and a
//! Level 1 monster Majestic Red Dragon, and Assault Mode Activate a second
//! attack.
//!
//! The lines of a turn are the shared planner's ([`planner`]); the rules here
//! are for the turns without one.

use crate::shared::planner::{self, Body, By, Card, Deck, Gain, Planner, State, World};
use ygo_policies::agent::{Hostile, Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;

const DRAGON: u32 = 70902743;
const ASSAULT_DRAGON: u32 = 77336644;
const RED_NOVA: u32 = 97489701;
const MAJESTIC_RED: u32 = 67030233;
const MAJESTIC_STAR: u32 = 7841112;
const STARDUST: u32 = 44508094;
const COLOSSAL: u32 = 23693634;
const ASSAULT_STARDUST: u32 = 61257789;
const ASSAULT_COLOSSAL: u32 = 38898779;
const BLACK_ROSE: u32 = 73580471;
const TRISHULA: u32 = 52687916;
const MIST_WURM: u32 = 27315304;
const CHAOS_KING: u32 = 36407615;
const HIGHLANDER: u32 = 75326861;

const VICE: u32 = 54343893;
const ORACLE: u32 = 42280216;
const CYBER: u32 = 70095154;
const TRICKY: u32 = 14778250;
const DARK_RESONATOR: u32 = 97021916;
const CREATION: u32 = 5780210;
const FLARE: u32 = 13708425;
const BARRIER: u32 = 89127526;
const ASCATOR: u32 = 78275321;
const SUPAY: u32 = 78552773;
const APPRENTICE: u32 = 40048324;
const SPROCKET: u32 = 61632317;
const BULB: u32 = 67441435;
const MAJESTIC_DRAGON: u32 = 21159309;
const BUG: u32 = 44341034;
const TUNINGWARE: u32 = 92676637;
const FADER: u32 = 19665973;
const SANGAN: u32 = 26202165;
const BERSERKER: u32 = 43014054;

const ASSAULT_MODE: u32 = 80280737;
const EARTHQUAKE: u32 = 82828051;
const CONCEALING: u32 = 12923641;
const RED_SCREEN: u32 = 18634367;
const GRACEFUL_REVIVAL: u32 = 98273947;
const FIRES: u32 = 46173679;
const ENGINE: u32 = 15576074;
const ONE_FOR_ONE: u32 = 2295440;
const FOOLISH: u32 = 81439173;
const HAND_DESTRUCTION: u32 = 74519184;
const DARK_CORE: u32 = 70231910;

const CARDS: &[Card] = &[
    // Face-up it gives a Level 1 Tuner back while the Dragon stands.
    Card::new(RED_SCREEN, By::Spell).when(|_, s| s.stands(DRAGON)).gives(Gain::Calls(Location::Graveyard, |d| d.is_tuner() && d.level == 1)).planned(),
    // 2000 ATK until the evening, for 2000 of our Life Points.
    Card::new(BERSERKER, By::Material).gives(Gain::Strength(2000)),
    Card::new(BERSERKER, By::Material).gives(Gain::Worth(-1300)),
];

/// What the lines of a turn are made of here, besides the cards that the
/// planner knows (the free bodies, Creation Resonator, Dark Bug, The Tricky).
#[derive(Clone, Default)]
pub struct Red;

impl Deck for Red {
    fn cards(&self) -> &'static [Card] {
        CARDS
    }

    fn begins(&self, _: &Turn, w: &World, s: &mut State) {
        if w.ctx.face_up_on_field(w.ctx.me, RED_SCREEN) {
            s.spells.push(RED_SCREEN);
        }
    }

    fn held(&self, _: &World, s: &State, code: u32) -> Option<f64> {
        let copies = s.hand.iter().filter(|c| **c == code).count();
        Some(match code {
            // Drawn, they pay for The Tricky.
            ASSAULT_DRAGON | ASSAULT_STARDUST | ASSAULT_COLOSSAL => 50.0,
            BARRIER | SPROCKET | SUPAY | BULB => 350.0,
            MAJESTIC_DRAGON => 250.0,
            VICE | ORACLE | CYBER | DARK_RESONATOR | FLARE | CREATION if copies == 1 => 650.0,
            _ => return None,
        })
    }

    fn stands(&self, w: &World, _: &State, b: &Body) -> Option<f64> {
        Some(match b.code {
            // The deck is built on him: with him Creation Resonator is free,
            // and two small Tuners are Red Nova Dragon.
            DRAGON => 3400.0,
            RED_NOVA => 5200.0 + 0.3 * (b.attack - 3500) as f64,
            // The Dragon is back in the evening.
            MAJESTIC_RED => 3800.0,
            planner::SCRAP_DRAGON => 2500.0,
            // Half of what is printed on him.
            VICE => 150.0 + 0.2 * b.attack as f64,
            _ if w.ctx.data(b.code).is(types::TOKEN) || b.code == FADER => 80.0,
            _ => return None,
        })
    }

    fn made(&self, w: &World, s: &mut State, code: u32, _: &[Body]) {
        // It takes the ATK of the strongest that lies face-up.
        if code == MAJESTIC_RED {
            let more = w.foes.iter().skip(s.gone).filter(|f| f.up).map(|f| f.attack).max().unwrap_or(0);
            if let Some(b) = s.field.last_mut() {
                b.attack += more;
            }
        }
    }

    fn first(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate(ENGINE) {
            return t.pick(i);
        }
        // Their field in Defense Position, for the Dragon to burn.
        let (hides, turns) = (t.activate(CONCEALING), t.activate(EARTHQUAKE));
        if (hides.is_some() || turns.is_some()) && Self::burns(t) {
            let up = upright(&ctx);
            let towers = up.iter().any(|c| c.attack >= 3000);
            if up.len() >= 2 || towers || ctx.monsters(ctx.opp).len() >= 3 {
                if let Some(i) = hides {
                    return t.pick(i);
                }
            }
            if let Some(i) = turns {
                return t.pick(i);
            }
        }
        None
    }
}

impl Red {
    /// Will the Dragon attack this turn?
    fn burns(t: &Turn) -> bool {
        let ctx = t.ctx;
        attack_to_come(t) && (dragon(&ctx).is_some_and(|c| ctx.can_attack(c)) || Planner::new(Red).line(t).is_some_and(|l| l.end.field.iter().any(|b| b.code == DRAGON && b.able)))
    }
}

/// The turns without a line.
#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    planner::planned(Red, Pilot)
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |code| ctx.canonical(code))
}

fn hand_has(ctx: &Ctx, pred: impl Fn(u32) -> bool) -> bool {
    ctx.hand().iter().any(|c| pred(code_of(ctx, c)))
}

fn hand_count(ctx: &Ctx, pred: impl Fn(u32) -> bool) -> usize {
    ctx.hand().iter().filter(|c| pred(code_of(ctx, c))).count()
}

fn in_grave(ctx: &Ctx, pred: impl Fn(u32) -> bool) -> bool {
    ctx.graveyard(ctx.me).iter().any(|c| pred(code_of(ctx, c)))
}

fn in_extra(ctx: &Ctx, code: u32) -> bool {
    ctx.count_in(ctx.me, Location::Extra, code) > 0
}

fn in_deck(ctx: &Ctx, code: u32) -> bool {
    ctx.count_in(ctx.me, Location::Deck, code) > 0
}

/// Level 5, for nothing, while the opponent alone has a monster.
fn free_body(code: u32) -> bool {
    matches!(code, VICE | ORACLE | CYBER)
}

fn tuner(ctx: &Ctx, code: u32, level: u32) -> bool {
    let data = ctx.data(code);
    code != 0 && data.is_monster() && data.is_tuner() && data.level == level && code != MAJESTIC_DRAGON
}

fn attack_to_come(t: &Turn) -> bool {
    t.ctx.main1() && t.ctx.obs.turn > 1 && t.ctx.my_turn() && t.ctx.attack_locks().is_empty()
}

fn dragon<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, DRAGON))
}

/// A face-up body of ours at this Level that is no Tuner.
fn body(ctx: &Ctx, level: u32) -> bool {
    ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.level == level && !ctx.view_data(c).is_tuner())
}

fn field_tuner(ctx: &Ctx, level: u32) -> bool {
    ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && tuner(ctx, code_of(ctx, c), level))
}

/// The Level 3 Tuner that comes this turn, or stands already.
fn tuner_ready(ctx: &Ctx) -> bool {
    let revived = ctx.in_hand(BUG) && in_grave(ctx, |c| tuner(ctx, c, 3));
    field_tuner(ctx, 3) || !ctx.obs.summon_used && (hand_has(ctx, |c| tuner(ctx, c, 3)) || revived)
}

/// Their monsters that would meet him in Attack Position.
fn upright<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack).collect()
}

fn no_waiting(code: u32) -> bool {
    matches!(code, ASSAULT_DRAGON | ASSAULT_STARDUST | ASSAULT_COLOSSAL)
}

impl Pilot {
    /// What the next Synchro Summon lacks.
    fn wanted(&self, ctx: &Ctx, code: u32) -> Option<f64> {
        let have = |c: u32| ctx.in_hand(c);
        let three = field_tuner(ctx, 3) || hand_has(ctx, |c| tuner(ctx, c, 3));
        let five = body(ctx, 5) || hand_has(ctx, |c| free_body(c) || c == TRICKY);
        Some(match code {
            CREATION => if dragon(ctx).is_some() && !have(CREATION) { 3200.0 } else if !three { 2500.0 } else { 1200.0 },
            FLARE => if !three { 2700.0 } else { 1000.0 },
            DARK_RESONATOR => if !three { 2800.0 } else { 1100.0 },
            ASCATOR => if !three { 2600.0 } else { 900.0 },
            ORACLE => if three && !five { 3000.0 } else { 1300.0 },
            FADER => if three && five { 2000.0 } else { 1500.0 },
            APPRENTICE => 1400.0,
            SUPAY => if three { 1500.0 } else { 800.0 },
            BARRIER | SPROCKET => if dragon(ctx).is_some() { 2600.0 } else { 700.0 },
            MAJESTIC_DRAGON => if dragon(ctx).is_some() && (body(ctx, 1) || hand_has(ctx, |c| matches!(c, BUG | TUNINGWARE))) { 3300.0 } else { 600.0 },
            BUG => if in_grave(ctx, |c| tuner(ctx, c, 3)) && !three { 2700.0 } else { 900.0 },
            _ => return None,
        })
    }

    /// Nothing is Summoned beside the Dragon to be destroyed by him.
    fn waits_beside_him(&self, t: &Turn, code: u32) -> bool {
        let ctx = t.ctx;
        let attack = ctx.data(code).attack;
        let weakest = ctx.monsters(ctx.opp).iter().map(|c| ctx.battle_stat(c)).min().unwrap_or(0);
        dragon(&ctx).is_some() && !(attack_to_come(t) && attack >= 800 && attack > weakest)
    }
}

impl Strategy for Pilot {
    fn flips_for_synchro(&self) -> bool {
        true
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let spare = |code: u32, first: i32, more: i32| if ctx.in_hand(code) && hand_count(ctx, |c| tuner(ctx, c, 3)) > 1 { more } else { first };
        Some(match code {
            DRAGON => 3300,
            RED_NOVA => 6000,
            MAJESTIC_RED | MAJESTIC_STAR => 4600,
            ASSAULT_DRAGON | ASSAULT_STARDUST | ASSAULT_COLOSSAL => {
                let here = ctx.hand().iter().any(|c| ctx.is(c, code));
                if here { 50 } else { 3700 }
            }
            VICE => if hand_count(ctx, free_body) > 1 { 1300 } else { 2000 },
            ORACLE => if hand_count(ctx, free_body) > 1 { 1200 } else { 1900 },
            CYBER => 2200,
            TRICKY => 1800,
            DARK_RESONATOR => spare(DARK_RESONATOR, 1900, 1000),
            FLARE => spare(FLARE, 1900, 1100),
            CREATION => spare(CREATION, 1800, 1200),
            ASCATOR => spare(ASCATOR, 1700, 1000),
            APPRENTICE => 1000,
            BARRIER | SPROCKET | SUPAY | BULB => 500,
            MAJESTIC_DRAGON => 700,
            BUG | TUNINGWARE => 800,
            BERSERKER => 900,
            ASSAULT_MODE => 1900,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        let hand = choice.at().is_some_and(|at| at.location == Location::Hand);
        let pressed = ctx.opp_attack_potential() * 5 >= ctx.my_lp() * 2;
        match (choice.kind, code) {
            // Halved, he holds nothing: he waits for the Tuner.
            (ChoiceKind::SpecialSummon, VICE) if hand => !tuner_ready(&ctx) && !pressed && hand_count(&ctx, |c| c == VICE) < 2,
            (ChoiceKind::SpecialSummon, TRICKY) if hand => {
                let synchro = tuner_ready(&ctx) && !body(&ctx, 5);
                let beats = attack_to_come(t) && ctx.opp_best_attack() < 2000 && ctx.opp_best_attack() > ctx.my_best_attack();
                let spare = ctx.hand().iter().any(|c| no_waiting(code_of(&ctx, c)));
                let stays = beats && (ctx.hand().len() >= 4 || spare) || pressed && ctx.monsters(ctx.me).is_empty();
                !(synchro || stays && dragon(&ctx).is_none())
            }
            (ChoiceKind::SpecialSummon, CREATION) if hand => {
                let step = body(&ctx, 5) || ctx.in_hand(TRICKY) && ctx.hand().len() >= 3;
                !step && self.waits_beside_him(t, CREATION)
            }
            (ChoiceKind::Activate, EARTHQUAKE) => {
                let up = upright(&ctx);
                let towers = up.iter().any(|c| c.attack >= 3000 && c.defense < 3000);
                let ours = dragon(&ctx).map_or(true, |c| c.position.attack);
                !(ours && Red::burns(t) && (up.len() >= 2 || towers))
            }
            // Only for the second attack or the last one.
            (ChoiceKind::Activate, BARRIER) => !ctx.incoming_attack().is_some_and(|(a, _)| a.attack >= ctx.my_lp().min(2000)),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // First the bodies that come only onto an empty field.
        for code in [VICE, CYBER, ORACLE] {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(code), Some(Location::Hand)) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(TRICKY), Some(Location::Hand)) {
            return t.pick(i);
        }
        if body(&ctx, 5) && !field_tuner(&ctx, 3) {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(CREATION), Some(Location::Hand)) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(FOOLISH) {
            return t.pick(i);
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let data = ctx.data(code);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let mine = ctx.monsters(ctx.me);
        // The last free body needs the field empty and a Tuner in the hand.
        let waiting = mine.is_empty()
            && ctx.monsters(ctx.opp).is_empty()
            && hand_has(&ctx, free_body)
            && hand_has(&ctx, |c| tuner(&ctx, c, 3))
            && ctx.my_lp() > 3000
            // Once: an open field is attacked, not waited out.
            && ctx.obs.turn <= 2;
        if waiting {
            return Some(None);
        }
        if data.is_tuner() && code != MAJESTIC_DRAGON {
            let partner = mine.iter().filter(|c| c.position.face_up && !ctx.view_data(c).is_tuner()).any(|c| {
                ctx.pile(ctx.me, Location::Extra).iter().filter_map(|e| e.code).any(|e| {
                    let made = ctx.data(e);
                    made.is(types::SYNCHRO) && made.level == c.level + data.level && !matches!(ctx.canonical(e), BLACK_ROSE)
                })
            });
            if partner && up {
                // Creation comes free later, so another goes first.
                let rank = match code { FLARE => 60.0, DARK_RESONATOR => 40.0, ASCATOR => 30.0, CREATION => 0.0, _ => 10.0 };
                return Some(Some(4500.0 + 100.0 * data.level as f64 + rank));
            }
            // Held for a body that is in the hand already.
            let open = attack_to_come(t) && ctx.monsters(ctx.opp).is_empty();
            if !open && hand_has(&ctx, |c| free_body(c) || c == TRICKY) && tuner(&ctx, code, 3) && hand_count(&ctx, |c| tuner(&ctx, c, 3)) == 1 {
                return Some(None);
            }
        }
        if self.waits_beside_him(t, code) {
            return Some(None);
        }
        Some(match code {
            MAJESTIC_DRAGON => None,
            BUG if up => {
                let revived = in_grave(&ctx, |c| tuner(&ctx, c, 3));
                revived.then_some(if body(&ctx, 5) { 4700.0 } else { 2100.0 })
            }
            BUG | TUNINGWARE if !up => return None,
            APPRENTICE | SUPAY | BARRIER | SPROCKET | BULB if up => None,
            BERSERKER if up && !field_tuner(&ctx, 3) => None,
            // A spent Level 1 or a token pays for a whole Level 5.
            VICE | CYBER | TRICKY if up => {
                let spent = mine.iter().any(|c| {
                    let small = ctx.view_data(c).is(types::TOKEN) || matches!(code_of(&ctx, c), FADER | BUG | TUNINGWARE);
                    small && !ctx.is(c, DRAGON)
                });
                (spent && dragon(&ctx).is_none()).then_some(2900.0 + if code == VICE { 100.0 } else { 0.0 })
            }
            VICE | CYBER | TRICKY | ORACLE => None,
            ASSAULT_DRAGON | ASSAULT_STARDUST | ASSAULT_COLOSSAL => None,
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        let mine = ctx.monsters(ctx.me);
        Some(match ctx.canonical(choice.code()?) {
            DRAGON => {
                // What stays beside him attacks, or is worth little.
                let left: i32 = mine.iter().filter(|c| c.level != 5 && c.level != 3 && c.attack >= 1500 && !(attack_to_come(t) && ctx.can_attack(c))).map(|c| c.attack).sum();
                left <= 1800
            }
            RED_NOVA | TRISHULA => true,
            MAJESTIC_RED => attack_to_come(t),
            BLACK_ROSE => ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 2500,
            _ => return None,
        })
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let theirs = ctx.monsters(ctx.opp);
        let flat = theirs.iter().filter(|c| !c.position.attack).count() as f64;
        Some(Some(match ctx.canonical(choice.code()?) {
            RED_NOVA => 9000.0,
            MAJESTIC_RED if attack_to_come(t) => 7000.0,
            TRISHULA => {
                let zones = [!ctx.graveyard(ctx.opp).is_empty(), ctx.pile(ctx.opp, Location::Hand).len() > 0, theirs.len() + ctx.spell_traps(ctx.opp).len() > 0];
                2700.0 + 700.0 * zones.iter().filter(|z| **z).count() as f64
            }
            MIST_WURM => 2300.0 + 700.0 * (theirs.len() + ctx.spell_traps(ctx.opp).len()).min(3) as f64,
            DRAGON => 3300.0 + if attack_to_come(t) { 400.0 * flat } else { 0.0 },
            STARDUST => 2900.0,
            CHAOS_KING => 2700.0,
            HIGHLANDER => 2800.0,
            _ => return None,
        }))
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            // About to be Synchro Material, or a wall.
            ORACLE | FADER | SUPAY | BULB | MAJESTIC_DRAGON => Some(Position::FACE_UP_DEFENSE),
            VICE if !attack_to_come(t) || ctx.opp_best_attack() >= 1000 => Some(Position::FACE_UP_DEFENSE),
            DRAGON | RED_NOVA | MAJESTIC_RED => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let code = ctx.canonical(t.choice(index).code()?);
        let synchros = || {
            ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).filter(|c| match code_of(&ctx, c) {
                DRAGON => in_deck(&ctx, ASSAULT_DRAGON),
                STARDUST => in_deck(&ctx, ASSAULT_STARDUST),
                COLOSSAL => in_deck(&ctx, ASSAULT_COLOSSAL),
                _ => false,
            })
        };
        Some(match code {
            ASSAULT_MODE => {
                if let Hostile::Link(link) = t.hostile_top() {
                    // What was to be destroyed comes back larger.
                    return Some(match synchros().find(|c| staples::doomed(&ctx, link, c.at)) {
                        Some(card) => Response::targeting(98.0, vec![card.at]),
                        None => Response::no(),
                    });
                }
                // The second attack of this turn.
                let again = ctx.my_turn() && ctx.phase() == Some(Phase::Battle) && ctx.battle_attacker().is_none();
                match synchros().filter(|c| !ctx.can_attack(c)).max_by_key(|c| c.attack) {
                    Some(card) if again => Response::targeting(97.0, vec![card.at]),
                    _ => Response::no(),
                }
            }
            RED_SCREEN if t.choice(index).at().is_some_and(|at| !ctx.card(at).is_some_and(|c| c.position.face_up)) => {
                // None of theirs attacks from now on, for 1000 LP a turn.
                let coming = ctx.opp_attack_potential();
                let hurt = coming >= 1500.min(ctx.my_lp()) && ctx.opp_best_attack() > ctx.my_best_attack();
                if !ctx.my_turn() && hurt && matches!(t.hostile_top(), Hostile::No) { Response::new(70.0) } else { Response::no() }
            }
            RED_SCREEN => Response::no(),
            // At the end of their turn, for the Synchro Summon of ours: in our
            // own End Phase the Dragon would destroy it.
            GRACEFUL_REVIVAL | FIRES if dragon(&ctx).is_some() && !ctx.my_turn() => {
                let majestic = in_extra(&ctx, MAJESTIC_RED) && ctx.in_hand(MAJESTIC_DRAGON)
                    && (code == FIRES || in_grave(&ctx, |c| matches!(c, BUG | TUNINGWARE)));
                let nova = code != FIRES && in_extra(&ctx, RED_NOVA) && in_grave(&ctx, |c| tuner(&ctx, c, 1)) && hand_has(&ctx, |c| tuner(&ctx, c, 3));
                if ctx.phase() == Some(Phase::End) && (majestic || nova) { Response::new(75.0) } else { Response::no() }
            }
            ORACLE | SUPAY | ASCATOR | APPRENTICE | TUNINGWARE | BUG => Response::new(115.0),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let hint = t.decision.hint;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let worth = self.value(&ctx, code).unwrap_or_else(|| {
            let data = ctx.data(code);
            if data.is_monster() { data.attack.max(data.defense).max(300) } else { 1500 }
        }) as f64;
        match (hint, member.at.location) {
            (Hint::AddToHand, Location::Deck) if source == Some(SANGAN) => self.wanted(&ctx, code),
            (Hint::AddToHand, Location::Deck) if source == Some(ORACLE) => Some(if code == ASCATOR { 2000.0 } else { 1000.0 }),
            // What The Tricky and Dark Core throw away.
            (Hint::Discard | Hint::ToGraveyard, Location::Hand) => {
                let dropped = match code {
                    // Dark Bug brings it back at once.
                    _ if tuner(&ctx, code, 3) && ctx.in_hand(BUG) && !ctx.obs.summon_used => 100.0,
                    // Each Tuner there is 500 ATK for Red Nova Dragon.
                    BARRIER | SPROCKET | SUPAY | BULB if in_extra(&ctx, RED_NOVA) => 200.0,
                    TRICKY if hand_count(&ctx, |c| c == TRICKY) > 1 => 700.0,
                    _ => worth,
                };
                Some(-dropped)
            }
            (Hint::ToGraveyard, Location::Deck) => Some(match code {
                BULB => 3000.0,
                _ if tuner(&ctx, code, 1) => 1500.0,
                SANGAN => 500.0,
                _ => 100.0,
            }),
            (Hint::SpecialSummon, Location::Deck | Location::Hand) if source == Some(ONE_FOR_ONE) => Some(match code {
                MAJESTIC_DRAGON if dragon(&ctx).is_some() && !ctx.in_hand(MAJESTIC_DRAGON) => 5000.0,
                TUNINGWARE | BUG if dragon(&ctx).is_some() => 3000.0,
                _ if tuner(&ctx, code, 1) && dragon(&ctx).is_some() => 4000.0,
                SUPAY => 1500.0,
                TUNINGWARE => 1200.0,
                _ => 500.0,
            }),
            (Hint::SpecialSummon | Hint::Target, Location::Graveyard) if matches!(source, Some(GRACEFUL_REVIVAL | RED_SCREEN)) && dragon(&ctx).is_some() => Some(match code {
                BUG | TUNINGWARE if ctx.in_hand(MAJESTIC_DRAGON) => 3000.0,
                _ if tuner(&ctx, code, 1) && in_extra(&ctx, RED_NOVA) => 2000.0,
                _ => 500.0,
            }),
            (Hint::SpecialSummon | Hint::Target, Location::Graveyard) if source == Some(BUG) => {
                Some(match code { FLARE => 3000.0, DARK_RESONATOR => 2900.0, _ => 2000.0 })
            }
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        matches!(t.ctx.canonical(code), HAND_DESTRUCTION | DARK_CORE).then_some(false)
    }

    fn allow_staple(&self, t: &Turn, code: u32) -> bool {
        !(code == staples::DARK_HOLE && dragon(&t.ctx).is_some())
    }
}
