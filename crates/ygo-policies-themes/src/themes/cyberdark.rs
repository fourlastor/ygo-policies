//! The `cyberdark` theme: Level 4 Machines of 800 ATK that wear a small
//! Dragon of the Graveyard as they are Normal Summoned.
//!
//! So the first question of every turn is whether a Dragon of Level 3 or less
//! lies in the Graveyard. Without one no Cyberdark is Summoned, and every
//! means of putting one there comes first: Dragon Ravine, Foolish Burial,
//! Armageddon Knight, Dark Grepher, Vanguard of the Dragon, a discard. With
//! one, a Cyberdark is a 2500 ATK monster that battle does not take. Where
//! Dragunity Phalanx lies there it comes back from its wearer and makes a
//! Synchro Monster the same turn. Future Fusion arms them all (Five-Headed
//! Dragon) or fills the Graveyard with Machines for Overload Fusion, the
//! viruses are paid with a monster that has done its attack or is about to be
//! lost, and Cyberdark Impact! comes once the biggest Dragon lies ready.
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Position};
use ygo_policies::staples;
use crate::common::battle::{before_battle, wins_now};
use crate::common::choices::{asker, card_of, place};
use crate::common::field::faces;

const ARMAGEDDON_KNIGHT: u32 = 28985331;
const ARMORED_CYBERN: u32 = 67159705;
const BLACK_ROSE_DRAGON: u32 = 73580471;
const BLIZZARD_DRAGON: u32 = 61802346;
const BRIONAC_DRAGON_OF_THE_ICE_BARRIER: u32 = 50321796;
const CHIMERATECH_OVERDRAGON: u32 = 64599569;
const CYBERDARK_DRAGON: u32 = 40418351;
const CYBERDARK_EDGE: u32 = 77625948;
const CYBERDARK_HORN: u32 = 41230939;
const CYBERDARK_IMPACT: u32 = 80033124;
const CYBERDARK_KEEL: u32 = 3019642;
const CYBERNETIC_HIDDEN_TECHNOLOGY: u32 = 92773018;
const CYBER_DRAGON: u32 = 70095154;
const CYBER_DRAGON_ZWEI: u32 = 5373478;
const CYBER_ELTANIN: u32 = 33093439;
const CYBER_END_DRAGON: u32 = 1546123;
const CYBER_TWIN_DRAGON: u32 = 74157028;
const DARK_ERUPTION: u32 = 674561;
const DARK_GREPHER: u32 = 14536035;
const DECK_DEVASTATION_VIRUS: u32 = 35027493;
const DRAGONS_GUNFIRE: u32 = 55991637;
const DRAGONS_MIRROR: u32 = 71490127;
const DRAGON_RAVINE: u32 = 62265044;
const DRAGUNITY_AKLYS: u32 = 36870345;
const DRAGUNITY_DUX: u32 = 28183605;
const DRAGUNITY_KNIGHT_VAJRAYANA: u32 = 21249921;
const DRAGUNITY_PARTISAN: u32 = 25988873;
const DRAGUNITY_PHALANX: u32 = 59755122;
const ERADICATOR_EPIDEMIC_VIRUS: u32 = 54974237;
const FIVE_HEADED_DRAGON: u32 = 99267150;
const FOOLISH_BURIAL: u32 = 81439173;
const FUSION_SAGE: u32 = 26902560;
const FUTURE_FUSION: u32 = 77565204;
const GAIA_KNIGHT_THE_FORCE_OF_EARTH: u32 = 97204936;
const HARDENED_ARMED_DRAGON: u32 = 68473226;
const HUNTER_DRAGON: u32 = 96005454;
const IRON_CHAIN_DRAGON: u32 = 19974580;
const LUSTER_DRAGON: u32 = 11091375;
const MASKED_DRAGON: u32 = 39191307;
const OVERLOAD_FUSION: u32 = 3659803;
const POLYMERIZATION: u32 = 24094653;
const POWER_BOND: u32 = 37630732;
const PROTO_CYBER_DRAGON: u32 = 26439287;
const RAINBOW_DARK_DRAGON: u32 = 79407975;
const RED_EYES_DARKNESS_METAL_DRAGON: u32 = 88264978;
const SCRAP_DRAGON: u32 = 76774528;
const STAMPING_DESTRUCTION: u32 = 81385346;
const STARDUST_DRAGON: u32 = 44508094;
const TERRAFORMING: u32 = 73628505;
const TRISHULA_DRAGON_OF_THE_ICE_BARRIER: u32 = 52687916;
const TRI_HORNED_DRAGON: u32 = 39111158;
const TWIN_HEADED_BEHEMOTH: u32 = 43586926;
const ULTIMATE_OFFERING: u32 = 80604091;
const VANGUARD_OF_THE_DRAGON: u32 = 77135531;

const CYBERDARKS: [u32; 3] = [CYBERDARK_HORN, CYBERDARK_EDGE, CYBERDARK_KEEL];
const DRAGUNITY: u16 = 0x29;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

/// This turn's Normal Summon is still to be made.
fn summon_open(t: &Turn) -> bool {
    !t.ctx.obs.summon_used
}

/// Their card we want gone most, among those `by` can take.
fn their_worst<'a>(ctx: &Ctx<'a>, by: u32, destroys: bool, fits: impl Fn(&CardView) -> bool) -> Option<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| fits(c) && ctx.reaches(c, by, true, destroys)).max_by_key(|c| ctx.threat(c))
}

/// A play of this kind of this card from there, where there is one.
fn play(t: &mut Turn, kind: ChoiceKind, code: u32, from: Location) -> Option<usize> {
    let i = t.find(kind, Some(code), Some(from))?;
    t.pick(i)
}

/// A small monster is Set where it cannot attack this turn and nothing of
/// theirs is there yet: face-up it only costs Life Points. The score of a Set
/// one, `None` for a monster this says nothing of.
fn opening(t: &Turn, c: &Choice) -> Option<Option<f64>> {
    let ctx = t.ctx;
    let data = ctx.data(card_of(t, c)?);
    if before_battle(t) || !ctx.monsters(ctx.opp).is_empty() || data.tributes() > 0 || data.attack >= 1500 {
        return None;
    }
    Some((c.kind == ChoiceKind::SetMonster).then_some(900.0 + data.defense.max(0) as f64 / 3.0))
}

/// Nothing stands between theirs and Life Points that run low: any monster
/// Set there is worth its card.
fn blocks(t: &Turn, c: &Choice) -> bool {
    let ctx = t.ctx;
    c.kind == ChoiceKind::SetMonster && ctx.monsters(ctx.me).is_empty() && !ctx.monsters(ctx.opp).is_empty() && ctx.my_lp() - ctx.opp_attack_potential() < 4000
}

fn is_dragon(ctx: &Ctx, c: &CardView) -> bool {
    ctx.view_data(c).is_monster() && ctx.view_data(c).race & races::DRAGON != 0
}

/// The Dragons of our Graveyard a Cyberdark can wear.
fn wearable<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.graveyard(ctx.me).into_iter().filter(|c| is_dragon(ctx, c) && ctx.view_data(c).level <= 3).collect()
}

/// The ATK a Cyberdark Summoned now would have.
fn armed(ctx: &Ctx) -> i32 {
    800 + wearable(ctx).iter().map(|c| ctx.view_data(c).attack).max().unwrap_or(0)
}

fn cyberdark_in_hand(ctx: &Ctx) -> bool {
    CYBERDARKS.iter().any(|c| ctx.in_hand(*c))
}

/// Their monster of 800 DEF or less that Dragon's Gunfire destroys.
fn scorched<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    their_worst(ctx, DRAGONS_GUNFIRE, true, |c| c.at.location == Location::MonsterZone && c.position.face_up && c.defense <= 800)
}

/// Somebody in the hand waits for a Dragon in the Graveyard.
fn wants_dragon(ctx: &Ctx) -> bool {
    wearable(ctx).is_empty() && (cyberdark_in_hand(ctx) || ctx.in_hand(DRAGUNITY_DUX))
}

/// "Cyber Dragons" of the hand and the field: Proto-Cyber Dragon counts once
/// it stands, Cyber Dragon Zwei with a Spell to show.
fn cyber_dragons(ctx: &Ctx) -> usize {
    let hand = ctx.count_in(ctx.me, Location::Hand, CYBER_DRAGON);
    let field = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && [CYBER_DRAGON, PROTO_CYBER_DRAGON, CYBER_DRAGON_ZWEI].iter().any(|k| ctx.is(c, *k))).count();
    hand + field
}

/// Power Bond on Cyber Twin Dragon: two attacks of 5600.
fn bond(t: &Turn) -> bool {
    let ctx = t.ctx;
    let theirs = ctx.monsters(ctx.opp);
    let stat = |c: &&CardView| if c.known() { ctx.battle_stat(c) } else { 1800 };
    let damage = match theirs.len() {
        0 => 11200,
        1 => 5600 + if theirs[0].position.attack { 5600 - stat(&theirs[0]) } else { 0 },
        _ => theirs.iter().filter(|c| c.position.face_up && c.position.attack).map(|c| 5600 - stat(c)).sum::<i32>().min(8000),
    };
    before_battle(t) && ctx.attack_locks().is_empty() && (damage >= ctx.opp_lp() || (ctx.my_lp() > 4000 && theirs.len() <= 2))
}

/// Machines Overload Fusion can banish, with a "Cyber Dragon" among them.
fn overload(ctx: &Ctx) -> i32 {
    let pile: Vec<&CardView> = ctx.graveyard(ctx.me).into_iter().chain(faces(ctx, ctx.me)).filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).race & races::MACHINE != 0).collect();
    let head = pile.iter().any(|c| [CYBER_DRAGON, CYBER_DRAGON_ZWEI].iter().any(|k| ctx.is(c, *k)) || (ctx.is(c, PROTO_CYBER_DRAGON) && c.at.location == Location::MonsterZone));
    if head { pile.len() as i32 } else { 0 }
}

/// A monster of ours that a virus or another Tribute costs us least: one that
/// is about to be lost, or has made its attack.
fn spent(t: &Turn, least: i32) -> Option<(CardRef, bool)> {
    let ctx = t.ctx;
    let fits = |c: &CardView| c.position.face_up && c.attack >= least && ctx.view_data(c).attribute & attributes::DARK != 0;
    let lost = ctx.incoming_attack().and_then(|(a, b)| b.filter(|b| ctx.attack_hurts(a, Some(b)))).filter(|c| c.at.controller == ctx.me && fits(c));
    let aimed = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp).and_then(|l| ctx.monsters(ctx.me).into_iter().find(|m| fits(m) && staples::doomed(&ctx, l, m.at)));
    if let Some(c) = lost.or(aimed) {
        return Some((c.at, true));
    }
    ctx.monsters(ctx.me).into_iter().filter(|c| fits(c)).min_by_key(|c| c.attack).map(|c| (c.at, false))
}

impl Pilot {
    /// Put a small Dragon in the Graveyard for the Cyberdark that waits.
    fn arm(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !ctx.face_up_on_field(ctx.me, DRAGON_RAVINE) {
            if let Some(i) = t.activate_from(DRAGON_RAVINE, Location::Hand).or_else(|| t.activate(TERRAFORMING)) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(FUTURE_FUSION) {
            return t.pick(i);
        }
        if ctx.hand_size(ctx.me) >= 1 {
            if let Some(i) = t.activate_from(DRAGON_RAVINE, Location::SpellTrapZone) {
                return t.pick(i);
            }
        }
        if wearable(&ctx).len() < 2 || wants_dragon(&ctx) {
            if let Some(i) = t.activate(FOOLISH_BURIAL) {
                return t.pick(i);
            }
        }
        let dragon = ctx.hand().into_iter().filter(|c| is_dragon(&ctx, c) && ctx.view_data(c).level <= 3).min_by_key(|c| -ctx.view_data(c).attack);
        if wants_dragon(&ctx) && summon_open(t) {
            if let (Some(i), Some(c)) = (t.activate_from(VANGUARD_OF_THE_DRAGON, Location::MonsterZone), dragon) {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        // Grepher: a DARK card we can spare for the one the Graveyard lacks.
        let spare = ctx.hand().into_iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).attribute & attributes::DARK != 0)
            .min_by_key(|c| self.value(&ctx, ctx.canonical(c.code.unwrap_or(0))).unwrap_or(ctx.view_data(c).attack));
        if wearable(&ctx).is_empty() {
            if let (Some(i), Some(c)) = (t.activate_from(DARK_GREPHER, Location::MonsterZone), spare) {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        None
    }

    /// Fusions out of the hand, the field and the Graveyard.
    fn fuse(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let me = ctx.me;
        if let Some(i) = t.activate(FUSION_SAGE) {
            return t.pick(i);
        }
        // Zwei is a Cyber Dragon for the turn, once it stands.
        if (ctx.in_hand(POWER_BOND) || ctx.in_hand(POLYMERIZATION)) && cyber_dragons(&ctx) >= 2 {
            if let Some(i) = t.activate_from(CYBER_DRAGON_ZWEI, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if bond(t) {
            if let Some(i) = t.activate(POWER_BOND) {
                return t.pick(i);
            }
        }
        let strength = ctx.field_strength(me);
        let machines = overload(&ctx);
        if before_battle(t) && machines >= 3 && machines * 800 > strength && machines * 800 > ctx.opp_best_attack() {
            if let Some(i) = t.activate(OVERLOAD_FUSION) {
                return t.pick(i);
            }
        }
        if !ctx.face_up_on_field(me, CYBER_TWIN_DRAGON) && !bond(t) && !ctx.in_hand(POWER_BOND) {
            if let Some(i) = t.activate(POLYMERIZATION) {
                return t.pick(i);
            }
        }
        // Cyberdark Dragon wears the biggest Dragon of the Graveyard.
        let dragon = ctx.graveyard(me).into_iter().filter(|c| is_dragon(&ctx, c)).map(|c| ctx.view_data(c).attack).max().unwrap_or(0);
        let bodies = ctx.graveyard(me).iter().filter(|c| ctx.view_data(c).is_monster()).count() as i32;
        let whole = 1000 + dragon + 100 * (bodies - 3).max(0);
        if dragon >= 1500 && whole >= 2800 && (whole > ctx.my_best_attack() || ctx.monsters(me).is_empty()) {
            if let Some(i) = t.activate(CYBERDARK_IMPACT) {
                return t.pick(i);
            }
        }
        // Five Dragons for Five-Headed Dragon, a small one left behind.
        let fallen = ctx.graveyard(me).into_iter().chain(faces(&ctx, me)).filter(|c| is_dragon(&ctx, c) && ctx.view_data(c).attack <= 2000 || ctx.is(c, RAINBOW_DARK_DRAGON) || ctx.is(c, TRI_HORNED_DRAGON)).count();
        if fallen >= 5 && !ctx.face_up_on_field(me, FIVE_HEADED_DRAGON) {
            if let Some(i) = t.activate(DRAGONS_MIRROR) {
                return t.pick(i);
            }
        }
        None
    }

    /// Phalanx out of its wearer, and the Synchro Monster the two make.
    fn phalanx(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if ctx.free_monster_zones(ctx.me) == 0 {
            return None;
        }
        play(t, ChoiceKind::Activate, DRAGUNITY_PHALANX, Location::SpellTrapZone)
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let waits = wants_dragon(ctx);
        let two = |code: u32| ctx.count_in(ctx.me, Location::Hand, code) >= 2;
        Some(match code {
            // In the Graveyard they are worth more than in the hand.
            HUNTER_DRAGON if ctx.in_hand(code) => if waits { 100 } else { 1300 },
            DRAGUNITY_PHALANX if ctx.in_hand(code) => if waits { 50 } else { 600 },
            TWIN_HEADED_BEHEMOTH | DRAGUNITY_AKLYS | DRAGUNITY_PARTISAN if ctx.in_hand(code) => if waits { 200 } else { 900 },
            RAINBOW_DARK_DRAGON if ctx.in_hand(code) => 150,
            TRI_HORNED_DRAGON if ctx.in_hand(code) => 400,
            FIVE_HEADED_DRAGON => 5000,
            CYBERDARK_DRAGON => 4000,
            CYBERDARK_HORN | CYBERDARK_EDGE | CYBERDARK_KEEL => if two(code) { 1100 } else { 1900 },
            RED_EYES_DARKNESS_METAL_DRAGON => 2800,
            DRAGUNITY_DUX => 2000,
            DRAGON_RAVINE => if ctx.face_up_on_field(ctx.me, code) || two(code) { 300 } else { 2500 },
            TERRAFORMING => if ctx.face_up_on_field(ctx.me, DRAGON_RAVINE) { 200 } else { 2000 },
            FUTURE_FUSION => if ctx.face_up_on_field(ctx.me, code) { 700 } else { 2900 },
            DRAGONS_MIRROR => 2000,
            CYBERDARK_IMPACT => 1600,
            CYBER_ELTANIN => 1500,
            CYBER_DRAGON => 2300,
            CYBER_DRAGON_ZWEI => 1800,
            PROTO_CYBER_DRAGON => 1500,
            ARMORED_CYBERN => 1200,
            POWER_BOND | OVERLOAD_FUSION => 2500,
            CYBER_TWIN_DRAGON => 4000,
            CYBER_END_DRAGON => 3900,
            CHIMERATECH_OVERDRAGON => 3100,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = card_of(t, c) else { return false };
        match (c.kind, code) {
            (ChoiceKind::Activate, POWER_BOND) => !bond(t),
            (ChoiceKind::Activate, OVERLOAD_FUSION) => {
                let machines = overload(&ctx);
                machines < 3 || machines * 800 <= ctx.field_strength(ctx.me)
            }
            // The Dragon it wears has to be there first.
            (ChoiceKind::NormalSummon, CYBERDARK_HORN | CYBERDARK_EDGE | CYBERDARK_KEEL) => wearable(&ctx).is_empty() && !wins_now(t, 800),
            (ChoiceKind::SpecialSummon, CYBER_ELTANIN) => {
                let light = ctx.graveyard(ctx.me).into_iter().chain(faces(&ctx, ctx.me))
                    .filter(|c| ctx.view_data(c).attribute & attributes::LIGHT != 0 && ctx.view_data(c).race & races::MACHINE != 0).count() as i32;
                let theirs: i32 = faces(&ctx, ctx.opp).iter().map(|c| c.attack.max(0)).sum();
                light < 4 || (theirs < ctx.field_strength(ctx.me) && light * 500 <= ctx.my_best_attack())
            }
            // The ones it banishes are the ones our Cyberdarks would wear.
            (ChoiceKind::SpecialSummon, RED_EYES_DARKNESS_METAL_DRAGON) => {
                let spare = faces(&ctx, ctx.me).iter().any(|c| is_dragon(&ctx, c) && c.attack <= 2000);
                !spare
            }
            (ChoiceKind::SpecialSummon, HARDENED_ARMED_DRAGON) => !ctx.hand().iter().any(|c| [RAINBOW_DARK_DRAGON, TRI_HORNED_DRAGON].iter().any(|k| ctx.is(c, *k))),
            (ChoiceKind::Activate, DRAGONS_GUNFIRE) if c.description & 0xf == 0 => ctx.opp_lp() > 1600 && ctx.hand_size(ctx.me) <= 5,
            // Of the monsters its fire takes one has to be theirs.
            (ChoiceKind::Activate, DRAGONS_GUNFIRE) => scorched(&ctx).is_none(),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let me = ctx.me;
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(CYBER_DRAGON), Some(Location::Hand)) {
            return t.pick(i);
        }
        if let Some(i) = self.phalanx(t) {
            return Some(i);
        }
        if let Some(i) = self.arm(t) {
            return Some(i);
        }
        if let Some(i) = self.fuse(t) {
            return Some(i);
        }
        // Aklys in its wearer's place, or for Vajrayana's price, takes a card.
        if before_battle(t) {
            if let Some(i) = t.activate_from(DRAGUNITY_KNIGHT_VAJRAYANA, Location::MonsterZone) {
                let aklys = ctx.spell_traps(me).iter().any(|c| ctx.is(c, DRAGUNITY_AKLYS)) && !(ctx.monsters(ctx.opp).is_empty() && ctx.spell_traps(ctx.opp).is_empty());
                let through = ctx.monsters(ctx.opp).is_empty() || (ctx.opp_best_attack() >= 1900 && ctx.opp_best_attack() < 3800);
                if aklys || through {
                    return t.pick(i);
                }
            }
        }
        // What none of ours beats does not attack until our next turn is over.
        if let Some(i) = t.activate_from(BLIZZARD_DRAGON, Location::MonsterZone) {
            let big = faces(&ctx, ctx.opp).into_iter().filter(|c| c.attack >= 1500 && ctx.reaches(c, BLIZZARD_DRAGON, true, false)).max_by_key(|c| c.attack);
            if let Some(target) = big {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        if let Some(target) = scorched(&ctx) {
            let i = t.find_where(|c| c.kind == ChoiceKind::Activate && c.code().map(|k| ctx.canonical(k)) == Some(DRAGONS_GUNFIRE) && c.description & 0xf == 1);
            if let Some(i) = i {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        if let Some(i) = t.activate(STAMPING_DESTRUCTION) {
            if let Some(target) = ctx.spell_traps(ctx.opp).into_iter().filter(|c| ctx.reaches(c, STAMPING_DESTRUCTION, true, true)).max_by_key(|c| ctx.threat(c)) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        // One more Normal Summon for 500, while somebody is ready for it.
        if ctx.my_lp() > 1500 && ctx.obs.summon_used && ctx.free_monster_zones(me) > 0 {
            let ready = (cyberdark_in_hand(&ctx) && !wearable(&ctx).is_empty())
                || (ctx.in_hand(DRAGUNITY_DUX) && wearable(&ctx).iter().any(|c| ctx.view_data(c).in_set(DRAGUNITY)))
                || (before_battle(t) && ctx.monsters(ctx.opp).is_empty() && ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0 && ctx.view_data(c).attack >= 1500));
            if ready {
                if let Some(i) = t.activate(ULTIMATE_OFFERING) {
                    return t.pick(i);
                }
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate(DARK_ERUPTION) {
            return t.pick(i);
        }
        if !ctx.main1() || ctx.obs.turn == 1 {
            // Its work is done: the virus is worth more than the body.
            for (code, least) in [(ERADICATOR_EPIDEMIC_VIRUS, 2500), (DECK_DEVASTATION_VIRUS, 2000)] {
                if let (Some(i), Some((at, _))) = (t.activate(code), spent(t, least)) {
                    if virus_worth(&ctx, code) {
                        return t.pick_targeting(i, vec![at]);
                    }
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        match self.rank(t, c) {
            Some(None) if blocks(t, c) => Some(Some(120.0)),
            told => told,
        }
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        (card_of(t, c)? == BLACK_ROSE_DRAGON).then_some(false)
    }

    fn extra_summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let theirs = (ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len()) as f64;
        let phalanx = ctx.graveyard(ctx.me).iter().chain(ctx.monsters(ctx.me).iter()).any(|c| ctx.is(c, DRAGUNITY_PHALANX));
        Some(match card_of(t, c)? {
            TRISHULA_DRAGON_OF_THE_ICE_BARRIER => Some(5200.0 + 250.0 * theirs.min(2.0)),
            // Phalanx on its wing makes a Level 8 the same turn.
            DRAGUNITY_KNIGHT_VAJRAYANA => Some(if phalanx { 5400.0 } else { 2100.0 }),
            SCRAP_DRAGON => Some(5000.0 + 100.0 * theirs.min(2.0)),
            STARDUST_DRAGON => Some(5050.0),
            BRIONAC_DRAGON_OF_THE_ICE_BARRIER => Some(3600.0 + 300.0 * theirs.min(3.0)),
            GAIA_KNIGHT_THE_FORCE_OF_EARTH => Some(4200.0),
            IRON_CHAIN_DRAGON => Some(4100.0),
            _ => return None,
        })
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        let code = card_of(t, c)?;
        Some(match code {
            CYBERDARK_HORN | CYBERDARK_EDGE | CYBERDARK_KEEL | CYBERDARK_DRAGON | DRAGUNITY_DUX | DRAGUNITY_KNIGHT_VAJRAYANA
            | ARMAGEDDON_KNIGHT | TWIN_HEADED_BEHEMOTH | MASKED_DRAGON | DRAGUNITY_AKLYS => Response::new(140.0),
            FUTURE_FUSION if place(c) == Some(Location::SpellTrapZone) => Response::new(120.0),
            ERADICATOR_EPIDEMIC_VIRUS | DECK_DEVASTATION_VIRUS => {
                let least = if code == ERADICATOR_EPIDEMIC_VIRUS { 2500 } else { 2000 };
                match spent(t, least) {
                    // It is lost anyway.
                    Some((at, true)) => Response::targeting(98.0, vec![at]),
                    // Before they have drawn and Set, or with a hand full of cards.
                    Some((at, false)) if !ctx.my_turn() && ctx.obs.chain.is_empty() && virus_worth(&ctx, code) && ctx.incoming_attack().is_none() => Response::targeting(70.0, vec![at]),
                    _ => Response::no(),
                }
            }
            // The one they attack is lost otherwise.
            CYBERNETIC_HIDDEN_TECHNOLOGY => {
                let hurts = ctx.incoming_attack().map_or(false, |(a, b)| ctx.attack_hurts(a, b));
                if hurts { Response::new(80.0) } else { Response::no() }
            }
            ULTIMATE_OFFERING if place(c) == Some(Location::SpellTrapZone) && t.view(c).map_or(false, |v| v.position.face_up) => Response::no(),
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        match t.ctx.canonical(code) {
            CYBERDARK_DRAGON | CHIMERATECH_OVERDRAGON | CYBER_ELTANIN | CYBER_TWIN_DRAGON | CYBER_END_DRAGON | FIVE_HEADED_DRAGON => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        t.decision.hint == Hint::FusionMaterial && (asker(t) == Some(OVERLOAD_FUSION) || (asker(t) == Some(FUTURE_FUSION) && t.memory.fusion_selection.as_ref().map(|f| f.destination) == Some(CHIMERATECH_OVERDRAGON)))
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        if t.decision.kind != DecisionKind::Option {
            return None;
        }
        match asker(t)? {
            // Fetch a wearer (1), or send the Dragon it is to wear (2).
            DRAGON_RAVINE => {
                let small = wearable(&ctx).iter().any(|c| ctx.is(c, DRAGUNITY_PHALANX));
                let host = ctx.in_hand(DRAGUNITY_DUX) || cyberdark_in_hand(&ctx);
                let wanted = if small || (!wearable(&ctx).is_empty() && !host) { 1 } else { 2 };
                t.choices().find(|(_, c)| c.description & 0xf == wanted).map(|(i, _)| i).or(Some(0))
            }
            // Spells or Traps.
            ERADICATOR_EPIDEMIC_VIRUS => Some((ctx.set_backrow(ctx.opp).len() >= 2) as usize),
            _ => None,
        }
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let by = asker(t)?;
        let data = ctx.data(code);
        let worth = self.value(&ctx, code).unwrap_or(if data.is_monster() { data.attack } else { 1000 }) as f64;
        let fallen = |code: u32| ctx.count_in(ctx.me, Location::Graveyard, code) > 0;
        if m.at.location == Location::Extra {
            return Some(match code {
                CHIMERATECH_OVERDRAGON if by == FUTURE_FUSION => if ctx.in_hand(OVERLOAD_FUSION) { 9900.0 } else { 100.0 },
                FIVE_HEADED_DRAGON => 9800.0,
                CYBER_TWIN_DRAGON => 9500.0,
                CYBER_END_DRAGON => 9000.0,
                CHIMERATECH_OVERDRAGON => 9300.0,
                _ => return None,
            });
        }
        // The Dragon a wearer takes: Phalanx for a Synchro Monster, else the strongest.
        let synchro = ctx.count_in(ctx.me, Location::Graveyard, DRAGUNITY_PHALANX) > 0;
        if m.at.location == Location::Graveyard && (CYBERDARKS.contains(&by) || [DRAGUNITY_DUX, DRAGUNITY_KNIGHT_VAJRAYANA, CYBERDARK_DRAGON].contains(&by)) {
            return Some(match code {
                DRAGUNITY_PHALANX if by != CYBERDARK_DRAGON && synchro && ctx.my_turn() && ctx.free_monster_zones(ctx.me) > 0 => 9000.0,
                _ => data.attack as f64,
            });
        }
        let lacking = |code: u32| match code {
            // What the Graveyard lacks, for whoever is to wear it.
            DRAGUNITY_PHALANX if !fallen(code) => 5200.0,
            HUNTER_DRAGON => if fallen(code) { 3000.0 } else { 5000.0 },
            RAINBOW_DARK_DRAGON if ctx.in_hand(CYBERDARK_IMPACT) => 3500.0,
            TWIN_HEADED_BEHEMOTH => 2500.0,
            CYBERDARK_HORN | CYBERDARK_EDGE | CYBERDARK_KEEL if !fallen(code) && !wearable(&ctx).is_empty() => 3200.0,
            DRAGUNITY_AKLYS => 2400.0,
            _ => 0.0,
        };
        match t.decision.hint {
            Hint::ToGraveyard if m.at.location == Location::Deck => Some(lacking(code)),
            Hint::FusionMaterial if by == FUTURE_FUSION && m.at.location == Location::Deck => {
                let named = t.memory.fusion_selection.as_ref().map(|f| f.destination);
                if named == Some(FIVE_HEADED_DRAGON) {
                    let taken = |code: u32| t.memory.fusion_selection.as_ref().map_or(0, |f| f.selected.iter().filter(|s| s.code.map(|c| ctx.canonical(c)) == Some(code)).count());
                    return Some(match code {
                        HUNTER_DRAGON => if taken(code) < 2 { 6000.0 } else { 1500.0 },
                        RAINBOW_DARK_DRAGON => 5500.0,
                        TRI_HORNED_DRAGON => 5000.0,
                        MASKED_DRAGON => 3000.0,
                        HARDENED_ARMED_DRAGON => 2800.0,
                        VANGUARD_OF_THE_DRAGON | LUSTER_DRAGON => 2500.0,
                        RED_EYES_DARKNESS_METAL_DRAGON => 100.0,
                        _ => 2000.0,
                    });
                }
                Some(4000.0 - worth / 10.0)
            }
            Hint::FusionMaterial | Hint::Banish if by == OVERLOAD_FUSION && m.at.location == Location::Graveyard => Some(4000.0),
            // Hunter Dragon stays behind for the next Cyberdark.
            Hint::FusionMaterial | Hint::Banish if by == DRAGONS_MIRROR => Some(match code {
                HUNTER_DRAGON => if ctx.count_in(ctx.me, Location::Graveyard, code) >= 2 { 1000.0 } else { -500.0 },
                RAINBOW_DARK_DRAGON => if ctx.in_hand(CYBERDARK_IMPACT) { 0.0 } else { 3500.0 },
                _ => if m.at.location == Location::Graveyard { 3000.0 } else { 500.0 - worth / 10.0 },
            }),
            Hint::Banish => Some(match code {
                HUNTER_DRAGON | DRAGUNITY_PHALANX => -4000.0,
                _ => -worth,
            }),
            Hint::ToDeck if by == CYBERDARK_IMPACT => Some(match m.at.location {
                Location::Graveyard => 3000.0,
                Location::Hand => 1000.0,
                _ => 0.0,
            }),
            Hint::AddToHand if by == DRAGON_RAVINE => Some(match code {
                DRAGUNITY_DUX => 5000.0,
                DRAGUNITY_PHALANX => 3000.0,
                _ => 1000.0,
            }),
            Hint::AddToHand if by == TERRAFORMING => Some(if code == DRAGON_RAVINE { 5000.0 } else { 1000.0 }),
            Hint::AddToHand if by == DARK_ERUPTION => Some(match code {
                CYBERDARK_HORN | CYBERDARK_EDGE | CYBERDARK_KEEL => if ctx.in_hand(code) { 3000.0 } else { 3500.0 },
                ARMAGEDDON_KNIGHT => if wearable(&ctx).is_empty() { 4000.0 } else { 2000.0 },
                _ => data.attack as f64 / 2.0,
            }),
            // Masked Dragon and Twin-Headed Behemoth: bodies first.
            Hint::SpecialSummon if by == MASKED_DRAGON => Some(match code {
                MASKED_DRAGON => 3000.0,
                TWIN_HEADED_BEHEMOTH => 2500.0,
                HARDENED_ARMED_DRAGON => 2000.0,
                _ => data.attack as f64,
            }),
            Hint::Summon => {
                let ready = !wearable(&ctx).is_empty();
                Some(match code {
                    DRAGUNITY_DUX => 5000.0,
                    CYBERDARK_HORN | CYBERDARK_EDGE | CYBERDARK_KEEL => if ready { 4500.0 } else { 0.0 },
                    _ => data.attack as f64 + if data.tributes() > 0 { -5000.0 } else { 0.0 },
                })
            }
            // Vajrayana's price: Aklys destroys a card as it goes.
            Hint::ToGraveyard if by == DRAGUNITY_KNIGHT_VAJRAYANA => Some(if code == DRAGUNITY_AKLYS { 5000.0 } else { 0.0 }),
            Hint::SynchroMaterial => Some(-(data.attack as f64) - if data.is_extra() && code != DRAGUNITY_KNIGHT_VAJRAYANA { 3000.0 } else { 0.0 }),
            Hint::Release if by == ERADICATOR_EPIDEMIC_VIRUS || by == DECK_DEVASTATION_VIRUS => Some(-(ctx.card(m.at).map_or(data.attack, |v| v.attack) as f64)),
            _ => None,
        }
    }

    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        code == ARMAGEDDON_KNIGHT || (CYBERDARKS.contains(&code) && !wearable(ctx).is_empty())
    }
}

/// Their hand and field hold enough for a virus to take.
fn virus_worth(ctx: &Ctx, code: u32) -> bool {
    let hand = ctx.hand_size(ctx.opp) as usize;
    if code == ERADICATOR_EPIDEMIC_VIRUS {
        let rows = ctx.spell_traps(ctx.opp).len();
        return hand + 2 * rows >= 4;
    }
    let small = faces(ctx, ctx.opp).iter().filter(|c| c.attack <= 1500).count();
    hand + 2 * small >= 3
}

impl Pilot {
    /// What our Normal Summon goes to, and what is Set: `None` for no opinion,
    /// `Some(None)` for a monster that stays in the hand.
    fn rank(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let set = c.kind == ChoiceKind::SetMonster;
        let best = ctx.opp_best_attack();
        let theirs = ctx.monsters(ctx.opp);
        let bare = ctx.monsters(ctx.me).is_empty();
        if CYBERDARKS.contains(&code) {
            if set {
                return Some((bare && wearable(&ctx).is_empty()).then_some(100.0));
            }
            if wearable(&ctx).is_empty() {
                return Some(None);
            }
            let whole = armed(&ctx);
            let fits = match code {
                CYBERDARK_HORN if theirs.iter().any(|c| !c.position.attack) => 200.0,
                CYBERDARK_EDGE if best >= whole || whole / 2 >= ctx.opp_lp() => 300.0,
                CYBERDARK_KEEL if theirs.iter().any(|c| c.position.face_up && ctx.battle_stat(c) < whole) => 100.0,
                _ => 0.0,
            };
            // A second copy goes before the only one Cyberdark Impact! needs.
            return Some(Some(3000.0 + fits + whole as f64 / 10.0));
        }
        let small = wearable(&ctx).iter().any(|c| ctx.view_data(c).in_set(DRAGUNITY));
        Some(match code {
            DRAGUNITY_DUX if !set => Some(if small { 4500.0 } else { 1700.0 }),
            DRAGUNITY_AKLYS | DRAGUNITY_PARTISAN if !set && ctx.in_hand(DRAGUNITY_DUX) => Some(3000.0),
            DRAGUNITY_PHALANX | DRAGUNITY_AKLYS | DRAGUNITY_PARTISAN => (set && bare).then_some(200.0),
            // They put the Dragon there that the Cyberdark of the next turn wears.
            ARMAGEDDON_KNIGHT if !set => Some(if wearable(&ctx).is_empty() { 3300.0 } else { 2100.0 }),
            DARK_GREPHER if !set => Some(if wearable(&ctx).is_empty() { 3100.0 } else { 1900.0 }),
            VANGUARD_OF_THE_DRAGON if !set && wants_dragon(&ctx) && ctx.hand().iter().any(|c| is_dragon(&ctx, c) && ctx.view_data(c).level <= 3) => Some(2900.0),
            PROTO_CYBER_DRAGON | CYBER_DRAGON_ZWEI if !set && (ctx.in_hand(POWER_BOND) || ctx.in_hand(POLYMERIZATION)) && ctx.in_hand(CYBER_DRAGON) => Some(3600.0),
            ARMORED_CYBERN => set.then_some(1500.0),
            PROTO_CYBER_DRAGON => set.then_some(500.0),
            // Better in battle than in the hand: fallen, it is worn.
            HUNTER_DRAGON if !set => Some(if best < 1700 || wants_dragon(&ctx) { 1900.0 } else { 900.0 }),
            HUNTER_DRAGON => None,
            _ => return opening(t, c),
        })
    }
}
