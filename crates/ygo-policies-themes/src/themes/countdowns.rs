//! The `countdowns` theme: the hand-made Countdown pilot, and above it what it
//! does not know of the cards that only this theme's lists play.
//!
//! Final Countdown itself needs a free Spell & Trap Zone, and so does each
//! lock. Mystical Cards of Light takes one and closes another: two of them
//! leave a single zone, and the clock then stays in the hand until the Deck
//! runs out. So zones are counted, the clock's is never given away before it
//! runs, and what only waits (Straight Flush, Enervating Mist, Damage
//! Polarizer) is Set in what is left. Cyber Valley stays on guard: his other
//! effects cost him and a card. Enchanted Javelin meets the biggest attack.
use std::cell::Cell;

use ygo_policies::agent::{Response, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::countdown::Countdown;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{Choice, ChoiceKind, Location};
use ygo_policies::Strategy;

const CARDS_OF_LIGHT: u32 = 48356796;
const CYBER_VALLEY: u32 = 3657444;
const DAMAGE_POLARIZER: u32 = 46031686;
const ENCHANTED_JAVELIN: u32 = 96355986;
const ENERVATING_MIST: u32 = 26022485;
const FINAL_COUNTDOWN: u32 = 95308449;
const HIEROGLYPH_LITHOGRAPH: u32 = 10248192;
const MESSENGER_OF_PEACE: u32 = 44656491;
const RECYCLE: u32 = 96316857;
const STRAIGHT_FLUSH: u32 = 25173686;

#[derive(Clone, Default)]
pub struct Pilot {
    /// Final Countdown has been activated.
    started: Cell<bool>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Countdown>::default()]))
}

impl Pilot {
    fn look(&self, t: &Turn) {
        if t.memory.activated.iter().any(|c| t.ctx.canonical(*c) == FINAL_COUNTDOWN) {
            self.started.set(true);
        }
    }

    /// Spell & Trap Zones we can still use: each Cards of Light closes one.
    fn free(ctx: &Ctx) -> usize {
        let used = ctx.spell_traps(ctx.me).into_iter().filter(|c| c.at.sequence < 5).count();
        let closed = ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, CARDS_OF_LIGHT)).count();
        5usize.saturating_sub(used + closed)
    }

    /// The zone Final Countdown is activated in.
    fn kept(&self) -> usize {
        usize::from(!self.started.get())
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        self.look(t);
        let ctx = t.ctx;
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        match choice.code().map(|c| ctx.canonical(c)) {
            Some(CYBER_VALLEY) => ctx.my_turn(),
            Some(RECYCLE | HIEROGLYPH_LITHOGRAPH) => choice.at().map_or(false, |at| at.location == Location::Hand),
            Some(MESSENGER_OF_PEACE) => choice.at().map_or(false, |at| at.location == Location::Hand) && ctx.face_up_on_field(ctx.me, MESSENGER_OF_PEACE),
            // Two draw a card more each turn, one does nothing.
            Some(CARDS_OF_LIGHT) => {
                let up = ctx.count_in(ctx.me, Location::SpellTrapZone, CARDS_OF_LIGHT);
                let hand = ctx.count_in(ctx.me, Location::Hand, CARDS_OF_LIGHT);
                !self.started.get() || up >= 2 || up + hand < 2 || Self::free(&ctx) < 2 * (2 - up) + 1
            }
            _ => false,
        }
    }

    fn value(&self, _: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            RECYCLE | HIEROGLYPH_LITHOGRAPH => 10,
            ENERVATING_MIST => 100,
            CARDS_OF_LIGHT => 200,
            STRAIGHT_FLUSH => 300,
            DAMAGE_POLARIZER => 500,
            ENCHANTED_JAVELIN => 1500,
            _ => return None,
        })
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        self.look(t);
        let ctx = t.ctx;
        let (free, kept) = (Self::free(&ctx), self.kept());
        match ctx.canonical(code) {
            _ if free <= kept => Some(false),
            ENERVATING_MIST | STRAIGHT_FLUSH | DAMAGE_POLARIZER => Some(free > kept + 2),
            ENCHANTED_JAVELIN => Some(true),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        match ctx.canonical(t.choice(index).code()?) {
            ENCHANTED_JAVELIN => {
                let (attacker, target) = ctx.incoming_attack()?;
                let damage = match target {
                    None => attacker.attack,
                    Some(c) if c.position.attack => attacker.attack - c.attack,
                    Some(_) => 0,
                };
                Some(if damage >= ctx.my_lp() || attacker.attack >= 2000 && damage > 0 { Response::new(89.0) } else { Response::no() })
            }
            STRAIGHT_FLUSH => Some(Response::new(90.0)),
            ENERVATING_MIST => Some(if ctx.hand_size(ctx.opp) >= 6 { Response::new(30.0) } else { Response::no() }),
            _ => None,
        }
    }
}
