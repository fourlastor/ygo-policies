//! The `gravekeepers` theme: the hand-made Gravekeeper pilot, and above it
//! what cost it duels with this theme's lists.
//!
//! Commandant is a body of 2100 under Necrovalley first and a search second:
//! he is discarded only while no Necrovalley is found and somebody else can
//! be Summoned. Spear Soldier and he attack as soon as they beat what stands
//! there, before another Spy is Set. Visionary takes one Tribute, and every
//! Tribute is somebody whose work is done. Gravekeeper's Stele brings back
//! who can be Summoned, the big ones only while a body for them stands.
use ygo_policies::agent::{Response, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::gravekeeper::Gravekeeper;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{Choice, ChoiceKind, Hint, Location, Member};
use ygo_policies::Strategy;

const ASSAILANT: u32 = 25262697;
const CHARM: u32 = 50412166;
const CHIEF: u32 = 62473983;
const COMMANDANT: u32 = 17393207;
const DESCENDANT: u32 = 30213599;
const GUARD: u32 = 37101832;
const NECROVALLEY: u32 = 47355498;
const SPEAR_SOLDIER: u32 = 63695531;
const SPY: u32 = 24317029;
const STELE: u32 = 99523325;
const VASSAL: u32 = 99690140;
const VISIONARY: u32 = 3825890;
const GRAVEKEEPERS: u16 = 0x2e;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Gravekeeper>::default()]))
}

fn valley(ctx: &Ctx) -> bool {
    ctx.face_up_on_field(ctx.me, NECROVALLEY)
}

fn found(ctx: &Ctx) -> bool {
    valley(ctx) || ctx.in_hand(NECROVALLEY)
}

/// Whether Commandant, discarded, still finds what we lack.
fn searches(ctx: &Ctx) -> bool {
    !found(ctx) && ctx.left(NECROVALLEY) > 0
}

/// Whether a Gravekeeper of ours is about to fall in battle.
fn falls(ctx: &Ctx) -> bool {
    matches!(ctx.incoming_attack(), Some((attacker, Some(target))) if target.code.map_or(false, |k| keeper(ctx, k)) && ctx.battle_stat(target) < attacker.attack)
}

fn keeper(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).is_monster() && ctx.data(code).in_set(GRAVEKEEPERS)
}

/// Gravekeepers of ours on the field: a body for the big ones.
fn bodies(ctx: &Ctx) -> usize {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.code.map_or(false, |k| keeper(ctx, k))).count()
}

/// Gravekeepers in the hand that need no Tribute.
fn small(ctx: &Ctx) -> usize {
    ctx.hand_codes().into_iter().filter(|c| keeper(ctx, *c) && ctx.data(*c).tributes() == 0).count()
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        match (choice.code().map(|c| ctx.canonical(c)), choice.at().map(|at| at.location)) {
            // The other body in the hand is the one Summoned.
            (Some(COMMANDANT), Some(Location::Hand)) => found(&ctx) || (small(&ctx) < 2 && bodies(&ctx) == 0),
            (Some(CHARM), Some(Location::Hand)) => !falls(&ctx),
            // Before the battle only for what our attackers cannot pass.
            (Some(DESCENDANT), Some(Location::MonsterZone)) => {
                ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.attack_locks().is_empty()
                    && !ctx.monsters(ctx.opp).into_iter().any(|c| c.position.face_up && ctx.battle_stat(c) >= ctx.my_best_attack())
            }
            _ => false,
        }
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let waits = searches(&ctx) && small(&ctx) >= 2;
        if code == COMMANDANT && choice.kind == ChoiceKind::SetMonster && !found(&ctx) && !waits {
            // Rather a wall than an empty field.
            return Some(Some(900.0));
        }
        if choice.kind != ChoiceKind::NormalSummon || !matches!(code, SPEAR_SOLDIER | COMMANDANT) || (code == COMMANDANT && waits) {
            return None;
        }
        let attack = ctx.data(code).attack + if valley(&ctx) { 500 } else { 0 };
        let theirs = ctx.monsters(ctx.opp);
        let attacks = ctx.main1() && t.has(ChoiceKind::EnterBattle);
        let prey = theirs.is_empty() || theirs.iter().any(|c| attack > ctx.battle_stat(c));
        let stands = attack > ctx.opp_best_attack();
        // Above a Spy that is Set, below Descendant and Assailant.
        if attacks && prey && (stands || theirs.len() <= 2) { Some(Some(2150.0 + attack as f64 / 100.0)) } else if code == COMMANDANT && stands { Some(Some(1700.0)) } else { None }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        (t.ctx.canonical(t.choice(index).code()?) == CHARM).then(|| if falls(&t.ctx) { Response::new(70.0) } else { Response::no() })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        match t.decision.hint {
            Hint::Tribute | Hint::Release if member.at.location == Location::MonsterZone => {
                let up = ctx.card(member.at).map_or(true, |c| c.position.face_up);
                Some(match code {
                    VASSAL => 3000.0,
                    SPY | GUARD if up => 2900.0,
                    SPY | GUARD => 1500.0,
                    COMMANDANT => 2100.0,
                    SPEAR_SOLDIER => 2000.0,
                    ASSAILANT => 1700.0,
                    DESCENDANT => 1300.0,
                    CHIEF => 600.0,
                    VISIONARY => 100.0,
                    _ => 2500.0,
                })
            }
            Hint::AddToHand if t.memory.last_activated.map(|c| ctx.canonical(c)) == Some(STELE) => {
                let base = bodies(&ctx) > 0 || small(&ctx) > 0;
                Some(match code {
                    DESCENDANT => 2500.0,
                    SPY => 2400.0,
                    ASSAILANT if valley(&ctx) => 2350.0,
                    COMMANDANT => if searches(&ctx) { 2600.0 } else { 2300.0 },
                    VISIONARY => if base { 2320.0 } else { 300.0 },
                    CHIEF => if base { 2310.0 } else { 400.0 },
                    SPEAR_SOLDIER => 2200.0,
                    GUARD => 2000.0,
                    _ => 1000.0,
                })
            }
            _ => None,
        }
    }

    /// Visionary comes for one Gravekeeper, not for two monsters.
    fn option(&self, t: &Turn) -> Option<usize> {
        t.choices().find(|(_, c)| c.description >> 20 == VISIONARY as u64 || c.description >> 4 == VISIONARY as u64).map(|(i, _)| i)
    }
}
