//! Naturia: small EARTH monsters that answer what the opponent does, and the
//! Synchro Monsters that forbid it.
//!
//! What the deck wants: Naturia Beast (no Spells) and Naturia Barkion (no
//! Traps) as early as they come. Cosmobeet waits in the hand for the
//! opponent's Normal Summon and is the Tuner for the Level 4 beside him;
//! Cherries, Vein and Rosewhip are the others. Cliff fights and falls, for he
//! brings the next one; he and Eggplant give nothing for a cost, so costs are
//! paid with Ladybug or the body worth least. Mantis and Horneedle stand
//! face-up, where they work. Under Bamboo Shoot, Tribute Summoned over a
//! Naturia, the opponent has no Spells and Traps at all. With Mosquito beside
//! another Naturia the weakest attacks the strongest, and the opponent takes
//! the damage.
//! Each Cliff that falls brings the next one from the Deck: three bodies for a card.
use ygo_policies::agent::{Hostile, Outcome, Response, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::tactics;
use ygo_policies::Strategy;

const NATURIA: u16 = 0x2a;
const CLIFF: u32 = 33866130;
const VEIN: u32 = 16940215;
const SUNFLOWER: u32 = 7478431;
const COSMOBEET: u32 = 98437424;
const TULIP: u32 = 70261145;
const ROSEWHIP: u32 = 61049315;
const RAGWEED: u32 = 87649699;
const HORNEEDLE: u32 = 84905691;
const PUMPKIN: u32 = 96653775;
const MANTIS: u32 = 51254980;
const WHITE_OAK: u32 = 24644634;
const LADYBUG: u32 = 19605133;
const SPIDERFANG: u32 = 25654671;
const ANTJAW: u32 = 99150062;
const STINKBUG: u32 = 25866285;
const FRUITFLY: u32 = 11390349;
const MOSQUITO: u32 = 17285476;
const BEANS: u32 = 44789585;
const DRAGONFLY: u32 = 70083723;
const BAMBOO: u32 = 20174189;
const HYDRANGEA: u32 = 47795344;
const CHERRIES: u32 = 60668166;
const ROCK: u32 = 54161401;
const BULB: u32 = 67441435;
const GIANT_RAT: u32 = 97017120;
const GIGAPLANT: u32 = 53257892;
const BEAST: u32 = 33198837;
const BARKION: u32 = 2956282;
const LANDOISE: u32 = 43932460;
const LEODRAKE: u32 = 16527176;
const EXTERIO: u32 = 99916754;
const BLACK_ROSE: u32 = 73580471;
const SCRAP_DRAGON: u32 = 76774528;
const FOREST: u32 = 37322745;
const TERRAFORMING: u32 = 73628505;
const MIRACLE_SYNCHRO: u32 = 36484016;
const MANE: u32 = 57201737;
const BARK: u32 = 11813722;
const APOPHIS: u32 = 28649820;
const URGENT_TUNING: u32 = 94634433;
const KUROGANE: u32 = 70156997;
const SANCTUARY: u32 = 80402389;
const GAIA_POWER: u32 = 56594520;
const LAIR_WIRE: u32 = 81128478;
const ADHESION: u32 = 62325062;
const NEGLECT: u32 = 22991179;
const ONE_FOR_ONE: u32 = 2295440;
const COLOSSEUM: u32 = 32391631;
const MIST_BODY: u32 = 47529357;
const GRACEFUL: u32 = 98273947;
const STAUNCH: u32 = 92854392;
const ATTACK_ORDERS: u32 = 52503575;
const FERTILIZER: u32 = 44887817;
const LONEFIRE: u32 = 48686504;
const WORLD_TREE: u32 = 5973663;
/// Spells and Traps that take more than one card of ours.
const SWEEPERS: [u32; 7] = [53129443, 19613556, 12580477, 53582587, 44095762, 69162969, 42703248];

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn naturia(ctx: &Ctx, card: &CardView) -> bool {
    card.known() && ctx.view_data(card).in_set(NATURIA)
}

fn face_up<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).collect()
}

fn earth(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).attribute & attributes::EARTH != 0
}

/// The level of a Synchro Monster we hold and want: Beast, Barkion, Landoise
/// with a Spell to pay him, and the big ones.
fn wanted(ctx: &Ctx, level: u32, all_earth: bool) -> bool {
    let spell = ctx.hand().iter().any(|c| ctx.view_data(c).is_spell());
    ctx.pile(ctx.me, Location::Extra).iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).any(|code| {
        let data = ctx.data(code);
        data.is(types::SYNCHRO)
            && data.level == level
            && match code {
                BEAST | BARKION | LEODRAKE => all_earth,
                // Without a Spell to discard he is still 2350 that stands.
                LANDOISE => all_earth && (spell || ctx.opp_best_attack() < 2350),
                // She clears the field; nobody is Summoned for her.
                BLACK_ROSE => false,
                _ => data.attack >= 2200,
            }
    })
}

/// This card, face-up beside what stands now, makes a Synchro Monster.
fn connects(ctx: &Ctx, code: u32) -> bool {
    let data = ctx.data(code);
    let is_earth = data.attribute & attributes::EARTH != 0;
    face_up(ctx).into_iter().any(|c| {
        let other = ctx.view_data(c);
        !other.is_extra() && !ctx.is(c, BAMBOO) && other.is_tuner() != data.is_tuner() && wanted(ctx, c.level + data.level, is_earth && earth(ctx, c))
    })
}

/// A monster of the hand that would connect with a Level 4 brought beside it.
fn tuner_in_hand(ctx: &Ctx, level: u32) -> bool {
    ctx.hand().iter().any(|c| {
        let data = ctx.view_data(c);
        data.is_monster() && data.is_tuner() && wanted(ctx, data.level + level, data.attribute & attributes::EARTH != 0)
    })
}

/// Mosquito turns the damage of every other Naturia's battles around.
fn mirror(ctx: &Ctx) -> bool {
    ctx.face_up_on_field(ctx.me, MOSQUITO) && !ctx.effects_drained()
}

fn others(ctx: &Ctx, code: u32) -> usize {
    face_up(ctx).into_iter().filter(|c| naturia(ctx, c) && !ctx.is(c, code)).count()
}

/// What one of ours is worth as a price: the least goes first.
fn price(ctx: &Ctx, code: u32, on_field: bool) -> f64 {
    let copies = ctx.hand().iter().filter(|c| ctx.is(c, code)).count();
    let spare = if !on_field && copies >= 2 { 500.0 } else { 0.0 };
    let base = match code {
        LADYBUG => 50.0,
        BULB => 100.0,
        MOSQUITO if on_field => 3000.0,
        BEANS if on_field && mirror(ctx) => 2500.0,
        CHERRIES => 700.0,
        ANTJAW | TULIP | SUNFLOWER | BEANS => 500.0,
        ROCK if !on_field => 800.0,
        STINKBUG => 600.0,
        RAGWEED => 900.0,
        CLIFF => 1300.0,
        WHITE_OAK => 1200.0,
        PUMPKIN => 1000.0,
        VEIN => 1000.0,
        ROSEWHIP => 1300.0,
        COSMOBEET => 1800.0,
        MANTIS => 1500.0,
        HORNEEDLE => 1700.0,
        BAMBOO if on_field => 4500.0,
        BAMBOO => 1500.0,
        BEAST | BARKION | EXTERIO => 6000.0,
        LANDOISE | LEODRAKE => 4000.0,
        _ => {
            let data = ctx.data(code);
            if data.is_monster() { data.attack.max(data.defense) as f64 } else { 1600.0 }
        }
    };
    base - spare
}

/// Is the attack going to cost us the monster it is aimed at?
fn falls(ctx: &Ctx, attacker: &CardView, target: &CardView) -> bool {
    let stat = if target.position.attack { target.attack } else if target.position.face_up { target.defense } else { ctx.view_data(target).defense };
    attacker.attack > stat || (attacker.attack == stat && target.position.attack)
}

/// The engine asks once more whether to attack when their field has changed
/// under the attack (its question 30): on only where there is something left
/// to win.
fn goes_on(t: &Turn) -> Option<bool> {
    if !t.choices().any(|(_, c)| c.description == 30) {
        return None;
    }
    let ctx = t.ctx;
    let attacker = ctx.battle_attacker()?;
    let foes = ctx.monsters(ctx.opp);
    let beats = |c: &&CardView| if c.position.face_up { matches!(ygo_policies::tactics::default_outcome(&ctx, attacker, c, 0), ygo_policies::agent::Outcome::Win { .. }) } else { attacker.attack >= 1500 };
    Some(foes.is_empty() || foes.iter().any(beats))
}

impl Pilot {
    /// Who takes the Mane's 3000 for one attack: the one who fights worst,
    /// for the last points or over a monster nobody else beats.
    fn maned(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        if !ctx.main1() || !t.has(ChoiceKind::EnterBattle) {
            return None;
        }
        let fighters: Vec<&CardView> = face_up(&ctx).into_iter().filter(|c| naturia(&ctx, c) && ctx.can_attack(c) && c.attack < 3000 && !matches!(ctx.canonical(c.code.unwrap_or(0)), BEAST | BARKION | BAMBOO)).collect();
        let weakest = fighters.iter().min_by_key(|c| c.attack)?;
        let total: i32 = fighters.iter().map(|c| c.attack.max(0)).sum();
        let foes = ctx.monsters(ctx.opp);
        let target = foes.iter().filter(|c| c.position.face_up).map(|c| ctx.battle_stat(c)).filter(|s| *s < 3000).max();
        let wins = foes.is_empty() && total - weakest.attack.max(0) + 3000 >= ctx.opp_lp();
        (wins || target.is_some_and(|s| s >= ctx.my_best_attack().max(1600))).then_some(weakest.at)
    }

    /// Their Traps are out of the way for a turn's attacks that are worth it.
    fn barked(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let attack: i32 = face_up(&ctx).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack.max(0)).sum();
        ctx.main1() && t.has(ChoiceKind::EnterBattle) && !ctx.set_backrow(ctx.opp).is_empty() && (attack >= 3000 || attack >= ctx.opp_lp() || attack >= 2200 && ctx.monsters(ctx.opp).len() <= 1 && ctx.my_best_attack() > ctx.opp_best_attack())
    }

    /// Cards that lie face-up for a reason: put down as soon as it is there.
    fn lasting(&self, t: &Turn, code: u32) -> bool {
        let ctx = t.ctx;
        if ctx.face_up_on_field(ctx.me, code) {
            return false;
        }
        match code {
            FOREST | SANCTUARY | WORLD_TREE => true,
            GAIA_POWER => face_up(&ctx).iter().any(|c| earth(&ctx, c)) || ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0),
            NEGLECT => ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).race & races::INSECT != 0),
            COLOSSEUM => mirror(&ctx) && others(&ctx, MOSQUITO) > 0,
            _ => false,
        }
    }
}

impl Strategy for Pilot {
    /// Monster Reborn waits for a body that is worth it.
    fn saves_reborn(&self) -> bool {
        true
    }

    fn flips_for_synchro(&self) -> bool {
        true
    }
    fn patient(&self) -> bool {
        true
    }
    /// No third body into a card that destroys them all.
    fn holds_back(&self) -> bool {
        true
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            EXTERIO => 4500,
            BAMBOO => 3000,
            BEAST => 3400,
            BARKION => 3300,
            LANDOISE => 2900,
            LEODRAKE => 3200,
            CLIFF => 1200,
            LADYBUG | BULB => 300,
            MOSQUITO => 2600,
            BEANS => 1400,
            COSMOBEET => 1900,
            HORNEEDLE => 2100,
            MANTIS => 2000,
            WHITE_OAK => 1700,
            ROSEWHIP => 1700,
            DRAGONFLY => 1200 + 200 * ctx.graveyard(ctx.me).iter().filter(|c| naturia(ctx, c)).count() as i32,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [FOREST, SANCTUARY, WORLD_TREE, NEGLECT, GAIA_POWER, COLOSSEUM] {
            if self.lasting(t, code) {
                if let Some(i) = t.activate(code) {
                    return t.pick(i);
                }
            }
        }
        if !ctx.face_up_on_field(ctx.me, FOREST) && !ctx.in_hand(FOREST) {
            if let Some(i) = t.activate(TERRAFORMING) {
                return t.pick(i);
            }
        }
        // Both have fallen, or one has: Exterio does the work of the two.
        let below = |code| ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, code));
        if below(BEAST) || below(BARKION) {
            if let Some(i) = t.activate(MIRACLE_SYNCHRO) {
                return t.pick(i);
            }
        }
        // A body that no Summon is spent on, when a Tuner is there for it.
        let tuner_up = face_up(&ctx).iter().any(|c| ctx.view_data(c).is_tuner() && wanted(&ctx, c.level + 4, earth(&ctx, c)));
        let tuner_soon = t.has(ChoiceKind::NormalSummon) && tuner_in_hand(&ctx, 4);
        let open = ctx.monsters(ctx.opp).is_empty();
        if ctx.main1() || tuner_up || tuner_soon {
            if tuner_up || tuner_soon || open || ctx.in_hand(ROCK) || ctx.opp_best_attack() < 1600 {
                if let Some(i) = t.activate(APOPHIS) {
                    return t.pick(i);
                }
            }
        }
        // Bulb and Fertilizer bring a Tuner or a body for one.
        if let Some(i) = t.activate_from(BULB, Location::Graveyard) {
            if connects(&ctx, BULB) {
                return t.pick(i);
            }
        }
        // The mirror: Mosquito first, then the one who fights.
        if let Some(i) = t.activate(ONE_FOR_ONE) {
            let spare = ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && !matches!(c.code.map(|c| ctx.canonical(c)), Some(MOSQUITO)));
            if spare && !mirror(&ctx) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(GRACEFUL) {
            let grave = ctx.graveyard(ctx.me);
            let find = |code: u32| grave.iter().find(|c| ctx.is(c, code)).map(|c| c.at);
            let aim = if !mirror(&ctx) { find(MOSQUITO).filter(|_| others(&ctx, MOSQUITO) > 0 || t.has(ChoiceKind::NormalSummon)) } else { find(BEANS) }
                .or_else(|| find(COSMOBEET).filter(|_| connects(&ctx, COSMOBEET)));
            if let Some(at) = aim {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if mirror(&ctx) && ctx.main1() && !ctx.monsters(ctx.opp).is_empty() {
            let fighter = |code: u32| face_up(&ctx).into_iter().find(|c| ctx.is(c, code) && ctx.can_attack(c)).map(|c| c.at);
            if let Some(at) = fighter(BEANS).or_else(|| fighter(CLIFF)).or_else(|| face_up(&ctx).into_iter().find(|c| naturia(&ctx, c) && !ctx.is(c, MOSQUITO) && ctx.can_attack(c)).map(|c| c.at)) {
                if let Some(i) = t.activate(MIST_BODY) {
                    return t.pick_targeting(i, vec![at]);
                }
            }
            if others(&ctx, MOSQUITO) > 0 {
                if let Some(i) = t.activate(ATTACK_ORDERS) {
                    return t.pick(i);
                }
            }
        }
        // 3000 for one attack: the one who fights worst takes it.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) {
            if let Some(at) = self.maned(t) {
                if let Some(i) = t.activate(MANE) {
                    return t.pick_targeting(i, vec![at]);
                }
            }
            if self.barked(t) {
                if let Some(i) = t.activate(BARK) {
                    return t.pick(i);
                }
            }
        }
        // Lonefire gives the garden's biggest.
        if let Some(i) = t.activate_from(LONEFIRE, Location::MonsterZone) {
            return t.pick(i);
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // No Normal Summon in the turn it is used, so it comes after one is
        // out of the question.
        if let Some(i) = t.activate(FERTILIZER) {
            let grave = ctx.graveyard(ctx.me);
            let score = |c: &&CardView| match ctx.canonical(c.code.unwrap_or(0)) {
                GIGAPLANT => 2400,
                BAMBOO => 2000,
                COSMOBEET if connects(&ctx, COSMOBEET) => 3000,
                CHERRIES if connects(&ctx, CHERRIES) => 3100,
                _ => ctx.view_data(c).attack,
            };
            let best = grave.into_iter().filter(|c| ctx.view_data(c).race & races::PLANT != 0).max_by_key(score);
            if let Some(card) = best {
                return t.pick_targeting(i, vec![card.at]);
            }
        }
        None
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        match (choice.kind, code) {
            // Another turn's Summon is dearer than an ordinary body back.
            (ChoiceKind::Activate, FERTILIZER) => t.planning() && choice.at().is_some_and(|at| at.location == Location::SpellTrapZone) && t.has(ChoiceKind::NormalSummon) && ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0),
            (ChoiceKind::Activate, FOREST | SANCTUARY | GAIA_POWER) => choice.at().is_some_and(|at| at.location == Location::Hand) && ctx.face_up_on_field(ctx.me, code),
            (ChoiceKind::Activate, MANE) => self.maned(t).is_none(),
            (ChoiceKind::Activate, BARK) => !self.barked(t),
            (ChoiceKind::Activate, COLOSSEUM) => !self.lasting(t, COLOSSEUM),
            (ChoiceKind::Activate, LADYBUG) => choice.at().is_some_and(|at| at.location == Location::MonsterZone),
            _ => false,
        }
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let data = ctx.data(code);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let threat = ctx.opp_best_attack();
        let open = ctx.monsters(ctx.opp).is_empty();
        let desperate = ctx.monsters(ctx.me).is_empty() && ctx.opp_attack_potential() * 2 >= ctx.my_lp();
        let spare = |except: u32| {
            let hand = ctx.hand();
            hand.iter().filter(|c| naturia(&ctx, c) && !ctx.is(c, except)).count() + hand.iter().filter(|c| ctx.is(c, except)).count().saturating_sub(1)
        };
        if up && data.tributes() == 0 && code != LADYBUG && connects(&ctx, code) {
            return Some(Some(4500.0 + data.attack as f64 / 10.0));
        }
        let naturia_up = face_up(&ctx).into_iter().filter(|c| naturia(&ctx, c)).count();
        Some(match (up, code) {
            (true, BAMBOO) => {
                let body = ctx.monsters(ctx.me).into_iter().any(|c| naturia(&ctx, c) && !ctx.view_data(c).is_extra() && !ctx.is(c, BAMBOO));
                (body && !ctx.face_up_on_field(ctx.me, BAMBOO)).then_some(5500.0)
            }
            (false, BAMBOO | HYDRANGEA | GIGAPLANT) => None,
            // Free, when the opponent Summons.
            (_, COSMOBEET) => (!up && desperate).then_some(300.0),
            (true, MOSQUITO) => (others(&ctx, MOSQUITO) > 0 && !mirror(&ctx)).then_some(4400.0),
            (false, MOSQUITO) => desperate.then_some(100.0),
            (true, _) if mirror(&ctx) && !open && data.in_set(NATURIA) && others(&ctx, MOSQUITO) == 0 => Some(match code {
                BEANS => 4300.0,
                CLIFF => 4200.0,
                _ => 4000.0 - data.attack as f64 / 10.0,
            }),
            (true, PUMPKIN) if !open && spare(PUMPKIN) > 0 => Some(if tuner_in_hand(&ctx, 4) { 4400.0 } else { 3300.0 }),
            (true, MANTIS) => Some(if spare(MANTIS) > 0 { 2700.0 } else if threat <= 1700 { 2000.0 } else { 1300.0 }),
            (false, MANTIS | HORNEEDLE | SPIDERFANG) => (threat > 2200 && spare(MANTIS) == 0).then_some(1000.0),
            (true, HORNEEDLE) => Some(if naturia_up > 0 { 2650.0 } else { 2300.0 }),
            // He fights a monster a little bigger and brings the next one;
            // before a much bigger one he lies down.
            (true, CLIFF) => Some(if open || threat <= 2400 && ctx.my_lp() > 3000 { 2250.0 } else { return Some(None) }),
            (false, CLIFF) => (!open && (threat > 2400 || ctx.my_lp() <= 3000)).then_some(1900.0),
            (true, FRUITFLY) => (naturia_up > 0 && !open).then_some(2500.0),
            (true, VEIN | TULIP | CHERRIES | STINKBUG | SUNFLOWER | ANTJAW | LADYBUG | BULB) => (open && ctx.monsters(ctx.me).is_empty() && ctx.obs.turn > 1 && data.attack >= 400).then_some(200.0),
            (false, CHERRIES) => Some(1600.0),
            (false, LADYBUG | VEIN | SUNFLOWER | ANTJAW | TULIP | STINKBUG | BULB) => desperate.then_some(150.0),
            (true, ROSEWHIP) => None,
            (false, ROSEWHIP) => Some(1250.0),
            (false, BEANS) => Some(1400.0),
            (true, BEANS) => None,
            (false, ROCK) => Some(500.0),
            _ => return None,
        })
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = |code| ctx.face_up_on_field(ctx.me, code);
        let set = ctx.set_backrow(ctx.opp).len();
        let threat = ctx.opp_best_attack();
        Some(Some(match code {
            BEAST if up(BEAST) => 2300.0,
            BEAST => 3700.0 + if threat > 2200 { -500.0 } else { 0.0 },
            BARKION if up(BARKION) => 2600.0,
            BARKION => 3500.0 + 200.0 * set.min(3) as f64,
            LANDOISE => {
                if !ctx.hand().iter().any(|c| ctx.view_data(c).is_spell()) { 2500.0 } else { 3300.0 }
            }
            LEODRAKE => 3300.0,
            BLACK_ROSE => {
                // She clears the field: ours goes too, but for the materials.
                let theirs = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
                let ours = (ctx.monsters(ctx.me).len() + ctx.spell_traps(ctx.me).len()).saturating_sub(2);
                if theirs >= ours + 2 && theirs >= 3 { 4200.0 } else { return Some(None) }
            }
            SCRAP_DRAGON => 3600.0,
            _ => return None,
        }))
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        // Under Bamboo Shoot nothing is made of him.
        if choice.at().is_some_and(|at| at.location == Location::Extra) && ctx.face_up_on_field(ctx.me, BAMBOO) {
            let level = ctx.data(code).level;
            let rest: Vec<&CardView> = face_up(&ctx).into_iter().filter(|c| !ctx.is(c, BAMBOO)).collect();
            if !rest.iter().any(|a| rest.iter().any(|b| a.at != b.at && ctx.view_data(a).is_tuner() && !ctx.view_data(b).is_tuner() && a.level + b.level == level)) {
                return Some(false);
            }
        }
        None
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        if matches!(code, ROSEWHIP | BEANS | ROCK | FRUITFLY) && !(mirror(&ctx) && code == BEANS) && !(ctx.my_turn() && ctx.monsters(ctx.opp).is_empty()) {
            return Some(Position::FACE_UP_DEFENSE);
        }
        if ctx.my_turn() && matches!(code, BEAST | BARKION | CLIFF) {
            return Some(Position::FACE_UP_ATTACK);
        }
        None
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = t.ctx;
        // Under the mirror ATK is no reason to sit down.
        !(card.position.attack && mirror(&ctx) && naturia(&ctx, card)) && !(card.position.face_up && ctx.is(card, ROSEWHIP) && !ctx.monsters(ctx.opp).is_empty())
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let attackers: Vec<(usize, &CardView)> = t
            .choices()
            .filter(|(i, c)| c.kind == ChoiceKind::Attack && t.fresh(*i))
            .filter_map(|(i, c)| c.at().and_then(|at| ctx.card(at)).map(|v| (i, v)))
            .collect();
        let foes: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).collect();
        if mirror(&ctx) && !foes.is_empty() {
            // The weakest into the strongest: the difference is theirs to pay.
            let strong = foes.iter().max_by_key(|c| if c.position.attack { c.attack } else { c.defense })?;
            let stat = if strong.position.attack { strong.attack } else { strong.defense };
            let order = |c: &CardView| match c.code.map(|c| ctx.canonical(c)) {
                Some(BEANS) => 0,
                Some(DRAGONFLY) if stat >= 2000 => 1,
                Some(CLIFF) => 2,
                _ => 3,
            };
            let mut mine: Vec<(usize, &CardView)> = attackers.iter().copied().filter(|(_, c)| naturia(&ctx, c) && !ctx.is(c, MOSQUITO)).collect();
            mine.sort_by_key(|(_, c)| (order(c), c.attack));
            for (i, c) in mine {
                let damage = stat - c.attack;
                let kept = order(c) < 2 && c.battles == 0;
                let last = damage >= ctx.opp_lp();
                if last || damage > 0 && (kept || order(c) == 2 && damage >= 300 || damage >= 1500 && !ctx.view_data(c).is_extra()) {
                    return t.pick_targeting(i, vec![strong.at]);
                }
            }
        }
        if let Some((i, target)) = tactics::plan_attack(self, t) {
            return t.pick_targeting(i, target.into_iter().collect());
        }
        // Cliff and Giant Rat fall against something a little bigger, and
        // what they bring still attacks or is a Synchro's other half.
        if ctx.my_lp() > 3000 {
            for (i, c) in &attackers {
                if !matches!(c.code.map(|c| ctx.canonical(c)), Some(CLIFF | GIANT_RAT)) || ctx.effects_drained() && ctx.is(c, CLIFF) {
                    continue;
                }
                let target = foes.iter().filter(|f| f.position.attack && f.attack >= c.attack && f.attack - c.attack <= 1000).min_by_key(|f| f.attack);
                if let Some(f) = target {
                    return t.pick_targeting(*i, vec![f.at]);
                }
            }
        }
        // No attack is left that is worth it: the spent ones, and the Tuner too
        // small for one, attack again as one.
        if !ctx.main1() {
            if let Some(i) = t.activate(URGENT_TUNING) {
                let own = face_up(&ctx);
                let makes = own.iter().any(|a| ctx.view_data(a).is_tuner() && own.iter().any(|b| !ctx.view_data(b).is_tuner() && !ctx.view_data(b).is_extra() && wanted(&ctx, a.level + b.level, earth(&ctx, a) && earth(&ctx, b))));
                if makes {
                    return t.pick(i);
                }
            }
        }
        None
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // Equal ATK: Cliff is glad of it.
        (ctx.is(attacker, CLIFF) && target.position.face_up && target.position.attack && target.attack == attacker.attack && !ctx.effects_drained())
            .then_some(Outcome::Win { trick: false })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let theirs = !ctx.my_turn();
        let link = match t.hostile_top() {
            Hostile::Link(link) => Some(link),
            _ => None,
        };
        let summoned: Vec<&CardView> = ctx.obs.event_cards.iter().filter(|(at, _)| at.controller == ctx.opp).filter_map(|(at, _)| ctx.card(*at)).collect();
        let worst = summoned.iter().map(|c| ctx.threat(c)).max().unwrap_or(0);
        let own = face_up(&ctx);
        let cheapest = own.iter().filter(|c| naturia(&ctx, c) && c.at != at).map(|c| price(&ctx, ctx.canonical(c.code.unwrap_or(0)), true)).fold(f64::MAX, f64::min);
        Some(match code {
            CLIFF | COSMOBEET | WHITE_OAK | RAGWEED | ANTJAW | CHERRIES | ROCK | BEANS | LADYBUG | PUMPKIN | GIANT_RAT => Response::new(120.0),
            MANTIS => {
                let hand = ctx.hand().into_iter().filter(|c| naturia(&ctx, c)).map(|c| price(&ctx, ctx.canonical(c.code.unwrap_or(0)), false)).fold(f64::MAX, f64::min);
                if worst >= 1500 || worst as f64 > hand + 300.0 { Response::new(110.0) } else { Response::no() }
            }
            HORNEEDLE => {
                if worst as f64 >= cheapest.min(2500.0) + 100.0 && worst >= 1300 { Response::new(105.0) } else { Response::no() }
            }
            // Two of ours for one of theirs: for a card that takes more, or
            // where the Forest and a body that is worth nothing pay for it.
            VEIN | SUNFLOWER => {
                let paid = ctx.face_up_on_field(ctx.me, FOREST) && cheapest <= 1000.0;
                let big = link.is_some_and(|l| SWEEPERS.contains(&ctx.canonical(l.code)) || l.targets.iter().any(|at| at.controller == ctx.me && ctx.card(*at).is_some_and(|c| ctx.view_data(c).is_extra())));
                if big || paid { Response::new(75.0) } else { Response::no() }
            }
            BEAST => {
                if link.is_some_and(|l| ctx.data(l.code).is_spell()) && ctx.deck_size(ctx.me) > 6 { Response::new(95.0) } else { Response::no() }
            }
            BARKION => {
                if link.is_some_and(|l| ctx.data(l.code).is_trap()) { Response::new(95.0) } else { Response::no() }
            }
            LANDOISE => {
                if link.is_some_and(|l| ctx.data(l.code).is_monster()) { Response::new(90.0) } else { Response::no() }
            }
            EXTERIO => {
                if link.is_some_and(|l| !ctx.data(l.code).is_monster()) && ctx.deck_size(ctx.me) > 4 { Response::new(96.0) } else { Response::no() }
            }
            STINKBUG => match ctx.incoming_attack() {
                Some((attacker, target)) if ctx.attack_hurts(attacker, target) => Response::new(70.0),
                _ => Response::no(),
            },
            APOPHIS if theirs => {
                let threatened = own.is_empty() && !ctx.monsters(ctx.opp).is_empty() && matches!(ctx.phase(), Some(Phase::Main1));
                if ctx.in_hand(ROCK) || threatened { Response::new(40.0) } else { Response::no() }
            }
            URGENT_TUNING => {
                let level = own.iter().flat_map(|a| own.iter().map(move |b| (a, b))).any(|(a, b)| ctx.view_data(a).is_tuner() && !ctx.view_data(b).is_tuner() && !ctx.view_data(b).is_extra() && wanted(&ctx, a.level + b.level, earth(&ctx, a) && earth(&ctx, b)));
                if theirs && level && ctx.incoming_attack().is_some() { Response::new(85.0) } else { Response::no() }
            }
            // The one who falls anyway is the price.
            KUROGANE => {
                let back = ctx.graveyard(ctx.me).into_iter().filter(|c| earth(&ctx, c) && ctx.view_data(c).level <= 4 && ctx.view_data(c).is_monster() && !ctx.is(c, CLIFF)).max_by_key(|c| {
                    let code = ctx.canonical(c.code.unwrap_or(0));
                    match code {
                        MOSQUITO if !mirror(&ctx) => 3000,
                        HORNEEDLE | MANTIS => 2300,
                        COSMOBEET => 2100,
                        _ => ctx.view_data(c).attack,
                    }
                });
                match (back, ctx.incoming_attack()) {
                    (Some(back), Some((attacker, Some(target)))) if theirs && target.at.controller == ctx.me && falls(&ctx, attacker, target) && earth(&ctx, target) && !ctx.is(target, CLIFF) => {
                        Response::targeting(62.0, vec![target.at, back.at])
                    }
                    _ => match (back, link) {
                        (Some(back), Some(link)) => {
                            let doomed = own.iter().find(|c| earth(&ctx, c) && (link.targets.contains(&c.at) || SWEEPERS[..3].contains(&ctx.canonical(link.code)) && ctx.data(link.code).is_spell() && !matches!(ctx.canonical(link.code), 19613556)));
                            match doomed {
                                Some(card) => Response::targeting(62.0, vec![card.at, back.at]),
                                None => Response::no(),
                            }
                        }
                        _ => Response::no(),
                    },
                }
            }
            LAIR_WIRE => {
                let best = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.targetable(c, true)).max_by_key(|c| ctx.threat(c));
                let hurts = ctx.incoming_attack().is_some_and(|(a, target)| ctx.attack_hurts(a, target));
                match best {
                    Some(card) if ctx.threat(card) >= 2300 || hurts && ctx.threat(card) >= 1500 => Response::targeting(58.0, vec![card.at]),
                    _ => Response::no(),
                }
            }
            ADHESION => {
                if summoned.iter().any(|c| c.position.face_up && c.attack >= 1700) { Response::new(60.0) } else { Response::no() }
            }
            NEGLECT => match ctx.incoming_attack() {
                Some((attacker, target)) if theirs && ctx.attack_hurts(attacker, target) => Response::new(60.0),
                _ => Response::no(),
            },
            STAUNCH => {
                if mirror(&ctx) && others(&ctx, MOSQUITO) > 0 && theirs {
                    let target = own.iter().filter(|c| naturia(&ctx, c) && !ctx.is(c, MOSQUITO)).min_by_key(|c| (!ctx.is(c, BEANS), c.attack))?;
                    Response::targeting(70.0, vec![target.at])
                } else {
                    Response::no()
                }
            }
            ATTACK_ORDERS => {
                if mirror(&ctx) && others(&ctx, MOSQUITO) > 0 && ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up) { Response::new(45.0) } else { Response::no() }
            }
            GRACEFUL if theirs => {
                let grave = ctx.graveyard(ctx.me);
                let find = |code: u32| grave.iter().find(|c| ctx.is(c, code)).map(|c| c.at);
                let aim = if !mirror(&ctx) { find(MOSQUITO).filter(|_| others(&ctx, MOSQUITO) > 0) } else { find(BEANS).filter(|_| others(&ctx, MOSQUITO) == 0) };
                match aim {
                    Some(at) if ctx.incoming_attack().is_some() || ctx.phase() == Some(Phase::End) => Response::targeting(50.0, vec![at]),
                    _ => Response::no(),
                }
            }
            _ => return None,
        })
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            // Nothing to wait for on the field.
            MANE | BARK => Some(false),
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        if let Some(on) = goes_on(t) {
            return Some(on);
        }
        matches!(t.decision.subject.map(|c| t.ctx.canonical(c)), Some(CLIFF | COSMOBEET | ANTJAW | CHERRIES | LADYBUG | FOREST | SANCTUARY)).then_some(true)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let data = ctx.data(code);
        let on_field = member.at.location == Location::MonsterZone;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let gain = |code: u32| -> f64 {
            let have = |code: u32| ctx.in_hand(code) || ctx.face_up_on_field(ctx.me, code);
            let body = data.attack as f64;
            match code {
                MOSQUITO if !mirror(&ctx) => 4600.0,
                BEANS if mirror(&ctx) => 4300.0,
                BEANS => 1500.0,
                _ if connects(&ctx, code) => 4000.0 + body / 10.0,
                COSMOBEET if !ctx.in_hand(COSMOBEET) => 2700.0,
                CLIFF => 2500.0,
                HORNEEDLE => 2600.0 - if have(HORNEEDLE) { 300.0 } else { 0.0 },
                MANTIS => 2550.0 - if have(MANTIS) { 300.0 } else { 0.0 },
                RAGWEED => 1300.0,
                ROSEWHIP => 2000.0,
                VEIN => 1700.0,
                LADYBUG => 600.0,
                _ => body,
            }
        };
        match t.decision.hint {
            // Each Cliff brings the next one: three bodies for a card, and the last fetches what is wanted.
            Hint::SpecialSummon if member.at.location == Location::Deck && code == CLIFF && source == Some(CLIFF) => Some(4900.0),
            Hint::SpecialSummon | Hint::AddToHand | Hint::Summon if data.is_monster() => {
                if data.in_set(NATURIA) || code == GIANT_RAT || code == BULB {
                    // From the hand by Pumpkin: what makes a Synchro Monster
                    // now, or the biggest body.
                    if source == Some(PUMPKIN) {
                        return Some(if connects(&ctx, code) { 5000.0 + data.attack as f64 / 10.0 } else if code == BAMBOO { 2600.0 } else { gain(code).min(2700.0) });
                    }
                    if source == Some(WHITE_OAK) {
                        return Some(match code {
                            COSMOBEET => 3000.0,
                            CLIFF | HORNEEDLE | MANTIS => 2500.0,
                            _ => 1000.0,
                        });
                    }
                    return Some(gain(code));
                }
                None
            }
            Hint::Release | Hint::Tribute | Hint::Discard | Hint::ToGraveyard | Hint::SynchroMaterial => {
                if member.at.location == Location::Deck {
                    return None;
                }
                if data.is_monster() || data.in_set(NATURIA) {
                    return Some(-price(&ctx, code, on_field));
                }
                None
            }
            Hint::Banish if member.at.location == Location::Graveyard => Some(match code {
                BEAST | BARKION if ctx.in_hand(MIRACLE_SYNCHRO) => -4000.0,
                LADYBUG | BULB => -3000.0,
                GIGAPLANT | COSMOBEET | CHERRIES => -1500.0,
                _ if data.is_monster() => -300.0 - data.attack as f64 / 10.0,
                _ => -10.0,
            }),
            _ => None,
        }
    }
}
