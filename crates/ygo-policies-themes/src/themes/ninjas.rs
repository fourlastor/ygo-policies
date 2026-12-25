//! The `ninjas` theme: small warriors who win by where a monster stands, not by how strong it is.
//!
//! Ninja Grandmaster Sasuke destroys whatever stands face-up in Defense Position, so the deck turns monsters over for him:
//! Jutte Fighter once a turn, Stumbling as they land, traps as they attack. Under Stumbling every Dream Clown destroys a
//! monster. Search Striker takes the Set ones. Lady Ninja Yae sends the traps home only in the turn the attack is meant to
//! count. An art of Transformation costs a Ninja who is about to go anyway, and Strike Ninja leaves before a blow lands.
//! Goe Goe the Gallant Ninja and Don Zaloog take the hand apart while it is full: a monster alone in their way is destroyed
//! at once, or they pass it with Shooting Star Bow - Ceal.
//! What is banished for a cost is D.D. Scout Plane, who comes back by himself.
use ygo_policies::agent::{value, Hostile, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::attributes;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase};
use ygo_policies::{staples, tactics};

const SASUKE: u32 = 4041838;
const STRIKE: u32 = 41006930;
const KUNOICHI: u32 = 56514812;
const GOE_GOE: u32 = 10236520;
const YAE: u32 = 82005435;
const JUTTE: u32 = 60410769;
const WHITE: u32 = 1571945;
const ARMED: u32 = 9076207;
const CRIMSON: u32 = 14618326;
const CLOWN: u32 = 13215230;
const STRIKER: u32 = 80885324;
const CAPTAIN: u32 = 2460565;
const TRIDENT: u32 = 20474741;
const LANDSTAR: u32 = 83602069;
const BOOST: u32 = 80457744;
const DON_ZALOOG: u32 = 76922029;
const SCOUT_PLANE: u32 = 3773196;
const ARMAGEDDON: u32 = 28985331;
const GREPHER: u32 = 14536035;
const FREED: u32 = 70676581;
const SORCERER: u32 = 9596126;
const ENVOY: u32 = 72989439;
const SIMORGH: u32 = 11366199;
const APEX: u32 = 29587993;
const RAIZA: u32 = 73125233;
const CAT: u32 = 24140059;
const STUMBLING: u32 = 34646691;
const FORCES: u32 = 403847;
const ARMY: u32 = 32807846;
const TRANSFORMATION: u32 = 70861343;
const DECOY: u32 = 89628781;
const DROP_OFF: u32 = 55773067;
const LIGHTFORCE: u32 = 49587034;
const HALF_COUNTER: u32 = 6799227;
const DESPERATE_TAG: u32 = 34149830;
const GREED: u32 = 38167722;
const KARMA_CUT: u32 = 71587526;
const REINFORCEMENTS: u32 = 17814387;
const BOW: u32 = 95638658;
const ROBBIN_GOBLIN: u32 = 88279736;
const SMASHING: u32 = 97169186;
const HAMMER: u32 = 26412047;
const SOUL_TAKER: u32 = 81510157;
const RETURNING: u32 = 95281259;
const BLACK_ROSE: u32 = 73580471;
const SEVEN_SWORDS: u32 = 43366227;
const DAREDEVIL: u32 = 93353691;

const NINJA: u16 = 0x2b;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

type Play = (f64, Vec<CardRef>);

fn ours<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).collect()
}

fn code(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn has(ctx: &Ctx, card: &CardView, attribute: u32) -> bool {
    ctx.view_data(card).attribute & attribute != 0
}

fn ninja(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).in_set(NINJA)
}

/// Monsters of this attribute in our Graveyard, for a cost that banishes them.
fn buried(ctx: &Ctx, attribute: u32) -> usize {
    ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).is_monster() && has(ctx, c, attribute)).count()
}

impl Pilot {
    fn tunes(&self, ctx: &Ctx, k: u32) -> i32 {
        let data = ctx.data(k);
        if data.is_tuner() {
            tactics::synchro_with_tuner(self, ctx, data.level).unwrap_or(0)
        } else {
            ours(ctx).iter().filter(|c| ctx.view_data(c).is_tuner() && c.level > 0).filter_map(|c| tactics::synchro_worth(self, ctx, c.level + data.level)).max().unwrap_or(0)
        }
    }

    /// His hit takes cards out of the hand.
    fn raids(&self, ctx: &Ctx, k: u32) -> bool {
        match k {
            GOE_GOE => ctx.hand_size(ctx.opp) >= 5,
            DON_ZALOOG => ctx.hand_size(ctx.opp) >= 1,
            _ => false,
        }
    }

    /// Their monster it pays most to turn to Defense Position: Sasuke destroys it there, or its DEF is what we can beat.
    fn turned<'a>(&self, ctx: &Ctx<'a>, sasuke: bool) -> Option<&'a CardView> {
        let best = ours(ctx).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).max().unwrap_or(0);
        ctx.monsters(ctx.opp).into_iter().filter(|m| m.position.face_up && m.position.attack && ctx.reaches(m, JUTTE, false, false))
            .filter(|m| sasuke || m.attack >= best && m.defense < best).max_by_key(|m| ctx.threat(m))
    }

    fn play(&self, t: &Turn, c: &Choice) -> Option<Option<Play>> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        let field = c.at().is_some_and(|a| a.location == Location::MonsterZone);
        let attacks = ctx.main1() && t.has(ChoiceKind::EnterBattle);
        Some(match k {
            JUTTE if field => {
                // Sasuke first, if he can still be summoned: Jutte's turn is for his attack.
                let there = ours(&ctx).iter().any(|c| code(&ctx, c) == SASUKE && ctx.can_attack(c) && !c.negated);
                let coming = !ctx.obs.summon_used && ctx.in_hand(SASUKE);
                if !attacks || coming && !there { None } else { self.turned(&ctx, there).map(|m| (45.0, vec![m.at])) }
            }
            YAE if field => {
                let theirs = ctx.spell_traps(ctx.opp).len();
                let swing: i32 = ours(&ctx).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
                let open = ctx.monsters(ctx.opp).is_empty();
                (attacks && (theirs >= 3 || theirs >= 1 && open && (swing >= ctx.opp_lp() || swing >= 3000))).then(|| (50.0, vec![]))
            }
            STUMBLING => (!ctx.face_up_on_field(ctx.me, STUMBLING) && !ctx.face_up_on_field(ctx.opp, STUMBLING)).then(|| {
                // What we summoned to attack goes first; the Clown and all of theirs come after.
                (if ctx.in_hand(CLOWN) || ctx.obs.summon_used || !attacks { 90.0 } else { 20.0 }, vec![])
            }),
            // One warrior is enough: from then on it is the card that decides every battle.
            FORCES => (!ours(&ctx).is_empty()).then(|| (55.0, vec![])),
            ARMY => Some((93.0, vec![])),
            RETURNING => {
                // Before the summon of the turn, if what comes back would be a better one than the hand has.
                let back = ctx.graveyard(ctx.me).into_iter().filter(|c| matches!(code(&ctx, c), SASUKE | CAPTAIN | TRIDENT | STRIKE | STRIKER | KUNOICHI | ARMAGEDDON | GOE_GOE)).map(|c| ctx.view_data(c).attack).max();
                let held = ctx.hand().iter().filter(|h| ctx.view_data(h).is_monster() && ctx.view_data(h).tributes() == 0).map(|h| ctx.view_data(h).attack).max().unwrap_or(0);
                back.filter(|b| *b > held || ctx.obs.summon_used).map(|_| (92.0, vec![]))
            }
            GREPHER if field => {
                let spare = ctx.hand().into_iter().find(|h| matches!(code(&ctx, h), SCOUT_PLANE | SIMORGH) || code(&ctx, h) == STRIKE && ctx.count_in(ctx.me, Location::Hand, STRIKE) > 1);
                spare.map(|h| (70.0, vec![h.at]))
            }
            STRIKE if field => None,
            BOW => {
                let goblin = ctx.face_up_on_field(ctx.me, ROBBIN_GOBLIN) && ctx.hand_size(ctx.opp) >= 1;
                let raider = ours(&ctx).into_iter().filter(|c| ctx.can_attack(c) && (self.raids(&ctx, code(&ctx, c)) || goblin && c.attack >= 1100))
                    .max_by_key(|c| (code(&ctx, c) == GOE_GOE, code(&ctx, c) == DON_ZALOOG, c.attack));
                raider.filter(|_| attacks && !ctx.monsters(ctx.opp).is_empty()).map(|r| (52.0, vec![r.at]))
            }
            SMASHING | HAMMER | SOUL_TAKER => {
                // The way is free for one card, and the hand is full only now.
                let there = ours(&ctx).iter().any(|c| ctx.can_attack(c) && self.raids(&ctx, code(&ctx, c)));
                let coming = !ctx.obs.summon_used && ctx.hand().iter().any(|h| self.raids(&ctx, code(&ctx, h)));
                let theirs = ctx.monsters(ctx.opp);
                match theirs.as_slice() {
                    [one] if attacks && (there || coming) && one.position.face_up && ctx.reaches(one, k, k == SOUL_TAKER, true) => {
                        if k == HAMMER && (!one.position.attack || ours(&ctx).iter().any(|c| c.position.attack && c.attack >= one.attack)) {
                            return None;
                        }
                        Some((91.5, if k == SOUL_TAKER { vec![one.at] } else { vec![] }))
                    }
                    _ => return None,
                }
            }
            _ => return None,
        })
    }

    fn body(&self, t: &Turn, k: u32) -> Option<f64> {
        let ctx = t.ctx;
        let data = ctx.data(k);
        let threat = ctx.opp_best_attack();
        let open = ctx.monsters(ctx.opp).is_empty();
        let attacks = ctx.main1() && t.has(ChoiceKind::EnterBattle);
        let forces = ctx.face_up_on_field(ctx.me, FORCES) as i32 * 200 * (ours(&ctx).len() as i32 + 1) + ours(&ctx).iter().map(|c| match code(&ctx, c) { LANDSTAR => 400, BOOST => 300, _ => 0 }).sum::<i32>();
        let attack = data.attack + forces;
        let stumbling = ctx.face_up_on_field(ctx.me, STUMBLING) || ctx.face_up_on_field(ctx.opp, STUMBLING);
        let tunes = self.tunes(&ctx, k);
        let tuned = if tunes > 0 { 1200.0 + tunes as f64 * 0.3 } else { 0.0 };
        let stands = open || attack > threat;
        let fighter = if stands || attack >= 1600 { attack as f64 + if attack >= 1600 { 1500.0 } else { 300.0 } } else { 200.0 };
        let down = ctx.monsters(ctx.opp).iter().any(|m| m.position.face_up && !m.position.attack);
        let hidden = ctx.monsters(ctx.opp).iter().any(|m| !m.position.face_up);
        let jutte = ours(&ctx).iter().any(|c| code(&ctx, c) == JUTTE && !c.negated) && !t.memory.activated.contains(&JUTTE);
        let sasuke = ours(&ctx).iter().any(|c| code(&ctx, c) == SASUKE && ctx.can_attack(c));
        let level = |l: u32, or_less: bool| ctx.hand().iter().any(|h| { let d = ctx.view_data(h); d.is_monster() && (d.level == l || or_less && d.level < l) && code(&ctx, h) != k });
        Some(tuned + match k {
            SASUKE if attacks && !stumbling && (down || jutte && !open) => 5600.0,
            SASUKE => fighter + 200.0,
            JUTTE if attacks && sasuke && self.turned(&ctx, true).is_some() => 5500.0,
            JUTTE if tunes == 0 => 700.0,
            CLOWN if stumbling && !open => 5800.0,
            CLOWN => if ctx.in_hand(STUMBLING) { 2400.0 } else { 1500.0 },
            STRIKER if attacks && hidden => fighter + 1300.0,
            CAPTAIN if level(4, true) => 4700.0,
            TRIDENT if level(3, false) => 4800.0,
            // The first hits are worth more than a larger body: the hand is never so full again.
            GOE_GOE | DON_ZALOOG if attacks && open && self.raids(&ctx, k) => if k == GOE_GOE { 5400.0 } else { 4300.0 + if ctx.face_up_on_field(ctx.me, ROBBIN_GOBLIN) { 500.0 } else { 0.0 } },
            YAE => if ctx.spell_traps(ctx.opp).len() >= 3 && !ours(&ctx).is_empty() && ctx.hand().iter().filter(|h| has(&ctx, h, attributes::WIND)).count() >= 2 { 3600.0 } else { fighter.min(1300.0) },
            ARMAGEDDON => fighter + 1200.0,
            KUNOICHI => fighter,
            LANDSTAR if tunes == 0 => if ours(&ctx).len() >= 2 { 1500.0 } else { 600.0 },
            SCOUT_PLANE | BOOST => return None,
            _ => fighter,
        })
    }

    /// One of our Ninjas goes away in the coming battle or by the effect on the chain.
    fn leaving<'a>(&self, t: &Turn<'a>) -> Option<&'a CardView> {
        let ctx = t.ctx;
        if let Hostile::Link(link) = t.hostile_top() {
            if let Some(c) = ours(&ctx).into_iter().find(|c| staples::doomed(&ctx, link, c.at)) {
                return Some(c);
            }
        }
        let (a, d) = ctx.incoming_attack()?;
        d.filter(|d| d.position.face_up && ctx.battle_stat(d) <= a.attack)
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let own = matches!(t.decision.kind, DecisionKind::Idle) || matches!(t.decision.kind, DecisionKind::Chain { triggers: false, .. }) && ctx.my_turn() && ctx.obs.chain.is_empty() && matches!(ctx.phase(), Some(Phase::Main1 | Phase::Main2));
        own && c.kind == ChoiceKind::Activate && matches!(self.play(t, c), Some(None))
    }

    fn value(&self, _: &Ctx, k: u32) -> Option<i32> {
        Some(match k {
            SASUKE => 2300,
            STRIKE => 1900,
            DAREDEVIL => 2600,
            SEVEN_SWORDS => 2350,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Turned to Defense Position the Clown destroys a monster.
        let prey = ctx.monsters(ctx.opp).iter().any(|m| ctx.reaches(m, CLOWN, true, true) && ctx.threat(m) >= 1000);
        if prey && !ctx.effects_drained() {
            if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at().and_then(|at| ctx.card(at)).is_some_and(|v| v.position.face_up && v.position.attack && code(&ctx, v) == CLOWN)) {
                return t.pick(i);
            }
        }
        let best = t.choices().filter(|(i, c)| c.kind == ChoiceKind::Activate && t.fresh(*i)).filter_map(|(i, c)| self.play(t, c).flatten().map(|(w, at)| (w, i, at))).max_by(|a, b| a.0.total_cmp(&b.0));
        let (w, i, at) = best?;
        // What waits for the summons of the turn is left to the end of it.
        if w < 60.0 && !ctx.obs.summon_used && t.has(ChoiceKind::NormalSummon) && !matches!(t.choice(i).code().map(|k| ctx.canonical(k)), Some(JUTTE)) {
            return None;
        }
        t.pick_targeting(i, at)
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let best = t.choices().filter(|(i, c)| c.kind == ChoiceKind::Activate && t.fresh(*i)).filter_map(|(i, c)| self.play(t, c).flatten().map(|(w, at)| (w, i, at))).max_by(|a, b| a.0.total_cmp(&b.0));
        let (_, i, at) = best?;
        t.pick_targeting(i, at)
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        let data = ctx.data(k);
        let threat = ctx.opp_best_attack();
        if data.tributes() > 0 {
            return None;
        }
        if c.kind == ChoiceKind::NormalSummon {
            return Some(match k {
                WHITE | ARMED | CRIMSON | CAT if !ctx.monsters(ctx.opp).is_empty() || ctx.obs.turn == 1 => None,
                _ => self.body(t, k),
            });
        }
        Some(match k {
            WHITE => Some(3000.0),
            CRIMSON | ARMED => Some(if ctx.spell_traps(ctx.opp).is_empty() { 1200.0 } else { 2500.0 }),
            CAT => Some(2300.0),
            SASUKE | STRIKE | KUNOICHI | GOE_GOE | STRIKER | CAPTAIN | TRIDENT | GREPHER | DON_ZALOOG => None,
            CLOWN if ctx.in_hand(STUMBLING) || ctx.face_up_on_field(ctx.me, STUMBLING) => None,
            SCOUT_PLANE => Some(1300.0),
            _ if data.attack >= 1600 => None,
            _ if threat > data.attack => Some(data.defense as f64 + 200.0),
            _ => return None,
        })
    }

    fn brings(&self, _: &Ctx, k: u32) -> bool {
        matches!(k, CAPTAIN | TRIDENT | ARMAGEDDON)
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        Some(match k {
            // What he is paid with is the Simorgh, who comes from the Graveyard as well, or a second Freed.
            GREPHER => ctx.in_hand(SIMORGH) || ctx.count_in(ctx.me, Location::Hand, FREED) > 1,
            BOOST | SORCERER | ENVOY => true,
            _ => return None,
        })
    }

    fn extra_summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        (ctx.canonical(c.code()?) == BLACK_ROSE).then(|| (ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 1500).then_some(3500.0))
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        let k = ctx.canonical(c.code()?);
        let trigger = matches!(t.decision.kind, DecisionKind::Chain { triggers: true, .. });
        let leaving = self.leaving(t);
        Some(match k {
            WHITE => ctx.monsters(ctx.opp).into_iter().filter(|m| !m.position.attack && ctx.reaches(m, WHITE, true, true)).max_by_key(|m| ctx.threat(m)).map(|m| Response::targeting(130.0, vec![m.at])).unwrap_or_else(Response::no),
            CLOWN | GOE_GOE | DON_ZALOOG | ARMAGEDDON | CAPTAIN | TRIDENT | SCOUT_PLANE | FREED | CAT if trigger => Response::new(130.0),
            TRANSFORMATION => {
                // Her Tribute is the one who is about to go; or, at the end of their turn, any who is worth less than she.
                let of = |c: &CardView| ninja(&ctx, c) && c.level >= 4;
                let late = !ctx.my_turn() && ctx.phase() == Some(Phase::End) || ctx.my_turn() && ctx.phase() == Some(Phase::Main2);
                match leaving.filter(|c| of(c)) {
                    Some(c) => Response::targeting(88.0, vec![c.at]),
                    None if late => ours(&ctx).into_iter().filter(|c| of(c)).min_by_key(|c| c.attack).map(|c| Response::targeting(60.0, vec![c.at])).unwrap_or_else(Response::no),
                    None => Response::no(),
                }
            }
            STRIKE if !trigger => match leaving {
                Some(l) if Some(l.at) == c.at() => Response::new(89.0),
                _ => Response::no(),
            },
            DECOY => match ctx.incoming_attack() {
                Some((_, Some(d))) if leaving.is_some_and(|l| l.at == d.at) && ninja(&ctx, d) && !d.position.attack => Response::targeting(70.0, vec![d.at]),
                Some((a, Some(d))) if leaving.is_some_and(|l| l.at == d.at) && ninja(&ctx, d) && a.attack - d.attack < ctx.my_lp() => Response::targeting(66.0, vec![d.at]),
                _ => Response::no(),
            },
            GREED => match leaving.filter(|l| has(&ctx, l, attributes::DARK)) {
                Some(l) => Response::targeting(84.0, vec![l.at]),
                None => ours(&ctx).into_iter().filter(|c| code(&ctx, c) == SCOUT_PLANE && !ctx.my_turn()).max_by_key(|c| c.attack).map(|c| Response::targeting(50.0, vec![c.at])).unwrap_or_else(Response::no),
            },
            HALF_COUNTER => match (ctx.battle_attacker(), ctx.battle_target()) {
                (Some(a), Some(d)) if d.at.controller == ctx.me && d.position.attack && d.attack <= a.attack && d.attack + ctx.view_data(a).attack / 2 > a.attack => Response::new(86.0),
                _ => Response::no(),
            },
            REINFORCEMENTS => {
                // It turns a battle that is lost by less than 500.
                let near = |c: &CardView, other: &CardView| c.at.controller == ctx.me && c.position.attack && c.attack <= ctx.battle_stat(other) && c.attack + 500 > ctx.battle_stat(other);
                match (ctx.battle_attacker(), ctx.battle_target()) {
                    (Some(a), Some(d)) if near(d, a) => Response::targeting(85.0, vec![d.at]),
                    (Some(a), Some(d)) if near(a, d) => Response::targeting(85.0, vec![a.at]),
                    _ => Response::no(),
                }
            }
            // Turned up while nobody attacks it only shows itself.
            DESPERATE_TAG => if ctx.incoming_attack().is_some() { Response::new(60.0) } else { Response::no() },
            DROP_OFF => Response::new(90.0),
            LIGHTFORCE => if ctx.hand_size(ctx.opp) > 0 { Response::new(55.0) } else { Response::no() },
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let hint = t.decision.hint;
        let k = ctx.canonical(m.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        if m.at.controller != ctx.me {
            return None;
        }
        let there = |k: u32| ctx.in_hand(k) || ctx.face_up_on_field(ctx.me, k);
        if hint == Hint::Banish {
            // The Scout Plane comes back at the end of the turn.
            let copies = ctx.count_in(ctx.me, m.at.location, k) as f64;
            return Some(if k == SCOUT_PLANE { 6000.0 } else { 300.0 * copies - value(self, &ctx, Some(k), None) as f64 });
        }
        if hint == Hint::AddToHand && matches!(m.at.location, Location::Deck | Location::Graveyard) && source != Some(FREED) {
            let strong = ctx.monsters(ctx.opp).iter().any(|m| m.position.face_up && m.position.attack && m.attack >= 1800);
            let small = ctx.hand().iter().any(|h| { let d = ctx.view_data(h); d.is_monster() && d.level <= 4 && code(&ctx, h) != CAPTAIN });
            return Some(match k {
                JUTTE if strong && there(SASUKE) && !there(JUTTE) => 5200.0,
                SASUKE if !there(SASUKE) => 5000.0,
                CAPTAIN if small && !ctx.obs.summon_used => 4800.0,
                CLOWN if there(STUMBLING) && !there(CLOWN) => 5100.0,
                TRIDENT if ctx.hand().iter().any(|h| ctx.view_data(h).is_monster() && ctx.view_data(h).level == 3) => 4900.0,
                ARMAGEDDON => 4600.0,
                STRIKER => 3500.0,
                SASUKE => 3400.0,
                KUNOICHI | STRIKE => 3300.0,
                _ => return None,
            });
        }
        if hint == Hint::ToGraveyard && m.at.location == Location::Deck {
            return Some(match k {
                SCOUT_PLANE => 5000.0 - 1500.0 * ctx.count_in(ctx.me, Location::Graveyard, SCOUT_PLANE) as f64,
                STRIKE => 3000.0 - 500.0 * buried(&ctx, attributes::DARK) as f64,
                SIMORGH => 2500.0,
                _ => return None,
            });
        }
        if hint == Hint::SpecialSummon && source == Some(TRANSFORMATION) {
            return Some(match k { SIMORGH => 5000.0, APEX => 4000.0, RAIZA => 3000.0, CAT => 100.0, _ => return None });
        }
        if hint == Hint::SpecialSummon && m.at.location == Location::Hand && matches!(source, Some(CAPTAIN | TRIDENT)) {
            let made = if ctx.data(k).is_tuner() { tactics::synchro_with_tuner(self, &ctx, ctx.data(k).level).unwrap_or(0) } else { 0 };
            return Some(ctx.data(k).attack as f64 + made as f64);
        }
        if matches!(hint, Hint::Discard | Hint::ToGraveyard) && m.at.location == Location::Hand {
            let several = ctx.count_in(ctx.me, Location::Hand, k) > 1;
            let keep = match k {
                SCOUT_PLANE => 200,
                SIMORGH => 500,
                APEX | CAT => 300,
                JUTTE if several => 600,
                YAE | BOOST => 800,
                STRIKE if source == Some(GREPHER) => 900,
                KUNOICHI | GOE_GOE if source == Some(YAE) => 1000,
                RAIZA if source == Some(YAE) => 900,
                SASUKE => 2300,
                KARMA_CUT => 1500,
                _ => return None,
            };
            return Some(-(keep as f64));
        }
        None
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        if ctx.effects_drained() || attacker.negated {
            return None;
        }
        let k = code(ctx, attacker);
        // Sasuke destroys what lies face-up, Search Striker what is Set: neither asks for its DEF.
        let taken = k == SASUKE && target.position.face_up && !target.position.attack || k == STRIKER && !target.position.face_up;
        (taken && ctx.reaches(target, k, false, true)).then_some(Outcome::Win { trick: false })
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        // The Clown is turned for what he destroys, not for safety's sake with nobody to destroy.
        let ctx = t.ctx;
        !(code(&ctx, card) == CLOWN && card.position.attack && ctx.monsters(ctx.opp).is_empty())
    }
}
