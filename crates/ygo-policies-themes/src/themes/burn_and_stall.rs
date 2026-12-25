//! The `burn-and-stall` theme: Life Points taken by effects, behind cards
//! that keep their monsters from attacking.
//!
//! One lock is up as soon as a monster of theirs could attack past what is
//! there, the next is kept for the day it breaks. A burn Spell is worth as
//! much next turn, so the hand waits for what makes each worth more, Dark
//! Room of Nightmare and Rapid-Fire Magician, and goes off at once when all
//! of it together wins. What burns both sides comes up beside Des Wombat, or
//! when we have more to lose. Solar Ray and Fairy Archer count the LIGHT
//! monsters, so Venus calls hers first; Stealth Bird rises and hides again
//! every turn; what punishes an attack lies Set for it.
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, DecisionKind, Location, Member, Phase, Position};
use ygo_policies::staples;

const ATTACK_AND_RECEIVE: u32 = 63689843;
const BLAST_SPHERE: u32 = 26302522;
const BOWGANIAN: u32 = 52090844;
const BURNING_LAND: u32 = 24294108;
const CHAIN_BURST: u32 = 48276469;
const COFFIN_SELLER: u32 = 65830223;
const CURSE_OF_DARKNESS: u32 = 84970821;
const CYBER_LARVA: u32 = 35050257;
const CYBER_PHOENIX: u32 = 3370104;
const DARK_ROOM_OF_NIGHTMARE: u32 = 85562745;
const DARK_SNAKE_SYNDROME: u32 = 47233801;
const DEFENSE_DRAW: u32 = 24268052;
const DES_KOALA: u32 = 69579761;
const DES_WOMBAT: u32 = 9637706;
const DIFFERENT_DIMENSION_CAPSULE: u32 = 11961740;
const EBON_MAGICIAN_CURRAN: u32 = 46128076;
const FAIRY_ARCHER: u32 = 48742406;
const FATAL_ABACUS: u32 = 77910045;
const GEM_FLASH_ENERGY: u32 = 57753602;
const GIANT_GERM: u32 = 95178994;
const GRAVITY_BIND: u32 = 85742772;
const HINOTAMA: u32 = 46130346;
const HOSHININGEN: u32 = 67629977;
const LEVEL_LIMIT_AREA_B: u32 = 3136426;
const MAGICAL_BLAST: u32 = 91819979;
const MECHA_DOG_MARRON: u32 = 94667532;
const MESSENGER_OF_PEACE: u32 = 44656491;
const METEOR_OF_DESTRUCTION: u32 = 33767325;
const MINOR_GOBLIN_OFFICIAL: u32 = 1918087;
const MYSTICAL_SHINE_BALL: u32 = 39552864;
const NEWDORIA: u32 = 4335645;
const NIGHTMARES_STEELCAGE: u32 = 58775978;
const NIMBLE_MOMONGA: u32 = 22567609;
const RAPID_FIRE_MAGICIAN: u32 = 6337436;
const REFLECT_BOUNDER: u32 = 2851070;
const RESTRUCTER_REVOLUTION: u32 = 99518961;
const ROYAL_MAGICAL_LIBRARY: u32 = 70791313;
const SKULL_INVITATION: u32 = 98139712;
const SOLAR_RAY: u32 = 44472639;
const STAUNCH_DEFENDER: u32 = 92854392;
const STEALTH_BIRD: u32 = 3510565;
const SUMMONER_MONK: u32 = 423585;
const SUPER_NIMBLE_MEGA_HAMSTER: u32 = 5220687;
const SWORDS_OF_REVEALING_LIGHT: u32 = 72302403;
const THE_AGENT_OF_CREATION_VENUS: u32 = 64734921;
const TOON_CANNON_SOLDIER: u32 = 79875176;
const TOON_TABLE_OF_CONTENTS: u32 = 89997728;
const TREMENDOUS_FIRE: u32 = 46918794;

/// Burn that is spent once.
const VOLLEY: &[u32] = &[METEOR_OF_DESTRUCTION, TREMENDOUS_FIRE, HINOTAMA, RESTRUCTER_REVOLUTION, MAGICAL_BLAST];
/// Continuous cards that burn both players.
const SHARED_FIRE: &[u32] = &[SKULL_INVITATION, CURSE_OF_DARKNESS, FATAL_ABACUS, CHAIN_BURST];

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

fn rooms(ctx: &Ctx) -> i32 {
    ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, DARK_ROOM_OF_NIGHTMARE)).count() as i32
}

fn magicians(ctx: &Ctx) -> i32 {
    ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, RAPID_FIRE_MAGICIAN)).count() as i32
}

/// Our face-up LIGHT monsters.
fn lights(ctx: &Ctx) -> i32 {
    ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && ctx.view_data(c).attribute == attributes::LIGHT).count() as i32
}

/// What a burn Spell of ours takes now, all that follows from it counted.
fn burn(ctx: &Ctx, code: u32) -> i32 {
    let casters = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && ctx.view_data(c).race == races::SPELLCASTER).count() as i32;
    let own = match code {
        METEOR_OF_DESTRUCTION if ctx.opp_lp() > 3000 => 1000,
        TREMENDOUS_FIRE => 1000,
        HINOTAMA => 500,
        RESTRUCTER_REVOLUTION => 200 * ctx.hand_size(ctx.opp) as i32,
        MAGICAL_BLAST => 200 * casters,
        _ => 0,
    };
    if own == 0 { 0 } else { own + 300 * rooms(ctx) + magicians(ctx) * (400 + 300 * rooms(ctx)) }
}

/// All of the hand's burn together.
fn volley(ctx: &Ctx) -> i32 {
    ctx.hand_codes().into_iter().map(|c| burn(ctx, ctx.canonical(c))).sum()
}

/// Whether the hand's Spells go now rather than later.
fn fires(ctx: &Ctx, code: u32) -> bool {
    let total = volley(ctx);
    if total >= ctx.opp_lp() || magicians(ctx) > 0 {
        return true;
    }
    // Meteor asks for more than 3000 Life Points: before they fall below.
    if code == METEOR_OF_DESTRUCTION && ctx.opp_lp() <= 4300 {
        return true;
    }
    if ctx.in_hand(RAPID_FIRE_MAGICIAN) && !ctx.obs.summon_used {
        return false;
    }
    rooms(ctx) > 0 && !ctx.in_hand(RAPID_FIRE_MAGICIAN) || ctx.hand().len() >= 6
}

/// Whether a lock of ours keeps this monster from attacking.
fn held(ctx: &Ctx, card: &CardView) -> bool {
    let level = card.level >= 4 && (up(ctx, GRAVITY_BIND) || up(ctx, LEVEL_LIMIT_AREA_B));
    level || (card.attack >= 1500 && up(ctx, MESSENGER_OF_PEACE)) || up(ctx, SWORDS_OF_REVEALING_LIGHT) || up(ctx, NIGHTMARES_STEELCAGE)
}

/// Their monsters that can still attack us.
fn loose<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.attack >= 1000 && !held(ctx, c)).collect()
}

/// No monster of theirs gets through.
fn safe(ctx: &Ctx) -> bool {
    [GRAVITY_BIND, LEVEL_LIMIT_AREA_B, MESSENGER_OF_PEACE, SWORDS_OF_REVEALING_LIGHT, NIGHTMARES_STEELCAGE].iter().any(|c| up(ctx, *c)) && loose(ctx).is_empty()
}

/// What this lock would stop that nothing stops now.
fn stops(ctx: &Ctx, code: u32) -> bool {
    loose(ctx).iter().any(|c| match code {
        GRAVITY_BIND | LEVEL_LIMIT_AREA_B => c.level >= 4,
        MESSENGER_OF_PEACE => c.attack >= 1500 && ctx.my_lp() > 1000,
        _ => true,
    })
}

fn is_lock(code: u32) -> bool {
    matches!(code, GRAVITY_BIND | LEVEL_LIMIT_AREA_B | MESSENGER_OF_PEACE | SWORDS_OF_REVEALING_LIGHT | NIGHTMARES_STEELCAGE)
}

/// A burn both players take is for us: Des Wombat takes ours, or we last
/// longer.
fn ours_to_burn(ctx: &Ctx) -> bool {
    up(ctx, DES_WOMBAT) || ctx.my_lp() >= ctx.opp_lp() + 1500 || (rooms(ctx) > 0 && ctx.my_lp() >= ctx.opp_lp() && ctx.my_lp() > 2500)
}

fn normal_spells(ctx: &Ctx) -> usize {
    ctx.hand().iter().filter(|c| ctx.view_data(c).is_spell() && !ctx.view_data(c).is(types::CONTINUOUS | types::EQUIP | types::FIELD | types::QUICKPLAY)).count()
}

/// The Set card of ours with this name, to be Flip Summoned.
fn turn_up(t: &Turn, code: u32) -> Option<usize> {
    let ctx = &t.ctx;
    t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.code().map(|x| ctx.canonical(x)) == Some(code) && c.at().and_then(|a| ctx.card(a)).map_or(false, |v| !v.position.face_up))
}

/// Our own turn with nothing to answer: the Main Phase's menu, and the
/// windows between its plays.
fn open(t: &Turn) -> bool {
    let ctx = &t.ctx;
    t.decision.kind == DecisionKind::Idle || (ctx.my_turn() && ctx.obs.chain.is_empty() && !ctx.phase().map_or(false, |p| p.is_battle()))
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if choice.kind != ChoiceKind::Activate || !open(t) {
            return false;
        }
        match code {
            _ if VOLLEY.contains(&code) => burn(ctx, code) == 0 || !fires(ctx, code),
            _ if is_lock(code) => !stops(ctx, code),
            // A Spell each for the Magician and the Library, when they lie there.
            TOON_TABLE_OF_CONTENTS => {
                let counted = magicians(ctx) > 0 || up(ctx, ROYAL_MAGICAL_LIBRARY);
                let bare = ctx.monsters(ctx.me).is_empty() && !ctx.hand().iter().any(|c| ctx.view_data(c).is_monster());
                !counted && !bare && ctx.hand().len() < 6
            }
            // A body for 500 only as the last blow.
            TOON_CANNON_SOLDIER => (500 + 300 * rooms(ctx)) * (ctx.monsters(ctx.me).len() as i32) < ctx.opp_lp(),
            BURNING_LAND => !ours_to_burn(ctx) || up(ctx, BURNING_LAND),
            // It doubles every turn: whoever has more left wins by it.
            DARK_SNAKE_SYNDROME => up(ctx, DARK_SNAKE_SYNDROME) || !(ours_to_burn(ctx) || ctx.my_lp() > ctx.opp_lp()),
            _ if ctx.data(code).is_spell() && up(ctx, CURSE_OF_DARKNESS) && !up(ctx, DES_WOMBAT) => ctx.my_lp() < 3500,
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate_from(DARK_ROOM_OF_NIGHTMARE, Location::Hand) {
            return t.pick(i);
        }
        // The Bird comes up, burns, and lies down again.
        for step in [turn_up(t, STEALTH_BIRD), t.activate(STEALTH_BIRD)] {
            if let Some(i) = step {
                return t.pick(i);
            }
        }
        let cards = ctx.hand_size(ctx.opp);
        if cards >= 3 || (cards >= 2 && safe(&ctx)) {
            if let Some(i) = turn_up(t, DES_KOALA) {
                return t.pick(i);
            }
        }
        if let Some(i) = turn_up(t, SUPER_NIMBLE_MEGA_HAMSTER) {
            return t.pick(i);
        }
        for lock in [LEVEL_LIMIT_AREA_B, MESSENGER_OF_PEACE, SWORDS_OF_REVEALING_LIGHT, NIGHTMARES_STEELCAGE, GRAVITY_BIND] {
            if let Some(i) = t.activate(lock) {
                return t.pick(i);
            }
        }
        if normal_spells(&ctx) >= 3 || safe(&ctx) {
            if let Some(i) = turn_up(t, ROYAL_MAGICAL_LIBRARY) {
                return t.pick(i);
            }
        }
        // Her monsters first, then what counts them.
        if let Some(i) = t.activate(THE_AGENT_OF_CREATION_VENUS) {
            if ctx.my_lp() > 1000 && ctx.free_monster_zones(ctx.me) > usize::from(ctx.in_hand(FAIRY_ARCHER) && !ctx.obs.summon_used) {
                return t.pick(i);
            }
        }
        if ctx.obs.summon_used || !ctx.in_hand(THE_AGENT_OF_CREATION_VENUS) {
            let shot = lights(&ctx) * 400 + 300 * rooms(&ctx);
            if shot >= 800 || shot >= ctx.opp_lp() || ctx.opp_best_attack() >= 1400 || !t.has(ChoiceKind::EnterBattle) {
                if let Some(i) = t.activate(FAIRY_ARCHER) {
                    return t.pick(i);
                }
            }
        }
        for code in SHARED_FIRE.iter().chain(&[BURNING_LAND, DARK_SNAKE_SYNDROME]) {
            if ours_to_burn(&ctx) && up(&ctx, DES_WOMBAT) || matches!(*code, BURNING_LAND | DARK_SNAKE_SYNDROME) {
                if let Some(i) = t.activate(*code) {
                    return t.pick(i);
                }
            }
        }
        for code in VOLLEY.iter().chain(&[TOON_TABLE_OF_CONTENTS]) {
            // The Magician is Summoned before the Spells he answers.
            if magicians(&ctx) == 0 && ctx.in_hand(RAPID_FIRE_MAGICIAN) && !ctx.obs.summon_used && volley(&ctx) < ctx.opp_lp() {
                break;
            }
            if let Some(i) = t.activate(*code) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(TOON_CANNON_SOLDIER) {
            return t.pick(i);
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        let summons = choice.kind == ChoiceKind::NormalSummon;
        let threat = loose(ctx).iter().map(|c| c.attack).max().unwrap_or(0);
        let calm = safe(ctx) || threat == 0;
        Some(match code {
            RAPID_FIRE_MAGICIAN => {
                let worth = normal_spells(ctx) >= 2 || (calm && normal_spells(ctx) >= 1);
                if worth { summons.then_some(5000.0) } else { (summons == (threat < 1600)).then_some(2400.0) }
            }
            ROYAL_MAGICAL_LIBRARY => {
                if summons { (calm && normal_spells(ctx) >= 2).then_some(3200.0) } else { Some(2500.0) }
            }
            THE_AGENT_OF_CREATION_VENUS => summons.then_some(5000.0),
            FAIRY_ARCHER => summons.then_some(3000.0 + 400.0 * f64::from(lights(ctx))),
            // Every LIGHT monster hits for 500 more.
            HOSHININGEN => if summons { (lights(ctx) >= 3 && ctx.monsters(ctx.opp).is_empty()).then_some(3900.0) } else { Some(1200.0) },
            // Attacked face-up, it stops the damage of the whole turn.
            CYBER_LARVA => if summons { (threat >= 1400).then_some(2600.0) } else { None },
            STEALTH_BIRD => (!summons).then_some(3600.0),
            BOWGANIAN => if calm { summons.then_some(3700.0) } else { (!summons).then_some(1300.0) },
            EBON_MAGICIAN_CURRAN => if calm && ctx.monsters(ctx.opp).len() >= 2 { summons.then_some(2800.0) } else { (!summons).then_some(900.0) },
            DES_KOALA => (!summons).then_some(3000.0 + 100.0 * ctx.hand_size(ctx.opp) as f64),
            SUPER_NIMBLE_MEGA_HAMSTER => (!summons).then_some(3900.0),
            DES_WOMBAT => {
                let fire = [BURNING_LAND, DARK_SNAKE_SYNDROME].iter().chain(SHARED_FIRE).filter(|c| ctx.in_hand(**c) || ctx.count_in(ctx.me, Location::SpellTrapZone, **c) > 0).count();
                if up(ctx, DES_WOMBAT) { return None }
                summons.then_some(2600.0 + 700.0 * fire.min(3) as f64)
            }
            // They punish the attack on a Set card.
            BLAST_SPHERE => (!summons).then_some(2900.0),
            NEWDORIA | MECHA_DOG_MARRON | GIANT_GERM if threat >= 1000 => (!summons).then_some(if code == GIANT_GERM { 2700.0 } else { 2300.0 }),
            // He attacks into it and takes what he brings.
            REFLECT_BOUNDER => summons.then_some(4000.0),
            _ => return None,
        })
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = &t.ctx;
        // They wait Set for the attack; the Bounder waits upright.
        !(ctx.is(card, BLAST_SPHERE) && !card.position.face_up || ctx.is(card, REFLECT_BOUNDER) && card.position.attack || ctx.is(card, CYBER_LARVA) && card.position.face_up)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = &t.ctx;
        match ctx.canonical(code) {
            MYSTICAL_SHINE_BALL => {
                let open = ctx.my_turn() && ctx.main1() && t.memory.last_activated.is_some() && ctx.monsters(ctx.opp).is_empty() && ctx.obs.turn > 1;
                Some(if open { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE })
            }
            REFLECT_BOUNDER => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = &t.ctx;
        // The LIGHT monsters are counted, not melted.
        let counted = up(ctx, FAIRY_ARCHER) || ctx.in_hand(FAIRY_ARCHER) || ctx.count_in(ctx.me, Location::SpellTrapZone, SOLAR_RAY) > 0;
        (choice.at().map(|a| a.location) == Some(Location::Extra) && counted && lights(ctx) >= 3).then_some(false)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = &t.ctx;
        if member.at.controller != ctx.me || member.at.location != Location::Deck {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let have = |c: u32| ctx.in_hand(c) || up(ctx, c);
        let by = t.memory.last_activated.map(|c| ctx.canonical(c))?;
        Some(match (by, code) {
            (DIFFERENT_DIMENSION_CAPSULE, DARK_ROOM_OF_NIGHTMARE) if !have(code) => 9000.0,
            (DIFFERENT_DIMENSION_CAPSULE, RAPID_FIRE_MAGICIAN) if !have(code) => 8000.0,
            (DIFFERENT_DIMENSION_CAPSULE, LEVEL_LIMIT_AREA_B) => 6000.0,
            (DIFFERENT_DIMENSION_CAPSULE, _) => f64::from(burn(ctx, code)),
            (TOON_TABLE_OF_CONTENTS, TOON_TABLE_OF_CONTENTS) => 3000.0,
            (TOON_TABLE_OF_CONTENTS, _) => 1000.0,
            (SUMMONER_MONK, RAPID_FIRE_MAGICIAN) if normal_spells(ctx) >= 1 || safe(ctx) => 5000.0,
            (SUMMONER_MONK, ROYAL_MAGICAL_LIBRARY) => 4000.0,
            (SUPER_NIMBLE_MEGA_HAMSTER, DES_WOMBAT) if !have(code) => 5000.0,
            (SUPER_NIMBLE_MEGA_HAMSTER, DES_KOALA) if ctx.hand_size(ctx.opp) >= 2 => 4000.0,
            (SUPER_NIMBLE_MEGA_HAMSTER, NIMBLE_MOMONGA) => 3000.0,
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        // The draw of the turn for a few hundred: only with the Magician up.
        (t.decision.subject.map(|c| t.ctx.canonical(c)) == Some(MAGICAL_BLAST)).then(|| burn(&t.ctx, MAGICAL_BLAST) >= 800.min(t.ctx.opp_lp()))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = &t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let link = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp);
        let dies = link.map_or(false, |l| l.targets.contains(&at) || staples::destroys(ctx, l, at));
        let his_end = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
        let on = |go: bool, score: f64| if go { Response::new(score) } else { Response::no() };
        Some(match code {
            MAGICAL_BLAST if at.location == Location::Graveyard => on(burn(ctx, code) >= 800.min(ctx.opp_lp()), 60.0),
            SOLAR_RAY => {
                let count = lights(ctx);
                let shot = 600 * count + 300 * rooms(ctx);
                let falls = link.map_or(false, |l| ctx.monsters(ctx.me).iter().filter(|c| staples::destroys(ctx, l, c.at) || l.targets.contains(&c.at)).count() * 2 > ctx.monsters(ctx.me).len());
                let attacked = ctx.incoming_attack().map_or(false, |(a, x)| x.is_some() && ctx.attack_hurts(a, x));
                on(count > 0 && (shot >= ctx.opp_lp() || dies || falls || count >= 4 || (count >= 2 && (his_end || attacked))), 90.0)
            }
            GRAVITY_BIND => {
                let phase = ctx.phase().map_or(false, |p| p.is_battle() || p == Phase::Main1);
                on(!ctx.my_turn() && phase && stops(ctx, code) && loose(ctx).iter().any(|c| c.position.attack && c.level >= 4), 89.0)
            }
            _ if SHARED_FIRE.contains(&code) => on(ours_to_burn(ctx) && !up(ctx, code), 60.0),
            GEM_FLASH_ENERGY => {
                let fuel = ctx.spell_traps(ctx.me).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| c.position.face_up && ctx.view_data(c).is_spell() && ctx.view_data(c).is(types::CONTINUOUS)).count();
                on(fuel > 0 && (his_end || dies), 62.0)
            }
            COFFIN_SELLER => on(!up(ctx, code) && !ctx.my_turn(), 58.0),
            // They are offered only when they work.
            MINOR_GOBLIN_OFFICIAL => on(!up(ctx, code), 63.0),
            ATTACK_AND_RECEIVE => on(true, 74.0),
            DEFENSE_DRAW => on(true, 70.0),
            STAUNCH_DEFENDER => {
                let ours = ctx.monsters(ctx.me);
                // Cyber Phoenix would negate what names one Machine.
                let phoenix = ours.iter().any(|c| c.position.face_up && c.position.attack && ctx.is(c, CYBER_PHOENIX));
                let best = ours
                    .into_iter()
                    .filter(|c| c.position.face_up)
                    .find(|c| if phoenix { ctx.is(c, GIANT_GERM) || ctx.is(c, NEWDORIA) } else { ctx.is(c, REFLECT_BOUNDER) && c.position.attack || ctx.is(c, GIANT_GERM) });
                match best {
                    Some(card) if ctx.incoming_attack().is_some() => Response::targeting(68.0, vec![card.at]),
                    _ => return None,
                }
            }
            _ => return None,
        })
    }
}
