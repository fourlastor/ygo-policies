//! Cards many decks share, played the same way everywhere.  A deck can veto a
//! staple with [`Strategy::allow_staple`] or take it over in its own hooks.

use crate::agent::{self, Hostile, Response, Strategy, Turn};
use crate::cards::attributes;
use crate::ctx::Ctx;
use crate::model::{CardRef, CardView, ChainLink, Choice, ChoiceKind, Location, Phase};
use crate::projection::{self, Use};

pub const MYSTICAL_SPACE_TYPHOON: u32 = 5318639;
pub const GIANT_TRUNADE: u32 = 42703248;
pub const HEAVY_STORM: u32 = 19613556;
pub const COLD_WAVE: u32 = 60682203;
pub const DARK_HOLE: u32 = 53129443;
pub const RAIGEKI: u32 = 12580477;
pub const BOOK_OF_MOON: u32 = 14087893;
pub const ALLURE_OF_DARKNESS: u32 = 1475311;
pub const POT_OF_DUALITY: u32 = 98645731;
pub const MONSTER_REBORN: u32 = 83764718;
pub const CALL_OF_THE_HAUNTED: u32 = 97077563;
pub const PREMATURE_BURIAL: u32 = 70828912;
pub const TRAP_HOLE: u32 = 4206964;
pub const BOTTOMLESS_TRAP_HOLE: u32 = 29401950;
pub const TORRENTIAL_TRIBUTE: u32 = 53582587;
pub const MIRROR_FORCE: u32 = 44095762;
pub const DIMENSIONAL_PRISON: u32 = 70342110;
pub const THREATENING_ROAR: u32 = 36361633;
pub const SEVEN_TOOLS: u32 = 3819470;
pub const SWORDS_OF_REVEALING_LIGHT: u32 = 72302403;
pub const GRAVITY_BIND: u32 = 85742772;
pub const WALL_OF_REVEALING_LIGHT: u32 = 17078030;
pub const MORPHTRONIC_BIND: u32 = 85101228;
/// Attackers are stuck in Defense Position for a turn: half the attacks.
pub const SPIDER_WEB: u32 = 69408987;
pub const MESSENGER_OF_PEACE: u32 = 44656491;
pub const LEVEL_LIMIT_AREA_B: u32 = 3136426;
pub const NIGHTMARES_STEELCAGE: u32 = 58775978;
/// Synchros several Extra Decks share: discard N, bounce N of theirs.
pub const BRIONAC: u32 = 50321796;
/// Destroy 1 card we control and 1 card they control.
pub const SCRAP_DRAGON: u32 = 76774528;
pub const WABOKU: u32 = 12607053;
pub const NEGATE_ATTACK: u32 = 14315573;
pub const DRAINING_SHIELD: u32 = 43250041;
pub const SAKURETSU_ARMOR: u32 = 56120475;
pub const MAGIC_CYLINDER: u32 = 62279055;
pub const SOLEMN_WARNING: u32 = 84749824;
/// What Solemn Warning costs, in Life Points.
pub const SOLEMN_WARNING_PRICE: i32 = 2000;
pub const SOLEMN_JUDGMENT: u32 = 41420027;
pub const COMPULSORY_EVACUATION_DEVICE: u32 = 94192409;
pub const DUST_TORNADO: u32 = 60082869;
pub const TRAP_DUSTSHOOT: u32 = 64697231;
pub const EFFECT_VEILER: u32 = 97268402;
pub const FORBIDDEN_CHALICE: u32 = 25789292;
pub const SHRINK: u32 = 55713623;
pub const ENEMY_CONTROLLER: u32 = 98045062;
pub const SMASHING_GROUND: u32 = 97169186;
pub const SHIELD_CRUSH: u32 = 30683373;
pub const BRAIN_CONTROL: u32 = 87910978;
pub const POT_OF_AVARICE: u32 = 67169062;
pub const DOUBLE_SUMMON: u32 = 43422537;
pub const LIGHTNING_VORTEX: u32 = 69162969;
/// From the hand, after an attack leaves us with no cards.
pub const GORZ: u32 = 44330098;
/// Removal the opponent may play: what Solemn Judgment weighs (see `taken_by`).
const FISSURE: u32 = 66788016;
const HAMMER_SHOT: u32 = 26412047;
const ICARUS_ATTACK: u32 = 53567095;
pub const RAIGEKI_BREAK: u32 = 4178474;
const SOUL_TAKER: u32 = 81510157;
const TRIBUTE_TO_THE_DOOMED: u32 = 79759861;
const OFFERINGS_TO_THE_DOOMED: u32 = 19230407;
const MYSTIC_BOX: u32 = 25774450;
const TWISTER: u32 = 45939841;
const KARMA_CUT: u32 = 71587526;
const NOBLEMAN_OF_CROSSOUT: u32 = 71044499;
const PHOENIX_WING_WIND_BLAST: u32 = 63356631;

/// Spells and Traps whose Special Summon is not worth a Solemn Warning:
/// Scapegoat, Fires of Doomsday, Ojama Trio, One for One, Emergency Teleport.
pub const SMALL_SUMMONS: &[u32] = &[73915051, 46173679, 29843091, 2295440, 67723438];

/// Continuous cards that keep the other player from attacking: a stall
/// deck's win condition, so they are the first thing to remove.
pub const ATTACK_LOCKS: &[u32] = &[
    SWORDS_OF_REVEALING_LIGHT,
    GRAVITY_BIND,
    WALL_OF_REVEALING_LIGHT,
    MORPHTRONIC_BIND,
    SPIDER_WEB,
    MESSENGER_OF_PEACE,
    LEVEL_LIMIT_AREA_B,
    NIGHTMARES_STEELCAGE,
];

pub fn value(code: u32) -> Option<i32> {
    Some(match code {
        DARK_HOLE | RAIGEKI | HEAVY_STORM => 2400,
        MONSTER_REBORN => 2100,
        MIRROR_FORCE | TORRENTIAL_TRIBUTE => 1800,
        BOTTOMLESS_TRAP_HOLE | DIMENSIONAL_PRISON | CALL_OF_THE_HAUNTED | PREMATURE_BURIAL => 1600,
        BOOK_OF_MOON => 1550,
        MYSTICAL_SPACE_TYPHOON => 1400,
        TRAP_HOLE | POT_OF_DUALITY => 1300,
        ALLURE_OF_DARKNESS => 1200,
        THREATENING_ROAR => 1100,
        SEVEN_TOOLS | GIANT_TRUNADE => 1000,
        COLD_WAVE => 900,
        SOLEMN_JUDGMENT => 1900,
        SOLEMN_WARNING => 1800,
        MAGIC_CYLINDER => 1700,
        BRAIN_CONTROL => 1600,
        SAKURETSU_ARMOR | COMPULSORY_EVACUATION_DEVICE | SMASHING_GROUND | ENEMY_CONTROLLER => 1500,
        DUST_TORNADO => 1300,
        DRAINING_SHIELD | NEGATE_ATTACK | EFFECT_VEILER | SHRINK | SHIELD_CRUSH | POT_OF_AVARICE => 1200,
        WABOKU => 1100,
        TRAP_DUSTSHOOT => 1000,
        DOUBLE_SUMMON => 900,
        _ => return None,
    })
}

pub fn is_revival(code: u32) -> bool {
    matches!(code, MONSTER_REBORN | CALL_OF_THE_HAUNTED | PREMATURE_BURIAL)
}

/// Staple spells/traps we would activate in our own Main Phase.
pub fn main_phase<S: Strategy + ?Sized>(s: &S, t: &mut Turn) -> Option<usize> {
    let ctx = t.ctx;
    let (me, opp) = (ctx.me, ctx.opp);
    // Not into a monster whose controller negates it for free every time.
    let usable = |t: &Turn, code: u32| -> Option<usize> {
        if s.allow_staple(t, code) && !ctx.wasted(code) {
            t.activate(code).filter(|i| !(ctx.valley() && from_graveyard(t, t.choice(*i))))
        } else {
            None
        }
    };
    let my_monsters = ctx.monsters(me);
    let opp_monsters = ctx.monsters(opp);
    let hand_monsters = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster()).count();

    // 0. The opponent's attack lock stalls us out: break it whatever it
    // costs -- but never our own locks with it.
    let locks = ctx.attack_locks();
    if !locks.is_empty() && (!my_monsters.is_empty() || hand_monsters > 0) {
        if let Some(i) = usable(t, MYSTICAL_SPACE_TYPHOON) {
            return t.pick_targeting(i, refs(&locks));
        }
        // These two hit both sides.
        if ctx.own_attack_locks().is_empty() {
            if let Some(i) = usable(t, HEAVY_STORM) {
                return t.pick(i);
            }
            if let Some(i) = usable(t, GIANT_TRUNADE) {
                return t.pick(i);
            }
        }
    }

    // 1. Clear the opponent's backrow before we commit to attacks.
    if let Some(i) = clear_backrow(s, t) {
        return Some(i);
    }
    // 1b. A face-up Spell/Trap their deck runs on (Toon World, Necrovalley...).
    if let Some(key) = key_spell_traps(&ctx).first() {
        if let Some(i) = usable(t, MYSTICAL_SPACE_TYPHOON) {
            return t.pick_targeting(i, vec![key.at]);
        }
    }

    // 2. Wipe a board we cannot beat.
    if !opp_monsters.is_empty() {
        let my_strength = ctx.field_strength(me);
        if let Some(i) = usable(t, RAIGEKI) {
            if ctx.swept_strength(RAIGEKI) >= 1500 {
                return t.pick(i);
            }
        }
        if let Some(i) = usable(t, DARK_HOLE) {
            let outclassed = ctx.opp_best_attack() > ctx.my_best_attack();
            // One Set monster, and nothing in our hand to attack for it: it
            // would be a card for a card, and theirs the next move.
            let lone_set = (s.patient() || crate::trial::on("hole-set")) && opp_monsters.len() == 1 && !opp_monsters[0].known() && {
                let ready: i32 = my_monsters.iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
                let next = t.choices().filter(|(_, c)| c.kind == ChoiceKind::NormalSummon).filter_map(|(_, c)| c.code()).map(|c| ctx.data(c).attack).max().unwrap_or(0);
                !ctx.main1() || ready + next < 1500
            };
            let battle_does_it = lone_set;
            let worth_it = if crate::trial::on("project-main") {
                projection::gain(s, t, &[], Use::Everything, 0) > agent::value(s, &ctx, Some(DARK_HOLE), None) * 8 / 10
            } else {
                let ours = if s.holds_back() && !my_monsters.is_empty() { my_strength + 1200 } else { my_strength };
                ours <= ctx.swept_strength(DARK_HOLE) && (opp_monsters.len() >= 2 || outclassed || my_monsters.is_empty())
            };
            if !battle_does_it && worth_it {
                return t.pick(i);
            }
        }
        if ctx.main1() && !my_monsters.is_empty() {
            if let Some(i) = usable(t, BOOK_OF_MOON) {
                // Flip a face-up monster that walls our whole team.
                let best = ctx.my_best_attack();
                let wall = opp_monsters
                    .iter()
                    .filter(|c| c.position.face_up && c.position.attack && c.attack >= best && c.defense < best)
                    .filter(|c| ctx.reaches(c, BOOK_OF_MOON, true, false))
                    .max_by_key(|c| c.attack);
                if let Some(w) = wall {
                    return t.pick_targeting(i, vec![w.at]);
                }
            }
        }
    }

    // 2b. Synchro removal: always one of their cards, paid with one of ours.
    let their_best = |by: u32, destroys: bool| {
        ctx.monsters(opp)
            .into_iter()
            .chain(ctx.spell_traps(opp))
            .filter(|c| ctx.reaches(c, by, true, destroys))
            .max_by_key(|c| ctx.threat(c))
    };
    // Brionac: discard our cheapest card, bounce their best.
    if let Some(target) = their_best(BRIONAC, false) {
        if let Some(i) = usable(t, BRIONAC) {
            let cheapest = ctx.hand().iter().map(|c| agent::value(s, &ctx, c.code, None)).min();
            if cheapest.map_or(false, |v| v < ctx.threat(target)) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
    }
    // Scrap Dragon: our cheapest card on the field for their best.
    if let Some(target) = their_best(SCRAP_DRAGON, true) {
        let threat = ctx.threat(target);
        if let Some(i) = usable(t, SCRAP_DRAGON) {
            let cheapest: Option<&CardView> =
                ctx.monsters(me).into_iter().chain(ctx.spell_traps(me)).min_by_key(|c| agent::value(s, &ctx, None, Some(c)));
            if let Some(ours) = cheapest {
                if threat >= 1200 && agent::value(s, &ctx, None, Some(ours)) + 300 < threat {
                    return t.pick_targeting(i, vec![ours.at, target.at]);
                }
            }
        }
    }

    // 2c. One-for-one removal and stalling.
    if let Some(i) = usable(t, SMASHING_GROUND) {
        // It destroys their face-up monster with the highest DEF.
        let highest = ctx.monsters(opp).into_iter().filter(|c| c.position.face_up).max_by_key(|c| c.defense);
        let worth_it = |c: &CardView| {
            if crate::trial::on("project-main") {
                projection::gain(s, t, &[], Use::Takes(c.at), 0) > agent::value(s, &ctx, Some(SMASHING_GROUND), None) * 8 / 10
            } else {
                ctx.sweep_worth(c) >= 1500
            }
        };
        if highest.map_or(false, |c| ctx.reaches(c, SMASHING_GROUND, false, true) && worth_it(c)) {
            return t.pick(i);
        }
    }
    if let Some(i) = usable(t, SHIELD_CRUSH) {
        let wall = ctx
            .monsters(opp)
            .into_iter()
            .filter(|c| !c.position.attack && ctx.reaches(c, SHIELD_CRUSH, true, true))
            .max_by_key(|c| ctx.threat(c));
        if let Some(wall) = wall.filter(|c| ctx.threat(c) >= 1200) {
            return t.pick_targeting(i, vec![wall.at]);
        }
    }
    // Brain Control: borrow their best monster for this turn's attacks.
    if ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.my_lp() > 2000 && ctx.free_monster_zones(me) > 0 {
        if let Some(i) = usable(t, BRAIN_CONTROL) {
            let best = ctx
                .monsters(opp)
                .into_iter()
                .filter(|c| c.position.face_up && !ctx.view_data(c).is_extra() && ctx.reaches(c, BRAIN_CONTROL, true, false))
                .max_by_key(|c| ctx.threat(c));
            if let Some(best) = best.filter(|c| ctx.threat(c) >= 1800) {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
    }
    if !opp_monsters.is_empty() && ctx.opp_best_attack() > ctx.my_best_attack() {
        if let Some(i) = usable(t, SWORDS_OF_REVEALING_LIGHT) {
            return t.pick(i);
        }
    }

    // 3. Card advantage.
    let dark_in_hand = ctx
        .hand()
        .iter()
        .any(|c| {
            let d = ctx.view_data(c);
            d.is_monster() && d.attribute & attributes::DARK != 0
        });
    // The last card of the hand has nothing to lose with it: two cards are
    // seen, and one of them stays when either is a DARK monster.
    let last = ctx.hand().len() == 1;
    if dark_in_hand || last {
        if let Some(i) = usable(t, ALLURE_OF_DARKNESS) {
            return t.pick(i);
        }
    }
    let wants_special = t.has(crate::model::ChoiceKind::SpecialSummon);
    if !ctx.main1() || !wants_special {
        if let Some(i) = usable(t, POT_OF_DUALITY) {
            return t.pick(i);
        }
    }
    if let Some(i) = usable(t, POT_OF_AVARICE) {
        let monsters = ctx.graveyard(me).iter().filter(|c| ctx.view_data(c).is_monster()).count();
        if monsters >= 5 && ctx.deck_size(me) >= 3 {
            return t.pick(i);
        }
    }
    // Double Summon once the Normal Summon is spent and another monster is ready.
    if let Some(i) = usable(t, DOUBLE_SUMMON) {
        let spent = !t.has(ChoiceKind::NormalSummon) && !t.has(ChoiceKind::SetMonster);
        let ready = ctx.hand().iter().any(|c| {
            let d = ctx.view_data(c);
            d.is_monster() && !d.is_extra() && d.tributes() == 0
        });
        if spent && ready && ctx.free_monster_zones(me) > 0 {
            return t.pick(i);
        }
    }
    if let Some(i) = usable(t, MONSTER_REBORN) {
        let best = ctx
            .graveyard(me)
            .into_iter()
            .chain(ctx.graveyard(opp))
            .filter(|c| ctx.view_data(c).is_monster())
            .max_by_key(|c| ctx.view_data(c).attack);
        if let Some(b) = best {
            let ordinary = s.saves_reborn() && !reborn_worth(t, b);
            if !ordinary && (ctx.view_data(b).attack >= 1600 || my_monsters.is_empty()) {
                return t.pick_targeting(i, vec![b.at]);
            }
        }
    }
    None
}

/// Monster Reborn is kept for a monster worth it: a big one or one that does
/// more than attack, one that beats what none of ours does, one whose attack
/// ends the duel, or the only one we can put before their attackers.
fn reborn_worth(t: &Turn, best: &CardView) -> bool {
    let ctx = t.ctx;
    let data = ctx.view_data(best);
    let theirs = ctx.monsters(ctx.opp);
    let ours: i32 = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).map(|c| c.attack.max(0)).sum();
    let wall = theirs.iter().map(|c| ctx.battle_stat(c)).max().unwrap_or(0);
    data.attack >= 2300
        || data.is_extra()
        || (!theirs.is_empty() && wall >= ctx.my_best_attack() && data.attack > wall)
        || (theirs.is_empty() && t.has(ChoiceKind::EnterBattle) && ours + data.attack >= ctx.opp_lp())
        || (ctx.monsters(ctx.me).is_empty() && !theirs.is_empty() && !t.has(ChoiceKind::NormalSummon))
}

/// How much this moment needs a card Pot of Duality shows us: an answer to a
/// monster we do not beat, a monster to Summon when we hold none, and not a
/// third of a kind or a Trap more than we can use.
pub fn needed<S: Strategy + ?Sized>(s: &S, t: &Turn, code: u32) -> f64 {
    let ctx = t.ctx;
    let data = ctx.data(code);
    let hand = ctx.hand();
    let held = hand.iter().filter(|c| ctx.is(c, code)).count();
    let mut score = agent::value(s, &ctx, Some(code), None) - 600 * held as i32;
    if data.is_monster() {
        let ready = hand.iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0).count();
        score += match (ready, ctx.monsters(ctx.me).len()) {
            (0, 0) => 1200,
            (0, _) => 500,
            (1, _) => 0,
            _ => -500,
        };
    } else {
        let unbeaten = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && !battle_takes(t, c));
        if unbeaten {
            score += match code {
                DARK_HOLE | SMASHING_GROUND => 1500,
                DIMENSIONAL_PRISON | MIRROR_FORCE | COMPULSORY_EVACUATION_DEVICE | RAIGEKI_BREAK | ICARUS_ATTACK => 800,
                BOOK_OF_MOON => 500,
                _ => 0,
            };
        }
        let traps = ctx.set_backrow(ctx.me).len() + hand.iter().filter(|c| ctx.view_data(c).is_trap()).count();
        if data.is_trap() && traps >= 3 {
            score -= 600;
        }
    }
    score as f64
}

/// Staples that clear the opponent's backrow before we commit to attacks.
pub fn clear_backrow<S: Strategy + ?Sized>(s: &S, t: &mut Turn) -> Option<usize> {
    let ctx = t.ctx;
    let (me, opp) = (ctx.me, ctx.opp);
    let usable = |t: &Turn, code: u32| -> Option<usize> {
        if s.allow_staple(t, code) && !ctx.wasted(code) { t.activate(code) } else { None }
    };
    let backrow = ctx.set_backrow(opp);
    let can_battle = t.has(crate::model::ChoiceKind::EnterBattle);
    let hand_monsters = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster()).count();
    if !ctx.main1() || !can_battle || (ctx.monsters(me).is_empty() && hand_monsters == 0) {
        return None;
    }
    // Cold Wave also stops us setting our own backrow: only for an attack.
    if !backrow.is_empty() && attack_is_coming(t) {
        if let Some(i) = usable(t, COLD_WAVE) {
            return t.pick(i);
        }
    }
    let my_set = ctx.set_backrow(me).len();
    // Both of these also sweep our own backrow: never over our own locks.
    let own_locks = !ctx.own_attack_locks().is_empty();
    if backrow.len() >= 2 && my_set <= 1 && !own_locks {
        if let Some(i) = usable(t, HEAVY_STORM) {
            return t.pick(i);
        }
    }
    if ctx.spell_traps(opp).len() >= 2 && my_set <= 1 && !own_locks {
        if let Some(i) = usable(t, GIANT_TRUNADE) {
            return t.pick(i);
        }
    }
    if !backrow.is_empty() {
        if let Some(i) = usable(t, MYSTICAL_SPACE_TYPHOON) {
            return t.pick_targeting(i, refs(&backrow));
        }
    }
    None
}

/// Will one of our monsters (on the field, or Normal Summoned from the hand
/// this turn) get damage through this turn on public numbers?
fn attack_is_coming(t: &Turn) -> bool {
    let ctx = t.ctx;
    let mut attackers: Vec<i32> = ctx
        .monsters(ctx.me)
        .iter()
        .filter(|c| c.position.face_up && c.position.attack)
        .map(|c| c.attack)
        .collect();
    if t.has(crate::model::ChoiceKind::NormalSummon) {
        let best_in_hand = ctx
            .hand()
            .iter()
            .map(|c| ctx.view_data(c))
            .filter(|d| d.is_monster() && d.tributes() == 0)
            .map(|d| d.attack)
            .max();
        attackers.extend(best_in_hand);
    }
    let Some(best) = attackers.iter().copied().max() else { return false };
    let blockers = ctx.monsters(ctx.opp);
    blockers.is_empty() || blockers.iter().any(|c| best > ctx.battle_stat(c))
}

fn refs(cards: &[&crate::model::CardView]) -> Vec<CardRef> {
    cards.iter().map(|c| c.at).collect()
}

/// The opponent's face-up Spells/Traps worth a card to remove: the ones
/// their deck runs on ([`crate::knowledge::owner_worth`]) and attack locks,
/// most valuable first.
pub fn key_spell_traps<'a>(ctx: &Ctx<'a>) -> Vec<&'a crate::model::CardView> {
    let mut key: Vec<_> = ctx
        .spell_traps(ctx.opp)
        .into_iter()
        .filter(|c| c.position.face_up && ctx.threat(c) >= 1500)
        .collect();
    key.sort_by_key(|c| -ctx.threat(c));
    key
}

/// The monster the opponent is Summoning, if we can see it.
pub fn opponent_summoning<'a>(ctx: &Ctx<'a>) -> Option<(&'a CardView, u32)> {
    ctx.obs
        .event_cards
        .iter()
        .filter(|(at, _)| at.controller == ctx.opp)
        .find_map(|(at, code)| Some((ctx.card(*at)?, (*code)?)))
}

/// Shrink the monster ours is battling, ATK against ATK, when halving it
/// turns our loss into a win.
fn shrink(ctx: &Ctx) -> Response {
    if ctx.phase().map_or(false, |p| !p.is_battle()) {
        return Response::no();
    }
    if let (Some(attacker), None) = (ctx.battle_attacker(), ctx.battle_target()) {
        // A direct attack that ends the duel, and would not with half its ATK.
        let halved = attacker.attack - ctx.view_data(attacker).attack / 2;
        if attacker.at.controller == ctx.opp && attacker.position.face_up && attacker.attack >= ctx.my_lp() && halved < ctx.my_lp() {
            return Response::targeting(65.0, vec![attacker.at]);
        }
    }
    let (Some(attacker), Some(target)) = (ctx.battle_attacker(), ctx.battle_target()) else { return Response::no() };
    let (ours, theirs) = if attacker.at.controller == ctx.me { (attacker, target) } else { (target, attacker) };
    if !ours.position.attack || !theirs.position.attack || !theirs.position.face_up {
        return Response::no();
    }
    let halved = theirs.attack - ctx.view_data(theirs).attack / 2;
    if ours.attack <= theirs.attack && ours.attack > halved {
        Response::targeting(65.0, vec![theirs.at])
    } else {
        Response::no()
    }
}

/// Forbidden Chalice: the effect a monster of theirs activates on the field
/// is negated, or its 400 ATK turn a battle of ours around.
fn chalice(t: &Turn) -> Response {
    let ctx = t.ctx;
    if let Hostile::Link(link) = t.hostile_top() {
        let on_field = link.source.controller == ctx.opp
            && link.source.location == Location::MonsterZone
            && ctx.card(link.source).map_or(false, |c| c.position.face_up && c.code == Some(link.code));
        if on_field {
            return Response::targeting(70.0, vec![link.source]);
        }
    }
    if let (Some(attacker), Some(target)) = (ctx.battle_attacker(), ctx.battle_target()) {
        let (ours, theirs) = if attacker.at.controller == ctx.me { (attacker, target) } else { (target, attacker) };
        let stat = ctx.battle_stat(theirs);
        if ours.position.face_up && ours.position.attack && theirs.position.face_up && ours.attack <= stat && ours.attack + 400 > stat {
            return Response::targeting(65.0, vec![ours.at]);
        }
    }
    Response::no()
}

/// Staples whose effect targets the card it answers.
const TARGETING: &[u32] = &[
    BOOK_OF_MOON,
    DIMENSIONAL_PRISON,
    SAKURETSU_ARMOR,
    MAGIC_CYLINDER,
    COMPULSORY_EVACUATION_DEVICE,
    ENEMY_CONTROLLER,
    SHRINK,
    DRAINING_SHIELD,
    EFFECT_VEILER,
    FORBIDDEN_CHALICE,
];

/// How much we want to chain a staple.  `None` for non-staples.  An answer
/// whose effect would not do its work is no answer: its target cannot be
/// reached (The Fool's coin, White Night Dragon against Spells and Traps),
/// or a monster of theirs negates every card of its kind.
pub fn chain<S: Strategy + ?Sized>(s: &S, t: &Turn, index: usize) -> Option<Response> {
    let response = chain_response(s, t, index)?;
    let ctx = t.ctx;
    let code = ctx.canonical(t.choice(index).code()?);
    let destroys = matches!(code, SAKURETSU_ARMOR | TRAP_HOLE | BOTTOMLESS_TRAP_HOLE);
    let unreachable = |card: &crate::model::CardView, aimed: bool| {
        card.at.controller == ctx.opp && !ctx.reaches(card, code, aimed, destroys)
    };
    let blocked = if TARGETING.contains(&code) {
        response.intent.iter().filter_map(|at| ctx.card(*at)).any(|c| unreachable(c, true))
    } else if matches!(code, TRAP_HOLE | BOTTOMLESS_TRAP_HOLE) {
        opponent_summoning(&ctx).map_or(false, |(card, _)| unreachable(card, false))
    } else {
        false
    };
    if response.score > 0.0 && !blocked && not_worth_it(s, t, code) {
        return Some(Response::no());
    }
    if !blocked && !ctx.wasted(code) && !ctx.my_turn() {
        if let Some(judged) = projected(s, t, code, &response) {
            return Some(judged);
        }
    }
    Some(if blocked || (response.score > 0.0 && ctx.wasted(code)) { Response::no() } else { response })
}

/// Battle takes this monster of theirs for nothing when we next attack: one
/// of ours on the field beats it as it stands, or one our hand can Normal
/// Summon.  A card spent on it does what the battle would have done.
pub fn battle_takes(t: &Turn, card: &CardView) -> bool {
    let ctx = t.ctx;
    let beats = |attacker: &CardView| {
        attacker.known() && matches!(crate::tactics::default_outcome(&ctx, attacker, card, 0), agent::Outcome::Win { trick: false })
    };
    let on_field = ctx.monsters(ctx.me).into_iter().any(|c| (!ctx.my_turn() || ctx.can_attack(c)) && beats(c));
    on_field
        || ctx.hand().into_iter().any(|c| {
            let data = ctx.view_data(c);
            let summonable = data.is_monster()
                && data.tributes() == 0
                && (!ctx.my_turn() || t.choices().any(|(_, k)| k.kind == ChoiceKind::NormalSummon && k.at() == Some(c.at)));
            summonable && beats(&CardView { position: crate::model::Position::FACE_UP_ATTACK, attack: data.attack, defense: data.defense, ..c.clone() })
        })
}

/// A monster that does more on the field than its ATK and DEF say: it goes
/// at the first chance, whoever could beat it in battle.
fn does_more(ctx: &Ctx, card: &CardView) -> bool {
    let data = ctx.view_data(card);
    data.is_extra() || ctx.threat(card) > card.attack.max(card.defense) + 300
}

/// The damage their attackers can still do this turn: ours stop one each,
/// the weakest.  `attacker` is attacking now.
fn damage_to_come(ctx: &Ctx, attacker: Option<&CardView>) -> i32 {
    let mut hits: Vec<i32> = ctx
        .monsters(ctx.opp)
        .into_iter()
        .filter(|c| c.position.face_up && c.position.attack && (Some(c.at) == attacker.map(|a| a.at) || ctx.can_attack(c) || !ctx.phase().map_or(false, |p| p.is_battle())))
        .map(|c| c.attack.max(0))
        .collect();
    hits.sort_unstable();
    hits.into_iter().skip(ctx.monsters(ctx.me).len()).sum()
}

/// What their attackers can still do this turn ends the duel, or leaves us
/// within one more attack: no card is too dear then.
pub fn at_stake(ctx: &Ctx, attacker: Option<&CardView>) -> bool {
    !ctx.my_turn() && ctx.my_lp() - damage_to_come(ctx, attacker) <= 1500
}

/// With this monster gone nothing of theirs stands before attackers of ours
/// that end the duel next turn.
fn opens_the_win(ctx: &Ctx, card: &CardView) -> bool {
    let alone = ctx.monsters(ctx.opp).iter().all(|c| c.at == card.at);
    let attack: i32 = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).map(|c| c.attack.max(0)).sum();
    alone && attack > 0 && attack >= ctx.opp_lp()
}

/// Our Deck runs out before theirs, and soon: a card more is a turn less.
pub fn thin_deck(ctx: &Ctx) -> bool {
    ctx.deck_size(ctx.me) <= 10 && ctx.deck_size(ctx.me) <= ctx.deck_size(ctx.opp)
}

/// Banished, it comes back by itself at the end of the turn.
fn comes_back(ctx: &Ctx, card: &CardView) -> bool {
    let code = card.code.map(|c| ctx.canonical(c));
    !ctx.effects_drained() && matches!(code, Some(crate::knowledge::DD_SURVIVOR | crate::knowledge::DD_SCOUT_PLANE))
}

/// With no monster of ours standing and none in hand to beat it, an ordinary
/// attacker is worth its Summon being stopped: it would cost us its attack
/// every turn, and a card to be rid of it.
fn opens_us(t: &Turn, card: &CardView, attack: i32) -> bool {
    let ctx = t.ctx;
    !ctx.my_turn() && attack >= 1400 && ctx.my_lp() >= 4000 && ctx.monsters(ctx.me).is_empty() && !battle_takes(t, card) && !attacker_answered(&ctx)
}

/// This activation is for a card in a Graveyard: under Necrovalley it does
/// nothing, and what it costs is paid.
pub fn from_graveyard(t: &Turn, choice: &Choice) -> bool {
    const EMERGENCY_CALL: u32 = 13504844;
    const FAULTROLL: u32 = 51808422;
    const DOUBLE_EDGED_SWORD: u32 = 21007444;
    const RETURN_OF_THE_SIX: u32 = 46874015;
    const POT_OF_AVARICE: u32 = 67169062;
    const ZEPHYROS: u32 = 14785765;
    const INDOMITABLE: u32 = 55136228;
    let Some(code) = choice.code().map(|c| t.ctx.canonical(c)) else { return false };
    match code {
        MONSTER_REBORN | CALL_OF_THE_HAUNTED | PREMATURE_BURIAL => true,
        EMERGENCY_CALL | DOUBLE_EDGED_SWORD | RETURN_OF_THE_SIX | POT_OF_AVARICE | FAULTROLL => true,
        ZEPHYROS | INDOMITABLE => choice.at().map_or(false, |at| at.location == Location::Graveyard),
        _ => false,
    }
}

/// Dark Hole in the hand is for what Cyber Dragon would not beat, and goes
/// before it: Summoned first he would only be swept away with them.
pub fn hole_first(t: &Turn, attack: i32) -> bool {
    let ctx = t.ctx;
    ctx.monsters(ctx.me).is_empty() && ctx.opp_best_attack() >= attack && t.activate(DARK_HOLE).is_some()
}

/// Another Set card of ours stops an attacker, and costs no Life Points: an
/// ordinary one is left to it.
fn attacker_answered(ctx: &Ctx) -> bool {
    ctx.set_backrow(ctx.me).into_iter().any(|c| c.code.map_or(false, |code| {
        let code = ctx.canonical(code);
        ONE_ATTACKER.contains(&code) || matches!(code, MIRROR_FORCE | BOTTOMLESS_TRAP_HOLE | TRAP_HOLE)
    }))
}

/// A Summon on their turn that leaves them ahead on the field: on an empty
/// field of ours any attacker, else one that beats all we have.  Two
/// thousand Life Points are less than what it would do turn after turn.
fn takes_the_field(ctx: &Ctx, attack: i32) -> bool {
    if ctx.my_turn() || ctx.my_lp() < 4000 || attacker_answered(ctx) {
        return false;
    }
    let ours = ctx.monsters(ctx.me);
    if ours.is_empty() {
        return attack >= 1000;
    }
    let best = ours.iter().map(|c| ctx.battle_stat(c)).max().unwrap_or(0);
    attack >= 1700 && attack > best && ctx.my_lp() >= 6000
}

/// Another card of ours on the chain already takes this monster.
fn already_taken(ctx: &Ctx, card: &CardView) -> bool {
    ctx.obs.chain.iter().filter(|link| link.controller == ctx.me).any(|link| {
        let code = ctx.canonical(link.code);
        match code {
            MIRROR_FORCE => card.position.attack,
            BOTTOMLESS_TRAP_HOLE | TRAP_HOLE => ctx.obs.event_cards.iter().any(|(at, _)| *at == card.at),
            DARK_HOLE | TORRENTIAL_TRIBUTE | RAIGEKI => true,
            _ => {
                (DESTROYS_ITS_TARGETS.contains(&code) || TAKES_ITS_TARGET.contains(&code) || RETURNS_ITS_TARGET.contains(&code) || code == BOOK_OF_MOON)
                    && link.targets.contains(&card.at)
            }
        }
    })
}

/// What an answer of ours does to the board here, and the Life Points it
/// costs: for the ones the projection judges.
fn does(ctx: &Ctx, code: u32) -> Option<(Use, i32)> {
    let summoned = || opponent_summoning(ctx).map(|(card, _)| card);
    let attacker = || ctx.incoming_attack().map(|(card, _)| card);
    let banishes = |card: &CardView| if comes_back(ctx, card) { Use::Holds(card.at) } else { Use::Takes(card.at) };
    Some(match code {
        TRAP_HOLE => (Use::Takes(summoned()?.at), 0),
        BOTTOMLESS_TRAP_HOLE => (banishes(summoned()?), 0),
        TORRENTIAL_TRIBUTE => summoned().map(|_| (Use::Everything, 0))?,
        SOLEMN_WARNING => (Use::Takes(summoned()?.at), SOLEMN_WARNING_PRICE),
        SOLEMN_JUDGMENT => (Use::Takes(summoned()?.at), ctx.my_lp() / 2),
        MIRROR_FORCE => attacker().map(|_| (Use::Attackers, 0))?,
        DIMENSIONAL_PRISON => (banishes(attacker()?), 0),
        BOOK_OF_MOON | ENEMY_CONTROLLER => (Use::Holds(attacker()?.at), 0),
        COMPULSORY_EVACUATION_DEVICE => (Use::Returns(attacker()?.at), 0),
        _ => return None,
    })
}

/// What our own cards on the chain are about to do.
fn already_done(ctx: &Ctx) -> Vec<Use> {
    let mut done = Vec::new();
    for link in ctx.obs.chain.iter().filter(|link| link.controller == ctx.me) {
        let code = ctx.canonical(link.code);
        let aimed = link.targets.iter().filter(|at| at.controller == ctx.opp && at.location == Location::MonsterZone);
        match code {
            BOOK_OF_MOON | ENEMY_CONTROLLER => done.extend(aimed.map(|at| Use::Holds(*at))),
            COMPULSORY_EVACUATION_DEVICE => done.extend(aimed.map(|at| Use::Returns(*at))),
            _ if DESTROYS_ITS_TARGETS.contains(&code) || TAKES_ITS_TARGET.contains(&code) => done.extend(aimed.map(|at| Use::Takes(*at))),
            _ => done.extend(does(ctx, code).map(|(one, _)| one)),
        }
    }
    done
}

/// An answer judged by the board it leaves ([`crate::projection`]): used when
/// it adds more than the card is worth kept, the one that adds most first.
/// `None`: a card or a moment it does not judge.
fn projected<S: Strategy + ?Sized>(s: &S, t: &Turn, code: u32, today: &Response) -> Option<Response> {
    use crate::trial::on;
    let ctx = t.ctx;
    let used = today.score > 0.0;
    // What the Solemn cards answer today is worth it (measured): the
    // projection only finds them more to answer.
    let solemn = matches!(code, SOLEMN_WARNING | SOLEMN_JUDGMENT);
    let more = solemn && !used && on("project-more");
    if !(used && !solemn && on("project") || more) || !s.allow_staple(t, code) {
        return None;
    }
    // An activation is another matter: there the answer saves what it takes.
    if !matches!(t.hostile_top(), Hostile::No) {
        return None;
    }
    let (card, price) = does(&ctx, code)?;
    if more && (ctx.my_lp() <= price || opponent_summoning(&ctx).map_or(false, |(c, _)| answered_free(s, t, c))) {
        return None;
    }
    let kept = agent::value(s, &ctx, Some(code), None) * if on("project-dear") { 11 } else { 8 } / 10;
    let gain = projection::gain(s, t, &already_done(&ctx), card, price) - kept;
    if gain <= 0 {
        return Some(Response::no());
    }
    let score = 50.0 + (gain as f64 / 100.0).min(49.0);
    Some(Response { score, intent: if used { today.intent.clone() } else { Vec::new() } })
}

/// Answers that hold an attacker for a turn, and leave it on the field.
const HOLDS_AN_ATTACKER: &[u32] = &[BOOK_OF_MOON, ENEMY_CONTROLLER];

/// A card is spent for its worth: what it takes from them, or saves us, and
/// not what something else of ours takes for nothing.  All of it gives way
/// when the duel is at stake.
fn not_worth_it<S: Strategy + ?Sized>(s: &S, t: &Turn, code: u32) -> bool {
    let on = |name: &str| s.patient() || crate::trial::on(name);
    let ctx = t.ctx;
    // A monster being Summoned.
    if matches!(code, TRAP_HOLE | BOTTOMLESS_TRAP_HOLE | TORRENTIAL_TRIBUTE) {
        let Some((card, _)) = opponent_summoning(&ctx) else { return false };
        if on("one-answer") && already_taken(&ctx, card) {
            return true;
        }
        if at_stake(&ctx, None) || opens_the_win(&ctx, card) {
            return false;
        }
        let alone = code != TORRENTIAL_TRIBUTE || ctx.monsters(ctx.opp).len() == 1;
        if on("comes-back") && code == BOTTOMLESS_TRAP_HOLE && comes_back(&ctx, card) {
            return true;
        }
        if crate::trial::on("boss-waits") && code == BOTTOMLESS_TRAP_HOLE && boss_to_come(&ctx, card) {
            return true;
        }
        return on("fodder") && alone && !does_more(&ctx, card) && battle_takes(t, card);
    }
    // An attack.
    let Some((attacker, target)) = ctx.incoming_attack() else { return false };
    if !(ONE_ATTACKER.contains(&code) || code == MIRROR_FORCE) {
        return false;
    }
    if on("one-answer") && already_taken(&ctx, attacker) {
        return true;
    }
    if at_stake(&ctx, Some(attacker)) || opens_the_win(&ctx, attacker) {
        return false;
    }
    let hurts = ctx.attack_hurts(attacker, target);
    // The monster of ours it would destroy.
    let lost = target.filter(|_| hurts).map_or(0, |c| agent::value(s, &ctx, None, Some(c)));
    let small = ctx.threat(attacker) < 1500 && lost < 1500;
    if code == MIRROR_FORCE {
        let hit = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.attack && ctx.reaches(c, MIRROR_FORCE, false, true));
        let worth: i32 = hit.clone().map(|c| ctx.sweep_worth(c)).sum();
        let several = hit.count() >= 2 && worth >= 2500;
        return on("mirror-worth") && !several && (!hurts || small || ctx.sweep_worth(attacker) < 1900 && lost < 1500);
    }
    if on("comes-back") && code == DIMENSIONAL_PRISON && comes_back(&ctx, attacker) && lost < 1500 {
        return true;
    }
    if crate::trial::on("boss-waits") && code == DIMENSIONAL_PRISON && lost < 1900 && boss_to_come(&ctx, attacker) {
        return true;
    }
    // Of the answers offered, one that holds the attacker for a turn goes to
    // the weaker attacker: the one that takes it is kept for the stronger.
    if on("cheap-first") && !HOLDS_AN_ATTACKER.contains(&code) {
        let holder = t.choices().any(|(_, c)| c.kind == ChoiceKind::Activate && c.code().map_or(false, |k| HOLDS_AN_ATTACKER.contains(&ctx.canonical(k))));
        let stronger = ctx.monsters(ctx.opp).into_iter().any(|c| c.at != attacker.at && c.position.face_up && c.attack > attacker.attack);
        return holder && attacker.position.face_up && (stronger || ctx.threat(attacker) < 1900);
    }
    false
}

/// This is not what their deck wins with, and that is still to come: with
/// one such answer of ours Set, and time to wait, it is kept.
fn boss_to_come(ctx: &Ctx, card: &CardView) -> bool {
    let bosses = ctx.their_bosses();
    let boss = card.code.map_or(false, |c| bosses.contains(&ctx.canonical(c)));
    let answers = ctx.set_backrow(ctx.me).iter().filter(|c| c.code.map_or(false, |k| [BOTTOMLESS_TRAP_HOLE, DIMENSIONAL_PRISON].contains(&ctx.canonical(k)))).count();
    !bosses.is_empty() && !boss && card.attack < 2300 && answers < 2 && ctx.my_lp() > 4000
}

/// What Torrential Tribute would take from them, less what it takes from us.
fn torrential_gain(ctx: &Ctx) -> i32 {
    ctx.swept_strength(TORRENTIAL_TRIBUTE) - ctx.field_strength(ctx.me)
}

/// On their turn, with their Normal Summon still to be made and cards in
/// hand to make it with, a Torrential Tribute kept one Summon longer takes
/// two monsters for one.  It is kept when what stands now cannot end the
/// duel and has no effect that could take the Trap first.
fn more_to_come(ctx: &Ctx) -> bool {
    !ctx.my_turn()
        && !ctx.obs.summon_used
        && ctx.hand_size(ctx.opp) > 0
        && ctx.opp_attack_potential() < ctx.my_lp()
        && ctx.monsters(ctx.opp).iter().all(|c| !c.position.face_up || ctx.effectless(c))
}

/// On their turn, a Set Trap of ours that answers this Summon once it is
/// made, and for nothing: the Solemn cards are then not worth their price.
/// Only for a monster that brings no effect with it: negating the Summon of
/// any other also stops what it does when it arrives, and when it goes.
fn answered_free<S: Strategy + ?Sized>(s: &S, t: &Turn, card: &CardView) -> bool {
    let ctx = t.ctx;
    let facts = ctx.facts(card);
    if ctx.my_turn() || !ctx.effectless(card) || facts.effect_payoff > 0 || facts.effect_collateral != 0 {
        return false;
    }
    let ready = |code: u32| {
        s.allow_staple(t, code)
            && !ctx.wasted(code)
            && ctx.reaches(card, code, false, true)
            && ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up && ctx.is(c, code))
    };
    let bottomless = card.attack >= 1500 && ready(BOTTOMLESS_TRAP_HOLE);
    let torrential = ready(TORRENTIAL_TRIBUTE) && torrential_gain(&ctx) >= 1000 && !more_to_come(&ctx);
    bottomless || torrential
}

/// Spells and Traps that destroy the cards they target.
const DESTROYS_ITS_TARGETS: &[u32] = &[
    SAKURETSU_ARMOR,
    TRAP_HOLE,
    SHIELD_CRUSH,
    MYSTICAL_SPACE_TYPHOON,
    DUST_TORNADO,
    ICARUS_ATTACK,
    RAIGEKI_BREAK,
    SOUL_TAKER,
    TRIBUTE_TO_THE_DOOMED,
    OFFERINGS_TO_THE_DOOMED,
    MYSTIC_BOX,
    TWISTER,
];
/// Spells and Traps that banish the monster they target, or take control of it.
const TAKES_ITS_TARGET: &[u32] = &[DIMENSIONAL_PRISON, BRAIN_CONTROL, KARMA_CUT, NOBLEMAN_OF_CROSSOUT];
/// Spells and Traps that return the monster they target to the hand or the
/// Deck: a card lost only when it goes back to the Extra Deck.
const RETURNS_ITS_TARGET: &[u32] = &[COMPULSORY_EVACUATION_DEVICE, PHOENIX_WING_WIND_BLAST];

/// What one of their Spells or Traps would take from us, in the worth of our
/// cards ([`agent::value`]): what a wipe destroys, less their own cards that
/// go with ours; what a removal targets, or picks by its text.  Nothing for a
/// card not known here.  `spent`: the card we would answer with, gone either
/// way.
fn taken_by<S: Strategy + ?Sized>(s: &S, t: &Turn, link: &ChainLink, spent: Option<CardRef>) -> i32 {
    let ctx = t.ctx;
    let code = ctx.canonical(link.code);
    let kinds = ctx.kind_of(code);
    let worth = |c: &CardView| agent::value(s, &ctx, c.code, Some(c));
    let total = |cards: Vec<&CardView>| -> i32 { cards.into_iter().map(worth).sum() };
    // Our monsters it destroys without targeting them.
    let hit = |pred: &dyn Fn(&CardView) -> bool| -> Vec<&CardView> {
        ctx.monsters(ctx.me).into_iter().filter(|c| pred(c) && ctx.reached_by(c, ctx.opp, kinds, false, true)).collect()
    };
    let face_up = |c: &CardView| c.position.face_up;
    // Our cards it targets, other than the answer itself.
    let aimed = |destroys: bool| -> Vec<&CardView> {
        link.targets
            .iter()
            .filter(|at| at.controller == ctx.me && at.location.is_field() && Some(**at) != spent)
            .filter_map(|at| ctx.card(*at))
            .filter(|c| ctx.reached_by(c, ctx.opp, kinds, true, destroys))
            .collect()
    };
    match code {
        DARK_HOLE | TORRENTIAL_TRIBUTE => total(hit(&|_| true)) - ctx.field_strength(ctx.opp),
        RAIGEKI => total(hit(&|_| true)),
        LIGHTNING_VORTEX => total(hit(&face_up)),
        MIRROR_FORCE => total(hit(&|c| c.position.attack)),
        HEAVY_STORM => {
            let ours = total(ctx.spell_traps(ctx.me).into_iter().filter(|c| Some(c.at) != spent).collect());
            let theirs: i32 = ctx.spell_traps(ctx.opp).into_iter().filter(|c| c.at != link.source).map(|c| ctx.threat(c)).sum();
            ours - theirs
        }
        // Their pick is the text's: the highest DEF, the lowest ATK, the
        // highest ATK in Attack Position.
        SMASHING_GROUND => hit(&face_up).into_iter().max_by_key(|c| c.defense).map_or(0, worth),
        FISSURE => hit(&face_up).into_iter().min_by_key(|c| c.attack).map_or(0, worth),
        HAMMER_SHOT => hit(&|c| c.position.face_up && c.position.attack).into_iter().max_by_key(|c| c.attack).map_or(0, worth),
        // The monsters we are Summoning.
        BOTTOMLESS_TRAP_HOLE => {
            let summoned = ctx.obs.event_cards.iter().filter(|(at, _)| at.controller == ctx.me).filter_map(|(at, _)| ctx.card(*at));
            total(summoned.filter(|c| c.attack >= 1500 && ctx.reached_by(c, ctx.opp, kinds, false, true)).collect())
        }
        _ if DESTROYS_ITS_TARGETS.contains(&code) => total(aimed(true)),
        _ if TAKES_ITS_TARGET.contains(&code) => total(aimed(false)),
        _ if RETURNS_ITS_TARGET.contains(&code) => total(aimed(false).into_iter().filter(|c| ctx.view_data(c).is_extra()).collect()),
        _ => 0,
    }
}

/// The monster of ours that Book of Moon takes out of reach of what they
/// just played, when it is worth the card.
fn saved_face_down<S: Strategy + ?Sized>(s: &S, t: &Turn) -> Option<CardRef> {
    let ctx = t.ctx;
    let Hostile::Link(link) = t.hostile_top() else { return None };
    let code = ctx.canonical(link.code);
    let ours = ctx.monsters(ctx.me);
    let worth = |c: &&CardView| agent::value(s, &ctx, None, Some(*c));
    let reached = match code {
        MIRROR_FORCE | BOTTOMLESS_TRAP_HOLE | TRAP_HOLE => ours.into_iter().filter(|c| c.position.face_up && doomed(&ctx, link, c.at)).collect::<Vec<_>>(),
        // A monster turned face-down no longer attacks: Prison finds nothing.
        DIMENSIONAL_PRISON if crate::trial::on("book-prison") => ours.into_iter().filter(|c| c.position.face_up && link.targets.contains(&c.at)).collect(),
        SMASHING_GROUND | FISSURE if ours.iter().filter(|c| c.position.face_up).count() == 1 => ours.into_iter().filter(|c| c.position.face_up).collect(),
        _ => return None,
    };
    reached.into_iter().filter(|c| !ctx.view_data(c).is(crate::cards::types::TOKEN)).max_by_key(|c| worth(c)).filter(|c| worth(c) >= 1900).map(|c| c.at)
}

/// Is this link of theirs about to take our card at `at` off the field?  Of
/// the Spells and Traps known here, and of any monster's effect aimed at it.
pub fn doomed(ctx: &Ctx, link: &ChainLink, at: CardRef) -> bool {
    let code = ctx.canonical(link.code);
    let aimed = link.targets.contains(&at);
    let summoned = ctx.obs.event_cards.iter().any(|(card, _)| *card == at);
    let Some(card) = ctx.card(at) else { return false };
    if link.controller != ctx.opp || at.controller != ctx.me {
        return false;
    }
    match code {
        BOTTOMLESS_TRAP_HOLE => summoned && card.attack >= 1500,
        TRAP_HOLE => summoned,
        MIRROR_FORCE => at.location == Location::MonsterZone && card.position.attack,
        DARK_HOLE | TORRENTIAL_TRIBUTE | RAIGEKI => at.location == Location::MonsterZone,
        _ if ctx.data(code).is_monster() => aimed && code != BRIONAC,
        _ => aimed && (DESTROYS_ITS_TARGETS.contains(&code) || TAKES_ITS_TARGET.contains(&code)),
    }
}

/// Would this Spell or Trap of theirs destroy our card at `at`?  Of the
/// removal [`taken_by`] knows.  A monster's effect aimed at it does too.
pub fn destroys(ctx: &Ctx, link: &ChainLink, at: CardRef) -> bool {
    let code = ctx.canonical(link.code);
    match code {
        HEAVY_STORM => at.location == Location::SpellTrapZone,
        _ if ctx.data(code).is_monster() => doomed(ctx, link, at),
        _ => DESTROYS_ITS_TARGETS.contains(&code) && link.targets.contains(&at),
    }
}

/// A Set card of ours that their Spell or Trap is about to destroy, used
/// while it still can be: what it does now, when that is worth anything.
/// `source`: their card, already spent.
pub fn before_it_goes(ctx: &Ctx, code: u32, source: CardRef) -> Option<Response> {
    // Their attacks are still to come this turn.
    let coming = !ctx.my_turn() && ctx.phase().map_or(false, |p| !matches!(p, Phase::Main2 | Phase::End));
    match code {
        MYSTICAL_SPACE_TYPHOON | DUST_TORNADO => ctx
            .spell_traps(ctx.opp)
            .into_iter()
            .filter(|c| c.at != source)
            .max_by_key(|c| ctx.threat(c))
            .map(|c| Response::targeting(25.0, vec![c.at])),
        THREATENING_ROAR | WABOKU if coming && !ctx.monsters(ctx.opp).is_empty() => Some(Response::new(30.0)),
        BOOK_OF_MOON | ENEMY_CONTROLLER if coming => ctx
            .monsters(ctx.opp)
            .into_iter()
            .filter(|c| c.position.face_up && c.position.attack && ctx.reaches(c, code, true, false))
            .max_by_key(|c| c.attack)
            .map(|c| Response::targeting(50.0, vec![c.at])),
        COMPULSORY_EVACUATION_DEVICE => ctx
            .monsters(ctx.opp)
            .into_iter()
            .filter(|c| ctx.reaches(c, code, true, false))
            .max_by_key(|c| ctx.threat(c))
            .filter(|c| ctx.threat(c) >= 1500)
            .map(|c| Response::targeting(70.0, vec![c.at])),
        _ => None,
    }
}

/// Solemn Judgment costs half our Life Points, whatever they are: it can
/// always be paid, and the fewer we have the less it costs.  That price is
/// weighed against what the answer saves.
fn judgment<S: Strategy + ?Sized>(s: &S, t: &Turn, spent: Option<CardRef>) -> Response {
    let ctx = t.ctx;
    let price = ctx.my_lp() / 2;
    // Our attack ends the duel if nothing stops it: any price is right.
    if let (Hostile::Link(link), Some(attacker)) = (t.hostile_top(), ctx.battle_attacker()) {
        let through = match ctx.battle_target() {
            None => attacker.attack,
            Some(b) if b.position.face_up && b.position.attack => attacker.attack - b.attack,
            Some(_) => 0,
        };
        let more: i32 = ctx.monsters(ctx.me).iter().filter(|c| c.at != attacker.at && ctx.can_attack(c)).map(|c| c.attack.max(0)).sum();
        let open = ctx.battle_target().is_none() && ctx.monsters(ctx.opp).is_empty();
        let total = through + if open { more } else { 0 };
        if attacker.at.controller == ctx.me && !ctx.data(link.code).is_monster() && total >= ctx.opp_lp() {
            return Response::new(90.0);
        }
    }
    // Life Points count for less than cards while there are many of them.
    let light = crate::trial::on("judgment-light") && ctx.my_lp() >= 5000;
    let price = if light { price * 6 / 10 } else { price };
    let worth = match t.hostile_top() {
        // A Spell or Trap: what it would take from us is worth the price,
        // and more than the Trap we give for it.
        Hostile::Link(link) => {
            let stake = taken_by(s, t, link, spent);
            stake >= price && stake > agent::value(s, &ctx, Some(SOLEMN_JUDGMENT), None)
        }
        // A Summon: the big monsters at any price, and any monster whose one
        // attack would cost as much as the Trap does.
        Hostile::No => opponent_summoning(&ctx).map_or(false, |(card, code)| {
            let data = ctx.data(code);
            let attack = card.attack.max(data.attack);
            (attack >= 2400 || data.is_extra() || attack >= price) && !answered_free(s, t, card)
        }),
        Hostile::Unseen => false,
    };
    // Next to a Solemn Warning that answers too (80), the cheaper goes first.
    let score = if ctx.my_lp() / 2 > SOLEMN_WARNING_PRICE { 79.0 } else { 85.0 };
    if worth { Response::new(score) } else { Response::no() }
}

/// Answers that stop one attacker.
const ONE_ATTACKER: &[u32] = &[
    DIMENSIONAL_PRISON,
    SAKURETSU_ARMOR,
    BOOK_OF_MOON,
    COMPULSORY_EVACUATION_DEVICE,
    ENEMY_CONTROLLER,
    MAGIC_CYLINDER,
    DRAINING_SHIELD,
];

/// Stronger monsters of theirs can still attack this turn, as many as we
/// have answers for one attacker: this attack is let through, the answers
/// wait for those.  Not when this one ends the duel either way.
fn stronger_to_come(t: &Turn, attacker: &CardView, target: Option<&CardView>, code: u32) -> bool {
    let ctx = t.ctx;
    let damage = match target {
        None => attacker.attack,
        Some(ours) if ours.position.attack => attacker.attack - ours.attack,
        Some(_) => 0,
    };
    if damage >= ctx.my_lp() || (code == MAGIC_CYLINDER && attacker.attack >= ctx.opp_lp()) {
        return false;
    }
    let answers = t
        .choices()
        .filter(|(_, c)| c.kind == ChoiceKind::Activate && c.code().map_or(false, |k| ONE_ATTACKER.contains(&ctx.canonical(k))))
        .count();
    let destroys = code == SAKURETSU_ARMOR;
    let stronger = ctx
        .monsters(ctx.opp)
        .into_iter()
        .filter(|c| c.at != attacker.at && ctx.can_attack(c) && c.attack > attacker.attack && ctx.reaches(c, code, true, destroys))
        .count();
    stronger >= answers.max(1)
}

fn chain_response<S: Strategy + ?Sized>(s: &S, t: &Turn, index: usize) -> Option<Response> {
    let ctx = t.ctx;
    let choice = t.choice(index);
    let code = ctx.canonical(choice.code()?);
    if !s.allow_staple(t, code) {
        return Some(Response::no());
    }
    let (me, opp) = (ctx.me, ctx.opp);
    let incoming = ctx.incoming_attack();
    // A Set card their Spell or Trap is about to destroy is used now.
    if let Hostile::Link(link) = t.hostile_top() {
        if choice.at().map_or(false, |at| destroys(&ctx, link, at)) {
            if let Some(response) = before_it_goes(&ctx, code, link.source) {
                return Some(response);
            }
        }
    }
    if ONE_ATTACKER.contains(&code) {
        if let Some((attacker, target)) = incoming {
            if stronger_to_come(t, attacker, target, code) {
                return Some(Response::no());
            }
        }
    }
    Some(match code {
        TRAP_HOLE | BOTTOMLESS_TRAP_HOLE => Response::new(100.0),
        TORRENTIAL_TRIBUTE => {
            let gain = torrential_gain(&ctx);
            if gain >= 1000 && !more_to_come(&ctx) {
                // Capped below Trap Hole so it never stacks on our own answer.
                Response::new((gain as f64 / 10.0).min(95.0))
            } else {
                Response::no()
            }
        }
        MIRROR_FORCE => match incoming {
            Some(_) => {
                let hit = ctx.monsters(opp).iter().filter(|c| c.position.attack && ctx.reaches(c, MIRROR_FORCE, false, true)).count();
                Response::new(50.0 + 20.0 * hit as f64)
            }
            None => Response::no(),
        },
        DIMENSIONAL_PRISON => match incoming {
            Some((attacker, target)) if ctx.attack_hurts(attacker, target) => {
                Response::targeting(85.0, vec![attacker.at])
            }
            _ => Response::no(),
        },
        SEVEN_TOOLS => {
            let hostile_trap = t.hostile_top().matches(|link| ctx.data(link.code).is_trap());
            if hostile_trap && ctx.my_lp() > 1500 {
                Response::new(90.0)
            } else {
                Response::no()
            }
        }
        // Face-down, ours is out of reach of their Mirror Force, of a trap
        // for the monster just Summoned, and of a Smashing Ground.
        BOOK_OF_MOON if saved_face_down(s, t).is_some() => {
            Response::targeting(82.0, saved_face_down(s, t).into_iter().collect())
        }
        BOOK_OF_MOON => match incoming {
            Some((attacker, target)) if attacker.position.face_up && ctx.attack_hurts(attacker, target) => {
                Response::targeting(80.0, vec![attacker.at])
            }
            _ => Response::no(),
        },
        THREATENING_ROAR => {
            let battle_opening = !ctx.my_turn()
                && matches!(ctx.phase(), Some(crate::model::Phase::BattleStart | crate::model::Phase::BattleStep));
            if !battle_opening {
                return Some(Response::no());
            }
            let declared = incoming.map(|(a, _)| a.at);
            let attackers: Vec<_> = ctx
                .monsters(opp)
                .into_iter()
                .filter(|c| c.position.face_up && c.position.attack && Some(c.at) != declared)
                .collect();
            let mine = ctx.monsters(me);
            let weakest = mine.iter().map(|c| ctx.battle_stat(c)).min().unwrap_or(0);
            let dangerous: Vec<_> = attackers.iter().filter(|c| mine.is_empty() || c.attack > weakest).collect();
            let damage: i32 = if mine.is_empty() { dangerous.iter().map(|c| c.attack).sum() } else { 0 };
            // It saves one battle, whichever: it waits for one that costs
            // more than a card, and leaves a single attacker to the Traps
            // that take it away.
            if crate::trial::on("roar-waits") && !dangerous.is_empty() {
                let mut falls: Vec<i32> = mine
                    .iter()
                    .filter(|c| attackers.iter().any(|a| a.attack > ctx.battle_stat(c)))
                    .map(|c| agent::value(s, &ctx, None, Some(c)))
                    .collect();
                falls.sort_unstable_by(|a, b| b.cmp(a));
                let lost: i32 = falls.iter().take(attackers.len()).sum();
                let hurt = damage_to_come(&ctx, None);
                let other = ctx.spell_traps(me).iter().any(|c| matches!(c.code.map(|k| ctx.canonical(k)), Some(DIMENSIONAL_PRISON | MIRROR_FORCE)));
                let enough = hurt >= ctx.my_lp() || hurt >= 3000 || lost >= 3000 || !other && (lost >= 1500 || hurt >= 1500 && ctx.my_lp() <= 4000);
                if !enough {
                    return Some(Response::no());
                }
            }
            if !dangerous.is_empty() && (damage >= 1500 || !mine.is_empty()) {
                Response::new(30.0)
            } else {
                Response::no()
            }
        }
        MYSTICAL_SPACE_TYPHOON => {
            let key = key_spell_traps(&ctx);
            let backrow = ctx.set_backrow(opp);
            let end_of_their_turn = !ctx.my_turn() && ctx.phase() == Some(crate::model::Phase::End);
            let before_our_attack = ctx.my_turn() && ctx.main1();
            // A face-up Spell or Trap their deck runs on goes at the first
            // chance: every turn it stays is a turn it works.
            let first_chance = ctx.phase().map_or(true, |p| !p.is_battle());
            if !key.is_empty() && first_chance {
                Response::targeting(25.0, refs(&key))
            } else if !backrow.is_empty() && (end_of_their_turn || before_our_attack) {
                Response::targeting(20.0, refs(&backrow))
            } else {
                Response::no()
            }
        }
        CALL_OF_THE_HAUNTED => {
            let end_of_their_turn = !ctx.my_turn() && ctx.phase() == Some(crate::model::Phase::End);
            let best = ctx
                .graveyard(me)
                .into_iter()
                .filter(|c| ctx.view_data(c).is_monster())
                .max_by_key(|c| ctx.view_data(c).attack);
            let in_time = |b: &CardView| {
                let Some((attacker, target)) = incoming else { return false };
                !crate::trial::on("call-worth") || (ctx.attack_hurts(attacker, target) && ctx.view_data(b).attack > attacker.attack)
            };
            match best {
                Some(b) if end_of_their_turn || in_time(b) => Response::targeting(25.0, vec![b.at]),
                _ => Response::no(),
            }
        }
        // Answers to a declared attack, weakest first: the stronger ones
        // are kept for when they are the only way out.
        WABOKU | NEGATE_ATTACK | DRAINING_SHIELD => match incoming {
            Some((attacker, target)) if ctx.attack_hurts(attacker, target) => {
                let others = ctx
                    .monsters(opp)
                    .iter()
                    .filter(|c| c.position.face_up && c.position.attack && c.at != attacker.at)
                    .count() as f64;
                let score = match code {
                    WABOKU => 45.0 + 10.0 * others,
                    NEGATE_ATTACK => 50.0 + 10.0 * others,
                    _ => 55.0,
                };
                Response::targeting(score, vec![attacker.at])
            }
            _ => Response::no(),
        },
        SAKURETSU_ARMOR => match incoming {
            Some((attacker, target)) if ctx.attack_hurts(attacker, target) || ctx.threat(attacker) >= 1500 => {
                Response::targeting(75.0, vec![attacker.at])
            }
            _ => Response::no(),
        },
        MAGIC_CYLINDER => match incoming {
            Some((attacker, _)) if attacker.attack >= ctx.opp_lp() => Response::targeting(99.0, vec![attacker.at]),
            Some((attacker, target)) if attacker.attack >= 1500 || ctx.attack_hurts(attacker, target) => {
                Response::targeting(88.0, vec![attacker.at])
            }
            _ => Response::no(),
        },
        COMPULSORY_EVACUATION_DEVICE => match incoming {
            Some((attacker, target)) if ctx.attack_hurts(attacker, target) => {
                // Back to the Extra Deck is as good as destroyed.
                let score = if ctx.view_data(attacker).is_extra() { 80.0 } else { 70.0 };
                Response::targeting(score, vec![attacker.at])
            }
            _ => Response::no(),
        },
        // Summons are negated with an empty chain; a stale Summon must not
        // make us negate an unrelated activation.  2000 Life Points, paid
        // whenever they leave us any.
        SOLEMN_WARNING => match (t.hostile_top(), opponent_summoning(&ctx)) {
            (Hostile::No, Some((card, code))) if ctx.my_lp() > SOLEMN_WARNING_PRICE => {
                let data = ctx.data(code);
                let attack = card.attack.max(data.attack);
                let worth = attack >= 1900 || data.is_extra() || opens_us(t, card, attack) || takes_the_field(&ctx, attack);
                if worth && !answered_free(s, t, card) { Response::new(80.0) } else { Response::no() }
            }
            // Against an activation it is only offered when that activation
            // Special Summons.  A Spell or Trap that does brings a Fusion or
            // the best monster of a Graveyard; tokens and Tuners are not
            // worth the Life Points.
            (Hostile::Link(link), _) if ctx.my_lp() > SOLEMN_WARNING_PRICE => {
                let code = ctx.canonical(link.code);
                if ctx.data(code).is_monster() || SMALL_SUMMONS.contains(&code) { Response::no() } else { Response::new(78.0) }
            }
            _ => Response::no(),
        },
        SOLEMN_JUDGMENT => judgment(s, t, choice.at()),
        DUST_TORNADO => {
            let locks = ctx.attack_locks();
            if !locks.is_empty() {
                return Some(Response::targeting(60.0, refs(&locks)));
            }
            let key = key_spell_traps(&ctx);
            let backrow = ctx.set_backrow(opp);
            let end_of_their_turn = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
            let before_our_attack = ctx.my_turn() && ctx.main1();
            // As for Typhoon: a face-up Spell or Trap their deck runs on
            // goes at the first chance.
            let first_chance = ctx.phase().map_or(true, |p| !p.is_battle());
            if !key.is_empty() && first_chance {
                Response::targeting(25.0, refs(&key))
            } else if !backrow.is_empty() && (end_of_their_turn || before_our_attack) {
                Response::targeting(20.0, refs(&backrow))
            } else {
                Response::no()
            }
        }
        // Only offered while their hand holds 4+ cards.
        TRAP_DUSTSHOOT if ctx.phase().map_or(true, |p| !p.is_damage_step()) => Response::new(30.0),
        TRAP_DUSTSHOOT => Response::no(),
        EFFECT_VEILER => match t.hostile_top() {
            Hostile::Link(link)
                if link.source.controller == opp
                    && link.source.location == Location::MonsterZone
                    && ctx.card(link.source).map_or(false, |c| c.position.face_up && c.code == Some(link.code)) =>
            {
                Response::targeting(70.0, vec![link.source])
            }
            _ => Response::no(),
        },
        SHRINK => shrink(&ctx),
        FORBIDDEN_CHALICE => chalice(t),
        // Only offered when it is free: our field is empty and we took damage.
        GORZ => Response::new(70.0),
        ENEMY_CONTROLLER => match incoming {
            Some((attacker, target)) if attacker.position.face_up && ctx.attack_hurts(attacker, target) => {
                Response::targeting(60.0, vec![attacker.at])
            }
            _ => Response::no(),
        },
        DARK_HOLE | RAIGEKI | HEAVY_STORM | COLD_WAVE | GIANT_TRUNADE | MONSTER_REBORN
        | POT_OF_DUALITY | ALLURE_OF_DARKNESS | PREMATURE_BURIAL | BRIONAC | SCRAP_DRAGON
        | SMASHING_GROUND | SHIELD_CRUSH | BRAIN_CONTROL | POT_OF_AVARICE | DOUBLE_SUMMON => Response::no(),
        _ => return None,
    })
}
