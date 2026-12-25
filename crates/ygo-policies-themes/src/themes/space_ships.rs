//! The `space-ships` theme: LIGHT fighters that get a prize for each battle
//! they win, and B.E.S. ships that battle does not destroy while they carry
//! counters.
//!
//! A fighter is Summoned where it wins a battle, with the Spells that raise
//! it in play before, and its prize is a token while there is room. Jade
//! Knight is Set to fetch the next one, Reflect Bounder stands in Attack to
//! be attacked. A ship is Summoned so that it has counters: for a token, for
//! Life Points (Mausoleum of the Emperor, Star Blast) or by an effect, and one
//! without counters attacks only for a trade or when Boss Rush replaces it.
//! Boss Rush itself waits for a ship on the field, since nothing is Normal
//! Summoned after it. Tragedy is Set before anything turns their monsters to
//! Defense: Crystal Core on our turn, Windstorm of Etaqua on either. The
//! tokens are material for a Synchro Monster once a Tuner comes.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Position};
use ygo_policies::{staples, tactics};
use crate::common::battle::{before_battle, wins_now};
use crate::common::choices::{asker, card_of, place};
use crate::common::field::faces;

const ANCIENT_SACRED_WYVERN: u32 = 25958491;
const AVENGING_KNIGHT_PARSHATH: u32 = 69514125;
const BLACK_ROSE_DRAGON: u32 = 73580471;
const BLUE_THUNDER_T_45: u32 = 14089428;
const BOSS_RUSH: u32 = 66947414;
const B_E_S_BIG_CORE: u32 = 14148099;
const B_E_S_BIG_CORE_MK_2: u32 = 75937826;
const B_E_S_COVERED_CORE: u32 = 15317640;
const B_E_S_CRYSTAL_CORE: u32 = 22790789;
const B_E_S_TETRAN: u32 = 44954628;
const C7_COMPLETED: u32 = 86198326;
const DIFFERENT_DIMENSION_CAPSULE: u32 = 11961740;
const FALCHION: u32 = 86170989;
const FAUSTIAN_BARGAIN: u32 = 68396778;
const GOLD_SARCOPHAGUS: u32 = 75500286;
const GRADIUS: u32 = 10992251;
const GRADIUS_OPTION: u32 = 14291024;
const HELPING_ROBO_FOR_COMBAT: u32 = 47025270;
const HONEST: u32 = 37742478;
const HYPER_SYNCHRON: u32 = 40348946;
const JADE_KNIGHT: u32 = 44364207;
const LIGHT_END_DRAGON: u32 = 25132288;
const LORD_BRITISH_SPACE_FIGHTER: u32 = 35514096;
const LUMINOUS_SPARK: u32 = 81777047;
const MACHINE_ASSEMBLY_LINE: u32 = 25518020;
const MAUSOLEUM_OF_THE_EMPEROR: u32 = 80921533;
const METAL_SHOOTER: u32 = 7200041;
const POWER_CAPSULE: u32 = 54289683;
const REFLECT_BOUNDER: u32 = 2851070;
const RIRYOKU: u32 = 34016756;
const RIVALRY_OF_WARLORDS: u32 = 90846359;
const ROAD_SYNCHRON: u32 = 71971554;
const RUSH_RECKLESSLY: u32 = 70046172;
const SCRAP_DRAGON: u32 = 76774528;
const SOLIDARITY: u32 = 86780027;
const STARDUST_DRAGON: u32 = 44508094;
const STAR_BLAST: u32 = 67196946;
const TERRAFORMING: u32 = 73628505;
const TRAGEDY: u32 = 35686187;
const UNITED_WE_STAND: u32 = 56747793;
const VICTORY_VIPER_XX03: u32 = 93130021;
const VYLON_CUBE: u32 = 41431329;
const VYLON_DELTA: u32 = 45215453;
const VYLON_SIGMA: u32 = 48370501;
const VYLON_SPHERE: u32 = 75886890;
const WHITE_ELEPHANTS_GIFT: u32 = 18756904;
const WINDSTORM_OF_ETAQUA: u32 = 59744639;

const CORES: [u32; 5] = [B_E_S_BIG_CORE_MK_2, B_E_S_COVERED_CORE, B_E_S_CRYSTAL_CORE, B_E_S_BIG_CORE, B_E_S_TETRAN];

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

/// The card in a player's Field Zone, face-up or Set.
fn field_zone<'a>(ctx: &Ctx<'a>, player: u8) -> Option<&'a CardView> {
    ctx.spell_traps(player).into_iter().find(|c| c.at.sequence == 5)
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

/// How much Rivalry of Warlords is worth now: two Types of theirs are one
/// monster less, and one is all they Summon from here on.
fn rivalry(ctx: &Ctx) -> f64 {
    let mut kinds: Vec<u32> = faces(ctx, ctx.opp).iter().map(|c| ctx.view_data(c).race).collect();
    kinds.sort_unstable();
    kinds.dedup();
    match kinds.len() {
        0 => 0.0,
        1 => if !ctx.my_turn() && ctx.obs.chain.is_empty() { 45.0 } else { 0.0 },
        _ => 96.0,
    }
}

/// Nothing stands between theirs and Life Points that run low: any monster
/// Set there is worth its card.
fn blocks(t: &Turn, c: &Choice) -> bool {
    let ctx = t.ctx;
    c.kind == ChoiceKind::SetMonster && ctx.monsters(ctx.me).is_empty() && !ctx.monsters(ctx.opp).is_empty() && ctx.my_lp() - ctx.opp_attack_potential() < 4000
}

/// Counters on a card.
fn counters(c: &CardView) -> u32 {
    c.counters as u32
}

fn is_core(ctx: &Ctx, c: &CardView) -> bool {
    CORES.iter().any(|k| ctx.is(c, *k))
}

/// A ship of ours stands face-up.
fn core_up(ctx: &Ctx) -> bool {
    faces(ctx, ctx.me).iter().any(|c| is_core(ctx, c))
}

/// Boss Rush is out: every ship that goes is replaced, nothing is Normal Summoned.
fn rush(ctx: &Ctx) -> bool {
    ctx.face_up_on_field(ctx.me, BOSS_RUSH)
}

/// Ships in the hand that are Summoned with counters.
fn ships_in_hand<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.hand().into_iter().filter(|c| (is_core(ctx, c) && !ctx.is(c, B_E_S_BIG_CORE_MK_2)) || ctx.is(c, METAL_SHOOTER)).collect()
}

/// A token the engine lets us Tribute: Blue Thunder's cannot be.
fn token(ctx: &Ctx) -> bool {
    ctx.monsters(ctx.me).iter().any(|c| ctx.view_data(c).is(types::TOKEN) && ctx.view_data(c).attack != 1500)
}

/// The ATK a monster of ours has once it is Summoned.
fn strength(ctx: &Ctx, code: u32) -> i32 {
    let data = ctx.data(code);
    let machine = data.race & races::MACHINE != 0;
    let field = field_zone(ctx, ctx.me).or(field_zone(ctx, ctx.opp)).map_or(false, |c| c.position.face_up && ctx.is(c, LUMINOUS_SPARK));
    let fallen: Vec<&CardView> = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).is_monster()).collect();
    let alike = !fallen.is_empty() && fallen.iter().all(|c| ctx.view_data(c).race & races::MACHINE != 0);
    data.attack
        + if field && data.attribute & attributes::LIGHT != 0 { 500 } else { 0 }
        + if machine && alike && ctx.face_up_on_field(ctx.me, SOLIDARITY) { 800 } else { 0 }
        + if machine && ctx.face_up_on_field(ctx.me, MACHINE_ASSEMBLY_LINE) { 200 } else { 0 }
}

/// Summoned now it wins a battle, with what the hand adds.
fn prey(t: &Turn, code: u32) -> bool {
    let ctx = t.ctx;
    let own = strength(&ctx, code) + if ctx.in_hand(RUSH_RECKLESSLY) { 700 } else { 0 };
    let light = ctx.data(code).attribute & attributes::LIGHT != 0;
    let any = ctx.in_hand(RIRYOKU) || (light && ctx.in_hand(HONEST));
    before_battle(t) && ctx.attack_locks().is_empty()
        && ctx.monsters(ctx.opp).iter().any(|c| {
            let stat = if c.known() { ctx.battle_stat(c) } else { 1700 };
            stat < own || (any && c.position.face_up && c.position.attack)
        })
}

/// Tragedy lies Set, and not since this turn as far as the engine offers it.
fn tragedy(ctx: &Ctx) -> bool {
    ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up && ctx.is(c, TRAGEDY))
}

/// Their face-up monsters in Attack.
fn upright<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    faces(ctx, ctx.opp).into_iter().filter(|c| c.position.attack).collect()
}

/// A Tuner Summoned now makes a Synchro Monster worth its material: a token
/// is there for nothing, a fighter about to be outfought is better used so.
fn tunes(ctx: &Ctx) -> bool {
    let best = ctx.opp_best_attack();
    faces(ctx, ctx.me).iter().any(|c| c.level == 4 && !ctx.view_data(c).is_tuner() && (ctx.view_data(c).is(types::TOKEN) || c.attack <= best))
}

impl Pilot {
    /// Life Points for a ship with its counters.
    fn launch(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let ships = ships_in_hand(&ctx);
        if ships.is_empty() || !summon_open(t) || rush(&ctx) || ctx.free_monster_zones(ctx.me) == 0 || ctx.my_lp() < 2500 || token(&ctx) {
            return None;
        }
        let field = field_zone(&ctx, ctx.me).or(field_zone(&ctx, ctx.opp));
        if field.map_or(false, |c| c.position.face_up && ctx.is(c, MAUSOLEUM_OF_THE_EMPEROR)) {
            if let Some(i) = t.activate_from(MAUSOLEUM_OF_THE_EMPEROR, Location::SpellTrapZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(MAUSOLEUM_OF_THE_EMPEROR, Location::Hand) {
            return t.pick(i);
        }
        if !t.memory.activated.contains(&STAR_BLAST) {
            if let Some(i) = t.activate(STAR_BLAST) {
                return t.pick(i);
            }
        }
        None
    }

    /// The Spells that raise our monsters, and those that find the next.
    fn prepare(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let me = ctx.me;
        let light = ctx.hand().into_iter().chain(faces(&ctx, me)).any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).attribute & attributes::LIGHT != 0);
        let machine_only = ctx.graveyard(me).iter().filter(|c| ctx.view_data(c).is_monster()).all(|c| ctx.view_data(c).race & races::MACHINE != 0);
        for code in [SOLIDARITY, MACHINE_ASSEMBLY_LINE, LUMINOUS_SPARK] {
            let useful = match code {
                SOLIDARITY => machine_only,
                LUMINOUS_SPARK => light && !ctx.face_up_on_field(me, code),
                _ => true,
            };
            if useful && (code == LUMINOUS_SPARK || ctx.spell_traps(me).len() < 4) {
                if let Some(i) = t.activate_from(code, Location::Hand) {
                    return t.pick(i);
                }
            }
        }
        for code in [TERRAFORMING, DIFFERENT_DIMENSION_CAPSULE, GOLD_SARCOPHAGUS] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        // The prize without the battle.
        if ctx.free_monster_zones(me) > 0 {
            if let Some(i) = t.activate(POWER_CAPSULE) {
                return t.pick(i);
            }
        }
        // Enough destroyed Machines on the line for one of Level 4 or more.
        let line = ctx.spell_traps(me).into_iter().find(|c| c.position.face_up && ctx.is(c, MACHINE_ASSEMBLY_LINE)).map_or(0, |c| counters(c));
        let back = ctx.graveyard(me).into_iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= line).max_by_key(|c| ctx.view_data(c).attack);
        if let (true, Some(back)) = (line >= 4, back) {
            if ctx.free_monster_zones(me) > 0 && ctx.view_data(back).attack >= 1200 {
                if let Some(i) = t.activate_from(MACHINE_ASSEMBLY_LINE, Location::SpellTrapZone) {
                    return t.pick_targeting(i, vec![back.at]);
                }
            }
        }
        None
    }

    /// What the ships do once a turn.
    fn ships(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Turned to Defense it goes to Tragedy with the rest, or to an attack.
        if before_battle(t) || tragedy(&ctx) {
            if let Some(i) = t.activate_from(B_E_S_CRYSTAL_CORE, Location::MonsterZone) {
                let best = ctx.my_best_attack();
                let ready = tragedy(&ctx);
                let turned = upright(&ctx).into_iter().filter(|c| ctx.reaches(c, B_E_S_CRYSTAL_CORE, true, false) && (ready || (c.attack >= best && c.defense < best))).max_by_key(|c| c.attack);
                if let Some(target) = turned {
                    return t.pick_targeting(i, vec![target.at]);
                }
            }
        }
        if tragedy(&ctx) && !upright(&ctx).is_empty() {
            if let Some(i) = t.activate(WINDSTORM_OF_ETAQUA) {
                return t.pick(i);
            }
        }
        let tetran = faces(&ctx, ctx.me).into_iter().find(|c| ctx.is(c, B_E_S_TETRAN)).map_or(0, |c| counters(c));
        if tetran >= 1 {
            let row = ctx.spell_traps(ctx.opp).into_iter().filter(|c| ctx.reaches(c, B_E_S_TETRAN, true, true)).max_by_key(|c| ctx.threat(c));
            if let (Some(i), Some(target)) = (t.activate_from(B_E_S_TETRAN, Location::MonsterZone), row) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        None
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let twice = |code: u32| ctx.count_in(ctx.me, Location::Hand, code) >= 2;
        let launcher = ctx.in_hand(STAR_BLAST) || ctx.in_hand(MAUSOLEUM_OF_THE_EMPEROR) || ctx.face_up_on_field(ctx.me, MAUSOLEUM_OF_THE_EMPEROR);
        Some(match code {
            BLUE_THUNDER_T_45 => 2000,
            REFLECT_BOUNDER => 1800,
            VICTORY_VIPER_XX03 | LORD_BRITISH_SPACE_FIGHTER => 1700,
            JADE_KNIGHT => 1500,
            FALCHION => 1300,
            GRADIUS => if ctx.in_hand(GRADIUS_OPTION) { 1900 } else { 1300 },
            GRADIUS_OPTION => if ctx.in_hand(GRADIUS) || ctx.face_up_on_field(ctx.me, GRADIUS) { 1700 } else { 700 },
            B_E_S_BIG_CORE_MK_2 => if twice(code) { 1300 } else { 2100 },
            B_E_S_CRYSTAL_CORE | B_E_S_BIG_CORE | B_E_S_COVERED_CORE | B_E_S_TETRAN | METAL_SHOOTER => if launcher && !twice(code) { 1900 } else { 900 },
            BOSS_RUSH => if rush(ctx) || twice(code) { 200 } else { 2900 },
            TRAGEDY => 2200,
            SOLIDARITY | LUMINOUS_SPARK => if ctx.face_up_on_field(ctx.me, code) || twice(code) { 900 } else { 2000 },
            VYLON_CUBE | HYPER_SYNCHRON => 1700,
            ROAD_SYNCHRON | VYLON_SPHERE => 1300,
            POWER_CAPSULE => if ctx.in_hand(VICTORY_VIPER_XX03) || ctx.face_up_on_field(ctx.me, VICTORY_VIPER_XX03) { 1700 } else { 700 },
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = card_of(t, c) else { return false };
        match (c.kind, code) {
            (ChoiceKind::Activate, BOSS_RUSH) if place(c) != Some(Location::MonsterZone) => ctx.my_turn() && (!core_up(&ctx) || rush(&ctx)),
            (ChoiceKind::Activate, STAR_BLAST) => ships_in_hand(&ctx).is_empty() || !summon_open(t) || rush(&ctx) || t.memory.activated.contains(&STAR_BLAST),
            (ChoiceKind::Activate, MAUSOLEUM_OF_THE_EMPEROR) if place(c) == Some(Location::SpellTrapZone) => ships_in_hand(&ctx).is_empty(),
            (ChoiceKind::Activate, WHITE_ELEPHANTS_GIFT) => gift(t).is_none(),
            // Without a counter its first battle is its last.
            (ChoiceKind::Attack, _) if CORES.contains(&code) && !rush(&ctx) => {
                let bare = t.view(c).map_or(false, |v| counters(v) == 0);
                bare && ctx.monsters(ctx.opp).is_empty() && ctx.my_best_attack() < ctx.opp_lp()
            }
            // Nothing is Normal Summoned with Boss Rush, so a ship first.
            (ChoiceKind::SetSpellTrap, BOSS_RUSH) => true,
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let me = ctx.me;
        if core_up(&ctx) && !rush(&ctx) {
            if let Some(i) = t.activate(BOSS_RUSH) {
                return t.pick(i);
            }
        }
        if let Some(i) = self.prepare(t) {
            return Some(i);
        }
        // Special Summoned it carries its three counters.
        let mk2 = ctx.graveyard(me).into_iter().find(|c| ctx.is(c, B_E_S_BIG_CORE_MK_2));
        let greater = ctx.graveyard(me).into_iter().chain(ctx.graveyard(ctx.opp)).any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).attack >= 2800);
        if let (Some(back), false) = (mk2, greater && !rush(&ctx)) {
            if let Some(i) = t.activate(staples::MONSTER_REBORN) {
                return t.pick_targeting(i, vec![back.at]);
            }
        }
        // The loop is broken: with Boss Rush gone the hand can be Summoned.
        if rush(&ctx) && ctx.monsters(me).is_empty() && ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && (ctx.view_data(c).level <= 4 || ctx.is(c, B_E_S_BIG_CORE_MK_2))) {
            if let Some(own) = ctx.spell_traps(me).into_iter().find(|c| c.position.face_up && ctx.is(c, BOSS_RUSH)) {
                if let Some(i) = t.activate(staples::MYSTICAL_SPACE_TYPHOON) {
                    return t.pick_targeting(i, vec![own.at]);
                }
            }
        }
        if let Some(i) = self.ships(t) {
            return Some(i);
        }
        if let Some(i) = self.launch(t) {
            return Some(i);
        }
        // Their Synchro and Fusion Monsters were Special Summoned for certain.
        if ctx.hand().iter().any(|c| ctx.view_data(c).is(types::NORMAL) && ctx.view_data(c).level <= 4) {
            let taken = their_worst(&ctx, FAUSTIAN_BARGAIN, false, |c| c.at.location == Location::MonsterZone && c.position.face_up && ctx.view_data(c).is_extra());
            if let (Some(i), Some(target)) = (t.activate(FAUSTIAN_BARGAIN), taken) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        if let (Some(i), Some(given)) = (t.activate(WHITE_ELEPHANTS_GIFT), gift(t)) {
            return t.pick_targeting(i, vec![given]);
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
        // What Hyper Synchron makes of a Dragon is banished in the End Phase.
        let hyper = faces(&ctx, ctx.me).iter().any(|c| ctx.is(c, HYPER_SYNCHRON));
        let behind = ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 1500;
        Some(match card_of(t, c)? {
            LIGHT_END_DRAGON => if wins_now(t, 1000) || (hyper && ctx.opp_best_attack() >= 2600 && ctx.opp_best_attack() < 3400) { Some(5200.0) } else { (!hyper).then_some(4300.0) },
            AVENGING_KNIGHT_PARSHATH => Some(4800.0),
            SCRAP_DRAGON | STARDUST_DRAGON => (!hyper).then_some(4700.0),
            ANCIENT_SACRED_WYVERN => (ctx.my_lp() >= ctx.opp_lp()).then_some(4600.0),
            BLACK_ROSE_DRAGON => behind.then_some(5000.0),
            VYLON_DELTA => (ctx.opp_best_attack() < 2800).then_some(3000.0),
            VYLON_SIGMA => (ctx.monsters(ctx.me).len() <= 2 && ctx.opp_best_attack() < 2500).then_some(3200.0),
            _ => return None,
        })
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        if attacker.negated || ctx.effects_drained() || !is_core(ctx, attacker) {
            return None;
        }
        match tactics::default_outcome(ctx, attacker, target, 0) {
            // It goes after the battle, unless a counter goes for it.
            Outcome::Win { .. } if counters(attacker) == 0 && !rush(ctx) => Some(Outcome::Trade),
            Outcome::Trade if counters(attacker) > 0 || rush(ctx) => Some(Outcome::Win { trick: false }),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, c: &CardView) -> bool {
        !(t.ctx.is(c, REFLECT_BOUNDER) && c.position.attack)
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        Some(match card_of(t, c)? {
            JADE_KNIGHT | FALCHION | LORD_BRITISH_SPACE_FIGHTER | VICTORY_VIPER_XX03 | BLUE_THUNDER_T_45 | VYLON_CUBE | HELPING_ROBO_FOR_COMBAT => Response::new(130.0),
            BOSS_RUSH if place(c) == Some(Location::SpellTrapZone) => Response::new(140.0),
            // All of them that lie or stand in Defense go.
            TRAGEDY => Response::new(130.0),
            WINDSTORM_OF_ETAQUA if tragedy(&ctx) => {
                let turned = upright(&ctx).len();
                let hit = ctx.incoming_attack().is_some();
                if turned >= 2 || (turned >= 1 && (hit || ctx.my_turn())) { Response::new(93.0) } else { Response::no() }
            }
            RIVALRY_OF_WARLORDS => Response::new(rivalry(&ctx)),
            VYLON_SPHERE => if ctx.my_lp() > 2000 { Response::new(60.0) } else { Response::no() },
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        match t.ctx.canonical(code) {
            REFLECT_BOUNDER | B_E_S_BIG_CORE_MK_2 | B_E_S_COVERED_CORE | B_E_S_BIG_CORE => Some(Position::FACE_UP_ATTACK),
            VYLON_DELTA => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        let first = t.choices().next()?.1.description;
        let from = (first >> 20) as u32;
        let pick = |n: u64| t.choices().find(|(_, c)| c.description & 0xf == n).map(|(i, _)| i);
        if asker(t) == Some(MAUSOLEUM_OF_THE_EMPEROR) || from == MAUSOLEUM_OF_THE_EMPEROR {
            return Some(0);
        }
        let room = ctx.free_monster_zones(ctx.me) > 0;
        match ctx.canonical(from) {
            // A token attacks this Battle Phase still, and stays.
            VICTORY_VIPER_XX03 => {
                let stops = ctx.spell_traps(ctx.opp).iter().any(|c| c.position.face_up && ctx.threat(c) >= 1500);
                if stops && pick(2).is_some() { pick(2) } else if room { pick(3).or(pick(1)) } else { pick(1) }
            }
            LORD_BRITISH_SPACE_FIGHTER => {
                let hidden = ctx.set_backrow(ctx.opp).len() + ctx.monsters(ctx.opp).iter().filter(|c| !c.position.face_up).count();
                if hidden > 0 && !ctx.monsters(ctx.opp).is_empty() { pick(2) } else if room { pick(3) } else { pick(1) }
            }
            FALCHION => pick(2).or(pick(1)),
            _ => None,
        }
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        if asker(t) != Some(STAR_BLAST) {
            return None;
        }
        // Down to Level 4: the ship with the greatest ATK we can pay for.
        let level = ships_in_hand(&ctx).iter().map(|c| ctx.view_data(c)).filter(|d| ctx.my_lp() - (d.level as i32 - 4) * 500 >= 1500).max_by_key(|d| d.attack).map(|d| d.level)?;
        t.choices().find(|(_, c)| c.description == (level as u64 - 4) * 500).map(|(i, _)| i)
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
        let have = |code: u32| ctx.in_hand(code) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, code));
        let tricks = ctx.in_hand(RUSH_RECKLESSLY) || ctx.in_hand(RIRYOKU) || ctx.in_hand(HONEST);
        match by {
            JADE_KNIGHT => return Some(match code {
                GRADIUS if ctx.in_hand(GRADIUS_OPTION) => 5000.0,
                BLUE_THUNDER_T_45 if !ctx.in_hand(code) => 4500.0,
                LORD_BRITISH_SPACE_FIGHTER | VICTORY_VIPER_XX03 if tricks => 4000.0,
                HYPER_SYNCHRON if faces(&ctx, ctx.me).iter().any(|c| c.level == 4) => 4600.0,
                REFLECT_BOUNDER => 3500.0,
                BLUE_THUNDER_T_45 => 3400.0,
                HELPING_ROBO_FOR_COMBAT => 3000.0,
                JADE_KNIGHT => 500.0,
                _ => 2000.0,
            }),
            DIFFERENT_DIMENSION_CAPSULE | GOLD_SARCOPHAGUS => return Some(match code {
                BOSS_RUSH if !have(BOSS_RUSH) => 5000.0,
                B_E_S_BIG_CORE_MK_2 if !ctx.in_hand(code) && !core_up(&ctx) => 4500.0,
                SOLIDARITY if !have(SOLIDARITY) => 4000.0,
                staples::MONSTER_REBORN => 3500.0,
                _ => 0.0,
            }),
            BOSS_RUSH => return Some(match code {
                B_E_S_BIG_CORE_MK_2 => 5000.0,
                B_E_S_COVERED_CORE => 4000.0,
                B_E_S_BIG_CORE => 3800.0,
                _ => 2000.0 + data.attack as f64 / 10.0,
            }),
            STAR_BLAST | MAUSOLEUM_OF_THE_EMPEROR if m.at.location == Location::Hand => return Some(match code {
                B_E_S_CRYSTAL_CORE if by == MAUSOLEUM_OF_THE_EMPEROR && (tragedy(&ctx) || ctx.in_hand(TRAGEDY)) => 5000.0,
                B_E_S_TETRAN => if ctx.spell_traps(ctx.opp).len() >= 2 { 4500.0 } else { 1500.0 },
                METAL_SHOOTER => 2450.0,
                B_E_S_BIG_CORE_MK_2 => 1000.0,
                _ if is_ship(code) => data.attack as f64,
                _ => 0.0,
            }),
            FALCHION => return Some(match code {
                VICTORY_VIPER_XX03 => 3000.0,
                LORD_BRITISH_SPACE_FIGHTER => 2900.0,
                JADE_KNIGHT => 2500.0,
                GRADIUS => 2700.0,
                _ => 2000.0,
            }),
            TERRAFORMING => return Some(match code {
                MAUSOLEUM_OF_THE_EMPEROR | LUMINOUS_SPARK => 5000.0,
                _ => 1000.0,
            }),
            VYLON_CUBE => return Some(match code {
                UNITED_WE_STAND => 3000.0,
                C7_COMPLETED => 2800.0,
                _ => 2000.0,
            }),
            _ => {}
        }
        match t.decision.hint {
            Hint::Release | Hint::Tribute => Some(if data.is(types::TOKEN) { 5000.0 } else { -worth }),
            Hint::SynchroMaterial => Some(if data.is(types::TOKEN) { 3000.0 } else { -worth }),
            _ => None,
        }
    }
}

fn is_ship(code: u32) -> bool {
    CORES.contains(&code) || code == METAL_SHOOTER
}

impl Pilot {
    /// What our Normal Summon goes to, and what is Set: `None` for no opinion,
    /// `Some(None)` for a monster that stays in the hand.
    fn rank(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let set = c.kind == ChoiceKind::SetMonster;
        let attacks = before_battle(t);
        let best = ctx.opp_best_attack();
        let open = ctx.monsters(ctx.opp).is_empty();
        let bare = ctx.monsters(ctx.me).is_empty();
        let wins = prey(t, code);
        // Boss Rush in the hand lacks only a ship to begin with.
        let first = ctx.in_hand(BOSS_RUSH) && !core_up(&ctx);
        Some(match code {
            B_E_S_BIG_CORE_MK_2 if set => None,
            B_E_S_BIG_CORE_MK_2 if bare => Some(if first {
                3600.0
            } else if best >= 1700 && best < strength(&ctx, code) {
                2650.0
            } else if open && attacks {
                1500.0
            } else if open {
                2100.0
            } else {
                1600.0
            }),
            B_E_S_BIG_CORE_MK_2 if first && our_least(&ctx, |c| c.attack <= 1700).is_some() => Some(2500.0),
            B_E_S_COVERED_CORE | B_E_S_CRYSTAL_CORE | B_E_S_BIG_CORE | B_E_S_TETRAN | METAL_SHOOTER => {
                if set {
                    None
                } else if t.memory.activated.contains(&STAR_BLAST) || token(&ctx) {
                    Some(4000.0 + ctx.data(code).attack as f64 / 10.0)
                } else if first && our_least(&ctx, |c| c.attack <= 1700).is_some() {
                    Some(2700.0)
                } else {
                    // Battle does not take it for three attacks, and Crystal
                    // Core turns one of theirs over every turn.
                    let given = our_least(&ctx, |c| c.attack <= 1700).is_some();
                    (given && ctx.data(code).tributes() == 1 && code != B_E_S_TETRAN && (best >= 1700 || (tragedy(&ctx) && code == B_E_S_CRYSTAL_CORE))).then_some(2450.0)
                }
            }
            BLUE_THUNDER_T_45 if !set && wins => Some(2900.0),
            HELPING_ROBO_FOR_COMBAT if !set && wins => Some(2750.0),
            // Whoever attacks it takes the ATK of the attacker.
            REFLECT_BOUNDER => (!set).then_some(if best >= 1700 { 2300.0 } else { 1650.0 }),
            VICTORY_VIPER_XX03 | LORD_BRITISH_SPACE_FIGHTER if set => Some(700.0),
            VICTORY_VIPER_XX03 if ctx.in_hand(POWER_CAPSULE) => Some(2700.0),
            VICTORY_VIPER_XX03 | LORD_BRITISH_SPACE_FIGHTER => {
                if wins { Some(2850.0) } else if open && attacks { Some(1300.0) } else { None }
            }
            FALCHION => {
                let back = ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).level == 4 && ctx.view_data(c).attribute & attributes::LIGHT != 0 && ctx.view_data(c).attack <= 1200 && ctx.view_data(c).race & races::MACHINE != 0);
                if set { Some(600.0) } else if wins { Some(if back { 2880.0 } else { 2400.0 }) } else if open && attacks { Some(1250.0) } else { None }
            }
            GRADIUS if !set => {
                let more = ctx.count_in(ctx.me, Location::Hand, GRADIUS_OPTION).min(ctx.free_monster_zones(ctx.me).saturating_sub(1) as usize);
                if more > 0 && (open || strength(&ctx, code) >= best) { Some(2300.0 + 400.0 * more as f64) } else { return None }
            }
            // Fallen in battle it fetches the next fighter.
            JADE_KNIGHT if set => Some(if open && attacks { 1100.0 } else { 1850.0 }),
            // Two cards for two: a Synchro Monster and an Equip Spell.
            VYLON_CUBE if !set && ctx.my_lp() >= ctx.opp_lp() && faces(&ctx, ctx.me).iter().any(|c| c.level == 4 && c.attack <= 1700 && !ctx.view_data(c).is_tuner()) => Some(3900.0),
            VYLON_CUBE | VYLON_SPHERE => (!set && tunes(&ctx)).then_some(3900.0),
            HYPER_SYNCHRON | ROAD_SYNCHRON if !set && tunes(&ctx) => Some(3800.0),
            _ => return opening(t, c),
        })
    }
}
