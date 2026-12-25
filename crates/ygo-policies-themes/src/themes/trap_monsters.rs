//! The `trap-monsters` theme: Continuous Traps that become monsters.
//!
//! They wait Set and rise when they are worth most: before an attack that
//! hurts, in answer to what would destroy the Set card, in the opponent's
//! End Phase when a king or Uria waits for bodies, and in our own Main Phase
//! to attack. What rose is a Tribute, fuel for Uria or a card for Magic
//! Planter, the used ones first. Different Dimension Capsule always fetches
//! the half of the plan that is missing: Temple of the Kings or Mystical
//! Beast of Serket, Skill Drain or its dragon, Uria. The Beast is never
//! Summoned without the Temple, and leaves with it at once for the largest
//! Fusion Monster.
//!
//! Magic Planter is fed: a Set continuous Trap is turned up to pay for it when no cheap one lies open. The Embodiment comes in
//! their Main Phase when our field is open to the attack. Uria stands in Attack: his printed ATK is 0, and the library would lay
//! him down.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};

const BEAST_KING_BARBAROS: u32 = 78651105;
const BOOT_UP_SOLDIER_DREAD_DYNAMO: u32 = 13316346;
const CAIUS_THE_SHADOW_MONARCH: u32 = 9748752;
const DIFFERENT_DIMENSION_CAPSULE: u32 = 11961740;
const EMBODIMENT_OF_APOPHIS: u32 = 28649820;
const FIENDISH_CHAIN: u32 = 50078509;
const FUSILIER_DRAGON_THE_DUAL_MODE_BEAST: u32 = 51632798;
const GILFORD_THE_LIGHTNING: u32 = 36354007;
const GRANMARG_THE_ROCK_MONARCH: u32 = 60229110;
const GREEN_GADGET: u32 = 41172955;
const IMPERIAL_CUSTOM: u32 = 9995766;
const MACHINE_KING: u32 = 46700124;
const MACHINE_KING_3000_B_C: u32 = 70406920;
const MAGIC_PLANTER: u32 = 1073952;
const MAJESTIC_MECH_OHKA: u32 = 69303178;
const MALEVOLENT_MECH_GOKU_EN: u32 = 31571902;
const MASK_OF_DARKNESS: u32 = 28933734;
const METAL_REFLECT_SLIME: u32 = 26905245;
const MIRROR_FORCE: u32 = 44095762;
const MOISTURE_CREATURE: u32 = 75285069;
const MYSTICAL_BEAST_OF_SERKET: u32 = 89194033;
const NIGHTMARE_WHEEL: u32 = 54704216;
const RED_GADGET: u32 = 86445415;
const SHADOW_SPELL: u32 = 29267084;
const SKILL_DRAIN: u32 = 82732705;
const SOUL_EXCHANGE: u32 = 68005187;
const STRONGHOLD_THE_MOVING_FORTRESS: u32 = 13955608;
const TEMPLE_OF_THE_KINGS: u32 = 29762407;
const THE_WICKED_AVATAR: u32 = 21208154;
const THE_WICKED_DREADROOT: u32 = 62180201;
const THE_WICKED_ERASER: u32 = 57793869;
const TIKI_CURSE: u32 = 3129635;
const TIKI_SOUL: u32 = 49514333;
const TORRENTIAL_TRIBUTE: u32 = 53582587;
const ULTIMATE_OFFERING: u32 = 80604091;
const URIA_LORD_OF_SEARING_FLAMES: u32 = 6007213;
const YELLOW_GADGET: u32 = 13839120;
const ZABORG_THE_THUNDER_MONARCH: u32 = 51945556;
const ZOMA_THE_SPIRIT: u32 = 79852326;
const BLUE_EYES_ULTIMATE: u32 = 23995346;

/// Traps that become monsters.
const RISERS: &[u32] = &[
    EMBODIMENT_OF_APOPHIS, ZOMA_THE_SPIRIT, TIKI_CURSE, TIKI_SOUL, METAL_REFLECT_SLIME, STRONGHOLD_THE_MOVING_FORTRESS,
    MACHINE_KING_3000_B_C,
];
const GADGETS: &[u32] = &[GREEN_GADGET, RED_GADGET, YELLOW_GADGET];
/// They fight at full size only while Skill Drain takes their own effects.
const DRAINED: &[u32] = &[FUSILIER_DRAGON_THE_DUAL_MODE_BEAST, MAJESTIC_MECH_OHKA, MALEVOLENT_MECH_GOKU_EN];

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn here(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

fn set_here(ctx: &Ctx, code: u32) -> bool {
    ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, code) && !c.position.face_up)
}

/// The face-up Traps of ours, those that stand as monsters among them.
fn face_up_traps<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.spell_traps(ctx.me)
        .into_iter()
        .chain(ctx.monsters(ctx.me))
        .filter(|c| c.position.face_up && c.code.is_some() && ctx.view_data(c).is_trap())
        .collect()
}

/// What a face-up Trap of ours still does for us.
fn trap_worth(ctx: &Ctx, card: &CardView) -> i32 {
    let Some(code) = card.code.map(|c| ctx.canonical(c)) else { return 1000 };
    let standing = card.at.location == Location::MonsterZone;
    let theirs = ctx.monsters(ctx.opp);
    let threat = ctx.opp_best_attack();
    match code {
        SKILL_DRAIN => 5000,
        NIGHTMARE_WHEEL | SHADOW_SPELL | FIENDISH_CHAIN => if theirs.is_empty() { 0 } else { 1300 },
        IMPERIAL_CUSTOM => 500,
        ULTIMATE_OFFERING => 1500,
        METAL_REFLECT_SLIME if standing => if threat >= 1800 { 1400 } else { 450 },
        STRONGHOLD_THE_MOVING_FORTRESS if standing => if card.attack >= 3000 { 3500 } else { 800 },
        // It fights no more than a wall of 500 does.
        ZOMA_THE_SPIRIT if standing => if card.position.attack && threat < 1800 { 1000 } else { 500 },
        TIKI_CURSE if standing => if threat < 1800 { 1100 } else { 700 },
        EMBODIMENT_OF_APOPHIS if standing => if threat < 1800 { 900 } else { 600 },
        TIKI_SOUL if standing => if threat < 1800 { 700 } else { 400 },
        _ if standing => card.attack.max(card.defense) / 2,
        _ => 300,
    }
}

/// Tributes he asks for.
fn needs(ctx: &Ctx, king: u32) -> usize {
    match king {
        THE_WICKED_AVATAR | THE_WICKED_DREADROOT | THE_WICKED_ERASER | GILFORD_THE_LIGHTNING | MOISTURE_CREATURE | BEAST_KING_BARBAROS => 3,
        _ => ctx.data(king).tributes() as usize,
    }
}

fn is_king(ctx: &Ctx, code: u32) -> bool {
    let data = ctx.data(code);
    data.is_monster() && !data.is_extra() && data.tributes() > 0 && !DRAINED.contains(&code) && code != URIA_LORD_OF_SEARING_FLAMES
}

/// What he takes and is, as he comes; `None` when he would take ours.
fn worth(ctx: &Ctx, king: u32, taken: usize) -> Option<i32> {
    let monsters = ctx.monsters(ctx.opp).len() - taken.min(ctx.monsters(ctx.opp).len());
    let backs = ctx.spell_traps(ctx.opp).len();
    let theirs = (monsters + backs) as i32;
    let set = ctx.set_backrow(ctx.opp).len();
    Some(match king {
        ZABORG_THE_THUNDER_MONARCH => if monsters == 0 { return None } else { 2400 + 1500 },
        // With no Set card of theirs it must destroy one of ours.
        GRANMARG_THE_ROCK_MONARCH => if set > 0 { 2400 + 1100 } else if ctx.set_backrow(ctx.me).is_empty() { 2400 } else { 2400 - 700 },
        // It must banish a card: one of ours, when they have none.
        CAIUS_THE_SHADOW_MONARCH => if theirs == 0 { return None } else { 2400 + 1400 },
        THE_WICKED_AVATAR => 3300 + 500 * backs as i32,
        THE_WICKED_DREADROOT => 4600,
        THE_WICKED_ERASER => if theirs < 3 { return None } else { 1200 * theirs },
        GILFORD_THE_LIGHTNING => 2800 + 1300 * monsters as i32,
        MOISTURE_CREATURE => 2800 + 900 * backs as i32,
        BEAST_KING_BARBAROS => 3000 + 1200 * theirs,
        MYSTICAL_BEAST_OF_SERKET => if here(ctx, TEMPLE_OF_THE_KINGS) { 6000 } else { return None },
        MACHINE_KING => {
            let machines = ctx.monsters(ctx.me).len() as i32;
            2200 + 100 * machines + if ctx.opp_best_attack() >= 1500 { 700 } else { 0 }
        }
        _ => ctx.data(king).attack,
    })
}

/// What a Tribute of ours costs.
fn body(ctx: &Ctx, card: &CardView) -> i32 {
    let Some(code) = card.code.map(|c| ctx.canonical(c)) else { return 1000 };
    if ctx.view_data(card).is_trap() {
        return trap_worth(ctx, card);
    }
    if is_king(ctx, code) || ctx.view_data(card).is_extra() {
        return 5000;
    }
    // A Gadget has brought its card already.
    if GADGETS.contains(&code) { 700 } else { card.attack.max(ctx.view_data(card).attack) * 2 / 3 }
}

fn hand(ctx: &Ctx) -> Vec<u32> {
    ctx.hand_codes().into_iter().map(|c| ctx.canonical(c)).collect()
}

/// Bodies still missing for what waits in the hand: a king, or the three
/// face-up Traps of Uria.
fn missing(ctx: &Ctx) -> usize {
    let set = ctx.spell_traps(ctx.me).iter().filter(|c| !c.position.face_up && c.code.map_or(false, |c| RISERS.contains(&ctx.canonical(c)))).count();
    let standing = ctx.monsters(ctx.me).iter().filter(|c| body(ctx, c) < 2000).count();
    let mut least = 0;
    for code in hand(ctx) {
        let lacks = if code == URIA_LORD_OF_SEARING_FLAMES {
            let up = face_up_traps(ctx).iter().filter(|c| trap_worth(ctx, c) < 3000).count();
            if fuel(ctx) >= 2 { 3usize.saturating_sub(up) } else { 0 }
        } else if is_king(ctx, code) && (code != MYSTICAL_BEAST_OF_SERKET || here(ctx, TEMPLE_OF_THE_KINGS)) {
            needs(ctx, code).saturating_sub(standing)
        } else {
            0
        };
        // The nearest one within reach comes first.
        if lacks > 0 && lacks <= set && (least == 0 || lacks < least) {
            least = lacks;
        }
    }
    least
}

/// Thousands of ATK Uria would have, three more Traps sent for it.
fn fuel(ctx: &Ctx) -> usize {
    let below = ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).is_trap() && ctx.view_data(c).is(types::CONTINUOUS)).count();
    let up = face_up_traps(ctx).iter().filter(|c| ctx.view_data(c).is(types::CONTINUOUS)).count();
    below + up.max(3).min(3)
}

/// The card of the plan that is missing, and how much.
fn wanted(ctx: &Ctx, code: u32) -> f64 {
    let have = |c: u32| ctx.in_hand(c) || here(ctx, c) || set_here(ctx, c);
    let coming = ctx.banished(ctx.me).iter().filter(|c| ctx.is(c, code) && !c.position.face_up).count();
    let base = match code {
        TEMPLE_OF_THE_KINGS if !have(code) => 9000.0,
        MYSTICAL_BEAST_OF_SERKET if !have(code) => 8000.0,
        URIA_LORD_OF_SEARING_FLAMES if !have(code) => 9000.0,
        SKILL_DRAIN if !have(code) => 9000.0,
        FUSILIER_DRAGON_THE_DUAL_MODE_BEAST if !have(code) => 8000.0,
        METAL_REFLECT_SLIME => 3000.0,
        TIKI_CURSE => 2500.0,
        MAGIC_PLANTER => 2400.0,
        TORRENTIAL_TRIBUTE => 2600.0,
        _ => return -1.0,
    };
    base - 7000.0 * coming as f64
}

/// Our attacker of this size finds something to hit this turn.
fn hits(t: &Turn, attack: i32) -> bool {
    let ctx = &t.ctx;
    ctx.main1()
        && (t.has(ChoiceKind::EnterBattle) || ctx.my_turn() && ctx.obs.turn > 1)
        && ctx.attack_locks().is_empty()
        && (ctx.monsters(ctx.opp).is_empty() || ctx.monsters(ctx.opp).iter().any(|c| attack > ctx.battle_stat(c)))
}

/// Rise in our own Main Phase: to attack at once, or as the body a king lacks.
fn rises_now(t: &Turn, code: u32) -> bool {
    let ctx = &t.ctx;
    if ctx.free_monster_zones(ctx.me) == 0 {
        return false;
    }
    if missing(ctx) > 0 && (!ctx.obs.summon_used || ctx.in_hand(URIA_LORD_OF_SEARING_FLAMES)) {
        return code != MACHINE_KING_3000_B_C;
    }
    match code {
        EMBODIMENT_OF_APOPHIS => hits(t, 1600) || (ctx.monsters(ctx.me).is_empty() && !ctx.monsters(ctx.opp).is_empty() && ctx.opp_best_attack() < 1800),
        TIKI_CURSE => hits(t, 1800),
        TIKI_SOUL => ctx.monsters(ctx.opp).is_empty() && hits(t, 1000),
        STRONGHOLD_THE_MOVING_FORTRESS => false,
        _ => false,
    }
}

/// The cheapest face-up Trap of ours, for Magic Planter.
fn spent<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    face_up_traps(ctx).into_iter().filter(|c| ctx.view_data(c).is(types::CONTINUOUS)).min_by_key(|c| trap_worth(ctx, c))
}

/// A Set Trap turned up to be sent for Magic Planter: a Planter that waits in
/// the hand is no card at all, and two new ones are more than the least of
/// our Traps. Not while a king or Uria counts on the body.
fn food(t: &Turn) -> Option<u32> {
    let ctx = &t.ctx;
    if !ctx.in_hand(MAGIC_PLANTER) || missing(ctx) > 0 || spent(ctx).map_or(false, |c| trap_worth(ctx, c) <= 600) {
        return None;
    }
    let set = |code: u32| ctx.set_backrow(ctx.me).iter().filter(|c| ctx.is(c, code)).count();
    let pressed = ctx.opp_attack_potential() + 1000 >= ctx.my_lp();
    [IMPERIAL_CUSTOM, TIKI_SOUL, EMBODIMENT_OF_APOPHIS, ZOMA_THE_SPIRIT, TIKI_CURSE, METAL_REFLECT_SLIME].into_iter().find(|code| {
        let wall = matches!(*code, METAL_REFLECT_SLIME | TIKI_CURSE);
        set(*code) > usize::from(wall && pressed)
            && (*code == IMPERIAL_CUSTOM || ctx.free_monster_zones(ctx.me) > 0)
            && t.choices().any(|(_, c)| c.kind == ChoiceKind::Activate && c.code().map(|x| ctx.canonical(x)) == Some(*code))
    })
}

/// Soul Exchange: their best monster, for a king who still finds something.
fn exchange(ctx: &Ctx) -> Option<CardRef> {
    if ctx.obs.summon_used {
        return None;
    }
    let target = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.targetable(c, true)).max_by_key(|c| ctx.threat(c))?;
    let ours = ctx.monsters(ctx.me).iter().filter(|c| body(ctx, c) < 1500).count();
    let comes = hand(ctx).into_iter().any(|k| is_king(ctx, k) && ours + 1 >= needs(ctx, k) && worth(ctx, k, 1).is_some());
    (comes && ctx.threat(target) >= 1300).then_some(target.at)
}

/// Our own turn with nothing to answer: the Main Phase's menu, and the
/// windows between its plays.
fn open(t: &Turn) -> bool {
    let ctx = &t.ctx;
    t.decision.kind == DecisionKind::Idle || (ctx.my_turn() && ctx.obs.chain.is_empty() && !ctx.phase().map_or(false, |p| p.is_battle()))
}

impl Strategy for Pilot {
    fn holds_back(&self) -> bool {
        true
    }

    fn saves_reborn(&self) -> bool {
        true
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        let idle = open(t);
        match choice.kind {
            ChoiceKind::Activate if idle => match code {
                MAGIC_PLANTER => {
                    let digs = missing(ctx) == 0 && [URIA_LORD_OF_SEARING_FLAMES, MYSTICAL_BEAST_OF_SERKET, FUSILIER_DRAGON_THE_DUAL_MODE_BEAST].iter().any(|c| ctx.graveyard(ctx.me).iter().any(|g| ctx.is(g, *c)));
                    spent(ctx).map_or(true, |c| trap_worth(ctx, c) > if digs || ctx.hand().len() <= 2 { 800 } else { 600 })
                }
                SOUL_EXCHANGE => exchange(ctx).is_none(),
                // It takes everything with it, ours too.
                THE_WICKED_ERASER => {
                    let theirs = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
                    let ours = ctx.monsters(ctx.me).len() + ctx.spell_traps(ctx.me).len();
                    theirs < ours + 2 || ctx.monsters(ctx.opp).iter().all(|c| ctx.battle_stat(c) < theirs as i32 * 1000)
                }
                IMPERIAL_CUSTOM => food(t) != Some(code) && !face_up_traps(ctx).iter().any(|c| trap_worth(ctx, c) >= 700),
                _ if RISERS.contains(&code) => !rises_now(t, code) && food(t) != Some(code),
                _ => false,
            },
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate_from(TEMPLE_OF_THE_KINGS, Location::Hand) {
            if !here(&ctx, TEMPLE_OF_THE_KINGS) {
                return t.pick(i);
            }
        }
        // The Temple and the Beast leave for the largest monster.
        if here(&ctx, MYSTICAL_BEAST_OF_SERKET) {
            if let Some(i) = t.activate_from(TEMPLE_OF_THE_KINGS, Location::SpellTrapZone) {
                return t.pick(i);
            }
        }
        // Skill Drain before the monsters that need it.
        let waits = hand(&ctx).iter().any(|c| DRAINED.contains(c)) && !ctx.obs.summon_used;
        let stands = ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, FUSILIER_DRAGON_THE_DUAL_MODE_BEAST));
        if (waits || stands) && !ctx.effects_drained() && ctx.my_lp() > 1500 {
            if let Some(i) = t.activate(SKILL_DRAIN) {
                return t.pick(i);
            }
        }
        // Bodies for the king of the hand, the least of them first.
        let lacking = missing(&ctx);
        for code in [TIKI_SOUL, EMBODIMENT_OF_APOPHIS, ZOMA_THE_SPIRIT, TIKI_CURSE, METAL_REFLECT_SLIME, STRONGHOLD_THE_MOVING_FORTRESS] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
            // Under the Temple one Trap is used the turn it is Set.
            if lacking > 0 && here(&ctx, TEMPLE_OF_THE_KINGS) && ctx.in_hand(MYSTICAL_BEAST_OF_SERKET) && !ctx.obs.summon_used {
                if let Some(i) = t.find(ChoiceKind::SetSpellTrap, Some(code), None) {
                    return t.pick(i);
                }
            }
        }
        // With the Temple up and no body Set, the hand gives one.
        if here(&ctx, TEMPLE_OF_THE_KINGS) && ctx.in_hand(MYSTICAL_BEAST_OF_SERKET) && !ctx.obs.summon_used && ctx.monsters(ctx.me).is_empty() {
            let waiting = RISERS.iter().any(|c| set_here(&ctx, *c));
            if !waiting {
                for code in [TIKI_SOUL, EMBODIMENT_OF_APOPHIS, ZOMA_THE_SPIRIT, TIKI_CURSE, METAL_REFLECT_SLIME] {
                    if let Some(i) = t.find(ChoiceKind::SetSpellTrap, Some(code), None) {
                        return t.pick(i);
                    }
                }
            }
        }
        if let Some(i) = t.activate(DIFFERENT_DIMENSION_CAPSULE) {
            return t.pick(i);
        }
        if let Some(target) = exchange(&ctx) {
            if let Some(i) = t.activate(SOUL_EXCHANGE) {
                return t.pick_targeting(i, vec![target]);
            }
        }
        if let Some(i) = t.activate(MAGIC_PLANTER) {
            return t.pick(i);
        }
        if let Some(i) = food(t).and_then(|code| t.activate(code)) {
            return t.pick(i);
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        let summons = choice.kind == ChoiceKind::NormalSummon;
        let threat = ctx.opp_best_attack();
        if is_king(ctx, code) {
            if !summons {
                return Some(None);
            }
            let mut costs: Vec<i32> = ctx.monsters(ctx.me).into_iter().map(|c| body(ctx, c)).collect();
            costs.sort_unstable();
            let taken = usize::from(t.memory.activated.iter().any(|c| ctx.canonical(*c) == SOUL_EXCHANGE));
            let needed = needs(ctx, code).saturating_sub(taken);
            if costs.len() < needed {
                // Barbaros alone is 1900; two Tributes make him 3000.
                return if code == BEAST_KING_BARBAROS && costs.is_empty() { None } else { Some(None) };
            }
            let cost: i32 = costs.iter().take(needed).sum();
            let Some(worth) = worth(ctx, code, 0) else { return Some(None) };
            return Some((worth - cost > 500).then_some(f64::from(6000 + worth - cost)));
        }
        if DRAINED.contains(&code) {
            if ctx.effects_drained() {
                return Some(summons.then_some(5500.0 + f64::from(ctx.data(code).attack) / 10.0));
            }
            // A turn of 2400 ATK, where it takes something.
            let strikes = code == MAJESTIC_MECH_OHKA && hits(t, 2400) && (ctx.monsters(ctx.opp).is_empty() || threat >= 1800);
            let kept = code == MALEVOLENT_MECH_GOKU_EN && here(ctx, ZOMA_THE_SPIRIT);
            if strikes || kept {
                return Some(summons.then_some(if kept { 5000.0 } else { 2400.0 }));
            }
            let only = !ctx.hand().iter().any(|c| c.at != choice.at().unwrap_or(c.at) && ctx.view_data(c).is_monster());
            if code == FUSILIER_DRAGON_THE_DUAL_MODE_BEAST && only && ctx.monsters(ctx.me).is_empty() {
                // Set, it stands at full size once Skill Drain turns up.
                return Some((!summons).then_some(1500.0));
            }
            return Some(None);
        }
        if GADGETS.contains(&code) {
            // The one whose card is not in the hand yet goes first.
            let next = match code {
                GREEN_GADGET => RED_GADGET,
                RED_GADGET => YELLOW_GADGET,
                _ => GREEN_GADGET,
            };
            let here_too = usize::from(!here(ctx, code)) * 100;
            return Some(summons.then_some(4000.0 + here_too as f64 + if ctx.in_hand(next) { 0.0 } else { 400.0 }));
        }
        if code == BOOT_UP_SOLDIER_DREAD_DYNAMO {
            let gadget = GADGETS.iter().any(|g| here(ctx, *g));
            let next = GADGETS.iter().any(|g| ctx.in_hand(*g));
            if gadget && next && summons && (threat < 2000 || ctx.monsters(ctx.opp).is_empty()) {
                return Some(Some(4700.0));
            }
            // Behind 2000 DEF, when no Gadget is there to call another.
            if !gadget && !next {
                return Some((!summons).then_some(2500.0));
            }
            return Some(None);
        }
        None
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = &t.ctx;
        if ctx.canonical(choice.code()?) != URIA_LORD_OF_SEARING_FLAMES {
            return None;
        }
        // Three Traps for one body: it must stand over theirs.
        let attack = fuel(ctx) as i32 * 1000;
        Some(attack >= 3000 && attack > ctx.opp_best_attack())
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // Beside Tiki Curse whatever battles another Trap of ours dies of it.
        let code = attacker.code.map(|c| ctx.canonical(c))?;
        let cursed = RISERS.contains(&code) && code != TIKI_CURSE && !ctx.effects_drained() && ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, TIKI_CURSE) && c.position.face_up);
        if !cursed || !target.position.face_up || attacker.attack <= 0 {
            return None;
        }
        let gap = ctx.battle_stat(target) - attacker.attack;
        let stays = gap < 0 || !target.position.attack || here(ctx, IMPERIAL_CUSTOM);
        if gap > 0 && gap + 500 >= ctx.my_lp() {
            return None;
        }
        Some(if stays { Outcome::Win { trick: false } } else { Outcome::Trade })
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        // Three Tributes, where the monster takes something for the third.
        let three = [
            u64::from(GILFORD_THE_LIGHTNING) << 20,
            u64::from(MOISTURE_CREATURE) << 20,
            (u64::from(BEAST_KING_BARBAROS) << 20) + 1,
        ];
        let theirs = t.ctx.monsters(t.ctx.opp).len() + t.ctx.spell_traps(t.ctx.opp).len();
        (theirs > 0).then(|| t.choices().find(|(_, c)| three.contains(&c.description)).map(|(i, _)| i)).flatten()
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = &t.ctx;
        let code = ctx.canonical(code);
        let threat = ctx.opp_best_attack();
        let attack = match code {
            EMBODIMENT_OF_APOPHIS => 1600,
            TIKI_CURSE => 1800,
            TIKI_SOUL => 1000,
            // Its printed ATK is 0: what it has comes from the Graveyard.
            URIA_LORD_OF_SEARING_FLAMES => return Some(Position::FACE_UP_ATTACK),
            _ if is_king(ctx, code) => return Some(Position::FACE_UP_ATTACK),
            _ => return None,
        };
        // A Tribute of the next turn hides behind its DEF.
        let fights = if ctx.my_turn() { hits(t, attack) && missing(ctx) == 0 } else { attack >= 1600 && threat < attack && missing(ctx) == 0 };
        Some(if fights { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = &t.ctx;
        let code = ctx.canonical(member.code?);
        let hint = t.decision.hint;
        let by = t.memory.last_activated.map(|c| ctx.canonical(c));
        let ours = member.at.controller == ctx.me;
        if by == Some(DIFFERENT_DIMENSION_CAPSULE) && member.at.location == Location::Deck {
            return Some(wanted(ctx, code));
        }
        if by == Some(TEMPLE_OF_THE_KINGS) && hint == Hint::SpecialSummon {
            return Some(f64::from(ctx.data(code).attack) + if code == BLUE_EYES_ULTIMATE { 500.0 } else { 0.0 });
        }
        if hint == Hint::Tribute {
            if !ours {
                return Some(20_000.0);
            }
            return ctx.card(member.at).map(|c| -f64::from(body(ctx, c)));
        }
        if !ours {
            return None;
        }
        // The price of Uria and of Magic Planter: the used ones first.
        if member.at.location.is_field() && matches!(hint, Hint::ToGraveyard | Hint::Release) {
            let card = ctx.card(member.at)?;
            if ctx.view_data(card).is_trap() {
                return Some(-f64::from(trap_worth(ctx, card)));
            }
        }
        if by == Some(MASK_OF_DARKNESS) && member.at.location == Location::Graveyard {
            return Some(match code {
                TORRENTIAL_TRIBUTE | MIRROR_FORCE => 3000.0,
                METAL_REFLECT_SLIME => 2600.0,
                SKILL_DRAIN => 2900.0,
                TIKI_CURSE => 2400.0,
                ZOMA_THE_SPIRIT | EMBODIMENT_OF_APOPHIS => 2200.0,
                _ => 1500.0,
            });
        }
        None
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = &t.ctx;
        // They keep their place among the Traps while they stand: one place
        // stays free for a Spell.
        let used = ctx.spell_traps(ctx.me).len();
        RISERS.contains(&ctx.canonical(code)).then(|| used < 4)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = &t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        if !RISERS.contains(&code) || at.location != Location::SpellTrapZone {
            return None;
        }
        if ctx.free_monster_zones(ctx.me) == 0 {
            return Some(Response::no());
        }
        // Up before the card is destroyed: it is no longer there then.
        if ctx.obs.chain.last().map_or(false, |l| l.controller == ctx.opp && (l.targets.contains(&at) || ygo_policies::staples::destroys(ctx, l, at))) {
            return Some(Response::new(95.0));
        }
        if ctx.my_turn() {
            return Some(Response::no());
        }
        if let Some((attacker, target)) = ctx.incoming_attack() {
            if !ctx.attack_hurts(attacker, target) {
                return Some(Response::no());
            }
            let score = match code {
                METAL_REFLECT_SLIME if attacker.attack < 3000 => 72.0,
                STRONGHOLD_THE_MOVING_FORTRESS if attacker.attack <= 2000 => 66.0,
                // It burns as it falls.
                ZOMA_THE_SPIRIT if attacker.attack >= 1500 => 64.0,
                TIKI_CURSE if attacker.attack <= 1800 => 66.5,
                TIKI_SOUL if attacker.attack <= 1800 => 61.0,
                // Whatever the attack does to it, a body is there tomorrow.
                ZOMA_THE_SPIRIT if target.is_none() => 60.0,
                _ if target.is_none() && ctx.opp_attack_potential() >= ctx.my_lp() - 1500 => 57.0,
                _ => return Some(Response::no()),
            };
            return Some(Response::new(score));
        }
        // Apophis comes in a Main Phase only: before they attack an open field.
        if code == EMBODIMENT_OF_APOPHIS && ctx.phase() == Some(Phase::Main1) {
            let walls = [METAL_REFLECT_SLIME, TIKI_CURSE, ZOMA_THE_SPIRIT].iter().any(|c| set_here(ctx, *c));
            let open = ctx.monsters(ctx.me).is_empty() && !walls;
            return Some(if open && ctx.opp_attack_potential() >= 1300 { Response::new(58.0) } else { Response::no() });
        }
        if ctx.phase() != Some(Phase::End) {
            return Some(Response::no());
        }
        let threat = ctx.opp_best_attack();
        let lacks = missing(ctx) > 0;
        Some(match code {
            MACHINE_KING_3000_B_C if !ctx.monsters(ctx.me).is_empty() => Response::new(40.0),
            _ if lacks => Response::new(80.0 - f64::from(trap_worth(ctx, ctx.card(at)?)) / 100.0),
            // It comes in Defense Position: up now, it attacks next turn.
            ZOMA_THE_SPIRIT if threat < 1800 => Response::new(50.0),
            _ => Response::no(),
        })
    }
}
