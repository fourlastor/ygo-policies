//! Koa'ki Meiru: monsters above their Level's numbers, each asking in our
//! End Phase for the Iron Core or for a card of its own kind to be shown.
//!
//! What the deck wants: the card to show stays in the hand, for showing costs
//! nothing and does for every End Phase, while the Core is spent once. So the
//! last card that can be shown for a body on the field is not played,
//! Summoned, Set or discarded, and the first body Summoned is the one whose
//! card is there. The Core is kept where it works by being shown: Urnight, a
//! monster from the Deck each turn, Automatic Laser, Iron Core Specimen Lab.
//! Where nothing can be shown, the body attacks, and is then a Tribute
//! (Rooklord, Strong Wind Dragon), a Synchro Material, or the Core is paid
//! for it. Boulder waits face-down and fetches what is missing.
use ygo_policies::agent::{Hostile, Response, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{staples, Strategy};

const ICE: u32 = 54520292;
const PANTHER: u32 = 74576482;
const HYDRO: u32 = 31692182;
const BOULDER: u32 = 6320631;
const TORNADO: u32 = 95204084;
const URNIGHT: u32 = 30936186;
const CRUSADER: u32 = 32314730;
const DRAGO: u32 = 12435193;
const MAXIMUS: u32 = 65026212;
const POWERHAND: u32 = 19642889;
const SPEEDER: u32 = 68809475;
const BERGZAK: u32 = 80367387;
const GUARDIAN: u32 = 45041488;
const ROOKLORD: u32 = 10060427;
const GHOUL: u32 = 5817857;
const SANDMAN: u32 = 49680980;
const TARO: u32 = 27416701;
const STRONG_WIND: u32 = 23770284;
const CORE: u32 = 36623431;
const TRANSPORT: u32 = 30770156;
const OVERCLOCK: u32 = 36560997;
const UMIIRUKA: u32 = 82999629;
const CORE_BLAST: u32 = 18517177;
const REINFORCEMENT: u32 = 8057630;
const LAB: u32 = 53039326;
const COMPRESSION: u32 = 13997673;
const SYNTHESIS: u32 = 99002135;
const RING: u32 = 46089249;
const LASER: u32 = 58990631;
const RECKONED: u32 = 11596936;
const CORE_BLASTER: u32 = 59385322;
const ARMOR: u32 = 20457551;
const BURDEN: u32 = 44947065;
const COMMAND_KNIGHT: u32 = 10375182;
const RAHZ: u32 = 89529919;
const GEARFRAME: u32 = 42940404;
const FORTRESS: u32 = 5556499;
const MICHIZURE: u32 = 37580756;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn face_up<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).collect()
}

fn koaki(code: u32) -> bool {
    asks(code) || matches!(code, HYDRO | BOULDER | TORNADO)
}

/// It asks for something in each of our End Phases.
fn asks(code: u32) -> bool {
    matches!(code, ICE | PANTHER | URNIGHT | CRUSADER | DRAGO | MAXIMUS | POWERHAND | SPEEDER | BERGZAK | GUARDIAN | ROOKLORD | GHOUL | SANDMAN)
}

fn count(ctx: &Ctx, code: u32) -> usize {
    ctx.hand().iter().filter(|c| ctx.is(c, code)).count()
}

/// What keeps `body` when it is shown.
fn shows(ctx: &Ctx, body: u32, card: &CardView) -> bool {
    let data = ctx.view_data(card);
    let race = |kind: u64| data.is_monster() && data.race as u64 & kind != 0;
    match body {
        ICE => data.is_spell() && data.is(types::CONTINUOUS),
        PANTHER => data.is_monster() && data.attribute & attributes::WATER != 0,
        URNIGHT | CRUSADER => race(races::BEAST_WARRIOR as u64),
        DRAGO => race(races::DRAGON as u64),
        SPEEDER => race(races::MACHINE as u64),
        BERGZAK | ROOKLORD => race(races::WARRIOR as u64),
        GUARDIAN | SANDMAN => race(races::ROCK as u64),
        GHOUL => race(races::ZOMBIE as u64),
        POWERHAND => data.is_trap() && !data.is(types::CONTINUOUS) && !data.is(types::COUNTER),
        MAXIMUS => koaki(code_of(ctx, card)),
        _ => false,
    }
}

/// How many cards of the hand can be shown for `body`, one copy of `without`
/// left out.
fn shown(ctx: &Ctx, body: u32, without: u32) -> usize {
    let all = ctx.hand().into_iter().filter(|c| shows(ctx, body, c)).count();
    let gone = ctx.hand().into_iter().any(|c| ctx.is(c, without) && shows(ctx, body, c));
    all - gone as usize
}

/// The body lives through our End Phase if `without` leaves the hand.
fn kept(ctx: &Ctx, body: u32, without: u32) -> bool {
    !asks(body) || shown(ctx, body, without) > 0
}

/// `code` is the last card of the hand that keeps a body of ours for nothing.
fn last_shown(ctx: &Ctx, code: u32) -> bool {
    face_up(ctx).into_iter().map(|c| code_of(ctx, c)).any(|body| body != MAXIMUS && asks(body) && kept(ctx, body, 0) && !kept(ctx, body, code))
}

/// A Core in the hand does more than keep one body.
fn core_works(ctx: &Ctx) -> bool {
    ctx.face_up_on_field(ctx.me, LAB) || ctx.face_up_on_field(ctx.me, URNIGHT) && kept(ctx, URNIGHT, 0)
}

/// What a card of the hand is worth as a price: the least goes first.
fn price(ctx: &Ctx, code: u32) -> f64 {
    let data = ctx.data(code);
    let copies = count(ctx, code);
    let spare = if copies >= 2 { 400.0 } else { 0.0 };
    let base = match code {
        CORE => if core_works(ctx) || ctx.in_hand(URNIGHT) || ctx.in_hand(MAXIMUS) { 2200.0 } else { 1100.0 },
        BOULDER => 700.0,
        HYDRO => 500.0,
        TORNADO => 700.0,
        SPEEDER => 700.0,
        TARO => 600.0,
        FORTRESS => 300.0,
        MAXIMUS => if ctx.in_hand(CORE) { 2600.0 } else { 900.0 },
        ROOKLORD => 1800.0,
        TRANSPORT | OVERCLOCK | UMIIRUKA | LAB if ctx.face_up_on_field(ctx.me, code) => 100.0,
        COMPRESSION | SYNTHESIS | RECKONED => 700.0,
        _ if data.is_monster() => data.attack.max(data.defense) as f64,
        _ => 1400.0,
    };
    let bound = if last_shown(ctx, code) { 2000.0 } else { 0.0 };
    base - spare + bound
}

fn cheapest(ctx: &Ctx, of: impl Fn(&CardView) -> bool) -> f64 {
    ctx.hand().into_iter().filter(|c| of(c)).map(|c| price(ctx, code_of(ctx, c))).fold(f64::MAX, f64::min)
}

fn prey<'a>(ctx: &Ctx<'a>, of: impl Fn(&CardView) -> bool) -> Option<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| of(c)).max_by_key(|c| ctx.threat(c))
}

/// The engine asks once more whether to attack when their field has changed
/// under the attack (its question 30): on only where there is something left
/// to win.
fn goes_on(t: &Turn) -> Option<bool> {
    if !t.choices().any(|(_, c)| c.description == 30) {
        return None;
    }
    let ctx = t.ctx;
    let attacker = ctx.battle_attacker()?;
    let foes = ctx.monsters(ctx.opp);
    let beats = |c: &&CardView| if c.position.face_up { matches!(ygo_policies::tactics::default_outcome(&ctx, attacker, c, 0), ygo_policies::agent::Outcome::Win { .. }) } else { attacker.attack >= 1500 };
    Some(foes.is_empty() || foes.iter().any(beats))
}

impl Pilot {
    /// Maximus comes for the last points, or where the next End Phases are
    /// paid for; what he destroys and strikes is worth a Core either way.
    fn maximus(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let left = count(&ctx, CORE).saturating_sub(1) + ctx.hand().iter().filter(|c| koaki(code_of(&ctx, c)) && !ctx.is(c, MAXIMUS)).count();
        let strikes = ctx.main1() && t.has(ChoiceKind::EnterBattle);
        left >= 1 || ctx.face_up_on_field(ctx.me, TRANSPORT) || strikes && !ctx.monsters(ctx.opp).is_empty() && ctx.opp_best_attack() >= 1900
    }

    /// A card of the hand is worth less than a Core: something is waiting for
    /// one. Otherwise the Core would be the dead card.
    fn needs_core(&self, ctx: &Ctx) -> bool {
        let waits = face_up(ctx).into_iter().any(|c| self.leaving(ctx, c))
            || [MAXIMUS, URNIGHT].into_iter().any(|c| ctx.in_hand(c))
            || [URNIGHT, LAB].into_iter().any(|c| ctx.face_up_on_field(ctx.me, c))
            || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, LASER));
        !ctx.in_hand(CORE) && waits && cheapest(ctx, |_| true) <= 1000.0
    }

    /// A body that will not be there after this turn.
    fn leaving(&self, ctx: &Ctx, card: &CardView) -> bool {
        let code = code_of(ctx, card);
        card.position.face_up && asks(code) && !kept(ctx, code, 0) && !ctx.in_hand(CORE)
    }

    fn pays_off(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        ctx.spell_traps(ctx.opp).len() + ctx.monsters(ctx.opp).len() >= 1
    }
}

impl Strategy for Pilot {
    fn patient(&self) -> bool {
        true
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            BOULDER => 900,
            HYDRO => 1000,
            TORNADO => 1300,
            URNIGHT => 2500,
            ROOKLORD => 2900,
            MAXIMUS => 3000,
            STRONG_WIND => 3200,
            CORE => if ctx.in_hand(CORE) { 300 } else { 900 },
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let own = face_up(&ctx);
        let bodies = own.iter().filter(|c| koaki(code_of(&ctx, c))).count();
        let foes = ctx.monsters(ctx.opp);
        // The Lab first, for it is shown the Core and fetches from the first
        // End Phase on.
        if ctx.in_hand(CORE) {
            if let Some(i) = t.activate(LAB) {
                return t.pick(i);
            }
        }
        for code in [BURDEN, UMIIRUKA, TRANSPORT] {
            if ctx.face_up_on_field(ctx.me, code) || last_shown(&ctx, code) {
                continue;
            }
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        if bodies > 0 && !last_shown(&ctx, OVERCLOCK) {
            if let Some(i) = t.activate_from(OVERCLOCK, Location::Hand) {
                return t.pick(i);
            }
        }
        if ctx.in_hand(CORE) {
            if let Some(i) = t.activate_from(URNIGHT, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        // A Core from the Deck for the card we need least.
        if self.needs_core(&ctx) {
            if let Some(i) = t.activate_from(TRANSPORT, Location::SpellTrapZone) {
                return t.pick(i);
            }
        }
        if ctx.free_monster_zones(ctx.me) > 0 {
            if let Some(i) = t.activate(SYNTHESIS) {
                return t.pick(i);
            }
        }
        if cheapest(&ctx, |c| koaki(code_of(&ctx, c))) <= 900.0 {
            if let Some(i) = t.activate(COMPRESSION) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(MAXIMUS, Location::MonsterZone) {
            return t.pick(i);
        }
        // A Tribute for Rooklord or a body for this turn's battle.
        if ctx.main1() && ctx.free_monster_zones(ctx.me) > 0 && ctx.in_hand(ROOKLORD) && !ctx.obs.summon_used && !ctx.monsters(ctx.me).iter().any(|c| koaki(code_of(&ctx, c))) {
            if let Some(i) = t.activate(REINFORCEMENT) {
                return t.pick(i);
            }
        }
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) && !own.is_empty() && ctx.set_backrow(ctx.opp).len() >= 2 {
            if let Some(i) = t.activate(RECKONED) {
                return t.pick(i);
            }
        }
        // The Core goes back for everything of theirs that was Special
        // Summoned at once.
        let special = foes.iter().filter(|c| c.position.face_up && (ctx.view_data(c).is_extra() || ctx.view_data(c).level >= 7)).map(|c| ctx.threat(c)).sum::<i32>();
        if special >= 2200 {
            if let Some(i) = t.activate_from(TORNADO, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        let foe = prey(&ctx, |c| c.position.face_up && ctx.targetable(c, true));
        if ctx.my_lp() > 1500 && foe.is_some_and(|c| ctx.threat(c) >= 1700 && c.attack >= ctx.my_best_attack()) || ctx.opp_lp() <= 1000 && ctx.my_lp() > 1000 {
            if let Some(i) = t.activate(RING) {
                return t.pick(i);
            }
        }
        // A card for a Special Summoned monster we cannot beat.
        if foe.is_some_and(|c| c.attack >= ctx.my_best_attack() && ctx.threat(c) as f64 >= cheapest(&ctx, |_| true) + 600.0) {
            if let Some(i) = t.activate_from(ICE, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        // The Core for 1000 more each: the last points.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) && foes.is_empty() {
            let fighters: Vec<_> = own.iter().filter(|c| ctx.can_attack(c)).collect();
            let grown = fighters.iter().filter(|c| koaki(code_of(&ctx, c))).count() as i32 * 1000;
            let total: i32 = fighters.iter().map(|c| c.attack.max(0)).sum();
            if total < ctx.opp_lp() && total + grown >= ctx.opp_lp() {
                if let Some(i) = t.activate_from(OVERCLOCK, Location::SpellTrapZone) {
                    return t.pick(i);
                }
            }
        }
        if ctx.main1() && foes.iter().any(|c| c.position.face_up && ctx.view_data(c).attribute & (attributes::LIGHT | attributes::DARK) != 0 && c.attack >= 1500) && own.iter().any(|c| koaki(code_of(&ctx, c)) && ctx.can_attack(c)) {
            if let Some(i) = t.activate_from(CORE_BLASTER, Location::Hand) {
                return t.pick(i);
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(card) = face_up(&ctx).into_iter().find(|c| self.leaving(&ctx, c)) {
            if let Some(i) = t.activate_from(ARMOR, Location::Hand) {
                return t.pick_targeting(i, vec![card.at]);
            }
        }
        None
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        let from_hand = choice.at().is_some_and(|at| at.location == Location::Hand);
        match (choice.kind, code) {
            (ChoiceKind::Activate, HYDRO) => true,
            (ChoiceKind::Activate, LAB) => from_hand && (!ctx.in_hand(CORE) || ctx.face_up_on_field(ctx.me, LAB)),
            (ChoiceKind::Activate, OVERCLOCK) if !from_hand => !(ctx.main1() && ctx.monsters(ctx.opp).is_empty()),
            (ChoiceKind::Activate, BURDEN | UMIIRUKA | TRANSPORT | OVERCLOCK) if from_hand => last_shown(&ctx, code),
            (ChoiceKind::Activate, TRANSPORT) => !self.needs_core(&ctx),
            (ChoiceKind::Activate, COMPRESSION) => cheapest(&ctx, |c| koaki(code_of(&ctx, c))) > 900.0,
            (ChoiceKind::Activate, PANTHER) => true,
            (ChoiceKind::SetSpellTrap, _) if ctx.data(code).is_trap() => last_shown(&ctx, code) || code != LASER && shown(&ctx, POWERHAND, 0) == 1 && ctx.in_hand(POWERHAND) && shown(&ctx, POWERHAND, code) == 0,
            _ => false,
        }
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let data = ctx.data(code);
        let threat = ctx.opp_best_attack();
        let own = ctx.monsters(ctx.me);
        let open = ctx.monsters(ctx.opp).is_empty();
        let strikes = ctx.main1() && t.has(ChoiceKind::EnterBattle);
        // The last card that keeps a body on the field is worth that body.
        if last_shown(&ctx, code) && !matches!(code, ROOKLORD | STRONG_WIND) {
            return Some(None);
        }
        Some(match (up, code) {
            (true, ROOKLORD) => {
                let fodder = own.iter().any(|c| koaki(code_of(&ctx, c)));
                if fodder && self.pays_off(t) { Some(6000.0) } else if fodder && kept(&ctx, ROOKLORD, ROOKLORD) { Some(3400.0) } else { None }
            }
            (true, STRONG_WIND) => {
                let dragon = own.iter().filter(|c| c.position.face_up && ctx.view_data(c).race & races::DRAGON != 0).map(|c| (ctx.view_data(c).attack, self.leaving(&ctx, c))).max();
                match dragon {
                    Some((attack, leaves)) if attack >= 1600 => {
                        let grown = 2400 + attack / 2;
                        (leaves || threat >= attack && grown > threat || open && ctx.monsters(ctx.me).len() >= 2).then_some(4500.0)
                    }
                    _ => return None,
                }
            }
            (true, GHOUL) => own.iter().any(|c| self.leaving(&ctx, c) || ctx.is(c, BOULDER)).then_some(2300.0),
            (false, ROOKLORD | GHOUL | STRONG_WIND | MAXIMUS) => None,
            (false, BOULDER) => Some(1700.0),
            (true, BOULDER) => Some(if open && !strikes { return Some(None) } else if open { 1650.0 } else { return Some(None) }),
            (false, HYDRO) => Some(1500.0),
            (true, HYDRO) => None,
            (false, SPEEDER) => Some(1900.0),
            (true, SPEEDER) => None,
            (true, TORNADO) => Some(if open || threat < 1500 { 1600.0 } else { 900.0 }),
            (true, GEARFRAME) => Some(3000.0),
            (true, RAHZ) => Some(if threat < 1600 { 2450.0 } else { 1500.0 }),
            (true, COMMAND_KNIGHT) => own.iter().any(|c| c.position.face_up && ctx.view_data(c).race & races::WARRIOR != 0).then_some(3000.0).or_else(|| (threat <= 1600).then_some(1900.0)),
            (true, TARO) => {
                let partner = own.iter().any(|c| c.position.face_up && c.level >= 4 && (self.leaving(&ctx, c) || c.attack <= threat || !ctx.is(c, URNIGHT)));
                partner.then_some(3200.0)
            }
            (false, TARO) => (own.is_empty() && !open).then_some(1200.0),
            (false, _) if asks(code) => None,
            (true, _) if asks(code) => {
                let mut score = data.attack as f64 + if code == URNIGHT { 400.0 } else { 0.0 };
                score += if kept(&ctx, code, code) { 700.0 } else if ctx.in_hand(CORE) { 300.0 } else if ctx.face_up_on_field(ctx.me, LAB) && ctx.in_hand(CORE) { 200.0 } else { -400.0 };
                // A strike and a card less: only over an open field or for a kill.
                let fights = strikes && (open || ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.attack < data.attack));
                if score < data.attack as f64 && !fights {
                    return Some(None);
                }
                Some(score)
            }
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(choice.code()?) {
            MAXIMUS => Some(self.maximus(t)),
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        (asks(code) && code != SPEEDER && ctx.my_turn() && ctx.main1()).then_some(Position::FACE_UP_ATTACK)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let aimed = match t.hostile_top() {
            Hostile::Link(link) => Some(link),
            _ => None,
        };
        Some(match code {
            BOULDER | CRUSADER | ROOKLORD | LAB | SPEEDER | GEARFRAME | RAHZ => Response::new(120.0),
            CORE_BLAST if ctx.face_up_on_field(ctx.me, CORE_BLAST) && ctx.card(at).is_some_and(|c| c.position.face_up) => Response::new(120.0),
            // Turned up before our Standby Phase, where it works.
            CORE_BLAST => {
                let more = ctx.monsters(ctx.opp).len() > ctx.monsters(ctx.me).len();
                if !ctx.my_turn() && ctx.phase() == Some(Phase::End) && more { Response::new(55.0) } else { Response::no() }
            }
            // At their End Phase: it strikes in our turn, and asks only after.
            REINFORCEMENT => {
                let best = ctx.graveyard(ctx.me).iter().map(|c| code_of(&ctx, c)).filter(|c| koaki(*c)).map(|c| ctx.data(c).attack).max().unwrap_or(0);
                if !ctx.my_turn() && ctx.phase() == Some(Phase::End) && best >= 1200 && ctx.free_monster_zones(ctx.me) > 0 {
                    Response::new(48.0)
                } else {
                    staples::before_it_goes(&ctx, code, at).filter(|_| best >= 1900).unwrap_or(Response::no())
                }
            }
            LASER => {
                let worst = staples::opponent_summoning(&ctx).map(|(c, _)| c.attack.max(ctx.threat(c)));
                if worst.is_some_and(|a| a >= 1500) { Response::new(86.0) } else { Response::no() }
            }
            RECKONED => {
                let set = ctx.set_backrow(ctx.opp).len();
                if ctx.my_turn() || set < 2 || ctx.phase() != Some(Phase::End) { Response::no() } else { Response::new(42.0) }
            }
            // He goes for the monster whose effect it is.
            GUARDIAN => match aimed {
                Some(link) if ctx.data(link.code).is_monster() && link.source.location == Location::MonsterZone => {
                    let worth = ctx.card(link.source).map_or(0, |c| ctx.threat(c));
                    let doomed = ctx.monsters(ctx.me).into_iter().any(|c| staples::doomed(&ctx, link, c.at));
                    if worth >= 2000 || doomed && worth >= 1000 { Response::new(82.0) } else { Response::no() }
                }
                _ => Response::no(),
            },
            SANDMAN => match aimed {
                Some(link) if ctx.data(link.code).is_trap() => {
                    let doomed = ctx.monsters(ctx.me).into_iter().filter(|c| staples::doomed(&ctx, link, c.at)).count();
                    if doomed >= 1 { Response::new(82.0) } else { Response::no() }
                }
                _ => Response::no(),
            },
            // In our End Phase a body falls to its upkeep, and one of theirs
            // goes with it.
            MICHIZURE if ctx.my_turn() && ctx.phase() == Some(Phase::End) => {
                if prey(&ctx, |c| ctx.targetable(c, true)).is_some_and(|c| ctx.threat(c) >= 1000) { Response::new(85.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        let of = |n: u64| t.choices().find(|(_, c)| c.description & 0xfffff == n).map(|(i, _)| i);
        let code = t.choices().next().map(|(_, c)| ctx.canonical((c.description >> 20) as u32))?;
        if code == LAB {
            return of(0).or_else(|| of(1));
        }
        if !asks(code) {
            return None;
        }
        let cores = count(&ctx, CORE);
        let bodies = face_up(&ctx).into_iter().filter(|c| c.attack >= 1500).count();
        let lab = ctx.face_up_on_field(ctx.me, LAB);
        if code == MAXIMUS {
            let spare = cheapest(&ctx, |c| koaki(code_of(&ctx, c)));
            let paid = if cores >= 1 && spare > 700.0 { of(0).or_else(|| of(1)) } else { of(1).or_else(|| of(0)) };
            return paid.or_else(|| of(2));
        }
        if let Some(i) = of(1) {
            // The Lab gives another for it, and enough are left to stand.
            if lab && bodies >= 3 && code != URNIGHT && ctx.hand().len() <= 5 {
                return of(2).or(Some(i));
            }
            return Some(i);
        }
        let works = lab || code != URNIGHT && core_works(&ctx);
        if cores >= 2 || !works { of(0).or_else(|| of(2)) } else { of(2) }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        if let Some(on) = goes_on(t) {
            return Some(on);
        }
        matches!(t.decision.subject.map(|c| t.ctx.canonical(c)), Some(BOULDER | CRUSADER | ROOKLORD | LAB | SPEEDER | GEARFRAME)).then_some(true)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        (last_shown(&ctx, code) || matches!(code, COMPRESSION | SYNTHESIS | RING)).then_some(false)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let data = ctx.data(code);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let on_field = member.at.location == Location::MonsterZone;
        match t.decision.hint {
            Hint::Discard | Hint::ToGraveyard | Hint::ToDeck if member.at.location == Location::Hand => Some(-price(&ctx, code)),
            Hint::Release | Hint::Tribute | Hint::SynchroMaterial if on_field => {
                let card = ctx.card(member.at)?;
                let base = match code {
                    BOULDER => 500.0,
                    // Strong Wind Dragon grows by half of what he is Tributed.
                    _ if ctx.in_hand(STRONG_WIND) && data.race & races::DRAGON != 0 && ctx.my_turn() => 1800.0 - data.attack as f64 / 2.0,
                    _ => ctx.battle_stat(card) as f64,
                };
                let gone = if self.leaving(&ctx, card) { 1500.0 } else if code == URNIGHT { -800.0 } else { 0.0 };
                let fresh = if ctx.can_attack(card) && ctx.main1() { 200.0 } else { 0.0 };
                Some(gone - base - fresh)
            }
            Hint::Banish => Some(match code {
                CORE => if ctx.graveyard(ctx.me).iter().filter(|c| ctx.is(c, CORE)).count() >= 2 { -100.0 } else { -900.0 },
                BOULDER | HYDRO => -300.0,
                ROOKLORD | MAXIMUS => -2500.0,
                _ if on_field => -5000.0,
                _ => -(data.attack as f64),
            }),
            Hint::AddToHand | Hint::SpecialSummon => {
                let summon = t.decision.hint == Hint::SpecialSummon;
                Some(match code {
                    CORE => {
                        let wants = ctx.in_hand(URNIGHT) || ctx.face_up_on_field(ctx.me, URNIGHT) || ctx.in_hand(MAXIMUS) || ctx.face_up_on_field(ctx.me, LAB);
                        if ctx.in_hand(CORE) { 100.0 } else if wants { 3200.0 } else { 1200.0 }
                    }
                    _ if source == Some(LAB) || !summon => {
                        let held = ctx.in_hand(code) as u8 as f64 * 500.0;
                        let base = match code {
                            URNIGHT => if ctx.face_up_on_field(ctx.me, URNIGHT) { 1800.0 } else { 2900.0 },
                            ROOKLORD => if ctx.monsters(ctx.me).iter().any(|c| koaki(code_of(&ctx, c))) { 3000.0 } else { 1700.0 },
                            MAXIMUS => if ctx.in_hand(CORE) { 2800.0 } else { 900.0 },
                            BOULDER => 1100.0,
                            _ if asks(code) => data.attack as f64 + if kept(&ctx, code, 0) { 500.0 } else { 0.0 },
                            _ => data.attack.max(data.defense) as f64,
                        };
                        base - held
                    }
                    _ => {
                        let stays = if kept(&ctx, code, 0) { 600.0 } else { 0.0 };
                        let tribute = if code == BOULDER && ctx.in_hand(ROOKLORD) && !ctx.obs.summon_used { 2500.0 } else { 0.0 };
                        data.attack.max(0) as f64 + stays + tribute
                    }
                })
            }
            Hint::Equip if on_field => Some(if koaki(code) { data.attack as f64 } else { 0.0 }),
            _ => None,
        }
    }
}
