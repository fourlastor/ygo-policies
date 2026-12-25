//! Equips: monsters that win with Equip Spells.
//!
//! A blade is worth what it changes in this turn's battle, so every choice (which body to Summon, which blade to
//! fetch, who wears it) asks the same question: what do our attacks take with it, and what without? On top of that:
//! Gearfried the Iron Knight is traded for the Swordmaster, on whom every Equip Card destroys a monster; the Iron Knight
//! himself breaks Blast with Chain and Smoke Grenade, which is what those two want; Gilford the Legend, paid with The
//! Trojan Horse, puts all spent blades back on the Warriors who strike most often; a Level 3 Tuner next to Trident Warrior
//! or Marauding Captain is a Synchro Monster at once; Sword of Deep-Seated pays the discards; and the cursed ones go on
//! their monsters, where Evocator Chevalier spends them.
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types, CardData};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member};

const ARMED_SAMURAI_BEN_KEI: u32 = 84430950;
const ARMOR_BREAKER: u32 = 87798440;
const AXE_OF_DESPAIR: u32 = 40619825;
const AXE_OF_FOOLS: u32 = 19578592;
const BLACK_PENDANT: u32 = 65169794;
const BLACK_ROSE_DRAGON: u32 = 73580471;
const BLAST_WITH_CHAIN: u32 = 98239899;
const COMMAND_KNIGHT: u32 = 10375182;
const DARKWORLD_SHACKLES: u32 = 83584898;
const DIVINE_SWORD_PHOENIX_BLADE: u32 = 31423101;
const EKIBYO_DRAKMORD: u32 = 69954399;
const EVOCATOR_CHEVALIER: u32 = 96872283;
const EXILED_FORCE: u32 = 74131780;
const FAIRY_OF_THE_SPRING: u32 = 20188127;
const FLINT: u32 = 75560629;
const FREED_THE_MATCHLESS_GENERAL: u32 = 49681811;
const FUSION_SWORD_MURASAME_BLADE: u32 = 37684215;
const GEARFRIED_THE_IRON_KNIGHT: u32 = 423705;
const GEARFRIED_THE_SWORDMASTER: u32 = 57046845;
const GILFORD_THE_LEGEND: u32 = 69933858;
const HAYABUSA_KNIGHT: u32 = 21015833;
const HIDDEN_ARMORY: u32 = 52105192;
const HORN_OF_THE_UNICORN: u32 = 64047146;
const IRON_BLACKSMITH_KOTETSU: u32 = 73431236;
const KUNAI_WITH_CHAIN: u32 = 37390589;
const LIGHTNING_BLADE: u32 = 55226821;
const LIGHT_LASER: u32 = 11471117;
const MARAUDING_CAPTAIN: u32 = 2460565;
const MATAZA_THE_ZAPPER: u32 = 22609617;
const NATURIA_BEAST: u32 = 33198837;
const NITRO_UNIT: u32 = 23842445;
const POWER_BREAKER: u32 = 6903857;
const POWER_TOOL_DRAGON: u32 = 2403771;
const REALLY_ETERNAL_REST: u32 = 28121403;
const RELEASE_RESTRAINT: u32 = 75417459;
const SEVEN_SWORDS_WARRIOR: u32 = 43366227;
const SHINE_PALACE: u32 = 82878489;
const SMOKE_GRENADE_OF_THE_THIEF: u32 = 63789924;
const SNIPE_HUNTER: u32 = 84290642;
const SUNLIGHT_UNICORN: u32 = 10321588;
const SUPERVISE: u32 = 95750695;
const SWORD_OF_DEEP_SEATED: u32 = 98495314;
const THE_TROJAN_HORSE: u32 = 38479725;
const THE_WARRIOR_RETURNING_ALIVE: u32 = 95281259;
const TRIDENT_WARRIOR: u32 = 20474741;
const TUNE_WARRIOR: u32 = 74093656;
const TWIN_SWORDS_OF_FLASHING_LIGHT_TRYCE: u32 = 21900719;
const UNITED_WE_STAND: u32 = 56747793;
const WICKED_BREAKING_FLAMBERGE_BAOU: u32 = 68427465;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

/// The ATK this Equip Spell gives a monster of ours with these data; `None`: it does not fit, or is no blade.
fn blade(ctx: &Ctx, code: u32, data: &CardData) -> Option<i32> {
    let warrior = data.race & races::WARRIOR != 0;
    let light = data.attribute & attributes::LIGHT != 0;
    Some(match code {
        AXE_OF_DESPAIR | AXE_OF_FOOLS => 1000,
        UNITED_WE_STAND => 800 * (faces(ctx).max(1)),
        FUSION_SWORD_MURASAME_BLADE if warrior => 800,
        HORN_OF_THE_UNICORN => 700,
        SHINE_PALACE if light => 700,
        SWORD_OF_DEEP_SEATED | BLACK_PENDANT | WICKED_BREAKING_FLAMBERGE_BAOU => 500,
        DIVINE_SWORD_PHOENIX_BLADE if warrior => 300,
        LIGHT_LASER if warrior && light => 0,
        TWIN_SWORDS_OF_FLASHING_LIGHT_TRYCE => -500,
        _ => return None,
    })
}

/// A curse: an Equip Spell that goes on a monster of theirs.
fn curse(code: u32) -> bool {
    matches!(code, DARKWORLD_SHACKLES | NITRO_UNIT | EKIBYO_DRAKMORD | FLINT)
}

fn faces(ctx: &Ctx) -> i32 {
    ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).count() as i32
}

fn worn(ctx: &Ctx) -> usize {
    ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.view_data(c).is(types::EQUIP)).count()
}

/// How often a monster attacks in a turn; Ben Kei once more for every blade.
fn swings(ctx: &Ctx, code: u32, more: usize) -> usize {
    match code {
        MATAZA_THE_ZAPPER | HAYABUSA_KNIGHT => 2,
        ARMED_SAMURAI_BEN_KEI => 1 + worn(ctx) + more,
        _ => 1,
    }
}

/// The attacks we have this turn, each with its ATK; `with`: this monster of ours has so much more, and so many more
/// attacks.
fn blows(ctx: &Ctx, with: Option<(CardRef, i32, usize)>) -> Vec<i32> {
    let mut all = Vec::new();
    for c in ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)) {
        let (attack, more) = with.filter(|w| w.0 == c.at).map_or((0, 0), |w| (w.1, w.2));
        let code = c.code.map_or(0, |k| ctx.canonical(k));
        let extra = if code == ARMED_SAMURAI_BEN_KEI && with.is_some_and(|w| w.0 == c.at) { more.max(1) } else { more };
        all.extend(std::iter::repeat_n(c.attack + attack, swings(ctx, code, 0) + extra));
    }
    all
}

/// What these attacks take: the monsters they destroy, and the damage at half its worth. A win is worth everything.
fn taken(ctx: &Ctx, blows: &[i32]) -> f64 {
    let mut blows = blows.to_vec();
    blows.sort_unstable();
    let mut theirs: Vec<(i32, bool, f64)> =
        ctx.monsters(ctx.opp).iter().map(|c| (ctx.battle_stat(c), c.position.face_up && c.position.attack, ctx.threat(c) as f64)).collect();
    theirs.sort_by(|a, b| b.0.cmp(&a.0));
    let (mut worth, mut damage, mut stands) = (0.0, 0, false);
    for (stat, exposed, threat) in theirs {
        match blows.iter().position(|b| *b > stat) {
            Some(i) => {
                let blow = blows.remove(i);
                worth += threat;
                damage += if exposed { blow - stat } else { 0 };
            }
            None => stands = true,
        }
    }
    if !stands {
        damage += blows.iter().map(|b| (*b).max(0)).sum::<i32>();
    }
    if damage >= ctx.opp_lp() && ctx.attack_locks().is_empty() { 100_000.0 } else { worth + damage as f64 * 0.5 }
}

fn face_up<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, code))
}

/// We may still attack this turn.
fn before_battle(t: &Turn) -> bool {
    t.ctx.main1() && t.has(ChoiceKind::EnterBattle) && t.ctx.attack_locks().is_empty()
}

/// The strongest monster of theirs that an effect of ours can take.
fn prey<'a>(ctx: &Ctx<'a>, by: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, by, true, true)).max_by_key(|c| ctx.threat(c))
}

/// Who wears this blade best, and what our attacks take more for it.
fn wearer(t: &Turn, code: u32) -> Option<(f64, CardRef)> {
    let ctx = t.ctx;
    if let Some(master) = face_up(&ctx, GEARFRIED_THE_SWORDMASTER) {
        // Every Equip Card put on him destroys a monster.
        if let Some(target) = prey(&ctx, GEARFRIED_THE_SWORDMASTER) {
            return Some((3000.0 + ctx.threat(target) as f64, master.at));
        }
    }
    if code == SMOKE_GRENADE_OF_THE_THIEF {
        // On the Iron Knight it breaks, and takes the best card of their hand.
        return face_up(&ctx, GEARFRIED_THE_IRON_KNIGHT).filter(|_| ctx.hand_size(ctx.opp) > 0).map(|c| (2000.0, c.at));
    }
    let now = blows(&ctx, None);
    let fights = before_battle(t);
    let base = taken(&ctx, &now);
    let seven = |c: &CardView| ctx.is(c, SEVEN_SWORDS_WARRIOR);
    ctx.monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up && !ctx.is(c, GEARFRIED_THE_IRON_KNIGHT) && !ctx.is(c, FREED_THE_MATCHLESS_GENERAL))
        .filter_map(|c| {
            let more = blade(&ctx, code, ctx.view_data(c))?;
            let twice = (code == TWIN_SWORDS_OF_FLASHING_LIGHT_TRYCE) as usize;
            let mut gain = if fights && ctx.can_attack(c) { taken(&ctx, &blows(&ctx, Some((c.at, more, twice)))) - base } else { 0.0 };
            if code == LIGHT_LASER && fights {
                // Whatever it battles is banished: what no attack of ours beats.
                gain += ctx.monsters(ctx.opp).iter().filter(|b| b.position.face_up && b.attack >= c.attack).map(|b| ctx.threat(b) as f64).fold(0.0, f64::max);
            }
            // It stands up to what would run it over next turn.
            let best = ctx.opp_best_attack();
            if c.position.attack && c.attack <= best && best < c.attack + more {
                gain += 500.0;
            }
            // 800 damage at once, and a monster for the blade when it is thrown.
            if seven(c) {
                gain += 900.0 + prey(&ctx, SEVEN_SWORDS_WARRIOR).map_or(0.0, |p| ctx.threat(p) as f64);
            }
            Some((gain, c.at))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
}

/// The monster of theirs this curse does the most to, and how much.
fn victim(t: &Turn, code: u32) -> Option<(f64, CardRef)> {
    let ctx = t.ctx;
    let held = ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && c.code.is_some_and(|k| curse(ctx.canonical(k)) && k != NITRO_UNIT)).count();
    let theirs: Vec<_> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, code, true, false)).collect();
    let ours = blows(&ctx, None);
    if code == NITRO_UNIT {
        // Its fall in battle burns them for its printed ATK.
        if !before_battle(t) {
            return None;
        }
        return theirs
            .into_iter()
            .filter(|c| ours.iter().any(|b| *b > ctx.battle_stat(c)) && !ctx.battle_proof(c))
            .map(|c| (ctx.view_data(c).attack as f64, c.at))
            .filter(|(burn, _)| *burn >= 1400.0 || *burn >= ctx.opp_lp() as f64)
            .max_by(|a, b| a.0.total_cmp(&b.0));
    }
    if held >= theirs.len() {
        return None;
    }
    theirs
        .into_iter()
        // One that is already held down shows it: its ATK is 100.
        .filter(|c| !(c.attack == 100 && ctx.view_data(c).attack > 100))
        .filter(|c| !ours.iter().any(|b| before_battle(t) && *b > ctx.battle_stat(c)))
        .map(|c| (ctx.threat(c) as f64 + if code == FLINT { -300.0 } else { 0.0 }, c.at))
        .filter(|(worth, _)| *worth >= 1500.0)
        .max_by(|a, b| a.0.total_cmp(&b.0))
}

/// An Equip Spell of ours that is not on the field yet.
fn unplayed(t: &Turn, choice: &Choice) -> Option<u32> {
    let code = t.ctx.canonical(choice.code()?);
    let at = choice.at()?;
    let played = at.location == Location::SpellTrapZone && t.view(choice).is_some_and(|c| c.position.face_up);
    let ours = matches!(at.location, Location::Hand | Location::SpellTrapZone) && !played;
    (choice.kind == ChoiceKind::Activate && ours && t.ctx.data(code).is(types::EQUIP)).then_some(code)
}

/// The card costs something besides itself.
fn price(ctx: &Ctx, code: u32) -> f64 {
    match code {
        WICKED_BREAKING_FLAMBERGE_BAOU | TWIN_SWORDS_OF_FLASHING_LIGHT_TRYCE => {
            // A blade in the Graveyard waits for Gilford, the Sword comes back by itself.
            if ctx.hand().iter().any(|c| throwaway(ctx, ctx.canonical(c.code.unwrap_or(0))) >= 3000.0) { 200.0 } else { 700.0 }
        }
        _ => 0.0,
    }
}

/// How gladly a card of the hand is discarded.
fn throwaway(ctx: &Ctx, code: u32) -> f64 {
    let copies = ctx.hand().iter().filter(|c| ctx.is(c, code)).count();
    match code {
        SWORD_OF_DEEP_SEATED => 5000.0,
        GEARFRIED_THE_SWORDMASTER => 3500.0,
        GILFORD_THE_LEGEND if copies > 1 => 3200.0,
        AXE_OF_DESPAIR | FUSION_SWORD_MURASAME_BLADE | LIGHTNING_BLADE | UNITED_WE_STAND | WICKED_BREAKING_FLAMBERGE_BAOU
        | TWIN_SWORDS_OF_FLASHING_LIGHT_TRYCE
            if ctx.in_hand(GILFORD_THE_LEGEND) => 3100.0,
        DIVINE_SWORD_PHOENIX_BLADE => 3000.0,
        TWIN_SWORDS_OF_FLASHING_LIGHT_TRYCE | WICKED_BREAKING_FLAMBERGE_BAOU => 1500.0,
        GILFORD_THE_LEGEND => 1000.0,
        _ if copies > 1 => 0.0,
        _ => -(ctx.data(code).attack.max(700) as f64),
    }
}

/// The best this body would do Normal Summoned now, with the blades of the hand: what our attacks take more.
fn arrival(t: &Turn, code: u32) -> f64 {
    let ctx = t.ctx;
    let data = ctx.data(code);
    let fits: Vec<i32> = ctx.hand().iter().filter_map(|c| blade(&ctx, ctx.canonical(c.code?), data)).filter(|b| *b > 0).collect();
    let best = if code == GEARFRIED_THE_IRON_KNIGHT { 0 } else { fits.iter().copied().max().unwrap_or(0) };
    let mut all = blows(&ctx, None);
    let base = taken(&ctx, &all);
    match code {
        ARMED_SAMURAI_BEN_KEI => all.extend(std::iter::repeat_n(data.attack + fits.iter().sum::<i32>(), 1 + fits.len())),
        COMMAND_KNIGHT => {
            for b in &mut all {
                *b += 400;
            }
            all.push(data.attack + 400 + best);
        }
        _ => all.extend(std::iter::repeat_n(data.attack + best, swings(&ctx, code, 0))),
    }
    if code == MARAUDING_CAPTAIN {
        let partner = ctx.hand().iter().filter_map(|c| c.code).filter(|k| *k != code && ctx.data(*k).is_monster() && ctx.data(*k).level <= 4).map(|k| ctx.data(k).attack).max();
        all.extend(partner);
    }
    taken(&ctx, &all) - base
}

/// Their monster that nothing of ours beats this turn, blades of the hand counted.
fn unbeaten(t: &Turn) -> i32 {
    let ctx = t.ctx;
    let best = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).map(|c| c.attack + ctx.hand().iter().filter_map(|b| blade(&ctx, b.code?, ctx.view_data(c))).max().unwrap_or(0)).max().unwrap_or(0);
    ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).map(|c| ctx.battle_stat(c)).filter(|s| *s >= best).max().unwrap_or(0)
}

/// Is this Level reached by a Tuner in the hand and this body, or the other way round?
fn tuner_in_hand(ctx: &Ctx, level: u32) -> bool {
    ctx.hand().iter().any(|c| ctx.view_data(c).is_tuner() && ctx.view_data(c).level == level)
}

/// Which Warrior a search should bring.
fn warrior_need(t: &Turn, code: u32) -> f64 {
    let ctx = t.ctx;
    let held = ctx.hand().iter().filter(|c| ctx.is(c, code)).count() as f64;
    let other = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4 && !ctx.is(c, code)).count();
    let summons = !ctx.obs.summon_used;
    let mut need = match code {
        GEARFRIED_THE_IRON_KNIGHT if ctx.in_hand(RELEASE_RESTRAINT) && face_up(&ctx, code).is_none() => 6000.0,
        EXILED_FORCE if unbeaten(t) >= 1900 => 3600.0 + unbeaten(t) as f64 / 10.0,
        MARAUDING_CAPTAIN if other > 0 && summons => 2600.0 + if tuner_in_hand(&ctx, 3) { 2000.0 } else { 0.0 },
        TUNE_WARRIOR if ctx.in_hand(TRIDENT_WARRIOR) || ctx.in_hand(MARAUDING_CAPTAIN) => 5000.0,
        TUNE_WARRIOR if ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.level >= 2) => 4500.0,
        TUNE_WARRIOR => 1700.0,
        TRIDENT_WARRIOR if tuner_in_hand(&ctx, 3) => 5200.0,
        POWER_BREAKER => 1900.0,
        COMMAND_KNIGHT if faces(&ctx) > 0 => 1800.0,
        _ => ctx.data(code).attack as f64 * 0.9,
    };
    if summons && t.ctx.my_turn() {
        need += arrival(t, code).min(6000.0) * 0.6;
    }
    need - 1500.0 * held
}

/// Which Equip Spell a search should bring.
fn blade_need(t: &Turn, code: u32) -> f64 {
    let ctx = t.ctx;
    let held = ctx.hand().iter().filter(|c| ctx.is(c, code)).count() as f64;
    let mut need = match code {
        AXE_OF_DESPAIR => 1500.0,
        UNITED_WE_STAND => 1300.0 + 300.0 * faces(&ctx) as f64,
        FUSION_SWORD_MURASAME_BLADE => 1400.0,
        HORN_OF_THE_UNICORN | SHINE_PALACE => 1200.0,
        AXE_OF_FOOLS => 1100.0,
        DARKWORLD_SHACKLES => 1450.0,
        SUPERVISE if ctx.face_up_on_field(ctx.me, EVOCATOR_CHEVALIER) || ctx.in_hand(EVOCATOR_CHEVALIER) => 1600.0,
        SWORD_OF_DEEP_SEATED if ctx.face_up_on_field(ctx.me, SNIPE_HUNTER) || ctx.in_hand(SNIPE_HUNTER) || ctx.face_up_on_field(ctx.me, SUNLIGHT_UNICORN) => 1700.0,
        SMOKE_GRENADE_OF_THE_THIEF if face_up(&ctx, GEARFRIED_THE_IRON_KNIGHT).is_some() && ctx.hand_size(ctx.opp) > 0 => 2600.0,
        DIVINE_SWORD_PHOENIX_BLADE if face_up(&ctx, SEVEN_SWORDS_WARRIOR).is_some() || face_up(&ctx, GEARFRIED_THE_SWORDMASTER).is_some() => 1600.0,
        _ => 700.0,
    };
    let use_now = if curse(code) { victim(t, code) } else { wearer(t, code) };
    if ctx.my_turn() {
        need += use_now.map_or(0.0, |u| (u.0 - price(&ctx, code)).clamp(0.0, 6000.0));
    }
    need - 700.0 * held
}

/// The least a blade must bring to be played: the last one of the hand waits for a battle it decides, more of them would
/// only wait for each other.
const LAST: f64 = 600.0;
const SPARE: f64 = 240.0;

fn enough(ctx: &Ctx) -> f64 {
    let blades = ctx.hand().iter().filter(|c| c.code.is_some_and(|k| blade(ctx, ctx.canonical(k), ctx.data(GEARFRIED_THE_SWORDMASTER)).is_some_and(|b| b > 0))).count();
    if blades >= 2 { SPARE } else { LAST }
}

/// Switches of the shared rules.
const PATIENT: bool = true;
const HOLDS_BACK: bool = false;
const SAVES_REBORN: bool = true;

impl Pilot {
    /// The Equip Spell that does most now.
    fn equip(&self, t: &mut Turn, least: f64) -> Option<usize> {
        let ctx = t.ctx;
        let (_, i, at) = t
            .choices()
            .filter(|(i, _)| t.fresh(*i))
            .filter_map(|(i, c)| unplayed(t, c).filter(|code| !ctx.wasted(*code)).map(|code| (i, code)))
            .filter_map(|(i, code)| {
                let (gain, at) = if curse(code) { victim(t, code)? } else { wearer(t, code)? };
                // The dearest blade last where any would do.
                let keep = blade(&ctx, code, ctx.data(GEARFRIED_THE_SWORDMASTER)).unwrap_or(0) as f64 / 100.0;
                Some((gain - price(&ctx, code) - keep, i, at))
            })
            .filter(|(gain, _, _)| *gain >= least)
            .max_by(|a, b| a.0.total_cmp(&b.0))?;
        t.pick_targeting(i, vec![at])
    }

    /// The blades of the hand that together end the duel on Ben Kei, or on one that strikes twice.
    fn all_in(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !before_battle(t) || taken(&ctx, &blows(&ctx, None)) >= 100_000.0 {
            return None;
        }
        for body in ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.can_attack(c) && !ctx.is(c, GEARFRIED_THE_IRON_KNIGHT)) {
            let data = ctx.view_data(body);
            let mut fits: Vec<(i32, usize)> = t
                .choices()
                .filter(|(i, _)| t.fresh(*i))
                .filter_map(|(i, c)| unplayed(t, c).and_then(|code| blade(&ctx, code, data).filter(|b| *b > 0).map(|b| (b, i))))
                .collect();
            fits.sort_unstable_by(|a, b| b.cmp(a));
            let ben = ctx.is(body, ARMED_SAMURAI_BEN_KEI);
            let more: i32 = fits.iter().map(|f| f.0).sum();
            if fits.is_empty() || taken(&ctx, &blows(&ctx, Some((body.at, more, if ben { fits.len() } else { 0 })))) < 100_000.0 {
                continue;
            }
            return t.pick_targeting(fits[0].1, vec![body.at]);
        }
        None
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let (Some(code), Some(at), ChoiceKind::Activate) = (choice.code(), choice.at(), choice.kind) else { return false };
        let code = ctx.canonical(code);
        match code {
            // It forbids this turn's Summon: only beside a monster that can use the blade at once, or with none to Summon.
            HIDDEN_ARMORY => {
                let body = ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0);
                let ready = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.can_attack(c) && !ctx.is(c, GEARFRIED_THE_IRON_KNIGHT));
                !ctx.obs.summon_used && body && !(ready && before_battle(t) && !ctx.monsters(ctx.opp).is_empty() && unbeaten(t) > 0)
            }
            DIVINE_SWORD_PHOENIX_BLADE if at.location == Location::Graveyard => {
                wearer(t, code).is_none_or(|(gain, _)| gain < 1000.0)
            }
            AXE_OF_DESPAIR if at.location == Location::Graveyard => true,
            SUPERVISE => false,
            _ => match unplayed(t, choice) {
                Some(code) if curse(code) => victim(t, code).is_none(),
                Some(code) => {
                    // More blades than this turn needs wait for the next one: they all fall together.
                    let gain = wearer(t, code).map_or(0.0, |(gain, _)| gain - price(&ctx, code));
                    gain < enough(&ctx) && self.clone().all_in_needs(t, code).is_none()
                }
                None => false,
            },
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            GEARFRIED_THE_IRON_KNIGHT => 2300,
            GEARFRIED_THE_SWORDMASTER => 3200,
            RELEASE_RESTRAINT => 1900,
            MATAZA_THE_ZAPPER | HAYABUSA_KNIGHT => 1700,
            ARMED_SAMURAI_BEN_KEI => 1900,
            GILFORD_THE_LEGEND => 2700,
            IRON_BLACKSMITH_KOTETSU => 900,
            SEVEN_SWORDS_WARRIOR => {
                if ctx.hand().iter().any(|c| c.code.is_some_and(|k| blade(ctx, ctx.canonical(k), ctx.data(SEVEN_SWORDS_WARRIOR)).is_some())) { 3300 } else { 2700 }
            }
            POWER_TOOL_DRAGON => 3000,
            NATURIA_BEAST => 2500,
            EVOCATOR_CHEVALIER => 2100,
            SUNLIGHT_UNICORN => 2100,
            SNIPE_HUNTER => 2000,
            SWORD_OF_DEEP_SEATED => 300,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Kotetsu turns up for a blade as soon as he can.
        if let Some(i) = t.find_where(|c| {
            c.kind == ChoiceKind::ChangePosition && t.view(c).is_some_and(|v| !v.position.face_up && ctx.is(v, IRON_BLACKSMITH_KOTETSU))
        }) {
            return t.pick(i);
        }
        if let Some(i) = self.all_in(t) {
            return Some(i);
        }
        // The Iron Knight makes way for the Swordmaster.
        if let Some(i) = t.activate(RELEASE_RESTRAINT) {
            let armed = ctx.hand().iter().chain(ctx.spell_traps(ctx.me).iter().filter(|c| !c.position.face_up)).any(|c| {
                ctx.view_data(c).is(types::EQUIP) || ctx.is(c, BLAST_WITH_CHAIN) || ctx.is(c, KUNAI_WITH_CHAIN)
            }) || ctx.face_up_on_field(ctx.me, ARMOR_BREAKER) || ctx.in_hand(ARMOR_BREAKER);
            let bigger = ctx.opp_best_attack() >= 1800;
            if armed || bigger || before_battle(t) && ctx.monsters(ctx.opp).is_empty() {
                return t.pick(i);
            }
        }
        if let Some(master) = face_up(&ctx, GEARFRIED_THE_SWORDMASTER) {
            if prey(&ctx, GEARFRIED_THE_SWORDMASTER).is_some() {
                // Armor Breaker goes on him, and comes off by itself next turn.
                if let Some(i) = t.activate_from(ARMOR_BREAKER, Location::MonsterZone) {
                    return t.pick_targeting(i, vec![master.at]);
                }
                if let Some(i) = self.equip(t, 3000.0) {
                    return Some(i);
                }
            }
            if let Some(i) = t.activate_from(ARMOR_BREAKER, Location::SpellTrapZone) {
                return t.pick(i);
            }
        }
        if let Some(knight) = face_up(&ctx, GEARFRIED_THE_IRON_KNIGHT) {
            if ctx.hand_size(ctx.opp) > 0 {
                if let Some(i) = t.activate(SMOKE_GRENADE_OF_THE_THIEF) {
                    return t.pick_targeting(i, vec![knight.at]);
                }
            }
        }
        // The blade goes to the Graveyard and a monster with it.
        if prey(&ctx, SEVEN_SWORDS_WARRIOR).is_some() && face_up(&ctx, SEVEN_SWORDS_WARRIOR).is_some() {
            if let Some(i) = t.activate_from(SEVEN_SWORDS_WARRIOR, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = self.chevalier(t) {
            return Some(i);
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        self.equip(t, enough(&t.ctx))
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let data = ctx.data(code);
        let normal = choice.kind == ChoiceKind::NormalSummon;
        let threat = ctx.opp_best_attack();
        let on_field = choice.at().is_some_and(|at| at.location == Location::MonsterZone);
        if on_field {
            // A Gemini Monster Summoned once more: the Chevalier with something to throw.
            return Some((normal && code == EVOCATOR_CHEVALIER && worn(&ctx) > 0 && !ctx.monsters(ctx.opp).is_empty()).then_some(3500.0));
        }
        match code {
            GILFORD_THE_LEGEND => {
                let spent = ctx.graveyard(ctx.me).iter().filter(|c| c.code.is_some_and(|k| blade(&ctx, ctx.canonical(k), data).is_some())).count();
                let horse = face_up(&ctx, THE_TROJAN_HORSE).is_some();
                let pays = horse && (spent > 0 || threat >= 1600) || spent >= 3;
                return Some((normal && pays).then_some(7000.0 + spent as f64));
            }
            FREED_THE_MATCHLESS_GENERAL => return None,
            IRON_BLACKSMITH_KOTETSU => {
                let armed = ctx.hand().iter().any(|c| ctx.view_data(c).is(types::EQUIP));
                return Some((!normal).then_some(if armed { 900.0 } else { 2300.0 }));
            }
            _ => {}
        }
        if data.tributes() > 0 {
            return None;
        }
        let small = matches!(code, MATAZA_THE_ZAPPER | HAYABUSA_KNIGHT | ARMED_SAMURAI_BEN_KEI);
        let fits = ctx.hand().iter().filter_map(|c| blade(&ctx, ctx.canonical(c.code?), data)).filter(|b| *b > 0).max().unwrap_or(0);
        let armed = if code == GEARFRIED_THE_IRON_KNIGHT { 0 } else { fits };
        if normal {
            let mut score = 1000.0 + data.attack as f64;
            if before_battle(t) || ctx.obs.turn > 1 && ctx.main1() {
                score += arrival(t, code).min(8000.0);
            }
            match code {
                GEARFRIED_THE_IRON_KNIGHT if ctx.in_hand(RELEASE_RESTRAINT) => score += 4000.0,
                TRIDENT_WARRIOR if tuner_in_hand(&ctx, 3) => score += 6000.0,
                MARAUDING_CAPTAIN if tuner_in_hand(&ctx, 3) || tuner_in_hand(&ctx, 2) => score += 5000.0,
                // A Tuner beside a body that stands is a Synchro Monster.
                _ if data.is_tuner() && ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && !ctx.view_data(c).is_tuner() && (5..=8).contains(&(c.level + data.level))) => score += 5000.0,
                _ if data.is_tuner() => score -= 800.0,
                EXILED_FORCE if unbeaten(t) >= 1900 => score += unbeaten(t) as f64 + 1500.0,
                EXILED_FORCE => score -= 900.0,
                ARMOR_BREAKER if face_up(&ctx, GEARFRIED_THE_SWORDMASTER).is_some() => score += 4000.0,
                ARMOR_BREAKER => return Some(None),
                _ => {}
            }
            let stands = data.attack + armed > threat || ctx.monsters(ctx.opp).is_empty();
            // Small Warriors come with a blade, or to end the duel.
            if small && (fits == 0 || ctx.obs.turn == 1) && arrival(t, code) < 50_000.0 {
                let others = ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0 && !ctx.is(c, code));
                if others || !stands || ctx.obs.turn == 1 {
                    return Some(None);
                }
            }
            if !stands && score < 4000.0 + data.attack as f64 {
                return Some(if data.attack >= 1700 && data.defense < 1500 { Some(900.0 + data.attack as f64 / 10.0) } else { None });
            }
            return Some(Some(score));
        }
        // Set: walls, and what has to hold the field for a turn.
        if matches!(code, SUNLIGHT_UNICORN | SNIPE_HUNTER | TRIDENT_WARRIOR) {
            return None;
        }
        Some((!small || ctx.monsters(ctx.me).is_empty()).then_some(data.defense as f64 - 500.0))
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        if choice.at()?.location != Location::Extra {
            return None;
        }
        Some(match code {
            BLACK_ROSE_DRAGON => ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 1800,
            _ => return None,
        })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        match code {
            BLAST_WITH_CHAIN if at.location == Location::SpellTrapZone && !t.own_top() => {
                if let Some(master) = face_up(&ctx, GEARFRIED_THE_SWORDMASTER) {
                    let worth = prey(&ctx, GEARFRIED_THE_SWORDMASTER).map_or(0, |c| ctx.threat(c));
                    if worth >= 1400 {
                        return Some(Response::targeting(90.0, vec![master.at]));
                    }
                }
                // On the Iron Knight it breaks at once, and destroys any card.
                let knight = face_up(&ctx, GEARFRIED_THE_IRON_KNIGHT)?;
                let best = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, code, true, true)).max_by_key(|c| ctx.threat(c))?;
                let dangerous = ctx.threat(best) >= 1800;
                let timely = ctx.incoming_attack().is_some() || ctx.my_turn() || ctx.phase() == Some(ygo_policies::model::Phase::End);
                (dangerous && timely).then(|| Response::targeting(85.0, vec![knight.at]))
            }
            KUNAI_WITH_CHAIN if at.location == Location::SpellTrapZone && !t.own_top() => {
                let master = face_up(&ctx, GEARFRIED_THE_SWORDMASTER)?;
                let target = prey(&ctx, GEARFRIED_THE_SWORDMASTER)?;
                (ctx.threat(target) >= 1400).then(|| Response::targeting(90.0, vec![master.at]))
            }
            SEVEN_SWORDS_WARRIOR | GILFORD_THE_LEGEND | TRIDENT_WARRIOR | MARAUDING_CAPTAIN | IRON_BLACKSMITH_KOTETSU => Some(Response::new(120.0)),
            SUPERVISE if at.location == Location::Graveyard => Some(Response::new(120.0)),
            // Back on top of the Deck it costs a monster, and our next draw.
            AXE_OF_DESPAIR => Some(Response::no()),
            // Only when more of theirs than of ours wear something.
            REALLY_ETERNAL_REST => {
                let on = |c: &&CardView| c.position.face_up && ctx.view_data(c).is(types::EQUIP);
                let cursed = ctx.spell_traps(ctx.me).into_iter().filter(on).filter(|c| c.code.is_some_and(|k| curse(ctx.canonical(k)))).count();
                let blessed = ctx.spell_traps(ctx.me).into_iter().filter(on).count() - cursed + ctx.spell_traps(ctx.opp).into_iter().filter(on).count();
                Some(if cursed > 0 && blessed == 0 && !t.own_top() { Response::new(60.0) } else { Response::no() })
            }
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        // Kunai with Chain on the Swordmaster: both effects where they are offered, else the equipping one.
        if t.memory.last_activated.map(|c| t.ctx.canonical(c)) != Some(KUNAI_WITH_CHAIN) || face_up(&t.ctx, GEARFRIED_THE_SWORDMASTER).is_none() {
            return None;
        }
        let of = |n: u64| t.choices().find(|(_, c)| c.description & 0xfffff == n).map(|(i, _)| i);
        of(3).or_else(|| of(2))
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(member.code?);
        let mine = member.at.controller == ctx.me;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let hint = t.decision.hint;
        if !mine {
            return None;
        }
        if source == Some(GILFORD_THE_LEGEND) {
            return Some(if member.at.location == Location::Graveyard {
                blade(&ctx, code, ctx.data(GILFORD_THE_LEGEND)).unwrap_or(-600) as f64 + 1000.0
            } else {
                match code {
                    ARMED_SAMURAI_BEN_KEI => 9000.0,
                    MATAZA_THE_ZAPPER => 8000.0,
                    HAYABUSA_KNIGHT => 7000.0,
                    GEARFRIED_THE_IRON_KNIGHT => -5000.0,
                    _ => ctx.data(code).attack as f64,
                }
            });
        }
        if source == Some(SEVEN_SWORDS_WARRIOR) || source == Some(EVOCATOR_CHEVALIER) {
            if hint.is_cost() || member.at.location == Location::SpellTrapZone {
                // What has done its work goes first, Supervise last.
                return Some(match code {
                    DIVINE_SWORD_PHOENIX_BLADE => 900.0,
                    DARKWORLD_SHACKLES | FLINT => 800.0,
                    NITRO_UNIT => 700.0,
                    SWORD_OF_DEEP_SEATED | HORN_OF_THE_UNICORN => 600.0,
                    SUPERVISE => 100.0,
                    AXE_OF_DESPAIR | UNITED_WE_STAND => 200.0,
                    _ => 400.0,
                });
            }
        }
        match hint {
            Hint::AddToHand if ctx.data(code).is(types::EQUIP) => Some(blade_need(t, code)),
            Hint::AddToHand if ctx.data(code).race & races::WARRIOR != 0 => Some(warrior_need(t, code)),
            Hint::Target if source == Some(THE_WARRIOR_RETURNING_ALIVE) => Some(warrior_need(t, code)),
            Hint::Target if source == Some(FAIRY_OF_THE_SPRING) => Some(blade_need(t, code)),
            Hint::Discard | Hint::ToGraveyard if member.at.location == Location::Hand => Some(throwaway(&ctx, code)),
            Hint::Tribute | Hint::Release => Some(match code {
                THE_TROJAN_HORSE => 9000.0,
                GEARFRIED_THE_IRON_KNIGHT if source == Some(RELEASE_RESTRAINT) => 9000.0,
                IRON_BLACKSMITH_KOTETSU => -300.0,
                _ => return None,
            }),
            Hint::SpecialSummon if member.at.location == Location::Hand && ctx.data(code).is_tuner() => Some(6000.0 + ctx.data(code).attack as f64),
            Hint::SpecialSummon if code == GEARFRIED_THE_SWORDMASTER => Some(if member.at.location == Location::Hand { 9000.0 } else { 5000.0 }),
            Hint::SpecialSummon if ctx.data(code).race & races::WARRIOR != 0 && ctx.my_turn() => Some(arrival(t, code) + ctx.data(code).attack as f64),
            Hint::Banish if member.at.location == Location::Graveyard && source == Some(DIVINE_SWORD_PHOENIX_BLADE) => Some(match code {
                GEARFRIED_THE_IRON_KNIGHT => -3000.0,
                MATAZA_THE_ZAPPER | ARMED_SAMURAI_BEN_KEI => -1500.0,
                GEARFRIED_THE_SWORDMASTER => 1000.0,
                _ => -(ctx.data(code).attack as f64) / 10.0,
            }),
            _ => None,
        }
    }

    fn patient(&self) -> bool {
        PATIENT
    }
    fn holds_back(&self) -> bool {
        HOLDS_BACK
    }
    fn saves_reborn(&self) -> bool {
        SAVES_REBORN
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        // A blade is never Set.
        t.ctx.data(code).is(types::EQUIP).then_some(false)
    }
}

impl Pilot {
    /// Would this blade, with the others of the hand, end the duel this turn?
    fn all_in_needs(&self, t: &Turn, code: u32) -> Option<()> {
        let ctx = t.ctx;
        if !before_battle(t) {
            return None;
        }
        ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.can_attack(c) && !ctx.is(c, GEARFRIED_THE_IRON_KNIGHT)).find_map(|body| {
            let data = ctx.view_data(body);
            blade(&ctx, code, data).filter(|b| *b > 0)?;
            let fits: Vec<i32> = ctx.hand().iter().filter_map(|c| blade(&ctx, ctx.canonical(c.code?), data)).filter(|b| *b > 0).collect();
            let more = if ctx.is(body, ARMED_SAMURAI_BEN_KEI) { fits.len() } else { 0 };
            (taken(&ctx, &blows(&ctx, Some((body.at, fits.iter().sum(), more)))) >= 100_000.0).then_some(())
        })
    }

    /// The Chevalier throws worn Equip Cards at their best cards, those that have done their work first.
    fn chevalier(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let target = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, EVOCATOR_CHEVALIER, true, true)).max_by_key(|c| ctx.threat(c));
        if let (Some(target), Some(i)) = (target, t.activate_from(EVOCATOR_CHEVALIER, Location::MonsterZone)) {
            // The last thing thrown is Supervise, at a card worth it.
            if worn(&ctx) > 1 || ctx.threat(target) >= 1200 {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        let knight = ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, EVOCATOR_CHEVALIER))?;
        let i = t.activate(SUPERVISE)?;
        target.filter(|c| ctx.threat(c) >= 1200)?;
        t.pick_targeting(i, vec![knight.at])
    }
}
