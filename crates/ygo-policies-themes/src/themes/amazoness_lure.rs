//! The `amazoness-lure` theme: Amazoness Swords Woman gives the opponent the
//! damage of her battles, and a table of Amazoness refills itself around her.
//!
//! The hand-made pilot of the Amazoness stands under this one. Here every
//! monster that comes, from the hand, from the Deck by Amazoness Village and
//! Queen's Pawn or from the Graveyard, is chosen by what it does at once: a
//! bigger monster opposite calls for Swords Woman, Spells and Traps for Sage,
//! something to beat or an open field for the most ATK. Swords Woman attacks
//! what is bigger while something keeps her or Village replaces her, and the
//! lures (Ring of Magnetism, Staunch Defender, Taunt, Shift, Battle Mania)
//! are played for her alone. Amazoness Spellcaster gives the ATK of their
//! biggest monster to the one of ours with the least of her own, just before
//! the attack. Hero Kid comes by Special Summon, for the cards that count
//! bodies, and Amazoness Archer shoots only to win.
use ygo_policies::agent::{Hostile, Response, Strategy, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::amazoness::Amazoness;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;
use crate::common::choices::{asker, card_of};

const ARCHER: u32 = 91869203;
const ARCHERS: u32 = 67987611;
const A_FORCES: u32 = 403847;
const BATTLE_MANIA: u32 = 31245780;
const BLOWPIPER: u32 = 73574678;
const CAPTAIN: u32 = 2460565;
const CHAIN_MASTER: u32 = 29654737;
const COMMAND_KNIGHT: u32 = 10375182;
const EARTHBOUND: u32 = 65743242;
const FAMILIAR_KNIGHT: u32 = 89731911;
const FIGHTER: u32 = 55821894;
const HERO_KID: u32 = 32679370;
const MIST_BODY: u32 = 47529357;
const PALADIN: u32 = 47480070;
const PAWN: u32 = 58477767;
const QUEEN: u32 = 15951532;
const RESCUE: u32 = 80193355;
const RING: u32 = 20436034;
const RISING_ENERGY: u32 = 78211862;
const SAGE: u32 = 53162898;
const SHIFT: u32 = 59560625;
const SOLIDARITY: u32 = 86780027;
const SPELLCASTER: u32 = 81325903;
const SPIRIT: u32 = 36100154;
const STAUNCH_DEFENDER: u32 = 92854392;
const SWORDS_WOMAN: u32 = 94004268;
const TAUNT: u32 = 90740329;
const TIGER: u32 = 10979723;
const TRAINEE: u32 = 89567993;
const UNFRIENDLY: u32 = 65475294;
const VILLAGE: u32 = 712559;
const WARRIOR_LADY: u32 = 5438492;
const WILLPOWER: u32 = 22082163;
const AMAZONESS: u16 = 0x4;

#[derive(Clone, Default)]
pub struct Pilot {
    /// The turn Village brought its monster.
    refilled: u32,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Amazoness>::default()]))
}

fn code_of(ctx: &Ctx, c: &CardView) -> u32 {
    c.code.map_or(0, |code| ctx.canonical(code))
}

fn sister(ctx: &Ctx, code: u32) -> bool {
    let d = ctx.data(code);
    d.is_monster() && d.in_set(AMAZONESS)
}

/// We can still attack this turn.
fn before_battle(t: &Turn) -> bool {
    t.ctx.my_turn() && t.ctx.main1() && t.has(ChoiceKind::EnterBattle) && t.ctx.attack_locks().is_empty()
}

/// Our attacks are done with, or there are none this turn.
fn after_battle(t: &Turn) -> bool {
    t.decision.kind == DecisionKind::Idle && !t.has(ChoiceKind::EnterBattle)
}

/// Our Swords Woman on the field, face-up.
fn lure<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.position.attack && ctx.is(c, SWORDS_WOMAN)).max_by_key(|c| ctx.battle_proof(c))
}

/// Who should be the only target: she, or the Fighter while no battle
/// fells her: neither costs us damage.
fn bearer<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    lure(ctx).or_else(|| ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, FIGHTER) && ctx.battle_proof(c)))
}

/// Their monsters that can attack next, the strongest first.
fn attackers<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    let mut all: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.known() && c.position.face_up).collect();
    all.sort_by_key(|c| -c.attack);
    all
}

fn sisters_up(ctx: &Ctx) -> i32 {
    ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && sister(ctx, code_of(ctx, c))).count() as i32
}

/// The ATK a monster has once it stands on our side.
fn arrives_with(ctx: &Ctx, code: u32) -> i32 {
    let up = |code: u32| ctx.face_up_on_field(ctx.me, code);
    let bodies = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).count() as i32 + 1;
    let mut attack = ctx.data(code).attack;
    if sister(ctx, code) && up(VILLAGE) {
        attack += 200;
    }
    match code {
        PALADIN => attack += 100 * (sisters_up(ctx) + 1),
        TIGER => attack += 400 * (sisters_up(ctx) + 1),
        COMMAND_KNIGHT => attack += 400,
        _ => {}
    }
    if up(COMMAND_KNIGHT) {
        attack += 400;
    }
    if up(A_FORCES) {
        attack += 200 * bodies;
    }
    if up(SOLIDARITY) && ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).is_monster()) {
        attack += 800;
    }
    attack
}

/// The one of ours that takes their biggest monster's ATK, and that monster.
fn exchange(ctx: &Ctx) -> Option<(CardRef, CardRef, i32)> {
    let ours = ctx
        .monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up && c.position.attack && ctx.can_attack(c) && sister(ctx, code_of(ctx, c)))
        .min_by_key(|c| ctx.view_data(c).attack)?;
    let big = ctx.monsters(ctx.opp).into_iter().filter(|c| c.known() && c.position.face_up).max_by_key(|c| ctx.view_data(c).attack)?;
    let gain = ctx.view_data(big).attack - ctx.view_data(ours).attack;
    let (hits, left) = (ours.attack + gain, if big.position.attack { big.attack - gain } else { big.defense });
    (gain > 0 && hits > left).then_some((ours.at, big.at, gain))
}

impl Pilot {
    /// Village still replaces one of ours this turn.
    fn refills(&self, ctx: &Ctx) -> bool {
        ctx.face_up_on_field(ctx.me, VILLAGE) && self.refilled != ctx.obs.turn
    }

    /// How much this monster does at once if it comes now.
    fn does(&self, ctx: &Ctx, code: u32, fights: bool) -> f64 {
        let power = arrives_with(ctx, code);
        let foes = ctx.monsters(ctx.opp);
        let open = foes.is_empty();
        let spirit = if ctx.face_up_on_field(ctx.me, SPIRIT) && sister(ctx, code) { 1000 } else { 0 };
        let falls = |c: &CardView| {
            let stat = if c.known() { ctx.battle_stat(c) } else { 1500 };
            stat < power || (stat < power + spirit && stat > power)
        };
        let beats = foes.iter().any(|c| falls(c));
        let above = foes.iter().filter(|c| c.known()).map(|c| ctx.battle_stat(c) - power).max().unwrap_or(0);
        let kept = ctx.face_up_on_field(ctx.me, QUEEN);
        let base = power as f64 / 10.0;
        match code {
            SWORDS_WOMAN if fights && above >= 300 && (kept || self.refills(ctx) || above >= 1000) => 2700.0 + above as f64 / 2.0,
            // Nobody gains by attacking her.
            SWORDS_WOMAN if ctx.opp_best_attack() > power || (!fights && open) => 2450.0 + if kept { 500.0 } else { 0.0 },
            SAGE if fights && !ctx.spell_traps(ctx.opp).is_empty() && (open || beats) => 2800.0,
            _ if fights && (open || beats) => 2300.0 + base,
            FIGHTER => 2150.0,
            CHAIN_MASTER => 2000.0 + base,
            _ => 1800.0 + base,
        }
    }

    /// A battle Swords Woman should look for: what it costs them, and whether
    /// she is worth it.
    fn burns(&self, ctx: &Ctx, her: &CardView, foe: &CardView) -> Option<i32> {
        let met = ctx.attack_meets(Some(her), foe);
        let damage = met.stat - her.attack;
        if damage <= 0 || met.facts.no_damage || met.facts.before_damage || !foe.position.face_up {
            return None;
        }
        // In Defense Position the difference is ours, and theirs by her, and she stays.
        let stays = ctx.battle_proof(her) || !foe.position.attack;
        let pays = damage >= ctx.opp_lp() || (!ctx.attack_negatable(foe) && (stays && damage >= 300 || self.refills(ctx) && damage >= 400 || damage >= 1200));
        pays.then_some(damage)
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            VILLAGE if ctx.face_up_on_field(ctx.me, VILLAGE) => 700,
            STAUNCH_DEFENDER | TAUNT | SHIFT | BATTLE_MANIA | EARTHBOUND => 900,
            RING | MIST_BODY | RISING_ENERGY | RESCUE => 1000,
            BLOWPIPER | HERO_KID => 900,
            ARCHERS | SPELLCASTER | PAWN => 1500,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = card_of(t, c) else { return false };
        if c.kind != ChoiceKind::Activate {
            return false;
        }
        match code {
            // Two bodies are worth more than 1200, unless it is the end.
            ARCHER => ctx.opp_lp() > 1200 * (ctx.monsters(ctx.me).len() as i32 / 2) || before_battle(t),
            RING => bearer(&ctx).map_or(true, |her| {
                let most = attackers(&ctx).first().map_or(0, |c| c.attack - her.attack + 500);
                !(ctx.battle_proof(her) || most >= 800 || (after_battle(t) && most >= 300))
            }),
            MIST_BODY => lure(&ctx).is_none() && !ctx.face_up_on_field(ctx.me, QUEEN),
            SPELLCASTER => !before_battle(t) || exchange(&ctx).is_none(),
            VILLAGE => c.at().map(|a| a.location) == Some(Location::Hand) && ctx.face_up_on_field(ctx.me, VILLAGE),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate(ARCHER) {
            return t.pick(i);
        }
        if let Some(her) = lure(&ctx).filter(|her| !ctx.battle_proof(her)) {
            if let Some(i) = t.activate(MIST_BODY) {
                return t.pick_targeting(i, vec![her.at]);
            }
        }
        if let (Some(i), Some(her)) = (t.activate(RING), bearer(&ctx)) {
            return t.pick_targeting(i, vec![her.at]);
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Once the others are there: what we cannot beat, or a great deal of damage.
        let (ours, big, gain) = exchange(&ctx)?;
        let foe = ctx.card(big)?;
        let best = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).max().unwrap_or(0);
        if ctx.battle_stat(foe) >= best || (gain >= 1500 && foe.position.attack) || 2 * gain >= ctx.opp_lp() {
            let i = t.activate(SPELLCASTER)?;
            return t.pick_targeting(i, vec![ours, big]);
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let normal = c.kind == ChoiceKind::NormalSummon;
        let fights = before_battle(t);
        let partner = ctx.hand().into_iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4 && !ctx.is(c, CAPTAIN)).count() > 0;
        if code == QUEEN {
            return None;
        }
        if sister(&ctx, code) {
            let score = self.does(&ctx, code, fights);
            let holds = matches!(code, SWORDS_WOMAN | FIGHTER) || ctx.face_up_on_field(ctx.me, QUEEN);
            let worst = ctx.opp_best_attack() - arrives_with(&ctx, code);
            // What does nothing now and would only cost us damage waits face-down.
            let hides = score < 2300.0 && !holds && worst >= 400;
            return Some(match (normal, hides) {
                (true, false) | (false, true) => Some(if hides { 1500.0 + ctx.data(code).defense as f64 / 10.0 } else { score }),
                _ => None,
            });
        }
        Some(match code {
            CAPTAIN if normal && partner => Some(2950.0),
            HERO_KID => {
                // He is worth something only by a Special Summon.
                let waits = ctx.in_hand(CAPTAIN) || !ctx.monsters(ctx.me).is_empty();
                if normal || waits { None } else { Some(700.0) }
            }
            WARRIOR_LADY if normal => {
                let falls = fights && ctx.monsters(ctx.opp).iter().any(|c| c.known() && c.position.face_up && c.position.attack && c.attack > 1100);
                falls.then_some(1900.0)
            }
            UNFRIENDLY if normal => {
                let fed = ctx.monsters(ctx.me).iter().any(|c| ctx.view_data(c).attack < 1500);
                Some(if fed || self.does(&ctx, code, fights) >= 2300.0 { 2400.0 } else { 900.0 })
            }
            _ => return None,
        })
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if ctx.effects_drained() {
            return None;
        }
        let mut best: Option<(i32, usize, CardRef)> = None;
        for (i, c) in t.choices() {
            if c.kind != ChoiceKind::Attack || card_of(t, c) != Some(SWORDS_WOMAN) {
                continue;
            }
            let Some(her) = t.view(c) else { continue };
            for foe in ctx.monsters(ctx.opp) {
                if let Some(damage) = self.burns(&ctx, her, foe) {
                    if best.map_or(true, |b| damage > b.0) {
                        best = Some((damage, i, foe.at));
                    }
                }
            }
        }
        let (_, i, foe) = best?;
        t.pick_targeting(i, vec![foe])
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        let attack = ctx.incoming_attack();
        let her = lure(&ctx);
        let foes = attackers(&ctx);
        let theirs = !ctx.my_turn();
        // What all of theirs cost them if they must attack her.
        let toll = |her: &CardView| -> i32 {
            let each = foes.iter().map(|c| (c.attack - her.attack).max(0));
            if ctx.battle_proof(her) { each.sum() } else { each.max().unwrap_or(0) }
        };
        Some(match card_of(t, c)? {
            VILLAGE if c.at().map(|a| a.location) != Some(Location::Hand) => {
                self.refilled = ctx.obs.turn;
                Response::new(130.0)
            }
            PAWN | WARRIOR_LADY | HERO_KID | TRAINEE | BLOWPIPER => Response::new(125.0),
            CHAIN_MASTER => Response::new(if ctx.my_lp() > 2500 && ctx.hand_size(ctx.opp) > 0 { 120.0 } else { 0.0 }),
            STAUNCH_DEFENDER => match (attack, her) {
                (Some((a, b)), Some(her)) => {
                    let elsewhere = b.map_or(true, |b| b.at != her.at);
                    let saves = elsewhere && b.map_or(true, |b| a.attack >= b.attack);
                    if toll(her) >= 700 || (saves && toll(her) >= 200) || toll(her) >= ctx.opp_lp() {
                        Response::targeting(82.0, vec![her.at])
                    } else {
                        Response::no()
                    }
                }
                (Some((a, _)), None) => {
                    // All of theirs run into one that beats them.
                    let wall = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.position.attack).max_by_key(|c| c.attack);
                    match wall {
                        Some(w) if w.attack > a.attack && foes.iter().all(|c| c.attack < w.attack) && foes.len() >= 2 => Response::targeting(80.0, vec![w.at]),
                        _ => Response::no(),
                    }
                }
                _ => Response::no(),
            },
            TAUNT => match her {
                Some(her) if theirs && toll(her) >= 500 && attack.is_none() => Response::targeting(76.0, vec![her.at]),
                _ => Response::no(),
            },
            BATTLE_MANIA => {
                let alone = her.map_or(false, |her| ctx.monsters(ctx.me).len() == 1 || ctx.battle_proof(her));
                let weakest = ctx.monsters(ctx.me).iter().filter(|c| c.position.attack).map(|c| c.attack).min().unwrap_or(0);
                let strong = !ctx.monsters(ctx.me).is_empty() && ctx.monsters(ctx.me).iter().all(|c| c.position.attack) && !foes.is_empty() && foes.iter().all(|c| c.attack < weakest);
                Response::new(if theirs && (strong || alone && her.map_or(0, |h| toll(h)) >= 500) { 78.0 } else { 0.0 })
            }
            SHIFT | EARTHBOUND => match attack {
                Some((a, Some(b))) => {
                    let to_her = her.filter(|her| her.at != b.at && a.attack - her.attack >= 300);
                    let stronger = ctx.monsters(ctx.me).into_iter().find(|c| c.at != b.at && c.position.face_up && c.position.attack && c.attack > a.attack);
                    let lost = a.attack >= if b.position.attack { b.attack } else { b.defense + 1 } && !ctx.is(b, SWORDS_WOMAN);
                    match to_her.or(stronger) {
                        Some(to) if lost || ctx.battle_proof(to) => Response::targeting(80.0, vec![to.at]),
                        _ => Response::no(),
                    }
                }
                _ => return None,
            },
            RISING_ENERGY => match attack {
                Some((a, Some(b))) if theirs => {
                    if ctx.is(b, SWORDS_WOMAN) && b.position.face_up && (a.attack + 1500 - b.attack >= ctx.opp_lp() || ctx.battle_proof(b)) {
                        Response::targeting(84.0, vec![a.at])
                    } else if b.position.attack && !ctx.is(b, SWORDS_WOMAN) && a.attack >= b.attack && a.attack < b.attack + 1500 {
                        Response::targeting(70.0, vec![b.at])
                    } else {
                        Response::no()
                    }
                }
                _ => Response::no(),
            },
            ARCHERS => match attack {
                Some((a, b)) if theirs => {
                    let saved = b.map_or(false, |b| b.position.attack && a.attack >= b.attack && a.attack - 500 < b.attack);
                    let weakest = ctx.monsters(ctx.me).iter().filter(|c| c.position.attack).map(|c| c.attack).min().unwrap_or(0);
                    let dragged = ctx.monsters(ctx.opp).iter().filter(|c| !c.position.attack && (!c.known() || ctx.view_data(c).attack - 500 < weakest)).count();
                    let kept = ctx.face_up_on_field(ctx.me, QUEEN) && a.attack - 500 < weakest;
                    Response::new(if saved || kept || (dragged > 0 && weakest >= 1500) { 84.0 } else { 0.0 })
                }
                _ => Response::no(),
            },
            RESCUE => match t.hostile_top() {
                Hostile::Link(link) => {
                    let hit = ctx.monsters(ctx.me).into_iter().any(|c| staples::doomed(&ctx, link, c.at) || staples::destroys(&ctx, link, c.at));
                    let comes = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster()).map(|c| ctx.view_data(c).attack).max().unwrap_or(0);
                    Response::new(if hit || comes >= 2000 { 92.0 } else { 0.0 })
                }
                _ => Response::no(),
            },
            WILLPOWER => {
                let grave = ctx.graveyard(ctx.me);
                let worth = grave.iter().any(|c| ctx.is(c, QUEEN) || ctx.is(c, SWORDS_WOMAN) || ctx.is(c, PALADIN));
                // At the end of their turn, or against an attack that finds us open.
                let open = attack.map_or(false, |(_, b)| b.is_none()) || (theirs && ctx.phase() == Some(Phase::End));
                Response::new(if worth && open { 80.0 } else { 0.0 })
            }
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        let power = arrives_with(&ctx, code);
        if code == HERO_KID {
            let fights = ctx.my_turn() && power >= 1200;
            return Some(if fights { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE });
        }
        // Under attack only she and the Fighter cost us nothing standing up.
        if sister(&ctx, code) && !ctx.my_turn() && !matches!(code, SWORDS_WOMAN | FIGHTER) && ctx.opp_best_attack() >= power {
            return Some(Position::FACE_UP_DEFENSE);
        }
        None
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let by = asker(t);
        if m.at.controller != ctx.me {
            // The Blowpiper takes 500 from what we beat for it, else from the biggest.
            if by == Some(BLOWPIPER) {
                let c = ctx.card(m.at)?;
                let best = ctx.my_best_attack();
                return Some(if c.position.attack && c.attack >= best && c.attack - 500 < best { 9000.0 } else { c.attack as f64 });
            }
            return None;
        }
        let code = ctx.canonical(m.code?);
        let fights = ctx.my_turn() && !matches!(ctx.phase(), Some(Phase::Main2 | Phase::End));
        match t.decision.hint {
            Hint::SpecialSummon | Hint::AddToHand if by == Some(CAPTAIN) || by == Some(WARRIOR_LADY) || by == Some(HERO_KID) || sister(&ctx, code) => {
                let counted = ctx.face_up_on_field(ctx.me, A_FORCES) || ctx.in_hand(A_FORCES) || ctx.face_up_on_field(ctx.me, SOLIDARITY);
                let kids = ctx.count_in(ctx.me, Location::Hand, HERO_KID) + ctx.count_in(ctx.me, Location::Graveyard, HERO_KID) + ctx.count_in(ctx.me, Location::MonsterZone, HERO_KID);
                Some(match code {
                    HERO_KID => if kids >= 3 { 500.0 } else if counted || ctx.opp_best_attack() >= 2000 { 3000.0 } else { 2380.0 },
                    QUEEN if t.decision.hint == Hint::SpecialSummon || !ctx.face_up_on_field(ctx.me, QUEEN) => 6000.0,
                    _ => {
                        let held = if t.decision.hint == Hint::AddToHand && ctx.in_hand(code) { 600.0 } else { 0.0 };
                        self.does(&ctx, code, fights) - held
                    }
                })
            }
            // Who makes room for the Queen, or is shot.
            Hint::Tribute | Hint::Release => Some(match code {
                HERO_KID => 9000.0,
                FAMILIAR_KNIGHT | CAPTAIN | WARRIOR_LADY => 8800.0,
                BLOWPIPER => 8500.0,
                SWORDS_WOMAN | QUEEN => 1000.0,
                _ => 8000.0 - ctx.card(m.at).map_or(0, |c| c.attack) as f64,
            }),
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        // Their attack goes to the monster we choose, not to us.
        (asker(t) == Some(EARTHBOUND) && t.decision.choices.len() > 1).then_some(1)
    }
}
