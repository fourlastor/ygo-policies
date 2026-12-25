//! The `dinosaurs` theme: strong Level 4 bodies and giants that some card lets down without their two Tributes.
//!
//! What the deck wants: Gilasaurus for nothing, Tributed for Big Evolution Pill, and a giant each turn for three turns;
//! or, by the list, Frostosaurus dropped by Ancient Rules, Hydrogeddon and Guaiba winning a battle and bringing the next
//! one, two or three fields and Continuous Spells behind plain attackers. Hunting Instinct answers their Special Summon
//! with the biggest Dinosaur of the hand.
//!
//! How the pilot goes about it: Fossil Dig fetches the half that is missing (a giant for the Pill, Gilasaurus for the
//! giant, Frostosaurus for Ancient Rules); the Pill is paid only when a giant follows it this turn; Hyper Hammerhead goes
//! for the monster nobody else beats; what gives power to a battle is used for a battle that would be lost.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase};

const GILASAURUS: u32 = 45894482;
const SABERSAURUS: u32 = 37265642;
const HYDROGEDDON: u32 = 22587018;
const OXYGEDDON: u32 = 58071123;
const WATER_DRAGON: u32 = 85066822;
const HAMMERHEAD: u32 = 2671330;
const STEGO: u32 = 79409334;
const EGG: u32 = 63259351;
const DRICERATOPS: u32 = 65287621;
const DINOBEAST: u32 = 6849042;
const CONDUCTOR: u32 = 85520851;
const ULTIMATE: u32 = 15894048;
const VELOCI: u32 = 52319752;
const DESTROYERSAURUS: u32 = 80186010;
const KABAZAULS: u32 = 51934376;
const FROSTOSAURUS: u32 = 6631034;
const GUAIBA: u32 = 11012887;
const VELO: u32 = 59312550;
const DINO: u32 = 17948378;
const PROTOPS: u32 = 23927545;
const MONOLOPH: u32 = 36717258;
const HERRA: u32 = 16111820;
const TITANO: u32 = 85028288;
const TYRANNUS: u32 = 62701967;
const METEOR: u32 = 17548456;

const PILL: u32 = 84808313;
const FOSSIL_DIG: u32 = 47325505;
const TRADE_IN: u32 = 38120068;
const TAIL_SWIPE: u32 = 83682725;
const EXCAVATION: u32 = 23869735;
const HUNTING_INSTINCT: u32 = 11925569;
const ANCIENT_RULES: u32 = 10667321;
const SWING_OF_MEMORIES: u32 = 96765646;
const ELEPHANTS_GIFT: u32 = 18756904;
const ORDER_TO_CHARGE: u32 = 78986941;
const NATURAL_TUNE: u32 = 62896588;
const BONDING: u32 = 45898858;
const JURASSIC_WORLD: u32 = 10080320;
const SOLIDARITY: u32 = 86780027;
const UMIIRUKA: u32 = 82999629;
const MOLTEN: u32 = 19384334;

const JURRAC: u16 = 0x22;

/// `swung`: the turn and the monster Swing of Memories brought, which dies in the End Phase.
#[derive(Clone, Default)]
pub struct Pilot {
    swung: Option<(u32, u32)>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

type Play = Option<(i32, Vec<CardRef>)>;

fn can_battle(t: &Turn) -> bool {
    t.ctx.main1() && t.has(ChoiceKind::EnterBattle)
}

fn dinosaur(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).race == races::DINOSAUR
}

/// ATK a monster of ours has once it stands on the field.
fn body(ctx: &Ctx, code: u32) -> i32 {
    let data = ctx.data(code);
    let mut attack = data.attack.max(0);
    if data.race == races::DINOSAUR && ctx.face_up_on_field(ctx.me, JURASSIC_WORLD) {
        attack += 300;
    }
    if data.attribute & attributes::WATER != 0 && ctx.face_up_on_field(ctx.me, UMIIRUKA) {
        attack += 500;
    }
    if data.attribute & attributes::FIRE != 0 && ctx.face_up_on_field(ctx.me, MOLTEN) {
        attack += 500;
    }
    let pure = !ctx.graveyard(ctx.me).is_empty() && ctx.graveyard(ctx.me).iter().all(|c| !ctx.view_data(c).is_monster() || ctx.view_data(c).race == races::DINOSAUR);
    if pure && data.race == races::DINOSAUR {
        attack += 800 * ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, SOLIDARITY)).count() as i32;
    }
    attack + if code == PROTOPS { 100 * ctx.monsters(ctx.opp).len() as i32 } else { 0 }
}

/// Tributes this monster of our hand takes as things stand.
fn needs(ctx: &Ctx, code: u32) -> u32 {
    let level = ctx.data(code).level;
    if level >= 5 && dinosaur(ctx, code) && ctx.face_up_on_field(ctx.me, PILL) {
        return 0;
    }
    match (code, level) {
        (DINOBEAST, _) => 1,
        (_, 0..=4) => 0,
        (_, 5 | 6) => 1,
        _ => 2,
    }
}

fn beaten(ctx: &Ctx, attack: i32) -> bool {
    let theirs = ctx.monsters(ctx.opp);
    theirs.is_empty() || theirs.iter().any(|c| !c.position.face_up || (ctx.battle_stat(c) < attack && !ctx.battle_proof(c)))
}

/// The biggest Dinosaur of the hand that costs Tributes: what the Pill is for.
fn giant(ctx: &Ctx) -> Option<(i32, u32)> {
    ctx.hand().into_iter().filter_map(|c| c.code).map(|k| ctx.canonical(k)).filter(|k| ctx.data(*k).level >= 5 && dinosaur(ctx, *k)).map(|k| (ctx.data(k).attack, k)).max()
}

impl Pilot {
    fn swung(&self, ctx: &Ctx, c: &CardView) -> bool {
        self.swung.map_or(false, |(turn, code)| turn == ctx.obs.turn && ctx.is(c, code))
    }

    /// What one of our monsters is still good for: the least is the Tribute.
    fn spent(&self, t: &Turn, c: &CardView) -> i32 {
        let ctx = t.ctx;
        let code = c.code.map_or(0, |k| ctx.canonical(k));
        let done = c.battles > 0 || (ctx.my_turn() && !can_battle(t));
        if self.swung(&ctx, c) && done {
            return 0;
        }
        if ctx.view_data(c).is(types::TOKEN) {
            return 10;
        }
        match code {
            GILASAURUS => 300,
            EGG | STEGO => 600,
            _ => {
                let attack = c.attack.max(ctx.view_data(c).attack);
                attack - if done { 400 } else { 0 } - if ctx.opp_best_attack() > c.attack { 400 } else { 0 }
            }
        }
    }

    fn tribute(&self, t: &Turn, but: Option<CardRef>, fits: impl Fn(&CardView) -> bool) -> Option<(i32, CardRef)> {
        let ctx = t.ctx;
        ctx.monsters(ctx.me).into_iter().filter(|c| Some(c.at) != but && fits(c)).map(|c| (self.spent(t, c), c.at)).min_by_key(|(cost, _)| *cost)
    }

    /// Gilasaurus lets them bring a monster back: what the best of them is.
    fn risk(ctx: &Ctx) -> i32 {
        if ctx.free_monster_zones(ctx.opp) == 0 {
            return 0;
        }
        ctx.graveyard(ctx.opp).iter().filter(|c| ctx.view_data(c).is_monster()).map(|c| ctx.view_data(c).attack).max().unwrap_or(0)
    }

    /// Does a Tribute, once it is there, bring a giant down this turn?
    fn tribute_pays(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        if ctx.obs.summon_used || ctx.face_up_on_field(ctx.me, PILL) {
            return false;
        }
        let one = ctx.hand().iter().filter_map(|c| c.code).any(|k| needs(&ctx, ctx.canonical(k)) == 1);
        one || (ctx.in_hand(PILL) && giant(&ctx).is_some())
    }

    fn plan(&self, t: &Turn, choice: &Choice) -> Option<Play> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let card = ctx.card(at);
        let plain = |order: i32| Some(Some((order, Vec::new())));
        let aimed = |order: i32, targets: Vec<CardRef>| Some(Some((order, targets)));
        if choice.kind == ChoiceKind::SpecialSummon && code == GILASAURUS && at.location == Location::Hand {
            let risk = Self::risk(&ctx);
            let paid = self.tribute(t, None, |c| c.code.map_or(false, |k| dinosaur(&ctx, k))).map_or(true, |(cost, _)| cost > 900);
            if self.tribute_pays(t) && paid && risk <= 2300 {
                return plain(950);
            }
            let ours: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
            let strikes = can_battle(t) && (ctx.monsters(ctx.opp).is_empty() || beaten(&ctx, body(&ctx, code)));
            let ends = can_battle(t) && ctx.monsters(ctx.opp).is_empty() && ours + body(&ctx, code) >= ctx.opp_lp();
            return Some((ends || (strikes && risk <= 1500)).then(|| (450, Vec::new())));
        }
        if choice.kind != ChoiceKind::Activate {
            return None;
        }
        let up = card.map_or(false, |c| c.position.face_up);
        match code {
            JURASSIC_WORLD | UMIIRUKA | MOLTEN if at.location == Location::Hand => Some((!ctx.face_up_on_field(ctx.me, code)).then(|| (1000, Vec::new()))),
            SOLIDARITY if at.location == Location::Hand => {
                let pure = ctx.graveyard(ctx.me).iter().all(|c| !ctx.view_data(c).is_monster() || ctx.view_data(c).race == races::DINOSAUR);
                Some(pure.then(|| (990, Vec::new())))
            }
            FOSSIL_DIG => plain(980),
            // He is an attacker first; the field is worth a card once somebody uses it.
            DESTROYERSAURUS => {
                let field = ctx.face_up_on_field(ctx.me, JURASSIC_WORLD) || ctx.in_hand(JURASSIC_WORLD);
                let others = ctx.hand().iter().filter(|c| c.at != at && ctx.view_data(c).is_monster()).count();
                Some((!field && (ctx.monsters(ctx.me).len() + others >= 2 || (others >= 1 && ctx.count_in(ctx.me, Location::Hand, DESTROYERSAURUS) > 1))).then(|| (970, Vec::new())))
            }
            TRADE_IN => {
                let eights = ctx.hand().iter().filter(|c| c.at != at && ctx.view_data(c).level == 8).count();
                let way = ctx.in_hand(PILL) || ctx.face_up_on_field(ctx.me, PILL) || ctx.in_hand(DINOBEAST);
                Some((eights >= 2 || (eights == 1 && !way)).then(|| (960, Vec::new())))
            }
            // The Pill, when a giant follows it this turn.
            PILL => {
                let paid = self.tribute(t, None, |c| c.code.map_or(false, |k| dinosaur(&ctx, k)));
                match (giant(&ctx), paid) {
                    (Some((attack, _)), Some((cost, paid)))
                        if !ctx.obs.summon_used && !ctx.face_up_on_field(ctx.me, PILL) && cost + 700 <= attack => aimed(940, vec![paid]),
                    _ => Some(None),
                }
            }
            ANCIENT_RULES => plain(930),
            BONDING => {
                // The three attack first; then they become the dragon.
                let later = !can_battle(t) || !ctx.monsters(ctx.me).iter().any(|c| ctx.can_attack(c)) || ctx.opp_best_attack() >= 2300;
                Some(later.then(|| (920, Vec::new())))
            }
            SWING_OF_MEMORIES => {
                let best = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).is(types::NORMAL)).max_by_key(|c| ctx.view_data(c).attack);
                let Some(best) = best else { return Some(None) };
                let attack = best.code.map_or(0, |k| body(&ctx, ctx.canonical(k)));
                let after = ctx.in_hand(ELEPHANTS_GIFT) || ctx.in_hand(ORDER_TO_CHARGE) || self.tribute_pays(t);
                Some((can_battle(t) && beaten(&ctx, attack) && (attack >= 2300 || after)).then(|| (910, vec![best.at])))
            }
            TITANO => {
                let strikes = can_battle(t) && card.map_or(false, |c| ctx.can_attack(c));
                Some((strikes && !t.memory.activated.contains(&TITANO)).then(|| (900, Vec::new())))
            }
            // 500 ATK for a body: when it wins his battle.
            TYRANNUS => {
                let Some(me) = card else { return Some(None) };
                let paid = self.tribute(t, Some(at), |c| c.code.map_or(false, |k| dinosaur(&ctx, k)));
                let turns = can_battle(t) && ctx.can_attack(me) && ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) >= me.attack && ctx.battle_stat(c) < me.attack + 500);
                Some(paid.filter(|(cost, _)| turns && *cost <= 1300).map(|(_, paid)| (890, vec![paid])))
            }
            // It keeps him from attacking: 1000 damage only where it ends the duel.
            CONDUCTOR => {
                let paid = self.tribute(t, Some(at), |_| true).map(|(_, paid)| paid).unwrap_or(at);
                Some((ctx.opp_lp() <= 1000).then(|| (995, vec![paid])))
            }
            EGG => {
                let counters = card.map_or(0, |c| c.counters);
                Some((counters >= 8 || (counters >= 6 && ctx.opp_best_attack() < 2400)).then(|| (880, vec![at])))
            }
            TAIL_SWIPE => {
                let giant = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.level >= 5 && ctx.view_data(c).race == races::DINOSAUR).max_by_key(|c| c.level);
                let Some(giant) = giant else { return Some(None) };
                let moved = ctx.monsters(ctx.opp).iter().filter(|c| !c.position.face_up || (c.level > 0 && c.level < giant.level)).count();
                let wall = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.battle_stat(c) >= giant.attack && c.level < giant.level);
                Some((can_battle(t) && (moved >= 2 || wall || (moved == 1 && giant.attack >= ctx.opp_lp()))).then(|| (870, vec![giant.at])))
            }
            EXCAVATION if !up => Some(self.digs_out(&ctx).filter(|attack| can_battle(t) && *attack >= 2300 && beaten(&ctx, *attack)).map(|_| (860, Vec::new()))),
            NATURAL_TUNE => {
                let field: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).collect();
                let plain = field.iter().filter(|c| ctx.view_data(c).is(types::NORMAL) && c.level <= 4).min_by_key(|c| c.attack);
                let Some(tuner) = plain else { return Some(None) };
                let makes = field.iter().any(|c| c.at != tuner.at && !ctx.view_data(c).is_tuner() && ygo_policies::tactics::synchro_worth(self, &ctx, c.level + tuner.level).is_some());
                let time = !can_battle(t) || ctx.opp_best_attack() >= 1900;
                Some((makes && time).then(|| (850, vec![tuner.at])))
            }
            ORDER_TO_CHARGE => {
                let paid = self.tribute(t, None, |c| c.position.face_up && ctx.view_data(c).is(types::NORMAL));
                let prey = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, ORDER_TO_CHARGE, true, true)).max_by_key(|c| ctx.threat(c));
                match (paid, prey) {
                    (Some((cost, paid)), Some(prey)) if ctx.threat(prey) >= cost + 700 => aimed(840, vec![paid, prey.at]),
                    _ => Some(None),
                }
            }
            ELEPHANTS_GIFT => {
                let paid = self.tribute(t, None, |c| c.position.face_up && !ctx.view_data(c).is(types::EFFECT));
                Some(paid.filter(|(cost, _)| *cost <= 1100 && !can_battle(t)).map(|(_, paid)| (830, vec![paid])))
            }
            HUNTING_INSTINCT => Some(None),
            _ => None,
        }
    }

    /// ATK of the best Dinosaur Fossil Excavation can bring: one that lies below, or one thrown for it.
    fn digs_out(&self, ctx: &Ctx) -> Option<i32> {
        let below = ctx.graveyard(ctx.me).into_iter().filter_map(|c| c.code).collect::<Vec<_>>();
        if !below.iter().any(|k| dinosaur(ctx, *k) && ctx.canonical(*k) != TITANO) {
            return None;
        }
        let thrown = ctx.hand().into_iter().filter_map(|c| c.code).filter(|k| ctx.data(*k).level >= 7);
        below.into_iter().chain(thrown).map(|k| ctx.canonical(k)).filter(|k| dinosaur(ctx, *k) && *k != TITANO).map(|k| body(ctx, k)).max()
    }
}

impl Strategy for Pilot {
    fn value(&self, _: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            PILL => 2300,
            FOSSIL_DIG => 1900,
            GILASAURUS => 1500,
            HYDROGEDDON | GUAIBA => 1950,
            HAMMERHEAD => 1700,
            ANCIENT_RULES => 1500,
            _ => return None,
        })
    }

    fn brings(&self, _: &Ctx, code: u32) -> bool {
        matches!(code, HYDROGEDDON | GUAIBA)
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let ours = ctx.my_turn() && matches!(ctx.phase(), Some(Phase::Main1 | Phase::Main2)) && ctx.obs.chain.is_empty();
        ours && matches!(self.plan(t, choice), Some(None))
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let mut best: Option<(i32, usize, Vec<CardRef>)> = None;
        for (i, choice) in t.choices() {
            let Some(Some((order, targets))) = self.plan(t, choice) else { continue };
            if t.fresh(i) && best.as_ref().map_or(true, |b| order > b.0) {
                best = Some((order, i, targets));
            }
        }
        let (_, i, targets) = best?;
        if t.choice(i).code() == Some(SWING_OF_MEMORIES) {
            self.swung = targets.first().and_then(|at| t.ctx.card(*at)).and_then(|c| c.code).map(|code| (t.ctx.obs.turn, code));
        }
        t.pick_targeting(i, targets)
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        if !dinosaur(&ctx, code) {
            return None;
        }
        let summon = choice.kind == ChoiceKind::NormalSummon;
        let stands = body(&ctx, code);
        let theirs = ctx.opp_best_attack();
        let empty = ctx.monsters(ctx.opp).is_empty();
        if ctx.data(code).level >= 5 {
            if !summon {
                return Some(None);
            }
            let crowd = if code == ULTIMATE && ctx.monsters(ctx.opp).len() >= 2 { 500.0 } else { 0.0 };
            if needs(&ctx, code) == 0 {
                return Some(Some(3000.0 + stands as f64 + crowd));
            }
            let mut costs: Vec<i32> = ctx.monsters(ctx.me).iter().map(|c| self.spent(t, c)).collect();
            costs.sort_unstable();
            let count = needs(&ctx, code) as usize;
            if costs.len() < count {
                return Some(None);
            }
            let cost: i32 = costs.iter().take(count).sum();
            // The Pill waits in the hand: the next giant comes without Tributes.
            return Some((cost + 800 <= stands).then_some(2600.0 + stands as f64 - cost as f64));
        }
        let holds = empty || stands >= theirs;
        let wins = can_battle(t) && beaten(&ctx, stands);
        Some(match (summon, code) {
            (true, HYDROGEDDON) if wins && !empty => Some(stands as f64 + 700.0),
            (true, GUAIBA) if wins && !empty => Some(stands as f64 + 700.0),
            (true, HAMMERHEAD) if can_battle(t) && self.bounces(&ctx).is_some() => Some(2700.0),
            (true, GILASAURUS) => (holds && !ctx.hand().iter().any(|c| c.code.map_or(false, |k| ctx.data(k).level <= 4 && ctx.data(k).attack > 1400))).then_some(1400.0),
            (true, EGG | STEGO) => None,
            (false, EGG) => Some(if ctx.monsters(ctx.me).is_empty() && theirs > 1900 { 1700.0 } else { 900.0 }),
            (false, STEGO) => Some(if ctx.monsters(ctx.me).is_empty() && theirs > 1900 { 1750.0 } else { 950.0 }),
            (true, VELOCI) => (holds || (can_battle(t) && beaten(&ctx, stands + 400))).then_some(stands as f64),
            (true, SABERSAURUS | OXYGEDDON | KABAZAULS | DESTROYERSAURUS) if holds || wins => Some(stands as f64),
            (true, VELO) if holds || theirs >= 1700 => Some(stands as f64),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(choice.code()?) {
            // Everything goes: only when they have clearly more to lose.
            METEOR => {
                let ours = ctx.monsters(ctx.me).len() + ctx.spell_traps(ctx.me).len();
                let theirs = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
                Some(theirs + 1 >= ours && ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me))
            }
            _ => None,
        }
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let code = ctx.canonical(attacker.code?);
        if !target.position.face_up {
            return None;
        }
        let stat = ctx.battle_stat(target);
        match code {
            // Whatever he does not destroy goes back to the hand.
            HAMMERHEAD if stat >= attacker.attack && !ctx.effects_drained() => {
                let big = ctx.view_data(target).is_extra() || ctx.view_data(target).level >= 5 || stat >= 2000;
                Some(if big { Outcome::Win { trick: true } } else if target.position.attack { Outcome::Lose } else { Outcome::Win { trick: true } })
            }
            VELOCI if !ctx.effects_drained() && stat < attacker.attack + 400 && stat >= attacker.attack && !ctx.battle_proof(target) => Some(Outcome::Win { trick: false }),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let up = t.view(choice).map_or(false, |c| c.position.face_up);
        let ending = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
        Some(match code {
            HUNTING_INSTINCT => {
                let best = ctx.hand().into_iter().filter_map(|c| c.code).map(|k| ctx.canonical(k)).filter(|k| dinosaur(&ctx, *k) && *k != TITANO).map(|k| (body(&ctx, k), k)).max();
                match best {
                    Some((attack, k)) if ctx.data(k).level >= 5 || attack >= 1500 => Response::new(100.0),
                    _ => Response::no(),
                }
            }
            EXCAVATION if up => return None,
            EXCAVATION => {
                let wall = ctx.incoming_attack().map_or(false, |(a, target)| target.is_none() && self.digs_out(&ctx).map_or(false, |attack| attack > a.attack));
                let good = self.digs_out(&ctx).map_or(false, |attack| attack >= 2300 && attack > ctx.opp_best_attack());
                if wall || (ending && good) { Response::new(95.0) } else { Response::no() }
            }
            HYDROGEDDON | GUAIBA | VELO | HERRA | HAMMERHEAD | WATER_DRAGON | DINOBEAST | GILASAURUS => Response::new(125.0),
            DINO => {
                let paid = self.tribute(t, None, |c| ctx.view_data(c).in_set(JURRAC)).map_or(9999, |(cost, _)| cost);
                if paid <= 1800 { Response::new(110.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let source = t.memory.last_activated.map(|k| ctx.canonical(k));
        match t.decision.hint {
            Hint::Tribute | Hint::Release if m.at.location == Location::MonsterZone => Some(5000.0 - self.spent(t, ctx.card(m.at)?) as f64),
            Hint::AddToHand if source == Some(FOSSIL_DIG) => Some(self.wanted(t, code)),
            Hint::SpecialSummon if source == Some(HUNTING_INSTINCT) || source == Some(EXCAVATION) => Some(body(&ctx, code) as f64),
            Hint::SpecialSummon if m.at.location == Location::Deck => Some(match code {
                DINO => 1900.0,
                VELO => if ctx.my_turn() { 1800.0 } else { 1950.0 },
                PROTOPS => 1850.0,
                GUAIBA => 1880.0,
                MONOLOPH => 1500.0,
                _ => body(&ctx, code) as f64,
            }),
            Hint::Target if source == Some(EXCAVATION) && m.at.location == Location::Graveyard => Some(if code == TITANO { -100.0 } else { body(&ctx, code) as f64 }),
            Hint::Discard if m.at.location == Location::Hand => {
                let level = ctx.data(code).level;
                let twin = ctx.count_in(ctx.me, Location::Hand, code) > 1;
                if source == Some(TRADE_IN) {
                    return Some(5000.0 - ctx.data(code).attack as f64 / 10.0 - if code == DINOBEAST { 100.0 } else { 0.0 });
                }
                if source == Some(EXCAVATION) {
                    let below = ctx.graveyard(ctx.me).iter().filter_map(|c| c.code).filter(|k| dinosaur(&ctx, *k)).map(|k| ctx.data(k).attack).max().unwrap_or(0);
                    if level >= 7 && ctx.data(code).attack > below && code != TITANO {
                        return Some(6000.0 + ctx.data(code).attack as f64);
                    }
                }
                Some(match code {
                    JURASSIC_WORLD | UMIIRUKA | MOLTEN if twin || ctx.face_up_on_field(ctx.me, code) => 4500.0,
                    PILL if twin || ctx.face_up_on_field(ctx.me, PILL) => 4400.0,
                    BONDING | ANCIENT_RULES => 3500.0,
                    WATER_DRAGON => 3800.0,
                    PILL | FOSSIL_DIG => 500.0,
                    _ if level >= 7 => 3200.0,
                    _ if ctx.data(code).is_monster() => 3000.0 - ctx.data(code).attack as f64,
                    _ => 1500.0,
                })
            }
            _ => None,
        }
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        t.memory.last_activated == Some(TAIL_SWIPE)
    }
}

impl Pilot {
    /// The monster Hyper Hammerhead sends back: big, and beyond what we have.
    fn bounces(&self, ctx: &Ctx) -> Option<CardRef> {
        let best = ctx.my_best_attack().max(1500);
        ctx.monsters(ctx.opp)
            .into_iter()
            .filter(|c| c.position.face_up && ctx.battle_stat(c) > best && (ctx.view_data(c).is_extra() || ctx.view_data(c).level >= 5 || ctx.battle_stat(c) >= 2000))
            .max_by_key(|c| ctx.threat(c))
            .map(|c| c.at)
    }

    /// What Fossil Dig should fetch: the half of a play the hand still lacks.
    fn wanted(&self, t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        let data = ctx.data(code);
        let held = ctx.in_hand(code);
        let giant = giant(&ctx).is_some();
        let active = ctx.face_up_on_field(ctx.me, PILL);
        let free = self.tribute(t, None, |_| true).map_or(false, |(cost, _)| cost <= 900) || ctx.in_hand(GILASAURUS);
        let normals = ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4);
        let need_big = (ctx.in_hand(PILL) || active || ctx.in_hand(ANCIENT_RULES)) && !giant;
        let fieldwork = body(&ctx, code) as f64;
        match code {
            FROSTOSAURUS if ctx.in_hand(ANCIENT_RULES) && !held => 9000.0,
            DRICERATOPS | HERRA | FROSTOSAURUS if need_big && !(code == FROSTOSAURUS && !active && !ctx.in_hand(PILL)) => 8000.0 + data.attack as f64,
            GILASAURUS if (ctx.in_hand(PILL) || ctx.in_hand(DINOBEAST) || giant) && !free && !active => 8500.0,
            OXYGEDDON if ctx.in_hand(BONDING) && ctx.count_in(ctx.me, Location::MonsterZone, HYDROGEDDON) >= 1 && !held && !ctx.face_up_on_field(ctx.me, OXYGEDDON) => 7000.0,
            HAMMERHEAD if self.bounces(&ctx).is_some() && !held => 6500.0,
            HYDROGEDDON | GUAIBA if !held && can_battle(t) && !ctx.monsters(ctx.opp).is_empty() && beaten(&ctx, body(&ctx, code)) => 6200.0,
            GILASAURUS if normals && !held => 2300.0,
            HYDROGEDDON | GUAIBA if !held => 2500.0,
            _ if data.level >= 5 => 900.0,
            _ => fieldwork,
        }
    }
}
