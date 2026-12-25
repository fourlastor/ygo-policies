//! The `gladiator-armoury` theme: one Gladiator Beast through one battle a
//! turn, and the right successor from the Deck.
//!
//! The hand-made pilot of the Gladiator Beasts stands under this one: it
//! knows the exchange, Gyzarus, Heraklinos, Test Tiger and War Chariot. Here
//! is what the armoury adds. A beast that will not fall may attack anything
//! and is exchanged all the same: Defensive Tactics, the Battle Archfiend
//! Shield and Battle Manica are played for that, before the attack, and
//! Murmillo then takes what it could not beat. Double Tag Team puts the other
//! half of Gyzarus beside every exchange, Gladiator Lash follows. Hoplomus
//! brings Spartacus and his weapon, Dimacari brings Alexander, Test Ape runs
//! into a bigger monster for a beast that attacks at once. Beasts that cannot
//! be Summoned from the hand pay for Disarm, Parry and Respite.
use ygo_policies::agent::{Hostile, Outcome, Response, Strategy, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::gladiator::Gladiator;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{staples, tactics};
use crate::common::choices::{asker, card_of};

const ALEXANDER: u32 = 42592719;
const ARCHFIEND_SHIELD: u32 = 8730435;
const BESTIARI: u32 = 41470137;
const COLOSSEUM: u32 = 52518793;
const DARIUS: u32 = 25924653;
const DEFENSIVE_TACTICS: u32 = 28877100;
const DIMACARI: u32 = 31247589;
const DISARM: u32 = 26834022;
const DOUBLE_TAG_TEAM: u32 = 67223587;
const EQUESTE: u32 = 57731460;
const GAIODIAZ: u32 = 90957527;
const GLADIATOR_LASH: u32 = 97234686;
const GLADIATORS_RETURN: u32 = 24285858;
const GLADIUS: u32 = 25407406;
const GYZARUS: u32 = 48156348;
const HALBERD: u32 = 99013397;
const HOPLOMUS: u32 = 4253484;
const LANISTA: u32 = 2067935;
const LAQUARI: u32 = 78868776;
const MANICA: u32 = 52496105;
const MURMILLO: u32 = 5975022;
const OCTAVIUS: u32 = 29590752;
const PARRY: u32 = 52228131;
const PROVING_GROUND: u32 = 35224440;
const RESPITE: u32 = 98891840;
const RETIARI: u32 = 612115;
const SAMNITE: u32 = 2619149;
const SECUTOR: u32 = 77642288;
const SPARTACUS: u32 = 79580323;
const TEST_APE: u32 = 3030892;
const TORAX: u32 = 65984457;
const TROJAN: u32 = 76384284;
const BEAST: u16 = 0x1019;

#[derive(Clone, Default)]
pub struct Pilot {
    /// The turn Defensive Tactics guards all of ours.
    guarded: u32,
    /// A beast that bears the Shield or Manica, and the turn it took it up.
    armed: Option<(u32, CardRef)>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Gladiator>::default()]))
}

fn code_of(ctx: &Ctx, c: &CardView) -> u32 {
    c.code.map_or(0, |code| ctx.canonical(code))
}

fn is_beast(ctx: &Ctx, c: &CardView) -> bool {
    let d = ctx.view_data(c);
    d.is_monster() && d.in_set(BEAST)
}

/// Our face-up Gladiator Beasts.
fn arena<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && is_beast(ctx, c)).collect()
}

/// We can still attack this turn.
fn before_battle(t: &Turn) -> bool {
    t.ctx.my_turn() && t.ctx.main1() && t.has(ChoiceKind::EnterBattle) && t.ctx.attack_locks().is_empty()
}

/// Cards of theirs on the field.
fn theirs(ctx: &Ctx) -> usize {
    ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len()
}

fn in_extra(ctx: &Ctx, code: u32) -> bool {
    ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, code))
}

/// What a card of ours in the hand is still good for there: a beast that must
/// come from the Deck is good for nothing but a price.
fn worth_in_hand(ctx: &Ctx, code: u32) -> i32 {
    let twice = ctx.count_in(ctx.me, Location::Hand, code) >= 2;
    match code {
        OCTAVIUS | ALEXANDER => 100,
        SPARTACUS => 200,
        SECUTOR => 250,
        RETIARI => 500,
        MURMILLO => 550,
        TORAX => 700,
        MANICA | GLADIUS => 750,
        HALBERD => if ctx.spell_traps(ctx.opp).is_empty() { 600 } else { 1300 },
        COLOSSEUM if ctx.face_up_on_field(ctx.me, COLOSSEUM) => 800,
        SAMNITE => 1100,
        HOPLOMUS => if twice { 700 } else { 1300 },
        ARCHFIEND_SHIELD => 1200,
        RESPITE | GLADIATORS_RETURN => 900,
        BESTIARI => 1400,
        DIMACARI | LANISTA => 1450,
        _ if twice => 1300,
        EQUESTE | DARIUS => 1700,
        LAQUARI => 1900,
        _ => 1800,
    }
}

/// Gladiator Beast cards of our hand, the one to give up first ahead.
fn purse<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    let mut held: Vec<&CardView> = ctx.hand().into_iter().filter(|c| ctx.view_data(c).in_set(BEAST)).collect();
    held.sort_by_key(|c| worth_in_hand(ctx, code_of(ctx, c)));
    held
}

/// A beast of ours that can attack and beats nothing that stands before it.
fn outgrown<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    let stands = ctx.monsters(ctx.opp);
    let best = arena(ctx).into_iter().filter(|c| ctx.can_attack(c) && c.position.attack).max_by_key(|c| c.attack)?;
    let wins = stands.iter().any(|c| !c.known() || matches!(tactics::default_outcome(ctx, best, c, 0), Outcome::Win { .. }));
    (!stands.is_empty() && !wins).then_some(best)
}

/// A monster that falls in battle for one from the Deck: its attack on this
/// one costs no more than we can spare.
fn falls_well(ctx: &Ctx, attack: i32, b: &CardView) -> bool {
    b.position.face_up && b.position.attack && b.attack > attack && ctx.my_lp() - (b.attack - attack) >= 2500
}

/// The weak beast of our hand that is theirs for as long as our attack takes.
fn gift(t: &Turn) -> Option<CardRef> {
    let ctx = t.ctx;
    let best = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).max().unwrap_or(0);
    let gift = ctx.hand().into_iter().filter(|c| is_beast(&ctx, c)).min_by_key(|c| ctx.view_data(c).attack)?;
    (before_battle(t) && ctx.view_data(gift).attack < best).then_some(gift.at)
}

/// The search waits for the turn that needs a beast: one to Summon, the other
/// half of Gyzarus, or the price of a Counter Trap that is Set.
fn search_pays(ctx: &Ctx) -> bool {
    let ready = |code: &u32| ctx.in_hand(*code);
    let playable = [LAQUARI, DARIUS, EQUESTE, HOPLOMUS, LANISTA, DIMACARI, BESTIARI];
    let fuses = !arena(ctx).is_empty() && !ctx.obs.summon_used && theirs(ctx) >= 1 && in_extra(ctx, GYZARUS) && !ctx.face_up_on_field(ctx.me, BESTIARI) && !ctx.in_hand(BESTIARI);
    let counters = ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, DISARM) || ctx.is(c, PARRY)) && purse(ctx).is_empty();
    let best = playable.iter().filter(|c| ready(c)).map(|c| ctx.data(*c).attack).max().unwrap_or(0);
    let weakest = ctx.monsters(ctx.opp).iter().filter(|c| c.known()).map(|c| ctx.battle_stat(c)).min();
    let answers = !ctx.obs.summon_used && weakest.map_or(false, |w| best <= w && w < ctx.data(LAQUARI).attack);
    (!playable.iter().any(ready) && !ctx.obs.summon_used) || fuses || counters || answers
}

impl Pilot {
    /// One of our beasts has an attack to make.
    fn swings(&self, ctx: &Ctx) -> bool {
        let stands = ctx.monsters(ctx.opp);
        arena(ctx).into_iter().filter(|c| ctx.can_attack(c) && c.position.attack).any(|a| {
            stands.is_empty() || stands.iter().any(|b| !b.known() || self.stands(ctx, a) || matches!(tactics::default_outcome(ctx, a, b, 0), Outcome::Win { .. }))
        })
    }

    /// This beast is still there after the battle, whatever it attacks.
    fn stands(&self, ctx: &Ctx, c: &CardView) -> bool {
        self.guarded == ctx.obs.turn || self.armed == Some((ctx.obs.turn, c.at))
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            GAIODIAZ => 2700,
            OCTAVIUS | ALEXANDER | SPARTACUS if ctx.in_hand(code) => 500,
            DIMACARI | LANISTA | SAMNITE => 1600,
            TORAX | RETIARI => 1000,
            DOUBLE_TAG_TEAM => 1700,
            DISARM => 1600,
            PARRY | DEFENSIVE_TACTICS | HALBERD | ARCHFIEND_SHIELD => 1400,
            MANICA | GLADIUS | GLADIATOR_LASH => 1100,
            RESPITE | TEST_APE => 1100,
            GLADIATORS_RETURN | TROJAN => 900,
            COLOSSEUM => if ctx.face_up_on_field(ctx.me, code) { 1000 } else { 1800 },
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = card_of(t, c) else { return false };
        match (c.kind, code) {
            // It breaks one of ours where they have none.
            (ChoiceKind::Activate, HALBERD) => ctx.spell_traps(ctx.opp).is_empty() || !before_battle(t) || !self.swings(&ctx),
            (ChoiceKind::Activate, PROVING_GROUND) => !search_pays(&ctx),
            (ChoiceKind::Activate, TROJAN) => gift(t).is_none(),
            (ChoiceKind::Activate, RESPITE) => {
                let held = purse(&ctx).iter().filter(|k| !ctx.is(k, RESPITE)).count();
                let idle = purse(&ctx).iter().filter(|k| !ctx.is(k, RESPITE) && worth_in_hand(&ctx, code_of(&ctx, k)) < 1000).count();
                !(idle >= 2 || (ctx.obs.summon_used && held >= 2))
            }
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !ctx.face_up_on_field(ctx.me, COLOSSEUM) {
            if let Some(i) = t.activate(COLOSSEUM) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(RESPITE) {
            return t.pick(i);
        }
        if before_battle(t) {
            // One that does not fall attacks what it does not beat.
            if let Some(weak) = outgrown(&ctx).filter(|c| !self.stands(&ctx, c)) {
                if let Some(i) = t.activate(DEFENSIVE_TACTICS) {
                    self.guarded = ctx.obs.turn;
                    return t.pick(i);
                }
                let least = ctx.monsters(ctx.opp).iter().filter(|c| c.known()).map(|c| ctx.battle_stat(c) - weak.attack).min().unwrap_or(0);
                if least <= 1200 && ctx.my_lp() - least >= 2500 {
                    for code in [MANICA, ARCHFIEND_SHIELD] {
                        if let Some(i) = t.activate(code) {
                            self.armed = Some((ctx.obs.turn, weak.at));
                            return t.pick_targeting(i, vec![weak.at]);
                        }
                    }
                }
            }
            if let (Some(i), Some(gift)) = (t.activate(TROJAN), gift(t)) {
                return t.pick_targeting(i, vec![gift]);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let normal = c.kind == ChoiceKind::NormalSummon;
        let attack = ctx.data(code).attack;
        let open = ctx.monsters(ctx.opp).is_empty();
        let wins = before_battle(t) && (open || ctx.monsters(ctx.opp).iter().any(|c| !c.known() || ctx.battle_stat(c) < attack));
        Some(match code {
            TEST_APE => {
                let falls = before_battle(t) && ctx.monsters(ctx.opp).iter().any(|c| falls_well(&ctx, 700, c));
                if normal { falls.then_some(2050.0) } else { (!falls).then_some(1000.0) }
            }
            // They come by an exchange, or not at all.
            OCTAVIUS | ALEXANDER | SPARTACUS => return None,
            LANISTA if normal => Some(if wins { 2050.0 } else { 1500.0 }),
            DIMACARI | SAMNITE if normal => Some(if wins { 1950.0 } else { 1300.0 }),
            RETIARI if normal => wins.then_some(1650.0),
            TORAX if normal => (wins && open).then_some(1500.0),
            MURMILLO | SECUTOR if normal && arena(&ctx).len() >= 2 => None,
            _ => return None,
        })
    }

    fn attack_outcome(&self, ctx: &Ctx, a: &CardView, b: &CardView) -> Option<Outcome> {
        if ctx.is(a, TEST_APE) {
            return falls_well(ctx, a.attack, b).then_some(Outcome::Win { trick: false });
        }
        if is_beast(ctx, a) && self.stands(ctx, a) && !matches!(code_of(ctx, a), TORAX | OCTAVIUS) {
            let hurt = if self.guarded == ctx.obs.turn { 0 } else { (ctx.battle_stat(b) - a.attack).max(0) };
            return Some(if ctx.my_lp() - hurt >= 2000 { Outcome::Win { trick: false } } else { Outcome::Lose });
        }
        None
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        let hostile = t.hostile_top();
        Some(match card_of(t, c)? {
            // They follow our own exchange, on top of what it chained.
            DOUBLE_TAG_TEAM => Response::new(if arena(&ctx).len() < 3 { 150.0 } else { 0.0 }),
            GLADIATOR_LASH => Response::new(if ctx.hand_size(ctx.opp) >= 1 { 140.0 } else { 0.0 }),
            TEST_APE => Response::new(110.0),
            DEFENSIVE_TACTICS => match ctx.incoming_attack() {
                Some((a, b)) if self.guarded != ctx.obs.turn => {
                    let lost = b.map_or(false, |b| is_beast(&ctx, b) && a.attack >= if b.position.attack { b.attack } else { b.defense + 1 });
                    let hit = match b { None => a.attack, Some(b) if b.position.attack => (a.attack - b.attack).max(0), _ => 0 };
                    if lost || hit >= ctx.my_lp() {
                        self.guarded = ctx.obs.turn;
                        Response::new(78.0)
                    } else {
                        Response::no()
                    }
                }
                _ => Response::no(),
            },
            DISARM | PARRY => match hostile {
                Hostile::Link(link) => {
                    let price = purse(&ctx).first().map_or(2000, |c| worth_in_hand(&ctx, code_of(&ctx, c)));
                    let gain = [Location::MonsterZone, Location::SpellTrapZone]
                        .iter()
                        .flat_map(|at| ctx.pile(ctx.me, *at))
                        .filter(|c| staples::doomed(&ctx, link, c.at) || staples::destroys(&ctx, link, c.at))
                        .count() as i32 * 1200;
                    let big = matches!(ctx.canonical(link.code), staples::MONSTER_REBORN | staples::DARK_HOLE | staples::HEAVY_STORM);
                    Response::new(if big || price <= 1200 || gain >= price { 88.0 } else { 0.0 })
                }
                _ => Response::no(),
            },
            TROJAN => Response::no(),
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        if asker(t) == Some(TROJAN) {
            return Some(Position::FACE_UP_ATTACK);
        }
        // One of ours that comes in our own Battle Phase attacks at once.
        let code = ctx.canonical(code);
        let fights = ctx.my_turn() && asker(t) == Some(TEST_APE) && ctx.data(code).attack >= 1500;
        fights.then_some(Position::FACE_UP_ATTACK)
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let by = asker(t);
        let data = ctx.data(code);
        let beast = data.is_monster() && data.in_set(BEAST);
        let up = |code: u32| ctx.face_up_on_field(ctx.me, code);
        let late = ctx.my_turn() && ctx.phase() != Some(Phase::Main1);
        match t.decision.hint {
            // The price: what must come from the Deck, or has done its work.
            Hint::ToDeck | Hint::Discard if m.at.location == Location::Hand => Some(if data.in_set(BEAST) {
                10_000.0 - worth_in_hand(&ctx, code) as f64
            } else {
                return None;
            }),
            Hint::SpecialSummon if by == Some(DOUBLE_TAG_TEAM) && beast => {
                let fuses = theirs(&ctx) >= 1 && in_extra(&ctx, GYZARUS);
                let spare = if m.at.location == Location::Hand { 1500.0 - worth_in_hand(&ctx, code) as f64 } else { 0.0 };
                Some(match code {
                    BESTIARI if fuses && !up(BESTIARI) => 4000.0,
                    // Any second half goes back to the Deck with her.
                    _ if fuses && up(BESTIARI) => 3000.0 + spare + data.attack as f64 / 10.0,
                    HOPLOMUS if ctx.opp_best_attack() >= 1800 && ctx.opp_best_attack() <= 2100 && !late => 2300.0,
                    LAQUARI => 2200.0,
                    _ => data.attack as f64 + spare / 10.0,
                })
            }
            Hint::SpecialSummon if by == Some(TEST_APE) && beast => {
                let more = !ctx.my_turn() && ctx.opp_best_attack() >= 1800;
                Some(match code {
                    BESTIARI if !arena(&ctx).is_empty() && theirs(&ctx) >= 1 && in_extra(&ctx, GYZARUS) => 3000.0,
                    HOPLOMUS if more => 2500.0,
                    _ => data.attack as f64,
                })
            }
            // Who follows whom at the end of a battle.
            Hint::SpecialSummon if beast && m.at.location == Location::Deck => {
                let set = ctx.set_backrow(ctx.opp).len();
                let lanista = late && !arena(&ctx).is_empty() && theirs(&ctx) >= 1 && in_extra(&ctx, GYZARUS) && ctx.count_in(ctx.me, Location::Graveyard, BESTIARI) > 0;
                Some(match code {
                    SPARTACUS => if ctx.opp_best_attack() > 2200 { 2500.0 } else { 2700.0 },
                    ALEXANDER => 2500.0,
                    OCTAVIUS => if set > 0 { 2960.0 } else { 1600.0 },
                    LANISTA => if lanista { 3350.0 } else { 1950.0 },
                    DIMACARI => if ctx.monsters(ctx.opp).is_empty() { 2250.0 } else { 1800.0 },
                    TORAX => if ctx.hand_size(ctx.me) <= 1 { 1700.0 } else { 1200.0 },
                    SAMNITE => 1700.0,
                    RETIARI => 1100.0,
                    SECUTOR => 900.0,
                    _ => return None,
                })
            }
            Hint::SpecialSummon if by == Some(TROJAN) => Some(-(data.attack as f64)),
            Hint::AddToHand if by == Some(PROVING_GROUND) && code == HOPLOMUS => {
                let best = ctx.opp_best_attack();
                let wall = arena(&ctx).is_empty() && !ctx.in_hand(HOPLOMUS) && (ctx.obs.turn == 1 || (1800..=2200).contains(&best));
                wall.then_some(2350.0)
            }
            Hint::AddToHand if by == Some(SPARTACUS) => Some(match code {
                HALBERD if !ctx.spell_traps(ctx.opp).is_empty() => 3000.0,
                ARCHFIEND_SHIELD => 2500.0,
                MANICA => 2000.0,
                _ => 1000.0,
            }),
            _ => None,
        }
    }
}
