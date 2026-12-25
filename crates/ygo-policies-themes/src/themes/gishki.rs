//! The `gishki` theme: what the hand-made pilot of the archetype does not know.
//!
//! The searcher of the turn is Normal Summoned before the Ritual, and is
//! then its Tribute; with a Ritual Monster in the hand, Shadow is what
//! Abyss and Ariel fetch.
use ygo_policies::agent::{Strategy, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::gishki::Gishki;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{ChoiceKind, Hint, Location, Member};

const AQUAMIRROR: u32 = 46159582;
const TETROGRE: u32 = 21496848;
const MIND_AUGUS: u32 = 11877465;
const SOUL_OGRE: u32 = 57272170;
const SHADOW: u32 = 29888389;
const ABYSS: u32 = 67111213;
const ARIEL: u32 = 92784374;
const CHAIN: u32 = 66399675;
const MARKER: u32 = 39905966;
const BEAST: u32 = 36227804;
const MANJU: u32 = 95492061;
const SONIC_BIRD: u32 = 57617178;

/// The Ritual Monsters of the Aquamirror.
fn great(code: u32) -> bool {
    matches!(code, TETROGRE | MIND_AUGUS | SOUL_OGRE)
}

fn holds_great(ctx: &Ctx) -> bool {
    ctx.hand().iter().filter_map(|c| c.code).any(|c| great(ctx.canonical(c)))
}

fn fallen(ctx: &Ctx, code: u32) -> bool {
    ctx.count_in(ctx.me, Location::Graveyard, code) > 0
}

/// Marker finds something to bring back.
fn marked(ctx: &Ctx) -> bool {
    [TETROGRE, MIND_AUGUS, SOUL_OGRE, AQUAMIRROR].iter().any(|c| fallen(ctx, *c))
}

/// What this one brings when it is Normal Summoned: `None` for nothing now.
fn brings(ctx: &Ctx, code: u32) -> Option<f64> {
    let monster = holds_great(ctx);
    let mirror = ctx.in_hand(AQUAMIRROR);
    match code {
        BEAST if fallen(ctx, MARKER) && marked(ctx) || fallen(ctx, ARIEL) || fallen(ctx, ABYSS) => Some(2350.0),
        MANJU if !(monster && mirror) => Some(2300.0),
        // Shadow is the whole Tribute, or the Aquamirror.
        ABYSS if monster => Some(2280.0),
        MARKER if marked(ctx) => Some(2250.0),
        SONIC_BIRD if monster && !mirror => Some(2150.0),
        CHAIN => Some(2000.0),
        _ => None,
    }
}

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Gishki>::default()]))
}

impl Strategy for Pilot {
    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Whoever searches does so before it is the Tribute.
        if t.activate_from(AQUAMIRROR, Location::Hand).is_some() {
            let best = ctx.hand().iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).filter_map(|c| brings(&ctx, c).map(|s| (c, s))).max_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((code, _)) = best {
                if let Some(i) = t.find(ChoiceKind::NormalSummon, Some(code), Some(Location::Hand)) {
                    return t.pick(i);
                }
            }
        }
        None
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        (t.decision.hint == Hint::AddToHand && member.at.location == Location::Deck && code == SHADOW && holds_great(&ctx) && matches!(source, Some(ABYSS | ARIEL))).then_some(6000.0)
    }
}
