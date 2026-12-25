//! The `gem-knights` theme: what the hand-made pilot of the archetype does not know.
//!
//! The deck wins by attacking with its Normal Monsters.  A Fusion is two of
//! them for one: made only where it beats what none of ours beats, or ends
//! the duel.  Gem-Merchant waits in the hand for a battle.
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::gem_knight::GemKnight;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member};
use Part::*;

const GEM_FUSION: u32 = 1264319;
const POLYMERIZATION: u32 = 24094653;
const GARNET: u32 = 91731841;
const TOURMALINE: u32 = 54620698;
const SAPPHIRE: u32 = 27126980;
const ALEXANDRITE: u32 = 90019393;
const EMERALD: u32 = 69243722;
const MERCHANT: u32 = 53408006;
const RUBY: u32 = 76614340;
const CITRINE: u32 = 67985943;
const TOPAZ: u32 = 49597193;
const AQUAMARINE: u32 = 13108445;
const PRISMAURA: u32 = 93379652;
const KNIGHTS: u32 = 0x1047;

#[derive(Clone, Copy)]
enum Part {
    Is(u32),
    Knight,
    Race(u32),
}

fn recipe(code: u32) -> Option<[Part; 2]> {
    Some(match code {
        RUBY => [Is(GARNET), Knight],
        CITRINE => [Race(races::PYRO), Knight],
        TOPAZ => [Is(TOURMALINE), Knight],
        AQUAMARINE => [Is(SAPPHIRE), Knight],
        PRISMAURA => [Race(races::THUNDER), Knight],
        _ => return None,
    })
}

fn knight(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).in_set(KNIGHTS as _) && ctx.view_data(card).is_monster()
}

fn fits(ctx: &Ctx, card: &CardView, part: Part) -> bool {
    match part {
        Is(code) => ctx.is(card, code),
        Knight => knight(ctx, card),
        Race(race) => ctx.view_data(card).is_monster() && ctx.view_data(card).race & race != 0,
    }
}

/// A Fusion we could make now, and what it wins us, in ATK.
struct Plan {
    code: u32,
    materials: [CardRef; 2],
    worth: f64,
}

/// What a material is worth to us where it is.
fn cost(ctx: &Ctx, card: &CardView, ahead: bool) -> f64 {
    if card.at.location == Location::MonsterZone {
        let attack = card.attack.max(0);
        // One that can still attack does so first.
        let strikes = ahead && ctx.can_attack(card) && attack > ctx.opp_best_attack();
        let extra = if ctx.view_data(card).is_extra() { 900.0 } else { 0.0 };
        return attack as f64 * if strikes { 1.0 } else { 0.65 } + extra;
    }
    // One monster a turn is Summoned: the others only wait in the hand.
    let waiting = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster()).count();
    let worth = match ctx.canonical(card.code.unwrap_or(0)) {
        GARNET => 700.0,
        ALEXANDRITE => 750.0,
        SAPPHIRE => 250.0,
        _ => 500.0,
    };
    worth * if waiting >= 4 { 0.6 } else if waiting == 3 { 0.8 } else { 1.0 }
}

fn gain(ctx: &Ctx, code: u32, materials: [&CardView; 2], ahead: bool) -> f64 {
    let attack = ctx.data(code).attack;
    let theirs = ctx.opp_best_attack();
    let open = ctx.monsters(ctx.opp).is_empty();
    let used = |c: &CardView| materials.iter().any(|m| m.at == c.at);
    let mut worth = attack as f64
        + match code {
            // A knight or his Fusion from the hand destroys a face-up card.
            PRISMAURA => {
                let price = ctx.hand().iter().any(|c| !used(c) && ctx.view_data(c).in_set(KNIGHTS as _));
                let prey = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).any(|c| c.position.face_up && ctx.threat(c) >= 1000);
                if price && prey { 900.0 } else { 100.0 }
            }
            CITRINE => 250.0,
            RUBY => 150.0,
            // Attacks twice, and burns.
            TOPAZ if ahead && open => 1500.0,
            TOPAZ if ahead && ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.battle_stat(c) < attack) => 800.0,
            // 2600 DEF, and a card of theirs back to the hand when she goes.
            AQUAMARINE if theirs >= 2450 => 900.0,
            _ => 0.0,
        };
    if attack > theirs && theirs > 0 && ctx.my_best_attack() <= theirs {
        worth += 700.0;
    } else if attack <= theirs && code != AQUAMARINE {
        worth -= 900.0;
    }
    let field: i32 = ctx.monsters(ctx.me).iter().filter(|c| !used(c) && ctx.can_attack(c)).map(|c| c.attack).sum();
    if ahead && open && field + attack * if code == TOPAZ { 2 } else { 1 } >= ctx.opp_lp() {
        worth += 5000.0;
    }
    worth
}

fn best_plan(t: &Turn, price: f64) -> Option<Plan> {
    let ctx = t.ctx;
    let ahead = ctx.main1() && ctx.obs.turn > 1;
    let pool: Vec<&CardView> = ctx.hand().into_iter().chain(ctx.monsters(ctx.me)).collect();
    let mut extra: Vec<u32> = ctx.pile(ctx.me, Location::Extra).iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).collect();
    extra.sort_unstable();
    extra.dedup();
    let mut best: Option<Plan> = None;
    for code in extra {
        let Some([first, second]) = recipe(code) else { continue };
        for a in pool.iter().filter(|c| fits(&ctx, c, first)) {
            for b in pool.iter().filter(|c| c.at != a.at && fits(&ctx, c, second)) {
                let worth = gain(&ctx, code, [a, b], ahead) - cost(&ctx, a, ahead) - cost(&ctx, b, ahead) - price;
                if best.as_ref().map_or(true, |p| worth > p.worth) {
                    best = Some(Plan { code, materials: [a.at, b.at], worth });
                }
            }
        }
    }
    best
}

/// It beats what none of ours beats, or ends the duel.
fn wanted(t: &Turn, spell: u32) -> bool {
    let ctx = t.ctx;
    let theirs = ctx.opp_best_attack();
    let price = if spell == POLYMERIZATION { 700.0 } else { 300.0 };
    best_plan(t, price).map_or(false, |p| {
        p.worth >= 4000.0 || p.worth > 0.0 && ctx.my_best_attack() <= theirs && theirs > 0 && ctx.data(p.code).attack > theirs
    })
}

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<GemKnight>::default()]))
}

/// The Gem-Merchant in the hand lifts this one by 1000 in a battle.
fn lifted(ctx: &Ctx, card: &CardView) -> bool {
    let data = ctx.view_data(card);
    card.position.face_up && data.is(types::NORMAL) && data.attribute & attributes::EARTH != 0
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        match (code, choice.at().map(|a| a.location)) {
            // Back to the hand for a knight out of the Graveyard: only for a
            // Fusion we want, or as what Prismaura sends away.
            (GEM_FUSION, Some(Location::Graveyard)) => {
                let price = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, PRISMAURA))
                    && !ctx.in_hand(GEM_FUSION)
                    && ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).any(|c| c.position.face_up && ctx.threat(c) >= 1000);
                !price && !wanted(t, code)
            }
            (GEM_FUSION | POLYMERIZATION, _) => !wanted(t, code),
            _ => false,
        }
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        // He is worth more in the hand of a Garnet.
        let normal = |c: &&CardView| matches!(ctx.canonical(c.code.unwrap_or(0)), GARNET | TOURMALINE | SAPPHIRE);
        (code == MERCHANT && (ctx.monsters(ctx.me).iter().any(normal) || ctx.hand().iter().any(normal))).then_some(None)
    }

    fn attack_trick(&self, ctx: &Ctx, attacker: &CardView) -> i32 {
        if ctx.in_hand(MERCHANT) && lifted(ctx, attacker) { 1000 } else { 0 }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        if ctx.canonical(t.choice(index).code()?) != MERCHANT {
            return None;
        }
        let attacker = ctx.battle_attacker()?;
        let ours = if attacker.at.controller == ctx.me { attacker } else { ctx.battle_target()? };
        let stat = if ours.position.attack { ours.attack } else { ours.defense };
        let theirs = if ours.at == attacker.at {
            match ctx.battle_target() {
                Some(target) => ctx.battle_stat(target),
                // Straight at them: only for the last of their Life Points.
                None => return Some(if ours.attack < ctx.opp_lp() && ours.attack + 1000 >= ctx.opp_lp() { Response::new(110.0) } else { Response::no() }),
            }
        } else {
            attacker.attack
        };
        Some(if stat <= theirs && stat + 1000 > theirs { Response::new(110.0) } else { Response::no() })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        if !matches!(source, Some(GEM_FUSION | POLYMERIZATION)) {
            return None;
        }
        if t.decision.hint == Hint::Banish {
            // The Normal Monsters come back from the Graveyard, the others do not.
            return Some(match code {
                ALEXANDRITE => 3000.0,
                EMERALD => 2500.0,
                SAPPHIRE => 1500.0,
                TOURMALINE => 1000.0,
                GARNET => 0.0,
                _ => 2000.0,
            });
        }
        let plan = best_plan(t, 0.0)?;
        if member.at.location == Location::Extra {
            return Some(if plan.code == code { 20_000.0 } else { ctx.data(code).attack as f64 });
        }
        (t.decision.hint == Hint::FusionMaterial && plan.materials.contains(&member.at)).then_some(20_000.0)
    }
}
