//! The `unions` theme: small Unions from Frontline Base, and what they wear,
//! pay for or become.
//!
//! What the pilot does. Frontline Base comes first and brings a Union each
//! turn: the letter that completes a Cannon, the Armored Cybern a Cyber Dragon
//! wears, a Tribute for Freed or a Monarch, else the best body. Machina
//! Gearframe is the Normal Summon that finds Machina Fortress; Machina Soldier
//! brings a Fortress that lies in the hand. A Union without a body of its own
//! is worn before the attack, one that can fight only after it. A Cyber Dragon
//! with Armored Cybern takes a monster of theirs each turn, and at 500 ATK or
//! less Machine Duplication makes two fresh ones of it.
use ygo_policies::agent::{Response, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Position};
use ygo_policies::{staples, Strategy};

const ARMORED_CYBERN: u32 = 67159705;
const ARMOR_BREAKER: u32 = 87798440;
const BURNING_BEAST: u32 = 59364406;
const CHIMERATECH_FORTRESS_DRAGON: u32 = 79229522;
const COMBINATION_ATTACK: u32 = 8964854;
const CYBER_DRAGON: u32 = 70095154;
const CYBER_DRAGON_ZWEI: u32 = 5373478;
const CYBER_END_DRAGON: u32 = 1546123;
const CYBER_TWIN_DRAGON: u32 = 74157028;
const DARK_BLADE: u32 = 11321183;
const D_D_WARRIOR_LADY: u32 = 7572887;
const EXILED_FORCE: u32 = 74131780;
const FORMATION_UNION: u32 = 26931058;
const FREED_THE_MATCHLESS_GENERAL: u32 = 49681811;
const FREEZING_BEAST: u32 = 85359414;
const FRONTLINE_BASE: u32 = 46181000;
const FROST_AND_FLAME_DRAGON: u32 = 55589254;
const HEAVY_MECH_SUPPORT_PLATFORM: u32 = 23265594;
const JUNK_SYNCHRON: u32 = 63977008;
const KIRYU: u32 = 84814897;
const MACHINA_FORTRESS: u32 = 5556499;
const MACHINA_GEARFRAME: u32 = 42940404;
const MACHINA_PEACEKEEPER: u32 = 78349103;
const MACHINA_SOLDIER: u32 = 60999392;
const MACHINE_DUPLICATION: u32 = 63995093;
const MARAUDING_CAPTAIN: u32 = 2460565;
const MATAZA_THE_ZAPPER: u32 = 22609617;
const MOBIUS_THE_FROST_MONARCH: u32 = 4929256;
const OILMAN: u32 = 31768112;
const PITCH_DARK_DRAGON: u32 = 47415292;
const PROTO_CYBER_DRAGON: u32 = 26439287;
const RETURN_FROM_THE_DIFFERENT_DIMENSION: u32 = 27174286;
const ROLL_OUT: u32 = 91597389;
const SOUL_EXCHANGE: u32 = 68005187;
const THESTALOS_THE_FIRESTORM_MONARCH: u32 = 26205777;
const XYZ_DRAGON_CANNON: u32 = 91998119;
const XY_DRAGON_CANNON: u32 = 2111707;
const XZ_TANK_CANNON: u32 = 99724761;
const X_HEAD_CANNON: u32 = 62651957;
const YZ_TANK_DRAGON: u32 = 25119460;
const Y_DRAGON_HEAD: u32 = 65622692;
const ZOMBYRA_THE_DARK: u32 = 88472456;
const Z_METAL_TANK: u32 = 64500000;

/// What the engine calls a Union's two effects.
const EQUIP: u64 = 1068;
const TAKE_OFF: u64 = 2;

const LETTERS: [u32; 3] = [X_HEAD_CANNON, Y_DRAGON_HEAD, Z_METAL_TANK];
const CANNONS: [u32; 4] = [XYZ_DRAGON_CANNON, XZ_TANK_CANNON, XY_DRAGON_CANNON, YZ_TANK_DRAGON];
/// Unions that are nothing by themselves: worn before the attack.
const GEAR: [u32; 6] = [HEAVY_MECH_SUPPORT_PLATFORM, OILMAN, ARMOR_BREAKER, PITCH_DARK_DRAGON, MACHINA_PEACEKEEPER, ARMORED_CYBERN];
/// Unions that fight first, and are worn when the attacks are done.
const BODIES: [u32; 6] = [MACHINA_GEARFRAME, Y_DRAGON_HEAD, Z_METAL_TANK, KIRYU, BURNING_BEAST, FREEZING_BEAST];

fn is_machine(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).race & races::MACHINE != 0
}

fn is_cyber(ctx: &Ctx, card: &CardView) -> bool {
    [CYBER_DRAGON, PROTO_CYBER_DRAGON].iter().any(|code| ctx.is(card, *code)) || card.code == Some(CYBER_DRAGON)
}

fn stands(ctx: &Ctx, code: u32) -> bool {
    ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, code))
}

fn seen(ctx: &Ctx, code: u32) -> usize {
    [Location::Hand, Location::MonsterZone, Location::SpellTrapZone, Location::Graveyard, Location::Banished].into_iter().map(|from| ctx.count_in(ctx.me, from, code)).sum()
}

/// Levels of the Machines in our hand besides one Fortress.
fn fuel(ctx: &Ctx) -> u32 {
    let mut fortress = false;
    ctx.hand_codes()
        .into_iter()
        .map(|code| {
            if ctx.canonical(code) == MACHINA_FORTRESS && !fortress {
                fortress = true;
                return 0;
            }
            let data = ctx.data(code);
            if data.is_monster() && data.race & races::MACHINE != 0 { data.level } else { 0 }
        })
        .sum()
}

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Pilot)
}

impl Pilot {
    /// The monster this Union of ours is best worn by.
    fn bearer<'a>(&self, ctx: &Ctx<'a>, union: u32, itself: Option<CardRef>) -> Option<&'a CardView> {
        let fits = |c: &CardView| match union {
            ARMOR_BREAKER => ctx.view_data(c).race & races::WARRIOR != 0,
            KIRYU | PITCH_DARK_DRAGON => ctx.is(c, DARK_BLADE),
            Y_DRAGON_HEAD => ctx.is(c, X_HEAD_CANNON),
            Z_METAL_TANK => ctx.is(c, X_HEAD_CANNON) || ctx.is(c, Y_DRAGON_HEAD),
            BURNING_BEAST => ctx.is(c, FREEZING_BEAST),
            FREEZING_BEAST => ctx.is(c, BURNING_BEAST),
            ARMORED_CYBERN => is_cyber(ctx, c) || [CYBER_TWIN_DRAGON, CYBER_END_DRAGON].iter().any(|code| ctx.is(c, *code)),
            _ => is_machine(ctx, c),
        };
        ctx.monsters(ctx.me)
            .into_iter()
            .filter(|c| c.position.face_up && Some(c.at) != itself && fits(c))
            .max_by_key(|c| (union == ARMOR_BREAKER && ctx.is(c, MATAZA_THE_ZAPPER), union == ARMORED_CYBERN && c.attack >= 1000, c.attack))
    }

    /// A Union of the hand or field that a Tribute Summon of this turn takes.
    fn tribute_wanted(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        !ctx.obs.summon_used && [FREED_THE_MATCHLESS_GENERAL, MOBIUS_THE_FROST_MONARCH, THESTALOS_THE_FIRESTORM_MONARCH].iter().any(|code| ctx.in_hand(*code))
    }

    /// Whom this Union of the field is to be worn by now, if by anyone.
    fn wearer<'a>(&self, t: &Turn<'a>, union: u32, itself: Option<CardRef>) -> Option<&'a CardView> {
        let ctx = t.ctx;
        let swings = ctx.main1() && t.has(ChoiceKind::EnterBattle);
        let bearer = self.bearer(&ctx, union, itself)?;
        if GEAR.contains(&union) {
            if self.tribute_wanted(t) && !matches!(union, ARMOR_BREAKER | ARMORED_CYBERN) {
                return None;
            }
            let good = match union {
                ARMORED_CYBERN => bearer.attack >= 1000,
                // It breaks a card for each blow that gets through.
                ARMOR_BREAKER => bearer.attack >= 1500 && swings && bearer.position.attack && ctx.can_attack(bearer) && {
                    let theirs = ctx.monsters(ctx.opp);
                    theirs.is_empty() || theirs.iter().any(|c| c.position.attack && c.attack < bearer.attack)
                },
                _ => bearer.attack >= 1500,
            };
            return good.then_some(bearer);
        }
        if swings || bearer.attack < 1500 {
            return None;
        }
        // The second body holds the field when nothing they have beats it.
        let own = itself.and_then(|at| ctx.card(at)).map_or(0, |c| c.attack);
        (own < ctx.opp_best_attack().max(1700) || bearer.attack >= 2400).then_some(bearer)
    }

    /// Unions put on.
    fn dress(&self, t: &mut Turn) -> Option<usize> {
        let found = t.choices().find_map(|(i, c)| {
            let place = c.at().map(|at| at.location);
            if c.kind != ChoiceKind::Activate || c.description != EQUIP || place != Some(Location::MonsterZone) || !t.fresh(i) {
                return None;
            }
            self.wearer(t, t.ctx.canonical(c.code()?), c.at()).map(|w| (i, w.at))
        });
        let (i, at) = found?;
        t.pick_targeting(i, vec![at])
    }

    /// Unions that can fight step down for it.
    fn step_down(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !ctx.main1() || !t.has(ChoiceKind::EnterBattle) || !ctx.attack_locks().is_empty() || ctx.free_monster_zones(ctx.me) == 0 {
            return None;
        }
        let theirs = ctx.monsters(ctx.opp);
        let ours = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).count();
        for code in BODIES {
            let off = t.find_where(|c| {
                c.kind == ChoiceKind::Activate
                    && c.description == TAKE_OFF
                    && c.at().map(|at| at.location) == Some(Location::SpellTrapZone)
                    && c.code().map(|c| ctx.canonical(c)) == Some(code)
            });
            let Some(i) = off else { continue };
            let attack = ctx.data(code).attack;
            let prey = theirs.iter().any(|c| c.known() && ctx.battle_stat(c) < attack);
            if theirs.is_empty() || prey && theirs.len() <= ours {
                return t.pick(i);
            }
        }
        None
    }

    /// Cyber Dragon spends 1000 ATK on a monster of theirs, and starts anew.
    fn cyber(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // At 500 ATK or less there are two more of him.
        if let Some(i) = t.activate(MACHINE_DUPLICATION) {
            let spent = ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && c.attack <= 500 && is_cyber(&ctx, c));
            if let Some(spent) = spent.filter(|_| seen(&ctx, CYBER_DRAGON) < 3) {
                return t.pick_targeting(i, vec![spent.at]);
            }
        }
        let shot = t.find_where(|c| {
            c.kind == ChoiceKind::Activate
                && c.description != TAKE_OFF
                && c.at().map(|at| at.location) == Some(Location::SpellTrapZone)
                && c.code().map(|c| ctx.canonical(c)) == Some(ARMORED_CYBERN)
        });
        if let Some(i) = shot {
            let wearer = self.bearer(&ctx, ARMORED_CYBERN, None).map_or(0, |c| c.attack);
            let ours = ctx.my_best_attack();
            let target = ctx
                .monsters(ctx.opp)
                .into_iter()
                .filter(|c| c.position.face_up && ctx.reaches(c, ARMORED_CYBERN, true, true))
                .filter(|c| ctx.battle_stat(c) >= ours || ctx.threat(c) >= 1700 || wearer < 2000)
                .max_by_key(|c| (ctx.battle_stat(c) >= ours, ctx.threat(c)));
            if let Some(target) = target {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        // Zwei bears the name for a turn, for Armored Cybern in our hand.
        if ctx.in_hand(ARMORED_CYBERN) || stands(&ctx, ARMORED_CYBERN) {
            if let Some(i) = t.activate_from(CYBER_DRAGON_ZWEI, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        None
    }

    /// The Cannons shoot with spare cards.
    fn shoot(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in CANNONS {
            let Some(i) = t.activate_from(code, Location::MonsterZone) else { continue };
            // A Fortress comes back, a second Base or letter is no loss.
            let hand = ctx.hand_codes();
            let spare = hand.iter().any(|c| ctx.canonical(*c) == MACHINA_FORTRESS || self.idle_card(&ctx, *c));
            let monsters = ctx.monsters(ctx.opp);
            let target = match code {
                XYZ_DRAGON_CANNON => monsters
                    .into_iter()
                    .filter(|c| ctx.reaches(c, code, true, true))
                    .filter(|c| spare || hand.len() >= 2 || ctx.battle_stat(c) >= 2800)
                    .max_by_key(|c| ctx.threat(c))
                    .filter(|c| ctx.threat(c) >= 1500)
                    .or_else(|| ctx.spell_traps(ctx.opp).into_iter().filter(|_| spare).max_by_key(|c| !c.position.face_up)),
                YZ_TANK_DRAGON => monsters.into_iter().find(|c| !c.position.face_up && (spare || hand.len() >= 3)),
                XZ_TANK_CANNON => ctx.spell_traps(ctx.opp).into_iter().find(|c| !c.position.face_up && (spare || hand.len() >= 3)),
                _ => ctx.spell_traps(ctx.opp).into_iter().find(|c| c.position.face_up && (spare || hand.len() >= 3)),
            };
            if let Some(target) = target {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        None
    }

    /// Cards of the hand that will do nothing more.
    fn idle_card(&self, ctx: &Ctx, code: u32) -> bool {
        let code = ctx.canonical(code);
        code == FRONTLINE_BASE && ctx.face_up_on_field(ctx.me, FRONTLINE_BASE)
            || LETTERS.contains(&code) && stands(ctx, XYZ_DRAGON_CANNON) && ctx.hand_codes().iter().filter(|c| LETTERS.contains(&ctx.canonical(**c))).count() >= 2
    }

    /// Whom the Base brings.
    fn from_hand(&self, t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        let more = |code: u32| ctx.count_in(ctx.me, Location::Hand, code) > 1;
        let can_summon = !ctx.obs.summon_used;
        match code {
            Y_DRAGON_HEAD | Z_METAL_TANK => {
                let other = if code == Y_DRAGON_HEAD { Z_METAL_TANK } else { Y_DRAGON_HEAD };
                let x = stands(&ctx, X_HEAD_CANNON) || can_summon && ctx.in_hand(X_HEAD_CANNON);
                let made = x || stands(&ctx, other) || can_summon && ctx.in_hand(other);
                if made { 6000.0 } else { 4000.0 }
            }
            ARMORED_CYBERN => {
                let wearer = ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && (is_cyber(&ctx, c) || ctx.is(c, CYBER_DRAGON_ZWEI)));
                let comes = can_summon && ctx.in_hand(PROTO_CYBER_DRAGON);
                if wearer || comes { 7000.0 } else { 1500.0 }
            }
            // Its search asks for a Normal Summon.
            MACHINA_GEARFRAME if can_summon && !more(code) => 2500.0,
            MACHINA_GEARFRAME => 5000.0,
            HEAVY_MECH_SUPPORT_PLATFORM => 4500.0,
            ARMOR_BREAKER if ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.attack >= 1500 && ctx.view_data(c).race & races::WARRIOR != 0) => 5500.0,
            ARMOR_BREAKER => 3200.0,
            PITCH_DARK_DRAGON => 3500.0,
            OILMAN => 4200.0,
            MACHINA_PEACEKEEPER => 3400.0,
            BURNING_BEAST | FREEZING_BEAST => 4000.0,
            _ => 3000.0,
        }
    }

    /// Freed looks for a Warrior.
    fn warrior(&self, ctx: &Ctx, code: u32) -> f64 {
        let small = ctx.hand_codes().into_iter().filter(|c| ctx.data(*c).is_monster() && ctx.data(*c).level <= 4).count();
        let low = ctx.graveyard(ctx.me).into_iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 2);
        let big = ctx.opp_best_attack();
        match code {
            JUNK_SYNCHRON if stands(ctx, FREED_THE_MATCHLESS_GENERAL) || low => 9000.0,
            EXILED_FORCE if big >= 2500 => 8800.0,
            MARAUDING_CAPTAIN if small > 0 => 8500.0,
            JUNK_SYNCHRON => 8000.0,
            D_D_WARRIOR_LADY if big >= 1900 => 8200.0,
            MATAZA_THE_ZAPPER if ctx.monsters(ctx.opp).is_empty() => 8100.0,
            ZOMBYRA_THE_DARK => 7500.0,
            EXILED_FORCE => 7000.0,
            _ => 5000.0 + ctx.data(code).attack as f64 / 10.0,
        }
    }
}

impl Strategy for Pilot {
    fn value(&self, _ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            CHIMERATECH_FORTRESS_DRAGON => 3000,
            XYZ_DRAGON_CANNON => 3100,
            XZ_TANK_CANNON | XY_DRAGON_CANNON => 2500,
            YZ_TANK_DRAGON => 2400,
            MACHINA_FORTRESS => 2500,
            FREED_THE_MATCHLESS_GENERAL => 2600,
            CYBER_DRAGON => 2100,
            MACHINA_GEARFRAME => 1900,
            FRONTLINE_BASE => 1600,
            ARMORED_CYBERN => 1500,
            MACHINA_PEACEKEEPER => 900,
            HEAVY_MECH_SUPPORT_PLATFORM => 1200,
            OILMAN => 800,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|code| ctx.canonical(code)) else { return false };
        let place = choice.at().map(|at| at.location);
        match (choice.kind, code) {
            // One Base brings one Union a turn; a second waits for its loss.
            (ChoiceKind::Activate, FRONTLINE_BASE) => place == Some(Location::Hand) && ctx.face_up_on_field(ctx.me, FRONTLINE_BASE) && ctx.hand_codes().iter().filter(|c| ctx.data(**c).is(types::UNION) && ctx.data(**c).level <= 4).count() < 2,
            // On and off only by the plan above.
            (ChoiceKind::Activate, _) if place == Some(Location::MonsterZone) && choice.description == EQUIP && ctx.data(code).is(types::UNION) => {
                self.wearer(t, code, choice.at()).is_none()
            }
            (ChoiceKind::Activate, HEAVY_MECH_SUPPORT_PLATFORM | OILMAN | ARMOR_BREAKER | PITCH_DARK_DRAGON | MACHINA_PEACEKEEPER | ARMORED_CYBERN) => {
                place == Some(Location::SpellTrapZone) && choice.description == TAKE_OFF
            }
            // Its price is ours: only where the game or the field is won.
            (ChoiceKind::Activate, RETURN_FROM_THE_DIFFERENT_DIMENSION) => {
                let comes: i32 = ctx.pile(ctx.me, Location::Banished).iter().filter(|c| ctx.view_data(c).is_monster()).map(|c| ctx.view_data(c).attack).sum();
                let ready = ctx.my_turn() && comes >= 3600 && ctx.monsters(ctx.opp).len() <= 1;
                !ready
            }
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if t.decision.kind != DecisionKind::Idle {
            return None;
        }
        // The field first, then who comes over it.
        if let Some(i) = t.activate_from(FRONTLINE_BASE, Location::Hand).filter(|_| !ctx.face_up_on_field(ctx.me, FRONTLINE_BASE)) {
            return t.pick(i);
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(CYBER_DRAGON), Some(Location::Hand)).filter(|_| !staples::hole_first(t, 2100)) {
            return t.pick(i);
        }
        if let Some(i) = self.cyber(t) {
            return Some(i);
        }
        if let Some(i) = self.shoot(t) {
            return Some(i);
        }
        // The search is resolved before anything pays.
        let gearframe = !ctx.obs.summon_used && ctx.in_hand(MACHINA_GEARFRAME) && ctx.count_in(ctx.me, Location::Hand, MACHINA_GEARFRAME) == 1;
        let soldier = !ctx.obs.summon_used && ctx.in_hand(MACHINA_SOLDIER) && ctx.monsters(ctx.me).is_empty() && ctx.in_hand(MACHINA_FORTRESS);
        if soldier {
            if let Some(i) = t.find(ChoiceKind::NormalSummon, Some(MACHINA_SOLDIER), Some(Location::Hand)) {
                return t.pick(i);
            }
        }
        if gearframe && seen(&ctx, MACHINA_FORTRESS) < 3 && !self.tribute_wanted(t) {
            if let Some(i) = t.find(ChoiceKind::NormalSummon, Some(MACHINA_GEARFRAME), Some(Location::Hand)).filter(|_| !staples::hole_first(t, 1800)) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(FRONTLINE_BASE, Location::SpellTrapZone) {
            return t.pick(i);
        }
        if let Some(i) = self.step_down(t) {
            return Some(i);
        }
        if let Some(i) = self.dress(t) {
            return Some(i);
        }
        // A Monarch with a monster of theirs as the Tribute.
        if !ctx.obs.summon_used && [MOBIUS_THE_FROST_MONARCH, THESTALOS_THE_FIRESTORM_MONARCH].iter().any(|code| ctx.in_hand(*code)) {
            if let Some(i) = t.activate(SOUL_EXCHANGE) {
                let best = ctx.monsters(ctx.opp).into_iter().max_by_key(|c| ctx.threat(c)).filter(|c| ctx.threat(c) >= 1500);
                if let Some(best) = best {
                    return t.pick_targeting(i, vec![best.at]);
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        let up = c.kind == ChoiceKind::NormalSummon;
        let small = ctx.monsters(ctx.me).into_iter().any(|c| c.attack <= 1500 && !ctx.view_data(c).is(types::SYNCHRO));
        let based = ctx.face_up_on_field(ctx.me, FRONTLINE_BASE);
        let theirs = ctx.monsters(ctx.opp);
        Some(match code {
            FREED_THE_MATCHLESS_GENERAL if up => {
                // A Union or a Captain goes; a fighter when only he can win.
                let least = ctx.monsters(ctx.me).into_iter().map(|c| ctx.view_data(c).attack).min().unwrap_or(9999);
                let needed = ctx.opp_best_attack() >= ctx.my_best_attack() && ctx.opp_best_attack() < 2300;
                (least <= 1500 || least <= 1900 && needed).then_some(3300.0)
            }
            FREED_THE_MATCHLESS_GENERAL => None,
            MOBIUS_THE_FROST_MONARCH if up => small.then_some(2900.0 + 200.0 * ctx.spell_traps(ctx.opp).len() as f64),
            THESTALOS_THE_FIRESTORM_MONARCH if up => small.then_some(3000.0),
            MACHINA_GEARFRAME if up && seen(&ctx, MACHINA_FORTRESS) + seen(&ctx, MACHINA_PEACEKEEPER) < 5 => Some(2400.0),
            MACHINA_SOLDIER if up && ctx.monsters(ctx.me).is_empty() && ctx.hand_codes().iter().any(|c| ctx.canonical(*c) == MACHINA_FORTRESS) => Some(2600.0),
            // The Base brings them for nothing.
            HEAVY_MECH_SUPPORT_PLATFORM | OILMAN | PITCH_DARK_DRAGON | MACHINA_PEACEKEEPER | ARMOR_BREAKER if up => {
                let worn = self.bearer(&ctx, code, None).map_or(false, |c| c.attack >= 1500);
                if worn && !based { Some(1300.0) } else { None }
            }
            ARMORED_CYBERN if up => (ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && is_cyber(&ctx, c)) && !theirs.is_empty()).then_some(2700.0),
            ARMORED_CYBERN => Some(1200.0),
            PROTO_CYBER_DRAGON if up => (ctx.in_hand(ARMORED_CYBERN) && based || stands(&ctx, ARMORED_CYBERN)).then_some(2500.0),
            X_HEAD_CANNON if up => Some(1900.0 + if ctx.in_hand(Y_DRAGON_HEAD) || ctx.in_hand(Z_METAL_TANK) { 300.0 } else { 0.0 }),
            Y_DRAGON_HEAD | Z_METAL_TANK if up && LETTERS.iter().any(|other| *other != code && stands(&ctx, *other)) => Some(2300.0),
            KIRYU if up => small.then_some(2000.0),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        Some(match code {
            MACHINA_FORTRESS => {
                // The search first: it brings the levels as well.
                let search = !ctx.obs.summon_used && ctx.in_hand(MACHINA_GEARFRAME) && ctx.count_in(ctx.me, Location::Hand, MACHINA_GEARFRAME) == 1 && t.has(ChoiceKind::NormalSummon);
                !search
            }
            CHIMERATECH_FORTRESS_DRAGON => {
                let machines = |p| ctx.monsters(p).into_iter().filter(|c| c.position.face_up && is_machine(&ctx, c)).collect::<Vec<_>>();
                let theirs = machines(ctx.opp).len();
                let ours = machines(ctx.me);
                let spent: i32 = ours.iter().map(|c| c.attack).sum();
                theirs >= 1 || ours.len() >= 2 && spent < 1000 * ours.len() as i32
            }
            XYZ_DRAGON_CANNON => true,
            XY_DRAGON_CANNON | XZ_TANK_CANNON | YZ_TANK_DRAGON => {
                // Two bodies become one that stands where they do not.
                let best = ctx.opp_best_attack();
                let third = ctx.free_monster_zones(ctx.me) > 0
                    && LETTERS.iter().filter(|l| stands(&ctx, **l) || ctx.count_in(ctx.me, Location::SpellTrapZone, **l) > 0 || ctx.in_hand(**l) && !ctx.obs.summon_used).count() == 3
                    && !ctx.obs.summon_used;
                !third && (best >= 1500 || !ctx.main1() || !t.has(ChoiceKind::EnterBattle))
            }
            FROST_AND_FLAME_DRAGON => true,
            _ => return None,
        })
    }

    fn extra_summon_score(&self, _t: &Turn, c: &Choice) -> Option<Option<f64>> {
        Some(Some(match c.code()? {
            XYZ_DRAGON_CANNON => 4000.0,
            XZ_TANK_CANNON => 3000.0,
            XY_DRAGON_CANNON => 2900.0,
            YZ_TANK_DRAGON => 2700.0,
            _ => return None,
        }))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let mine = ctx.my_turn();
        Some(match code {
            MACHINA_GEARFRAME | MACHINA_PEACEKEEPER | HEAVY_MECH_SUPPORT_PLATFORM | OILMAN if choice.at().map(|at| at.location) == Some(Location::SpellTrapZone) => Response::no(),
            // A Warrior of our choice for a card of chance.
            FREED_THE_MATCHLESS_GENERAL => Response::new(60.0),
            COMBINATION_ATTACK => {
                let again = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.battles > 0).max_by_key(|c| c.attack);
                let open = ctx.monsters(ctx.opp).is_empty();
                match again.filter(|c| mine && (open || ctx.monsters(ctx.opp).iter().any(|o| o.known() && ctx.battle_stat(o) < c.attack))) {
                    Some(again) => Response::targeting(70.0, vec![again.at]),
                    None => Response::no(),
                }
            }
            // A worn body steps down after the attacks, and attacks as well.
            FORMATION_UNION => {
                let phase = ctx.phase().map_or(false, |p| p.is_battle());
                let worn = ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up && BODIES.iter().any(|b| ctx.is(c, *b))).map(|c| ctx.view_data(c).attack).max().unwrap_or(0);
                let struck = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.position.attack).all(|c| c.battles > 0);
                let open = ctx.monsters(ctx.opp).iter().all(|c| c.known() && ctx.battle_stat(c) < worn);
                if mine && phase && worn > 0 && struck && open { Response::new(66.0) } else { Response::no() }
            }
            ROLL_OUT => {
                // Worn in their turn it takes the blow; in ours it steps down as
                // a body.
                let worn: Vec<u32> = ctx.graveyard(ctx.me).into_iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).filter(|c| ctx.data(*c).is(types::UNION)).collect();
                let useful = worn.iter().any(|c| self.bearer(&ctx, *c, None).map_or(false, |b| b.attack >= 1500));
                if useful && (!mine || ctx.main1()) { Response::new(45.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let mine = member.at.controller == ctx.me;
        let code = member.code.map(|c| ctx.canonical(c))?;
        let data = ctx.data(code);
        let from = member.at.location;
        let last = t.memory.last_activated.map(|c| ctx.canonical(c));
        match t.decision.hint {
            Hint::SpecialSummon if mine && from == Location::Hand && last == Some(MACHINA_SOLDIER) => Some(if code == MACHINA_FORTRESS { 9000.0 } else { data.attack as f64 }),
            Hint::SpecialSummon if mine && from == Location::Hand && data.is(types::UNION) => Some(self.from_hand(t, code)),
            Hint::Discard if mine && from == Location::Hand && data.is_monster() && data.race & races::MACHINE != 0 => {
                // A Fortress pays for itself and comes back; then what is least.
                let gearframe = seen(&ctx, MACHINA_FORTRESS) < 3;
                Some(match code {
                    MACHINA_FORTRESS => -100.0,
                    HEAVY_MECH_SUPPORT_PLATFORM | OILMAN | MACHINA_PEACEKEEPER => -500.0,
                    ARMORED_CYBERN => -900.0,
                    MACHINA_GEARFRAME if gearframe => -3000.0,
                    CYBER_DRAGON => -2500.0,
                    _ => -(data.attack as f64),
                })
            }
            Hint::Discard if mine && from == Location::Hand && self.idle_card(&ctx, code) => Some(-50.0),
            Hint::Discard if mine && from == Location::Hand && last == Some(FROST_AND_FLAME_DRAGON) && data.attribute & (attributes::FIRE | attributes::WATER) != 0 => Some(-300.0),
            // What Shreddder sends has to be of their monster's Level.
            Hint::ToGraveyard if mine && from == Location::Hand && data.race & races::MACHINE != 0 => {
                let level = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.level > 0 && c.level <= 7).max_by_key(|c| ctx.threat(c)).map_or(4, |c| c.level);
                let reach = if data.level >= level { 1000.0 } else { 0.0 };
                Some(reach - if code == MACHINA_FORTRESS { 200.0 } else { data.attack as f64 / 4.0 + 100.0 * data.level as f64 / 4.0 })
            }
            Hint::ToGraveyard if mine && from == Location::Deck => Some(if code == MACHINA_FORTRESS { 9000.0 } else { data.attack as f64 }),
            Hint::AddToHand if mine && from == Location::Deck => Some(match code {
                MACHINA_FORTRESS if ctx.count_in(ctx.me, Location::Hand, MACHINA_FORTRESS) + ctx.count_in(ctx.me, Location::Graveyard, MACHINA_FORTRESS) < 2 => 9500.0,
                _ if data.race & races::WARRIOR != 0 => self.warrior(&ctx, code),
                MACHINA_GEARFRAME => 8500.0,
                MACHINA_PEACEKEEPER if fuel(&ctx) < 8 => 8000.0,
                ARMORED_CYBERN if ctx.in_hand(CYBER_DRAGON) || stands(&ctx, CYBER_DRAGON) => 8800.0,
                Y_DRAGON_HEAD | Z_METAL_TANK if stands(&ctx, X_HEAD_CANNON) || ctx.in_hand(X_HEAD_CANNON) => 8300.0,
                ARMOR_BREAKER => 6000.0,
                _ => return None,
            }),
            Hint::Equip | Hint::Target if mine && from == Location::Graveyard && last == Some(ROLL_OUT) => {
                let fits = self.bearer(&ctx, code, None).map_or(0.0, |b| b.attack as f64);
                Some(if fits == 0.0 { -1000.0 } else { fits + if BODIES.contains(&code) { data.attack as f64 } else if code == ARMORED_CYBERN { 2500.0 } else { 800.0 } })
            }
            Hint::Release if mine && from == Location::MonsterZone => {
                let card = ctx.card(member.at)?;
                Some(-(card.attack.max(0) as f64) - if data.is(types::UNION) { 0.0 } else { 300.0 })
            }
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let down = (FORMATION_UNION as u64) << 20 | 2;
        t.decision.choices.iter().position(|c| c.description == down).filter(|_| t.ctx.my_turn())
    }

    fn position(&self, _t: &Turn, code: u32) -> Option<Position> {
        // They fall in Defense as well, but cost no Life Points.
        matches!(code, HEAVY_MECH_SUPPORT_PLATFORM | OILMAN | MACHINA_PEACEKEEPER | ARMORED_CYBERN).then_some(Position::FACE_UP_DEFENSE)
    }

    fn holds_back(&self) -> bool {
        true
    }
}
