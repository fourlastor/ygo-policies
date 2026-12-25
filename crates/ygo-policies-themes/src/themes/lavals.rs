//! The `lavals` theme: the hand-made Flamvell pilot, and above it what it does
//! not know of this theme's list; the planner looks for the Synchro Summons.
//!
//! The Graveyard is the deck's second hand: Laval Miller is Set on the first
//! turn to be run into, Flamvell Firedog comes when he has something to
//! destroy, and no Laval is banished from the Graveyard but for a battle that
//! turns on it. Thunder Crash destroys our own monsters: it ends a duel, or
//! follows an attack of monsters that leave anyway.
use ygo_policies::agent::{Response, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::flamvell::Flamvell;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{Choice, ChoiceKind, Phase};
use ygo_policies::Strategy;

const FIREDOG: u32 = 23297235;
const LANCELORD: u32 = 123709;
const MILLER: u32 = 89893715;
const PROMINENCE: u32 = 89770167;
const REKINDLING: u32 = 74845897;
const THUNDER_CRASH: u32 = 69196160;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Flamvell>::default()]))
}

/// Whether 300 ATK more let Prominence beat one of theirs that nobody of ours
/// beats without.
fn flares(ctx: &Ctx) -> bool {
    let ours = ctx.my_best_attack();
    let him = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, PROMINENCE)).map(|c| c.attack).max().unwrap_or(0);
    him >= ours && ctx.monsters(ctx.opp).into_iter().any(|c| c.position.face_up && (him..him + 300).contains(&ctx.battle_stat(c)))
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        match choice.code().map(|c| ctx.canonical(c)) {
            Some(PROMINENCE) => ctx.my_turn() && !(ctx.main1() && t.has(ChoiceKind::EnterBattle) && flares(&ctx)),
            Some(THUNDER_CRASH) => {
                let ours = ctx.monsters(ctx.me).len() as i32;
                let leaving = t.memory.activated.iter().any(|c| ctx.canonical(*c) == REKINDLING) && ours >= 3 && ctx.phase() == Some(Phase::Main2);
                300 * ours < ctx.opp_lp() && !leaving
            }
            _ => false,
        }
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let fights = t.has(ChoiceKind::EnterBattle);
        let theirs = ctx.monsters(ctx.opp);
        let falls = theirs.is_empty() || theirs.iter().any(|c| !c.position.face_up || ctx.battle_stat(c) < 1900);
        Some(match (choice.kind, ctx.canonical(choice.code()?)) {
            // He stays a turn and goes to the Graveyard in the End Phase.
            (ChoiceKind::NormalSummon, LANCELORD) if !fights => Some(500.0),
            (ChoiceKind::NormalSummon, FIREDOG) if !fights || !falls => Some(1850.0),
            (ChoiceKind::SetMonster, MILLER) if ctx.monsters(ctx.me).is_empty() && (!fights || !falls) => Some(2400.0),
            _ => return None,
        })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        match ctx.canonical(t.choice(index).code()?) {
            PROMINENCE => Some(match ctx.incoming_attack() {
                Some((attacker, Some(target))) if ctx.is(target, PROMINENCE) && (target.attack..target.attack + 300).contains(&attacker.attack) => Response::new(90.0),
                _ => Response::no(),
            }),
            _ => None,
        }
    }
}
