//! The `ally-of-justice` theme: DARK Machines, small Tuners among them.
//!
//! Black Salvo waits until a Level 4 DARK Machine lies in the Graveyard, then
//! the two are a Level 7 Synchro Monster for one Normal Summon; Junk Synchron
//! does the same with a Level 2 for Ally of Justice Catastor. Quarantine
//! stands on the field until then. Where their monsters are LIGHT, or DNA
//! Transplant and Genex Ally Changer make them so, Core Destroyer and Thousand
//! Arms do the fighting. Reverse Break and Enemy Catcher take monsters that
//! were turned face-down before. The big Normal Monsters come by Ancient Rules
//! beside the Normal Summon, Ally Mind with an Acrobat Monkey for a Level 8.
//! The three Reactors together become Flying Fortress SKY FIRE, and Dark
//! Flattop takes one of them back every turn.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Position};
use ygo_policies::tactics;
use crate::common::battle::before_battle;
use crate::common::choices::{asker, card_of, place};
use crate::common::copies::seen;
use crate::common::field::faces;

const ACROBAT_MONKEY: u32 = 47372349;
const ALLY_MIND: u32 = 40155554;
const ALLY_OF_JUSTICE_CATASTOR: u32 = 26593852;
const ALLY_OF_JUSTICE_CLAUSOLAS: u32 = 89386122;
const ALLY_OF_JUSTICE_CORE_DESTROYER: u32 = 36629203;
const ALLY_OF_JUSTICE_COSMIC_GATEWAY: u32 = 8822710;
const ALLY_OF_JUSTICE_CYCLE_READER: u32 = 8233522;
const ALLY_OF_JUSTICE_CYCLONE_CREATOR: u32 = 45586855;
const ALLY_OF_JUSTICE_DECISIVE_ARMOR: u32 = 9888196;
const ALLY_OF_JUSTICE_ENEMY_CATCHER: u32 = 45033006;
const ALLY_OF_JUSTICE_FIELD_MARSHAL: u32 = 69461394;
const ALLY_OF_JUSTICE_GARADHOLG: u32 = 25771826;
const ALLY_OF_JUSTICE_NULLFIER: u32 = 76650663;
const ALLY_OF_JUSTICE_QUARANTINE: u32 = 72845813;
const ALLY_OF_JUSTICE_REVERSE_BREAK: u32 = 55982698;
const ALLY_OF_JUSTICE_RUDRA: u32 = 52265835;
const ALLY_OF_JUSTICE_THOUSAND_ARMS: u32 = 85876417;
const ALLY_OF_JUSTICE_THUNDER_ARMOR: u32 = 71438011;
const ALLY_OF_JUSTICE_UNKNOWN_CRUSHER: u32 = 22371016;
const ALLY_OF_JUSTICE_UNLIMITER: u32 = 82377606;
const ALLY_SALVO: u32 = 59482302;
const ANCIENT_RULES: u32 = 10667321;
const BIRTHRIGHT: u32 = 35539880;
const BLACK_ROSE_DRAGON: u32 = 73580471;
const BLACK_SALVO: u32 = 88671720;
const BOOK_OF_ECLIPSE: u32 = 35480699;
const CHAOS_BURST: u32 = 4923662;
const COMMON_CHARITY: u32 = 40465719;
const CURSE_OF_ANUBIS: u32 = 66742250;
const CYBER_TECH_ALLIGATOR: u32 = 48766543;
const DARK_ERUPTION: u32 = 674561;
const DARK_FLATTOP: u32 = 67904682;
const DARK_ILLUSION: u32 = 5562461;
const DNA_TRANSPLANT: u32 = 56769674;
const FAKE_EXPLOSION: u32 = 41234315;
const FLYING_FORTRESS_SKY_FIRE: u32 = 16898077;
const FOOLISH_BURIAL: u32 = 81439173;
const GENEX_ALLY_CHANGER: u32 = 20127343;
const JUNK_SYNCHRON: u32 = 63977008;
const JUSTI_BREAK: u32 = 62271284;
const KARAKURI_SHOGUN_MDL_00_BUREI: u32 = 23874409;
const KARAKURI_STEEL_SHOGUN_MDL_00X_BUREIDO: u32 = 66976526;
const KARAKURI_STRATEGIST_MDL_248_NISHIPACHI: u32 = 66625883;
const LEECHING_THE_LIGHT: u32 = 90263923;
const MACHINA_ARMORED_UNIT: u32 = 31828916;
const MAGIC_PLANTER: u32 = 1073952;
const MECHANICALCHASER: u32 = 7359741;
const MYSTIC_PLASMA_ZONE: u32 = 18161786;
const MYSTIC_TOMATO: u32 = 83011277;
const NOBLEMAN_OF_CROSSOUT: u32 = 71044499;
const SCRAP_DRAGON: u32 = 76774528;
const SCROLL_OF_BEWITCHMENT: u32 = 10352095;
const SOLIDARITY: u32 = 86780027;
const SPELL_REACTOR_RE: u32 = 15175429;
const SUMMONERS_ART: u32 = 79816536;
const SUMMON_REACTOR_SK: u32 = 89493368;
const SWORDS_OF_CONCEALING_LIGHT: u32 = 12923641;
const TRAP_REACTOR_Y_FI: u32 = 52286175;
const TRISHULA_DRAGON_OF_THE_ICE_BARRIER: u32 = 52687916;
const WHITE_ELEPHANTS_GIFT: u32 = 18756904;

const REACTORS: [u32; 3] = [SUMMON_REACTOR_SK, TRAP_REACTOR_Y_FI, SPELL_REACTOR_RE];
const BIG_NORMALS: [u32; 3] = [CYBER_TECH_ALLIGATOR, ALLY_OF_JUSTICE_CLAUSOLAS, ALLY_MIND];

#[derive(Clone, Default)]
pub struct Pilot {
    /// The monster Genex Ally Changer made LIGHT, and the turn it did.
    marked: Option<(u32, CardRef)>,
}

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

/// Our monster of the least worth, among those that fit.
fn our_least<'a>(ctx: &Ctx<'a>, fits: impl Fn(&CardView) -> bool) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| fits(c)).min_by_key(|c| c.attack.max(c.defense))
}

/// Some of these Levels, one at least, add up to `sum`.
fn adds_up(levels: &[u32], sum: u32) -> bool {
    sum > 0 && (0..levels.len()).any(|i| levels[i] == sum || (levels[i] < sum && adds_up(&levels[i + 1..], sum - levels[i])))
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

/// A Normal Monster of ours for White Elephant's Gift: one that has made its
/// attack, or that theirs will take.
fn gift(t: &Turn) -> Option<CardRef> {
    let ctx = t.ctx;
    let late = !ctx.main1() || !t.has(ChoiceKind::EnterBattle);
    let best = ctx.opp_best_attack();
    let given = our_least(&ctx, |c| c.position.face_up && ctx.view_data(c).is(types::NORMAL) && !ctx.view_data(c).is(types::TOKEN) && (late || c.attack < best))?;
    // The last one stays where theirs would end the duel without it.
    if ctx.monsters(ctx.me).len() == 1 && ctx.opp_attack_potential() >= ctx.my_lp() {
        return None;
    }
    (given.attack < best || (given.attack <= 1900 && ctx.hand_size(ctx.me) <= 2)).then_some(given.at)
}

/// Nothing stands between theirs and Life Points that run low: any monster
/// Set there is worth its card.
fn blocks(t: &Turn, c: &Choice) -> bool {
    let ctx = t.ctx;
    c.kind == ChoiceKind::SetMonster && ctx.monsters(ctx.me).is_empty() && !ctx.monsters(ctx.opp).is_empty() && ctx.my_lp() - ctx.opp_attack_potential() < 4000
}

/// A Level 4 DARK Machine lies ready for Black Salvo.
fn salvo_ready(ctx: &Ctx) -> bool {
    ctx.free_monster_zones(ctx.me) >= 2
        && ctx.graveyard(ctx.me).iter().any(|c| {
            let data = ctx.view_data(c);
            data.is_monster() && data.level == 4 && data.race & races::MACHINE != 0 && data.attribute & attributes::DARK != 0
        })
}

/// A Level 2 lies ready for Junk Synchron.
fn junk_ready(ctx: &Ctx) -> bool {
    ctx.free_monster_zones(ctx.me) >= 2 && ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level == 2 && !ctx.view_data(c).is_tuner())
}

/// A Synchro Monster of this Level waits in our Extra Deck.
fn waits(ctx: &Ctx, level: u32) -> bool {
    ctx.obs.cards.iter().any(|c| c.at.controller == ctx.me && c.at.location == Location::Extra && c.code.is_some() && ctx.view_data(c).is(types::SYNCHRO) && ctx.view_data(c).level == level)
}

/// This Tuner Level makes a Synchro Monster worth its material: with `more`
/// brought from the Graveyard always, else where theirs stand above ours.
fn tunes(ctx: &Ctx, tuner: u32, more: &[u32]) -> bool {
    let mut others: Vec<u32> = faces(ctx, ctx.me).iter().filter(|c| !ctx.view_data(c).is_tuner() && !ctx.view_data(c).is_extra() && c.attack <= 2400).map(|c| c.level).collect();
    others.extend(more);
    let makes = |levels: &[u32]| levels.iter().any(|w| waits(ctx, *w) && *w > tuner && adds_up(&others, *w - tuner));
    let behind = !ctx.monsters(ctx.opp).is_empty() && ctx.opp_best_attack() >= ctx.my_best_attack();
    let free = !more.is_empty();
    (makes(&[7, 8, 9, 10]) && (free || behind || ctx.my_best_attack() < 2000)) || (makes(&[5, 6]) && (free || behind))
}

/// The card of the hand that a discard costs us least.
fn spare<'a>(pilot: &Pilot, ctx: &Ctx<'a>, limit: i32) -> Option<&'a CardView> {
    let worth = |c: &CardView| {
        let data = ctx.view_data(c);
        pilot.value(ctx, ctx.canonical(c.code.unwrap_or(0))).unwrap_or(if data.is_monster() { data.attack } else { 1500 })
    };
    ctx.hand().into_iter().min_by_key(|c| worth(c)).filter(|c| worth(c) <= limit)
}

impl Pilot {
    /// Their monster is LIGHT now, as far as we can tell.
    fn lit(&self, ctx: &Ctx, c: &CardView) -> bool {
        c.position.face_up
            && (ctx.face_up_on_field(ctx.me, DNA_TRANSPLANT) || ctx.view_data(c).attribute & attributes::LIGHT != 0 || self.marked == Some((ctx.obs.turn, c.at)))
    }

    /// Our monsters that destroy a LIGHT monster whatever its ATK.
    fn hunter(&self, ctx: &Ctx) -> bool {
        faces(ctx, ctx.me).iter().any(|c| c.position.attack && !c.negated && [ALLY_OF_JUSTICE_CORE_DESTROYER, ALLY_OF_JUSTICE_UNKNOWN_CRUSHER].iter().any(|k| ctx.is(c, *k)))
    }

    /// A monster of theirs the hunters lack only the Attribute for.
    fn unlit<'a>(&self, ctx: &Ctx<'a>) -> Option<&'a CardView> {
        faces(ctx, ctx.opp).into_iter().filter(|c| !self.lit(ctx, c)).max_by_key(|c| c.attack.max(c.defense))
    }

    /// Unlimiter's target: doubled it wins the duel or takes their best monster.
    fn doubled(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        if !before_battle(t) || !ctx.attack_locks().is_empty() {
            return None;
        }
        let best = faces(&ctx, ctx.me).into_iter().filter(|c| c.position.attack && ctx.view_data(c).in_set(1) && !ctx.is(c, ALLY_OF_JUSTICE_UNLIMITER) && ctx.can_attack(c)).max_by_key(|c| ctx.view_data(c).attack)?;
        let whole = 2 * ctx.view_data(best).attack;
        let theirs = ctx.opp_best_attack();
        let wins = ctx.monsters(ctx.opp).is_empty() && whole >= ctx.opp_lp();
        (wins || (theirs >= best.attack && theirs >= 2000 && theirs < whole)).then_some(best.at)
    }

    /// The discard for Cyclone Creator: their Set cards go back to the hand
    /// for a turn, which is worth one of ours only before an attack.
    fn cyclone(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        let rows = ctx.set_backrow(ctx.opp).len();
        let ours: i32 = faces(&ctx, ctx.me).iter().filter(|c| c.position.attack && ctx.can_attack(c)).map(|c| c.attack).sum();
        if !before_battle(t) || !ctx.attack_locks().is_empty() || rows == 0 || ours < 1700 || ctx.opp_best_attack() >= ctx.my_best_attack() {
            return None;
        }
        spare(self, &ctx, if rows >= 2 { 1200 } else { 800 }).map(|c| c.at)
    }

    /// Everything that turns their monsters into what ours can take.
    fn expose(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !before_battle(t) || !ctx.attack_locks().is_empty() {
            return None;
        }
        let coming = summon_open(t) && (ctx.in_hand(ALLY_OF_JUSTICE_CORE_DESTROYER) || ctx.in_hand(ALLY_OF_JUSTICE_UNKNOWN_CRUSHER));
        if let Some(target) = self.unlit(&ctx) {
            if self.hunter(&ctx) && ctx.battle_stat(target) >= 1200 {
                for code in [GENEX_ALLY_CHANGER, SCROLL_OF_BEWITCHMENT] {
                    if let Some(i) = t.activate(code) {
                        self.marked = Some((ctx.obs.turn, target.at));
                        return t.pick_targeting(i, vec![target.at]);
                    }
                }
            }
            if self.hunter(&ctx) || coming || (ctx.in_hand(ALLY_OF_JUSTICE_COSMIC_GATEWAY) && ctx.monsters(ctx.opp).len() >= 2) {
                if let Some(i) = t.activate(DNA_TRANSPLANT) {
                    return t.pick(i);
                }
            }
        }
        // Theirs face-down first, then the one that destroys what lies so.
        let breaker = summon_open(t) && ctx.in_hand(ALLY_OF_JUSTICE_REVERSE_BREAK);
        let catcher = summon_open(t) && ctx.in_hand(ALLY_OF_JUSTICE_ENEMY_CATCHER) && !ctx.monsters(ctx.me).is_empty();
        let upright = faces(&ctx, ctx.opp).iter().filter(|c| c.attack >= 1500).count();
        if upright > 0 && (breaker || catcher || ctx.in_hand(NOBLEMAN_OF_CROSSOUT)) && ctx.opp_best_attack() >= ctx.my_best_attack() {
            for code in [SWORDS_OF_CONCEALING_LIGHT, BOOK_OF_ECLIPSE] {
                if let Some(i) = t.activate(code) {
                    return t.pick(i);
                }
            }
        }
        // The ATK of theirs for each of ours: the last attack.
        let ours: Vec<&CardView> = faces(&ctx, ctx.me).into_iter().filter(|c| c.position.attack && ctx.can_attack(c)).collect();
        if let Some(target) = faces(&ctx, ctx.opp).into_iter().filter(|c| self.lit(&ctx, c)).max_by_key(|c| c.attack) {
            let theirs: i32 = ctx.monsters(ctx.opp).iter().map(|c| ctx.battle_stat(c)).sum();
            let whole: i32 = ours.iter().map(|c| c.attack + target.attack).sum();
            if whole - theirs >= ctx.opp_lp() || (ours.len() >= 2 && ctx.opp_best_attack() >= ctx.my_best_attack()) {
                if let Some(i) = t.activate(LEECHING_THE_LIGHT) {
                    return t.pick_targeting(i, vec![target.at]);
                }
            }
        }
        if let (Some(i), Some(at)) = (t.activate(ALLY_OF_JUSTICE_UNLIMITER), self.doubled(t)) {
            return t.pick_targeting(i, vec![at]);
        }
        if let (Some(i), Some(cost)) = (t.activate_from(ALLY_OF_JUSTICE_CYCLONE_CREATOR, Location::MonsterZone), self.cyclone(t)) {
            return t.pick_targeting(i, vec![cost]);
        }
        None
    }

    /// The Reactors, SKY FIRE and Dark Flattop.
    fn fortress(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate_from(SUMMON_REACTOR_SK, Location::MonsterZone) {
            return t.pick(i);
        }
        if ctx.free_monster_zones(ctx.me) > 0 {
            if let Some(i) = t.activate_from(DARK_FLATTOP, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(FLYING_FORTRESS_SKY_FIRE, Location::MonsterZone) {
            if let (Some(cost), Some(target)) = (spare(self, &ctx, 2000), their_worst(&ctx, FLYING_FORTRESS_SKY_FIRE, true, |_| true)) {
                return t.pick_targeting(i, vec![cost.at, target.at]);
            }
        }
        // All their Spells and Traps for a card, or one that is Set for none.
        let armor = |n: u64| t.find_where(|c| c.kind == ChoiceKind::Activate && c.code().map(|k| ctx.canonical(k)) == Some(ALLY_OF_JUSTICE_DECISIVE_ARMOR) && c.description & 0xf == n);
        let (one, all) = (armor(0), armor(1));
        if let (Some(i), Some(cost), true) = (all, spare(self, &ctx, 1500), ctx.spell_traps(ctx.opp).len() >= 2) {
            return t.pick_targeting(i, vec![cost.at]);
        }
        if let (Some(i), Some(target)) = (one, their_worst(&ctx, ALLY_OF_JUSTICE_DECISIVE_ARMOR, true, |c| !c.position.face_up)) {
            return t.pick_targeting(i, vec![target.at]);
        }
        None
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let twice = ctx.count_in(ctx.me, Location::Hand, code) >= 2;
        let salvo = ctx.in_hand(BLACK_SALVO) && !salvo_ready(ctx);
        let rises = ctx.in_hand(BIRTHRIGHT) || ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up && ctx.is(c, BIRTHRIGHT));
        Some(match code {
            BLACK_SALVO => if salvo_ready(ctx) && !twice { 2500 } else { 1500 },
            // In the Graveyard Black Salvo takes them back.
            ALLY_OF_JUSTICE_QUARANTINE | ALLY_OF_JUSTICE_NULLFIER | ALLY_OF_JUSTICE_GARADHOLG | MECHANICALCHASER => if salvo { 500 } else if twice { 1300 } else { 1700 },
            ALLY_OF_JUSTICE_THOUSAND_ARMS | ALLY_OF_JUSTICE_REVERSE_BREAK => if salvo { 400 } else { 1300 },
            ALLY_OF_JUSTICE_CORE_DESTROYER => 1800,
            ALLY_OF_JUSTICE_UNLIMITER => if ctx.in_hand(JUNK_SYNCHRON) { 300 } else { 900 },
            ALLY_SALVO | ALLY_OF_JUSTICE_CYCLE_READER => 700,
            JUNK_SYNCHRON => 2200,
            ALLY_OF_JUSTICE_THUNDER_ARMOR | ALLY_OF_JUSTICE_COSMIC_GATEWAY => 700,
            CYBER_TECH_ALLIGATOR | ALLY_OF_JUSTICE_CLAUSOLAS | ALLY_MIND => if rises { 700 } else if ctx.in_hand(ANCIENT_RULES) && !twice { 2300 } else { 1000 },
            ANCIENT_RULES => if ctx.hand().iter().any(|c| BIG_NORMALS.iter().any(|k| ctx.is(c, *k))) { 2400 } else { 1100 },
            FLYING_FORTRESS_SKY_FIRE => if ctx.face_up_on_field(ctx.me, DARK_FLATTOP) { 100 } else { 1600 },
            SUMMON_REACTOR_SK => if ctx.in_hand(FAKE_EXPLOSION) || twice { 700 } else { 2000 },
            TRAP_REACTOR_Y_FI | SPELL_REACTOR_RE => if twice { 800 } else { 1600 },
            FAKE_EXPLOSION => if seen(ctx, SUMMON_REACTOR_SK) > 0 { 1900 } else { 900 },
            DNA_TRANSPLANT => if twice || ctx.face_up_on_field(ctx.me, code) { 700 } else { 2100 },
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = card_of(t, c) else { return false };
        match (c.kind, code) {
            (ChoiceKind::Activate, GENEX_ALLY_CHANGER | SCROLL_OF_BEWITCHMENT) => !(self.hunter(&ctx) && self.unlit(&ctx).is_some() && before_battle(t)),
            (ChoiceKind::Activate, ALLY_OF_JUSTICE_CYCLONE_CREATOR) => self.cyclone(t).is_none(),
            (ChoiceKind::Activate, ALLY_OF_JUSTICE_UNLIMITER) => self.doubled(t).is_none(),
            // The whole hand is too much for it.
            (ChoiceKind::Activate, ALLY_OF_JUSTICE_DECISIVE_ARMOR) => c.description & 0xf == 2,
            (ChoiceKind::Activate, WHITE_ELEPHANTS_GIFT) => gift(t).is_none(),
            (ChoiceKind::Activate, BOOK_OF_ECLIPSE) => ctx.my_turn() && !(ctx.in_hand(ALLY_OF_JUSTICE_REVERSE_BREAK) || ctx.in_hand(ALLY_OF_JUSTICE_ENEMY_CATCHER) || ctx.in_hand(NOBLEMAN_OF_CROSSOUT)),
            (ChoiceKind::Activate, MAGIC_PLANTER) => ctx.face_up_on_field(ctx.me, DNA_TRANSPLANT) && (self.hunter(&ctx) || ctx.in_hand(ALLY_OF_JUSTICE_CORE_DESTROYER)) && ctx.count_in(ctx.me, Location::SpellTrapZone, DNA_TRANSPLANT) < 2,
            // One LIGHT monster face-up destroys it.
            (ChoiceKind::NormalSummon, ALLY_OF_JUSTICE_REVERSE_BREAK) => faces(&ctx, ctx.opp).iter().any(|c| self.lit(&ctx, c)),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let me = ctx.me;
        if let Some(i) = self.fortress(t) {
            return Some(i);
        }
        if let Some(i) = t.activate(SUMMONERS_ART) {
            return t.pick(i);
        }
        if ctx.free_monster_zones(me) > 0 {
            if let Some(i) = t.activate(ANCIENT_RULES) {
                return t.pick(i);
            }
        }
        for code in [MACHINA_ARMORED_UNIT, SOLIDARITY, MYSTIC_PLASMA_ZONE] {
            if !ctx.face_up_on_field(me, code) && (code == MYSTIC_PLASMA_ZONE || ctx.spell_traps(me).len() < 4) {
                if let Some(i) = t.activate_from(code, Location::Hand) {
                    return t.pick(i);
                }
            }
        }
        // The Tuner that finds its material ready, or the material itself.
        let waiting = (salvo_ready(&ctx) && !ctx.in_hand(BLACK_SALVO) && ctx.count_in(me, Location::Graveyard, BLACK_SALVO) > 0)
            || (junk_ready(&ctx) && !ctx.in_hand(JUNK_SYNCHRON) && ctx.count_in(me, Location::Graveyard, JUNK_SYNCHRON) > 0);
        if waiting && summon_open(t) {
            if let Some(i) = t.activate(DARK_ERUPTION) {
                return t.pick(i);
            }
        }
        let lacks = (ctx.in_hand(BLACK_SALVO) && !salvo_ready(&ctx)) || (ctx.in_hand(JUNK_SYNCHRON) && !junk_ready(&ctx)) || ctx.in_hand(FAKE_EXPLOSION) || ctx.face_up_on_field(me, DARK_FLATTOP);
        if lacks {
            if let Some(i) = t.activate(FOOLISH_BURIAL) {
                return t.pick(i);
            }
        }
        self.expose(t)
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate(MAGIC_PLANTER) {
            return t.pick(i);
        }
        if let (Some(i), Some(given)) = (t.activate(WHITE_ELEPHANTS_GIFT), gift(t)) {
            return t.pick_targeting(i, vec![given]);
        }
        if ctx.hand_size(ctx.me) <= 4 {
            if let Some(i) = t.activate(DARK_ERUPTION) {
                return t.pick(i);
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

    fn extra_summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let theirs = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
        let fallen = |code: u32| ctx.count_in(ctx.me, Location::Graveyard, code) > 0;
        let bright = faces(&ctx, ctx.opp).iter().any(|c| ctx.view_data(c).attribute & attributes::DARK == 0) || ctx.face_up_on_field(ctx.me, DNA_TRANSPLANT);
        Some(match card_of(t, c)? {
            TRISHULA_DRAGON_OF_THE_ICE_BARRIER => (theirs + ctx.hand_size(ctx.opp) as usize >= 2).then_some(5600.0),
            ALLY_OF_JUSTICE_DECISIVE_ARMOR => Some(5300.0),
            ALLY_OF_JUSTICE_FIELD_MARSHAL => Some(5100.0),
            KARAKURI_STEEL_SHOGUN_MDL_00X_BUREIDO => Some(5000.0),
            DARK_FLATTOP => (REACTORS.iter().any(|k| fallen(*k)) || fallen(FLYING_FORTRESS_SKY_FIRE)).then_some(5050.0),
            SCRAP_DRAGON => Some(4900.0),
            KARAKURI_SHOGUN_MDL_00_BUREI => Some(4800.0),
            BLACK_ROSE_DRAGON => (ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 1500).then_some(5200.0),
            ALLY_OF_JUSTICE_CATASTOR => if bright { Some(4300.0) } else { return None },
            _ => return None,
        })
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        if attacker.negated || ctx.effects_drained() {
            return None;
        }
        let as_if = |attack: i32| Some(tactics::default_outcome(ctx, &CardView { attack, ..attacker.clone() }, target, 0));
        let lit = self.lit(ctx, target);
        match ctx.canonical(attacker.code?) {
            ALLY_OF_JUSTICE_CORE_DESTROYER if lit && ctx.reaches(target, ALLY_OF_JUSTICE_CORE_DESTROYER, false, true) => Some(Outcome::Win { trick: false }),
            ALLY_OF_JUSTICE_UNKNOWN_CRUSHER if lit => match tactics::default_outcome(ctx, attacker, target, 0) {
                Outcome::Lose if ctx.my_lp() - (ctx.battle_stat(target) - attacker.attack) >= 1500 => Some(Outcome::Trade),
                other => Some(other),
            },
            // It goes before damage against anything that is not LIGHT.
            ALLY_OF_JUSTICE_THOUSAND_ARMS if !lit => Some(Outcome::Lose),
            ALLY_OF_JUSTICE_GARADHOLG if lit => as_if(attacker.attack + 200),
            ALLY_OF_JUSTICE_RUDRA if lit => as_if(attacker.attack + 700),
            ALLY_OF_JUSTICE_REVERSE_BREAK if !target.position.face_up && ctx.reaches(target, ALLY_OF_JUSTICE_REVERSE_BREAK, false, true) => Some(Outcome::Win { trick: false }),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        let code = card_of(t, c)?;
        let struck = ctx.incoming_attack().and_then(|(a, b)| b.map(|b| (a, b)));
        let hurts = ctx.incoming_attack().map_or(false, |(a, b)| ctx.attack_hurts(a, b));
        let normals = |player: u8| ctx.monsters(player).iter().filter(|c| c.position.face_up && c.position.attack && ctx.view_data(c).is(types::NORMAL)).count();
        Some(match code {
            BLACK_SALVO | JUNK_SYNCHRON | KARAKURI_SHOGUN_MDL_00_BUREI | KARAKURI_STEEL_SHOGUN_MDL_00X_BUREIDO | MYSTIC_TOMATO | ALLY_OF_JUSTICE_ENEMY_CATCHER | DARK_FLATTOP => Response::new(140.0),
            SUMMON_REACTOR_SK if ctx.my_turn() && ctx.obs.chain.is_empty() => return None,
            SUMMON_REACTOR_SK | TRAP_REACTOR_Y_FI | SPELL_REACTOR_RE => Response::new(120.0),
            FLYING_FORTRESS_SKY_FIRE if !ctx.my_turn() => Response::new(115.0),
            MACHINA_ARMORED_UNIT if place(c) == Some(Location::SpellTrapZone) && t.view(c).map_or(false, |v| v.position.face_up) => Response::new(125.0),
            FAKE_EXPLOSION => {
                let there = [Location::Hand, Location::Graveyard].iter().any(|at| ctx.count_in(ctx.me, *at, SUMMON_REACTOR_SK) > 0);
                if there && ctx.free_monster_zones(ctx.me) > 0 { Response::new(92.0) } else { Response::no() }
            }
            DNA_TRANSPLANT if !ctx.my_turn() => match struck {
                // What attacks the hunter becomes its prey.
                Some((a, b)) if !self.lit(&ctx, a) && ctx.is(b, ALLY_OF_JUSTICE_CORE_DESTROYER) && !ctx.face_up_on_field(ctx.me, code) => Response::new(97.0),
                _ => Response::no(),
            },
            CHAOS_BURST => match struck {
                Some((a, b)) if hurts => Response::targeting(82.0, vec![b.at, a.at]),
                _ if hurts && ctx.my_lp() <= 3000 && !ctx.monsters(ctx.me).is_empty() => Response::new(70.0),
                _ => Response::no(),
            },
            JUSTI_BREAK => {
                let theirs = ctx.monsters(ctx.opp).len() - normals(ctx.opp);
                let ours = ctx.monsters(ctx.me).len() - normals(ctx.me);
                if theirs > ours { Response::new(94.0) } else { Response::no() }
            }
            // It is offered only where a DARK monster of ours is aimed at.
            DARK_ILLUSION if ctx.obs.chain.last().map_or(false, |l| l.controller == ctx.opp) => Response::new(97.0),
            CURSE_OF_ANUBIS if !ctx.my_turn() => if hurts { Response::new(76.0) } else { Response::no() },
            COMMON_CHARITY => if ctx.hand().iter().any(|c| ctx.view_data(c).is(types::NORMAL)) { Response::new(55.0) } else { Response::no() },
            BOOK_OF_ECLIPSE if !ctx.my_turn() => {
                let many = faces(&ctx, ctx.opp).iter().filter(|c| c.position.attack).count();
                if hurts && many >= 1 && (many <= 2 || ctx.my_lp() <= 4000) { Response::new(75.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        match t.ctx.canonical(code) {
            DARK_FLATTOP | TRAP_REACTOR_Y_FI => Some(Position::FACE_UP_DEFENSE),
            CYBER_TECH_ALLIGATOR | ALLY_OF_JUSTICE_CLAUSOLAS | FLYING_FORTRESS_SKY_FIRE => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        match asker(t)? {
            DNA_TRANSPLANT | GENEX_ALLY_CHANGER | SCROLL_OF_BEWITCHMENT => t.choices().find(|(_, c)| c.description == attributes::LIGHT as u64).map(|(i, _)| i),
            _ => None,
        }
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let data = ctx.data(code);
        let up = |code: u32| ctx.face_up_on_field(ctx.me, code);
        // Ally Mind and Acrobat Monkey are a Level 8 Synchro Monster.
        let mind = waits(&ctx, 8) && (up(ACROBAT_MONKEY) || (ctx.in_hand(ACROBAT_MONKEY) && summon_open(t)));
        Some(match asker(t)? {
            SUMMONERS_ART => match code {
                ALLY_MIND if mind => 5500.0,
                _ if ctx.in_hand(code) => 1000.0,
                _ => data.attack as f64,
            },
            ANCIENT_RULES => if code == ALLY_MIND && mind { 5500.0 } else { data.attack as f64 },
            BLACK_SALVO if m.at.location == Location::Graveyard => 3000.0 - data.attack as f64 / 10.0,
            JUNK_SYNCHRON if m.at.location == Location::Graveyard => if data.is_tuner() { 100.0 } else { 1000.0 * data.level as f64 },
            DARK_FLATTOP => match code {
                FLYING_FORTRESS_SKY_FIRE => 5000.0,
                SUMMON_REACTOR_SK => if up(code) { 1000.0 } else { 4000.0 },
                TRAP_REACTOR_Y_FI | SPELL_REACTOR_RE => if up(code) { 900.0 } else { 3500.0 },
                _ => data.attack as f64,
            },
            MYSTIC_TOMATO => match code {
                SPELL_REACTOR_RE => if up(SUMMON_REACTOR_SK) && !up(code) { 5000.0 } else { 2500.0 },
                TRAP_REACTOR_Y_FI => if up(SUMMON_REACTOR_SK) && !up(code) { 4900.0 } else { 900.0 },
                ALLY_OF_JUSTICE_CYCLONE_CREATOR => 3000.0,
                MYSTIC_TOMATO => 2700.0,
                _ => data.attack as f64,
            },
            FOOLISH_BURIAL => match code {
                FLYING_FORTRESS_SKY_FIRE => if up(DARK_FLATTOP) { 6000.0 } else { -1.0 },
                ALLY_OF_JUSTICE_UNLIMITER if ctx.in_hand(JUNK_SYNCHRON) => 4500.0,
                SUMMON_REACTOR_SK if ctx.in_hand(FAKE_EXPLOSION) => 4400.0,
                ALLY_OF_JUSTICE_NULLFIER | ALLY_OF_JUSTICE_QUARANTINE | ALLY_OF_JUSTICE_GARADHOLG | TRAP_REACTOR_Y_FI => 4000.0,
                _ => 0.0,
            },
            DARK_ERUPTION => match code {
                BLACK_SALVO => if salvo_ready(&ctx) { 5000.0 } else { 1500.0 },
                JUNK_SYNCHRON => if junk_ready(&ctx) { 4900.0 } else { 2000.0 },
                ALLY_OF_JUSTICE_CORE_DESTROYER => 3000.0,
                SPELL_REACTOR_RE | TRAP_REACTOR_Y_FI => 2500.0,
                ALLY_OF_JUSTICE_CYCLONE_CREATOR => 2200.0,
                _ => data.attack as f64,
            },
            MAGIC_PLANTER => if code == DNA_TRANSPLANT { 5000.0 } else { 0.0 },
            _ => match t.decision.hint {
                Hint::Release | Hint::Tribute | Hint::SynchroMaterial => -(ctx.card(m.at).map_or(data.attack, |v| v.attack) as f64) - if REACTORS.contains(&code) { 1000.0 } else { 0.0 },
                _ => return None,
            },
        })
    }

    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        (code == BLACK_SALVO && salvo_ready(ctx)) || (code == JUNK_SYNCHRON && junk_ready(ctx))
    }
}

impl Pilot {
    /// What our Normal Summon goes to, and what is Set: `None` for no opinion,
    /// `Some(None)` for a monster that stays in the hand.
    fn rank(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let set = c.kind == ChoiceKind::SetMonster;
        let attacks = before_battle(t);
        let open = ctx.monsters(ctx.opp).is_empty();
        let best = ctx.opp_best_attack();
        let theirs = faces(&ctx, ctx.opp);
        let lit = theirs.iter().filter(|c| self.lit(&ctx, c)).count();
        let hidden = ctx.monsters(ctx.opp).iter().any(|c| !c.position.face_up);
        let up = |code: u32| ctx.face_up_on_field(ctx.me, code);
        Some(match code {
            BLACK_SALVO if set => None,
            BLACK_SALVO => if salvo_ready(&ctx) && tunes(&ctx, 3, &[4]) { Some(4000.0) } else { tunes(&ctx, 3, &[]).then_some(3600.0) },
            JUNK_SYNCHRON if !set && junk_ready(&ctx) && tunes(&ctx, 3, &[2]) => Some(3950.0),
            JUNK_SYNCHRON if !set && tunes(&ctx, 3, &[]) => Some(3500.0),
            ALLY_OF_JUSTICE_CYCLONE_CREATOR | GENEX_ALLY_CHANGER if !set && tunes(&ctx, 3, &[]) => Some(3300.0),
            ALLY_SALVO if !set => tunes(&ctx, 2, &[]).then_some(3400.0),
            ACROBAT_MONKEY if !set && up(ALLY_MIND) && waits(&ctx, 8) => Some(3700.0),
            ACROBAT_MONKEY => if set { Some(1600.0) } else { (attacks && open).then_some(1000.0) },
            GENEX_ALLY_CHANGER if set => Some(1500.0),
            ALLY_OF_JUSTICE_QUARANTINE if !set && !up(code) && (open || best < 1700) => Some(2200.0),
            ALLY_OF_JUSTICE_CORE_DESTROYER | ALLY_OF_JUSTICE_UNKNOWN_CRUSHER if set => None,
            ALLY_OF_JUSTICE_CORE_DESTROYER | ALLY_OF_JUSTICE_UNKNOWN_CRUSHER => {
                if attacks && lit > 0 { Some(3000.0) } else if attacks && (open || best < 1200) { Some(1300.0) } else { None }
            }
            ALLY_OF_JUSTICE_THOUSAND_ARMS if set => None,
            ALLY_OF_JUSTICE_THOUSAND_ARMS => {
                let all = !theirs.is_empty() && lit == theirs.len() && !hidden;
                if attacks && (open || (all && best < 1700)) { Some(1800.0 + 500.0 * lit as f64) } else { None }
            }
            ALLY_OF_JUSTICE_REVERSE_BREAK if !set => if attacks && hidden && lit == 0 { Some(2800.0) } else { (attacks && open).then_some(1200.0) },
            ALLY_OF_JUSTICE_ENEMY_CATCHER if !set && hidden && attacks && our_least(&ctx, |c| c.attack <= 1700).is_some() => Some(3000.0),
            ALLY_OF_JUSTICE_ENEMY_CATCHER => None,
            // The third one makes the fortress.
            TRAP_REACTOR_Y_FI | SPELL_REACTOR_RE if !set && REACTORS.iter().all(|k| *k == code || up(*k)) => Some(4500.0),
            TRAP_REACTOR_Y_FI => set.then_some(1750.0),
            // 2000 ATK that costs them 800 Life Points a turn and an attack.
            SUMMON_REACTOR_SK if !set && our_least(&ctx, |c| c.attack <= 1700 && !REACTORS.iter().any(|k| ctx.is(c, *k))).is_some() => Some(2600.0),
            SUMMON_REACTOR_SK if !set && (best >= 1600 || ctx.in_hand(BLACK_SALVO)) => Some(2300.0),
            // For a monster of ours that theirs will take, or one more attacker.
            CYBER_TECH_ALLIGATOR | ALLY_OF_JUSTICE_CLAUSOLAS if !set => {
                let given = our_least(&ctx, |_| true).map_or(0, |c| if c.position.face_up { c.attack } else { 900 });
                let own = ctx.data(code).attack;
                (own >= given + 400 && (best >= given || ctx.hand_size(ctx.me) >= 4)).then_some(2300.0 + (own - given) as f64 / 10.0)
            }
            KARAKURI_STRATEGIST_MDL_248_NISHIPACHI => set.then_some(900.0),
            _ => return opening(t, c),
        })
    }
}
