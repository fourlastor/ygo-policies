//! The `tiny-machines` theme: small Machines that serve Gearframe and Fortress.
//!
//! Machina Gearframe, Machina Fortress and Cyber Dragon win ([`Engine`]); the
//! small ones pay for Fortress, and the Tuners among them turn a body on the
//! field into a Synchro Monster. [`best_synchro`] reckons every sum the field
//! can make, with a Tuner of the hand too, and takes one only where what comes
//! is worth more than the bodies it takes: that decides the Normal Summon,
//! Magnet Circle LV2 and the Level Symphonic Warrior Basses gives. Turbo
//! Booster is sent at the monster that one of ours could not beat.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::machina::Machina;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member};
use crate::common::battle::{after_battle, before_battle};
use crate::common::choices::{asker, card_of, place};
use crate::common::field::faces;
use crate::common::machina::{kept, Engine};

// CODES
const ALLY_OF_JUSTICE_CATASTOR: u32 = 26593852;
const ANCIENT_FAIRY_DRAGON: u32 = 25862681;
const ARMORY_ARM: u32 = 29071332;
const BICULAR: u32 = 83392426;
const BLACK_ROSE_DRAGON: u32 = 73580471;
const CARD_TROOPER: u32 = 85087012;
const DARKSEA_RESCUE: u32 = 34659866;
const GAIA_KNIGHT_THE_FORCE_OF_EARTH: u32 = 97204936;
const IRON_CHAIN_DRAGON: u32 = 19974580;
const KARAKURI_SHOGUN_MDL_00_BUREI: u32 = 23874409;
const KARAKURI_STEEL_SHOGUN_MDL_00X_BUREIDO: u32 = 66976526;
const MACHINA_FORTRESS: u32 = 5556499;
const MAGICAL_ANDROID: u32 = 43385557;
const MAGNET_CIRCLE_LV2: u32 = 94940436;
const RED_DRAGON_ARCHFIEND: u32 = 70902743;
const SCRAP_DRAGON: u32 = 76774528;
const STARDUST_DRAGON: u32 = 44508094;
const SYMPHONIC_WARRIOR_BASSES: u32 = 68933343;
const SYMPHONIC_WARRIOR_DRUMSS: u32 = 94331452;
const SYMPHONIC_WARRIOR_PIAANO: u32 = 31826057;
const SYNCHRO_SOLDIER: u32 = 79796561;
const TRICULAR: u32 = 20797524;
const TUNINGWARE: u32 = 92676637;
const TURBO_BOOSTER: u32 = 60187739;
const TURBO_CANNON: u32 = 13574687;
const TURBO_ROCKET: u32 = 6142213;
const UNICYCULAR: u32 = 57308711;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Engine>::default(), Box::<Machina>::default()]))
}

/// A body for a Synchro Summon: its Level, whether it is a Tuner or a
/// Machine, and what the field loses with it.
#[derive(Clone, Copy)]
struct Body {
    at: Option<CardRef>,
    code: u32,
    level: u32,
    tuner: bool,
    machine: bool,
    cost: i32,
    attack: i32,
}

fn body(ctx: &Ctx, code: u32, at: Option<CardRef>, level: u32, attack: i32) -> Body {
    let data = ctx.data(code);
    let cost = match code {
        // He comes back from the Graveyard.
        MACHINA_FORTRESS => 1500,
        // They draw a card.
        TUNINGWARE | DARKSEA_RESCUE => -500,
        CARD_TROOPER => 900,
        _ if data.is_extra() => attack.max(data.attack) + 300,
        _ => attack * 3 / 4,
    };
    Body { at, code, level, tuner: data.is_tuner(), machine: data.race & races::MACHINE != 0, cost, attack }
}

/// Our face-up monsters as bodies.
fn field(ctx: &Ctx) -> Vec<Body> {
    faces(ctx, ctx.me).into_iter().map(|c| body(ctx, ctx.canonical(c.code.unwrap_or(0)), Some(c.at), c.level, c.attack)).collect()
}

/// What a Synchro Monster is worth on this field; none that we do not reckon.
fn worth(ctx: &Ctx, code: u32, spent: &[CardRef]) -> Option<i32> {
    let theirs: i32 = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).map(|c| ctx.threat(c)).sum();
    let left: i32 = ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me)).filter(|c| !spent.contains(&c.at)).map(|c| c.attack.max(700)).sum();
    let best = faces(ctx, ctx.opp).into_iter().max_by_key(|c| c.attack);
    let field = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
    Some(match code {
        SCRAP_DRAGON => if field > 0 { 3800 } else { 3000 },
        RED_DRAGON_ARCHFIEND => 3200,
        KARAKURI_STEEL_SHOGUN_MDL_00X_BUREIDO => 3250,
        STARDUST_DRAGON => 3100,
        KARAKURI_SHOGUN_MDL_00_BUREI => 3000,
        // Only to clear a field that beats ours.
        BLACK_ROSE_DRAGON => if theirs > left + 3000 { 4500 } else { 1000 },
        GAIA_KNIGHT_THE_FORCE_OF_EARTH => 2700,
        IRON_CHAIN_DRAGON => 2600,
        // He destroys what is not DARK, however strong.
        ALLY_OF_JUSTICE_CATASTOR => match best {
            Some(c) if c.attack >= 2200 && ctx.view_data(c).attribute & ygo_policies::cards::attributes::DARK == 0 => 3300,
            _ => 2300,
        },
        MAGICAL_ANDROID => 2500,
        ARMORY_ARM => 1500,
        // The shot at once, and again each turn.
        TURBO_CANNON => best.map_or(0, |c| 800 + ctx.threat(c)),
        _ => return None,
    })
}

/// The best Synchro Summon of these bodies: what it gains, the monster, its materials.
fn best_synchro(ctx: &Ctx, bodies: &[Body], allowed: impl Fn(u32) -> bool) -> Option<(i32, u32, Vec<CardRef>)> {
    let mut best: Option<(i32, u32, Vec<CardRef>)> = None;
    let extras: Vec<u32> = ctx.pile(ctx.me, Location::Extra).iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).filter(|c| allowed(*c)).collect();
    for tuner in bodies.iter().filter(|b| b.tuner) {
        let others: Vec<&Body> = bodies.iter().filter(|b| !b.tuner).take(6).collect();
        for set in 1u32..1 << others.len() {
            let used: Vec<&Body> = others.iter().enumerate().filter(|(i, _)| set >> i & 1 == 1).map(|(_, b)| *b).collect();
            let low = tuner.level + used.iter().map(|b| b.level).sum::<u32>();
            // Tuningware may count as 2.
            let high = low + used.iter().filter(|b| b.code == TUNINGWARE).count() as u32;
            let spent: Vec<CardRef> = used.iter().filter_map(|b| b.at).chain(tuner.at).collect();
            let cost = tuner.cost + used.iter().map(|b| b.cost).sum::<i32>();
            for &code in &extras {
                let level = ctx.data(code).level;
                let machines = matches!(code, KARAKURI_SHOGUN_MDL_00_BUREI | KARAKURI_STEEL_SHOGUN_MDL_00X_BUREIDO);
                if !(low..=high).contains(&level) || (machines && used.iter().any(|b| !b.machine)) || (code == TURBO_CANNON) != (tuner.code == TURBO_ROCKET && level == 3) {
                    continue;
                }
                if let Some(value) = worth(ctx, code, &spent) {
                    if best.as_ref().map_or(true, |b| value - cost > b.0) {
                        best = Some((value - cost, code, spent.clone()));
                    }
                }
            }
        }
    }
    best.filter(|(gain, _, _)| *gain > 300)
}

/// The Synchro Summon a card of the hand would open, by what it gains.
fn opens(ctx: &Ctx, code: u32) -> Option<i32> {
    let data = ctx.data(code);
    let mut bodies = field(ctx);
    let before = best_synchro(ctx, &bodies, |_| true).map_or(0, |(gain, _, _)| gain);
    bodies.push(body(ctx, code, None, data.level, data.attack));
    best_synchro(ctx, &bodies, |_| true).map(|(gain, _, _)| gain).filter(|gain| *gain > before)
}

/// The Synchro lists whose sums are reckoned here; `rescue` has Tuners of its own.
fn reckons(ctx: &Ctx) -> bool {
    ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, KARAKURI_SHOGUN_MDL_00_BUREI) || ctx.is(c, KARAKURI_STEEL_SHOGUN_MDL_00X_BUREIDO) || ctx.is(c, TURBO_CANNON))
}

/// What Turbo Booster destroys: the best monster that has battled ours.
fn booster_ready(ctx: &Ctx) -> bool {
    ctx.face_up_on_field(ctx.me, TURBO_BOOSTER) && ctx.my_turn()
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        match (c.kind, card_of(t, c)) {
            // Another Type or Attribute helps nobody, and from the Graveyard it costs a WIND monster.
            (ChoiceKind::Activate, Some(SYMPHONIC_WARRIOR_PIAANO | SYMPHONIC_WARRIOR_DRUMSS)) => true,
            (ChoiceKind::Activate, Some(SYMPHONIC_WARRIOR_BASSES)) => place(c) != Some(Location::MonsterZone) || self.raised(&ctx).is_none(),
            // It costs the Battle Phase.
            (ChoiceKind::Activate, Some(ANCIENT_FAIRY_DRAGON)) => before_battle(t),
            (ChoiceKind::Activate, Some(MAGNET_CIRCLE_LV2)) if reckons(&ctx) => !ctx.hand().iter().any(|c| {
                let code = ctx.canonical(c.code.unwrap_or(0));
                ctx.view_data(c).level <= 2 && ctx.view_data(c).is(types::TUNER) && opens(&ctx, code).is_some()
            }),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // It destroys what one of ours has fought and not beaten.
        if after_battle(t) {
            if let Some(i) = t.activate_from(TURBO_BOOSTER, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if !reckons(&ctx) {
            return None;
        }
        let offered: Vec<(usize, u32)> = t
            .choices()
            .filter(|(i, c)| c.kind == ChoiceKind::SpecialSummon && place(c) == Some(Location::Extra) && t.fresh(*i))
            .filter_map(|(i, c)| card_of(t, c).map(|code| (i, code)))
            .collect();
        let bodies = field(&ctx);
        if let Some((_, code, spent)) = best_synchro(&ctx, &bodies, |code| offered.iter().any(|(_, c)| *c == code)) {
            // Over an open field the materials attack first.
            let attack: i32 = bodies.iter().filter(|b| b.at.map_or(false, |at| spent.contains(&at) && ctx.card(at).map_or(false, |c| ctx.can_attack(c)))).map(|b| b.attack).sum();
            let wait = before_battle(t) && ctx.monsters(ctx.opp).is_empty() && attack > ctx.data(code).attack;
            if let Some((i, _)) = offered.into_iter().find(|(_, c)| *c == code).filter(|_| !wait) {
                return t.pick_targeting(i, spent);
            }
        }
        if let (Some(i), Some(target)) = (t.activate_from(SYMPHONIC_WARRIOR_BASSES, Location::MonsterZone), self.raised(&ctx)) {
            return t.pick_targeting(i, vec![target]);
        }
        None
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        // Chosen in `main_phase`, or not worth its materials.
        (place(c) == Some(Location::Extra) && reckons(&t.ctx) && t.ctx.data(c.code()?).is(types::SYNCHRO)).then_some(false)
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        if !reckons(&ctx) || c.kind != ChoiceKind::NormalSummon {
            return None;
        }
        let booster = ctx.in_hand(TURBO_BOOSTER) && ctx.free_monster_zones(ctx.me) >= 2;
        // Turbo Booster follows him: together they are Turbo Cannon.
        if code == TURBO_ROCKET && booster {
            let target = faces(&ctx, ctx.opp).iter().map(|c| ctx.threat(c)).max().unwrap_or(0);
            return Some(if target >= 1500 { Some(4200.0) } else { None });
        }
        if ctx.data(code).is_tuner() {
            return Some(opens(&ctx, code).map(|gain| 2600.0 + gain as f64 / 2.0));
        }
        None
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // Turbo Booster takes it afterwards.
        if !booster_ready(ctx) || ctx.is(attacker, TURBO_BOOSTER) || !target.position.face_up || ctx.threat(target) < 1700 {
            return None;
        }
        let beaten = target.attack - attacker.attack;
        if !target.position.attack && target.defense >= attacker.attack && target.defense - attacker.attack <= 1000 {
            Some(Outcome::Trade)
        } else if target.position.attack && beaten > 0 && beaten <= 1500 && ctx.my_lp() - beaten >= 2500 && ctx.threat(target) >= attacker.attack + 700 {
            Some(Outcome::Trade)
        } else {
            None
        }
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        // Her draw and his brothers are free.
        Some(match card_of(t, t.choice(i))? {
            TUNINGWARE | DARKSEA_RESCUE | TRICULAR | BICULAR => Response::new(120.0),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        match t.decision.hint {
            Hint::SpecialSummon if asker(t) == Some(MAGNET_CIRCLE_LV2) && reckons(&ctx) => Some(opens(&ctx, code).unwrap_or(0) as f64),
            // The small ones without a partner pay first.
            Hint::Discard if m.at.location == Location::Hand => Some(match code {
                TURBO_BOOSTER | UNICYCULAR | BICULAR | SYNCHRO_SOLDIER => -200.0,
                DARKSEA_RESCUE | TUNINGWARE => -350.0,
                _ => -(kept(&ctx, code) as f64),
            }),
            _ => None,
        }
    }
}

impl Pilot {
    /// The Symphonic Warrior whose Level, raised by the cards of our hand,
    /// makes a better sum than the one it has.
    fn raised(&self, ctx: &Ctx) -> Option<CardRef> {
        let now = field(ctx);
        let before = best_synchro(ctx, &now, |_| true).map_or(0, |(gain, _, _)| gain);
        (0..now.len())
            .filter(|i| matches!(now[*i].code, SYMPHONIC_WARRIOR_BASSES | SYMPHONIC_WARRIOR_DRUMSS | SYMPHONIC_WARRIOR_PIAANO))
            .filter_map(|i| {
                let mut then = now.clone();
                then[i].level += ctx.hand().len() as u32;
                best_synchro(ctx, &then, |_| true).map(|(gain, _, _)| (gain, now[i].at))
            })
            .filter(|(gain, _)| *gain > before)
            .max_by_key(|(gain, _)| *gain)
            .and_then(|(_, at)| at)
    }
}
