//! The `harpies` theme: the hand-made Harpie pilot, and above it what it does
//! not know of this theme's lists.
//!
//! Harpie Queen is the best body of the deck (1900, and a "Harpie Lady" on
//! the field for the Hunting Ground and Elegant Egotist): she is Summoned, and
//! discarded for the Hunting Ground only while another Lady can come under it
//! this turn. Hysteric Party is paid with what is stuck in the hand. Slip
//! Summon brings a Lady for the destruction, or for the wall when none stands.
use ygo_policies::agent::{Response, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::harpie::Harpie;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{Choice, ChoiceKind, Hint, Location, Member};
use ygo_policies::Strategy;

const CYBER_HARPIE_LADY: u32 = 80316585;
const ELEGANT_EGOTIST: u32 = 90219263;
const HARPIE_GIRL: u32 = 34100324;
const HARPIE_LADY: u32 = 76812113;
const HARPIE_LADY_1: u32 = 91932350;
const HARPIE_LADY_2: u32 = 27927359;
const HARPIE_LADY_3: u32 = 54415063;
const HARPIE_LADY_SISTERS: u32 = 12206212;
const HARPIE_QUEEN: u32 = 75064463;
const HARPIES_PET_BABY_DRAGON: u32 = 6924874;
const HARPIES_PET_DRAGON: u32 = 52040216;
const HUNTING_GROUND: u32 = 75782277;
const SLIP_SUMMON: u32 = 94484482;

const LADIES: [u32; 6] = [HARPIE_LADY, HARPIE_QUEEN, HARPIE_LADY_1, HARPIE_LADY_2, HARPIE_LADY_3, CYBER_HARPIE_LADY];

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Harpie>::default()]))
}

fn ladies_held(ctx: &Ctx) -> usize {
    ctx.hand_codes().into_iter().filter(|c| LADIES.contains(&ctx.canonical(*c))).count()
}

fn harpies_up(ctx: &Ctx) -> usize {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && (ctx.is(c, HARPIE_LADY_SISTERS) || LADIES.iter().any(|k| ctx.is(c, *k)))).count()
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        choice.kind == ChoiceKind::Activate
            && choice.code().map(|c| ctx.canonical(c)) == Some(HARPIE_QUEEN)
            && choice.at().map(|at| at.location) == Some(Location::Hand)
            && (ctx.in_hand(HUNTING_GROUND) || ctx.face_up_on_field(ctx.me, HUNTING_GROUND) || ctx.obs.summon_used || ladies_held(&ctx) < 2 || ctx.spell_traps(ctx.opp).is_empty())
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        // Alone he is 1200 ATK that everybody passes.
        if ctx.canonical(choice.code()?) == HARPIES_PET_BABY_DRAGON && harpies_up(&ctx) == 0 && !ctx.monsters(ctx.opp).is_empty() {
            return Some((choice.kind == ChoiceKind::SetMonster).then_some(300.0));
        }
        None
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me || member.at.location != Location::Hand {
            return None;
        }
        let code = ctx.canonical(member.code?);
        match t.decision.hint {
            Hint::Discard | Hint::ToGraveyard => Some(match code {
                HARPIE_LADY_SISTERS => 9000.0,
                HARPIES_PET_DRAGON => 8900.0,
                HARPIE_GIRL => 8800.0,
                HUNTING_GROUND if ctx.face_up_on_field(ctx.me, HUNTING_GROUND) => 8500.0,
                ELEGANT_EGOTIST if harpies_up(&ctx) == 0 && ladies_held(&ctx) == 0 => 7000.0,
                HARPIES_PET_BABY_DRAGON => 6000.0,
                // She comes back with the others.
                _ if LADIES.contains(&code) => 5000.0,
                _ => return None,
            }),
            // Sisters in the hand have no other way to the field.
            Hint::SpecialSummon if code == HARPIE_LADY_SISTERS => Some(4000.0),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        if ctx.canonical(t.choice(index).code()?) != SLIP_SUMMON {
            return None;
        }
        let pays = ctx.face_up_on_field(ctx.me, HUNTING_GROUND) && !ctx.spell_traps(ctx.opp).is_empty() && ladies_held(&ctx) > 0;
        let wall = ctx.monsters(ctx.me).is_empty() && ctx.opp_attack_potential() >= 1500;
        Some(if pays { Response::new(80.0) } else if wall { Response::new(40.0) } else { Response::no() })
    }
}
