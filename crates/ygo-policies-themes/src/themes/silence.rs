//! The `silence` theme: Machines behind a lock on Traps or on Spells.
//!
//! Machina Gearframe, Machina Fortress and Cyber Dragon win, as in the other
//! Machine themes ([`Engine`]); a lock comes once an attacker stands, never
//! instead of one. Jinzo comes for one small Tribute, or from the Graveyard:
//! he is paid for Fortress first, then Scrap Recycler or Foolish Burial sends
//! Jinzo - Returner after him, he attacks, and Jinzo - Lord takes the place he
//! would lose in the End Phase. Royal Decree answers their first Trap, or
//! turns up before our attack. Tyrant's Temper answers a Trap that would take
//! more than its Tribute.
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::machina::Machina;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member};
use ygo_policies::staples;
use crate::common::battle::{after_battle, before_battle, wins_now};
use crate::common::choices::{asker, card_of};
use crate::common::copies::seen;
use crate::common::field::faces;
use crate::common::machina::{kept, machine, Engine};

// CODES
const AMPLIFIER: u32 = 303660;
const BOOT_UP_SOLDIER_DREAD_DYNAMO: u32 = 13316346;
const CARD_TROOPER: u32 = 85087012;
const FOOLISH_BURIAL: u32 = 81439173;
const FORCED_CEASEFIRE: u32 = 97806240;
const GREEN_GADGET: u32 = 41172955;
const JINZO: u32 = 77585513;
const JINZO_LORD: u32 = 35803249;
const JINZO_RETURNER: u32 = 9418534;
const MACHINA_FORTRESS: u32 = 5556499;
const MALICE_DISPERSION: u32 = 13626450;
const MARYOKUTAI: u32 = 71466592;
const RED_GADGET: u32 = 86445415;
const ROYAL_DECREE: u32 = 51452091;
const SANGUINE_SWAMP: u32 = 60627999;
const SCRAP_RECYCLER: u32 = 4334811;
const SONIC_JAMMER: u32 = 84550200;
const SPELL_CANCELLER: u32 = 84636823;
const TRAP_EATER: u32 = 13821299;
const TRIBUTE_TO_THE_DOOMED: u32 = 79759861;
const TYRANTS_TEMPER: u32 = 4638410;
const YELLOW_GADGET: u32 = 13839120;
const ZOMA_THE_SPIRIT: u32 = 79852326;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Engine>::default(), Box::<Machina>::default()]))
}

/// A Jinzo lies where Jinzo - Returner finds him.
fn fallen(ctx: &Ctx) -> bool {
    ctx.count_in(ctx.me, Location::Graveyard, JINZO) > 0
}

/// Jinzo - Returner sent from the Deck now brings a Jinzo who gets something done.
fn returner_works(t: &Turn) -> bool {
    let ctx = t.ctx;
    let lord = ctx.in_hand(JINZO_LORD);
    let open = ctx.monsters(ctx.opp).iter().all(|c| ctx.battle_stat(c) < 2400);
    fallen(&ctx) && seen(&ctx, JINZO_RETURNER) < 2 && !ctx.face_up_on_field(ctx.me, JINZO) && (lord || (before_battle(t) && open))
}

/// The monster a Tribute costs us least.
fn fodder<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.is(c, JINZO) && !ctx.is(c, JINZO_LORD) && !ctx.is(c, SPELL_CANCELLER) && !ctx.is(c, MACHINA_FORTRESS)).min_by_key(|c| stands_for(ctx, c))
}

/// What a monster of ours on the field is worth to us.
fn stands_for(ctx: &Ctx, card: &CardView) -> i32 {
    let code = ctx.canonical(card.code.unwrap_or(0));
    match code {
        // His effect has been used, or will not win the turn.
        CARD_TROOPER => 900,
        MARYOKUTAI => 1000,
        SONIC_JAMMER if card.position.face_up => 300,
        ZOMA_THE_SPIRIT => 1300,
        _ if card.position.face_up => card.attack.max(card.defense / 2),
        _ => ctx.data(code).attack.max(700),
    }
}

/// The cheapest card of the hand to discard besides the one that asks, with its worth.
fn discard<'a>(ctx: &Ctx<'a>, asking: u32) -> Option<(&'a CardView, i32)> {
    let mut hand: Vec<&CardView> = ctx.hand();
    if let Some(own) = hand.iter().position(|c| ctx.is(c, asking)) {
        hand.remove(own);
    }
    hand.into_iter().map(|c| (c, thrown(ctx, ctx.canonical(c.code.unwrap_or(0))))).min_by_key(|(_, worth)| *worth)
}

/// What a card thrown away from the hand costs us here.
fn thrown(ctx: &Ctx, code: u32) -> i32 {
    match code {
        // One Decree is enough.
        ROYAL_DECREE if ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, ROYAL_DECREE)) => 50,
        TRAP_EATER | AMPLIFIER | MALICE_DISPERSION | FORCED_CEASEFIRE => 300,
        SPELL_CANCELLER => 500,
        _ => kept(ctx, code),
    }
}

fn decree(ctx: &Ctx) -> bool {
    ctx.face_up_on_field(ctx.me, ROYAL_DECREE)
}

impl Strategy for Pilot {
    fn value(&self, _ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            JINZO => 2500,
            JINZO_LORD => 2700,
            SPELL_CANCELLER => 2000,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        match (c.kind, card_of(t, c)) {
            // For the Jinzo that falls in our End Phase, after his attack, or
            // for the 200 ATK more that beat what stands there.
            (ChoiceKind::SpecialSummon, Some(JINZO_LORD)) => {
                let lent = ctx.count_in(ctx.me, Location::Graveyard, JINZO_RETURNER) > 0;
                let best = ctx.opp_best_attack();
                !(lent && after_battle(t)) && !(before_battle(t) && (2400..2600).contains(&best))
            }
            (ChoiceKind::Activate, Some(ROYAL_DECREE)) => decree(&ctx),
            (ChoiceKind::Activate, Some(FORCED_CEASEFIRE)) => decree(&ctx) || !wins_now(t, 0),
            (ChoiceKind::Activate, Some(MALICE_DISPERSION)) => {
                let theirs = ctx.spell_traps(ctx.opp).iter().any(|c| c.position.face_up && ctx.view_data(c).is_trap());
                decree(&ctx) || !theirs
            }
            // Only for Traps of ours that wait, on a Jinzo who stays.
            (ChoiceKind::Activate, Some(AMPLIFIER)) => ctx.count_in(ctx.me, Location::Graveyard, JINZO_RETURNER) > 0 || !ctx.spell_traps(ctx.me).iter().any(|c| ctx.view_data(c).is_trap()),
            (ChoiceKind::Activate, Some(SANGUINE_SWAMP)) => ctx.spell_traps(ctx.me).len() > 1 || ctx.set_backrow(ctx.opp).len() < 2,
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(JINZO_LORD), Some(Location::Hand)) {
            return t.pick(i);
        }
        let attackers = before_battle(t) && ctx.my_best_attack() > 0;
        if attackers && !ctx.set_backrow(ctx.opp).is_empty() {
            for lock in [ROYAL_DECREE, SANGUINE_SWAMP, FORCED_CEASEFIRE] {
                if let Some(i) = t.activate_from(lock, Location::SpellTrapZone) {
                    return t.pick(i);
                }
            }
        }
        if returner_works(t) {
            if let Some(i) = t.activate(FOOLISH_BURIAL) {
                return t.pick(i);
            }
        }
        // A Jinzo thrown away is one Jinzo - Returner finds.
        if let Some(i) = t.activate(TRIBUTE_TO_THE_DOOMED) {
            let target = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, TRIBUTE_TO_THE_DOOMED, true, true)).max_by_key(|c| ctx.threat(c));
            if let (Some(target), Some((paid, worth))) = (target, discard(&ctx, TRIBUTE_TO_THE_DOOMED)) {
                let stops = ctx.battle_stat(target) >= ctx.my_best_attack();
                if worth <= if stops { 950 } else { 300 } && ctx.threat(target) >= 1700 {
                    return t.pick_targeting(i, vec![paid.at, target.at]);
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let summon = c.kind == ChoiceKind::NormalSummon;
        let theirs = ctx.opp_best_attack();
        Some(match code {
            SCRAP_RECYCLER if summon && returner_works(t) => Some(if ctx.in_hand(JINZO_LORD) { 4800.0 } else { 3900.0 }),
            JINZO if summon => {
                let paid = stands_for(&ctx, fodder(&ctx)?);
                let traps = ctx.set_backrow(ctx.opp).len() as i32;
                if theirs >= 2400 || paid > 1900 + 200 * traps {
                    None
                } else {
                    Some((3300 + 200 * traps - paid / 4) as f64)
                }
            }
            SPELL_CANCELLER if summon => {
                let paid = fodder(&ctx)?;
                let others = faces(&ctx, ctx.me).iter().filter(|c| c.at != paid.at).map(|c| c.attack).max().unwrap_or(0);
                // He is small: another one does the fighting, or nobody is there to fight.
                if theirs < 1800 && stands_for(&ctx, paid) <= 1300 && (others >= 2100 || ctx.monsters(ctx.opp).is_empty()) {
                    Some(2700.0)
                } else {
                    None
                }
            }
            // 2000 ATK beside a Gadget, a wall without one.
            BOOT_UP_SOLDIER_DREAD_DYNAMO => {
                let gadget = [RED_GADGET, GREEN_GADGET, YELLOW_GADGET].iter().any(|g| ctx.face_up_on_field(ctx.me, *g));
                match (summon, gadget) {
                    (true, true) => Some(3000.0),
                    (true, false) => None,
                    _ => return None,
                }
            }
            // Beaten, he brings Jinzo for our next turn.
            JINZO_RETURNER if !summon && fallen(&ctx) => Some(2300.0),
            _ => return None,
        })
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let theirs = ctx.obs.chain.last().filter(|link| link.controller == ctx.opp);
        let trap = |code: u32| ctx.data(code).is_trap();
        Some(match card_of(t, t.choice(i))? {
            ROYAL_DECREE => Response::new(if theirs.map_or(false, |link| trap(link.code)) { 95.0 } else { 0.0 }),
            TYRANTS_TEMPER => {
                let link = match theirs.filter(|link| trap(link.code)) {
                    Some(link) => link,
                    None => return Some(Response::no()),
                };
                // One goes for the others; one that would fall anyway goes first.
                let ours = ctx.monsters(ctx.me);
                let doomed: Vec<&CardView> = ours.iter().copied().filter(|c| staples::doomed(&ctx, link, c.at)).collect();
                let lost: i32 = doomed.iter().map(|c| stands_for(&ctx, c)).sum();
                match ours.into_iter().min_by_key(|c| stands_for(&ctx, c)) {
                    Some(paid) if lost > stands_for(&ctx, paid) + 600 => Response::targeting(90.0, vec![paid.at]),
                    _ => Response::no(),
                }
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
        let by = asker(t);
        match t.decision.hint {
            Hint::ToGraveyard if m.at.location == Location::Deck && matches!(by, Some(SCRAP_RECYCLER | FOOLISH_BURIAL)) => {
                let levels: u32 = ctx.hand().iter().filter(|c| machine(&ctx, c)).map(|c| ctx.view_data(c).level).sum();
                Some(match code {
                    JINZO_RETURNER if returner_works(t) => 5000.0,
                    MACHINA_FORTRESS if levels >= 8 && ctx.count_in(ctx.me, Location::Graveyard, MACHINA_FORTRESS) == 0 => 4500.0,
                    JINZO if !fallen(&ctx) && seen(&ctx, JINZO_RETURNER) < 2 => 4000.0,
                    MACHINA_FORTRESS => 2500.0,
                    JINZO => 2000.0,
                    // He is wanted there later, after a Jinzo.
                    JINZO_RETURNER => 0.0,
                    _ => 500.0,
                })
            }
            Hint::Discard | Hint::ToGraveyard if m.at.location == Location::Hand => Some(-(thrown(&ctx, code) as f64)),
            Hint::Tribute | Hint::Release if m.at.location == Location::MonsterZone => ctx.card(m.at).map(|card| -(stands_for(&ctx, card) as f64)),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        let back = ctx.spell_traps(ctx.me);
        let swamp = back.iter().any(|c| ctx.is(c, SANGUINE_SWAMP));
        match code {
            ROYAL_DECREE => Some(!back.iter().any(|c| ctx.is(c, ROYAL_DECREE))),
            // Alone or not at all.
            SANGUINE_SWAMP => Some(back.is_empty()),
            _ if swamp && ctx.data(code).is(types::TRAP) => Some(false),
            _ => None,
        }
    }
}
