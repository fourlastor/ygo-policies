//! Damage without a battle, and the walls it waits behind.
use ygo_policies::agent::Turn;
use ygo_policies::ctx::Ctx;
use ygo_policies::model::{CardView, ChoiceKind, Location};

pub const BOWGANIAN: u32 = 52090844;
pub const DARK_ROOM_OF_NIGHTMARE: u32 = 85562745;
pub const DES_KOALA: u32 = 69579761;
pub const GRAVITY_BIND: u32 = 85742772;
pub const LEVEL_LIMIT_AREA_B: u32 = 3136426;
pub const NIGHTMARE_WHEEL: u32 = 54704216;
pub const SOLAR_FLARE_DRAGON: u32 = 45985838;
pub const STEALTH_BIRD: u32 = 3510565;
pub const SWORDS_OF_REVEALING_LIGHT: u32 = 72302403;

/// A card of ours with this name lies face-up.
fn stands(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

/// A lock of ours keeps this monster of theirs from attacking.
pub fn held(ctx: &Ctx, card: &CardView) -> bool {
    stands(ctx, SWORDS_OF_REVEALING_LIGHT) || card.level >= 4 && (stands(ctx, GRAVITY_BIND) || stands(ctx, LEVEL_LIMIT_AREA_B))
}

/// The strongest attack their field can make in their next turn, our locks and Nightmare Wheels counted.
pub fn fear(ctx: &Ctx) -> i32 {
    let wheels = ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, NIGHTMARE_WHEEL)).count();
    let mut loose: Vec<i32> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && !held(ctx, c)).map(|c| c.attack).collect();
    loose.sort_unstable_by(|a, b| b.cmp(a));
    loose.get(wheels).copied().unwrap_or(0)
}

/// A lock of ours stands, whoever comes next.
pub fn locked(ctx: &Ctx) -> bool {
    [SWORDS_OF_REVEALING_LIGHT, GRAVITY_BIND, LEVEL_LIMIT_AREA_B].iter().any(|c| stands(ctx, *c)) && fear(ctx) < 1000
}

/// The Set monster of ours with this name, to be Flip Summoned.
pub fn turn_up(t: &Turn, code: u32) -> Option<usize> {
    t.find_where(|c| c.kind == ChoiceKind::ChangePosition && t.view(c).is_some_and(|v| !v.position.face_up && t.ctx.is(v, code)))
}

/// The Room first, then the Bird up and down, then who may stand up now. `calm`: nobody of theirs gets at them.
pub fn play(t: &mut Turn, calm: bool) -> Option<usize> {
    let ctx = t.ctx;
    if let Some(i) = t.activate_from(DARK_ROOM_OF_NIGHTMARE, Location::Hand) {
        return t.pick(i);
    }
    if let Some(i) = turn_up(t, STEALTH_BIRD) {
        return t.pick(i);
    }
    // Down again, unless nobody stands before it and it may peck first.
    let pecks = calm && ctx.monsters(ctx.opp).is_empty() && ctx.main1() && t.has(ChoiceKind::EnterBattle);
    if let Some(i) = t.activate_from(STEALTH_BIRD, Location::MonsterZone).filter(|_| !pecks) {
        return t.pick(i);
    }
    let cards = ctx.hand_size(ctx.opp);
    if cards >= 3 || 400 * cards as i32 >= ctx.opp_lp() {
        if let Some(i) = turn_up(t, DES_KOALA) {
            return t.pick(i);
        }
    }
    for code in [BOWGANIAN, SOLAR_FLARE_DRAGON] {
        if let Some(i) = turn_up(t, code).filter(|_| calm || code == SOLAR_FLARE_DRAGON && stands(&ctx, SOLAR_FLARE_DRAGON)) {
            return t.pick(i);
        }
    }
    None
}

/// The Normal Summon of a burner; `None`: not one of them.
pub fn score(t: &Turn, code: u32, up: bool, calm: bool) -> Option<Option<f64>> {
    let ctx = t.ctx;
    let fear = fear(&ctx);
    Some(match code {
        STEALTH_BIRD => (!up).then_some(if ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, STEALTH_BIRD)) { 3000.0 } else { 3600.0 }),
        BOWGANIAN => if calm { up.then_some(3700.0) } else { (!up).then_some(700.0) },
        // It burns at the end of the very turn it comes.
        SOLAR_FLARE_DRAGON => if calm || fear < 1500 || stands(&ctx, SOLAR_FLARE_DRAGON) { up.then_some(3400.0) } else { (!up).then_some(800.0) },
        DES_KOALA => (!up).then_some(2600.0 + 100.0 * ctx.hand_size(ctx.opp) as f64),
        _ => return None,
    })
}

/// One of the monsters [`score`] knows.
pub fn is_burner(code: u32) -> bool {
    matches!(code, STEALTH_BIRD | BOWGANIAN | SOLAR_FLARE_DRAGON | DES_KOALA)
}
