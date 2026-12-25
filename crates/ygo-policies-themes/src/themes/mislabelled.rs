//! Mislabelled: DNA Surgery makes every face-up monster one Type, DNA Transplant one Attribute, and a card made against
//! that Type then hits everybody.
//!
//! The Trap is Set and waits. It is turned up when a partner is there to use it, in our Main Phase and just before the
//! partner, and names what that partner hits: Machine for a Cyber Dragon that takes all their monsters with it into
//! Chimeratech Fortress Dragon, for System Down and for Electric Virus; Insect for Insect Barrier, which then stops every
//! attack of theirs; Warrior for Cipher Soldier; Dragon for Buster Blader; LIGHT for Elemental Absorber, Leeching the
//! Light and Lyna. Without the pair each list is a beatdown, and the partners lie in the hand until they are worth
//! something: no Electric Virus is Summoned, no Barrier put down alone. The Skilled Magicians get their Spells while they
//! stand, three at once if the hand has them: the next Buster Blader comes from the Deck the same turn.
use std::cell::Cell;

use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{lethal, staples, tactics};
use crate::common::battle::before_battle;

const ASSAULT_ARMOR: u32 = 88190790;
const BREAKER_THE_MAGICAL_WARRIOR: u32 = 71413901;
const BUSTER_BLADER: u32 = 78193831;
const CARD_TROOPER: u32 = 85087012;
const CHAINSAW_INSECT: u32 = 77252217;
const CHIMERATECH_FORTRESS_DRAGON: u32 = 79229522;
const CIPHER_SOLDIER: u32 = 79853073;
const COMMAND_KNIGHT: u32 = 10375182;
const CYBER_DRAGON: u32 = 70095154;
const DARK_MAGICIAN: u32 = 46986414;
const DD_ASSAILANT: u32 = 70074904;
const DD_WARRIOR_LADY: u32 = 7572887;
const DNA_SURGERY: u32 = 74701381;
const DNA_TRANSPLANT: u32 = 56769674;
const DOOM_DOZER: u32 = 76039636;
const DRAGON_MANIPULATOR: u32 = 63018132;
const DRAGON_SEEKER: u32 = 28563545;
const ELECTRIC_VIRUS: u32 = 24725825;
const ELECTROMAGNETIC_BAGWORM: u32 = 7914843;
const ELEMENTAL_ABSORBER: u32 = 94253609;
const ELEMENTAL_HERO_NEOS_ALIUS: u32 = 69884162;
const ERADICATING_AEROSOL: u32 = 94716515;
const EXILED_FORCE: u32 = 74131780;
const FUTURE_FUSION: u32 = 77565204;
const HONEST: u32 = 37742478;
const HOWLING_INSECT: u32 = 93107608;
const INSECT_BARRIER: u32 = 23615409;
const INSECT_KNIGHT: u32 = 35052053;
const INSECT_QUEEN: u32 = 91512835;
const KOAKI_MEIRU_BEETLE: u32 = 39037517;
const LEECHING_THE_LIGHT: u32 = 90263923;
const LYNA_THE_LIGHT_CHARMER: u32 = 73318863;
const MACHINA_FORTRESS: u32 = 5556499;
const MACHINA_GEARFRAME: u32 = 42940404;
const MACHINA_PEACEKEEPER: u32 = 78349103;
const MAGIC_PLANTER: u32 = 1073952;
const MARAUDING_CAPTAIN: u32 = 2460565;
const MIRACLE_RESTORING: u32 = 68334074;
const PINCH_HOPPER: u32 = 26185991;
const PRIDEFUL_ROAR: u32 = 66518841;
const PROTO_CYBER_DRAGON: u32 = 26439287;
const REINFORCEMENT_OF_THE_ARMY: u32 = 32807846;
const SAMURAI_SWORD_BARON: u32 = 14344682;
const SHADOW_IMPRISONING_MIRROR: u32 = 99735427;
const SHADOW_TAMER: u32 = 37620434;
const SKILLED_DARK_MAGICIAN: u32 = 73752131;
const SKILLED_WHITE_MAGICIAN: u32 = 46363422;
const SPELL_POWER_GRASP: u32 = 75014062;
const SYSTEM_DOWN: u32 = 18895832;
const TOON_GEMINI_ELF: u32 = 42386471;
const TOON_TABLE_OF_CONTENTS: u32 = 89997728;
const VERDANT_SANCTUARY: u32 = 80402389;
const WARRIOR_ELIMINATION: u32 = 90873992;
const ZOMBYRA_THE_DARK: u32 = 88472456;

#[derive(Clone, Default)]
pub struct Pilot {
    /// The Type our DNA Surgery names.
    name: Cell<u32>,
    /// The turn we last saw begin, and the zones where a card of ours lay then: what is Set since cannot be used in it.
    lay: Cell<(u32, u32)>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn face_up<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, code))
}

/// Their face-up monsters: those a label sticks to.
fn faced<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).collect()
}

/// Their field is empty and this body more ends the duel.
fn last_blow(t: &Turn, choice: &Choice, code: u32) -> bool {
    let ctx = &t.ctx;
    let ours: i32 = lethal::attackers(ctx).iter().map(|c| c.attack.max(0)).sum();
    choice.kind == ChoiceKind::NormalSummon && before_battle(t) && ctx.obs.turn > 1 && ctx.monsters(ctx.opp).is_empty() && ctx.data(code).tributes() == 0
        && ours < ctx.opp_lp() && ours + ctx.data(code).attack >= ctx.opp_lp()
}

/// A Trap or a Spell of ours face-down that may be turned up now.
fn ready(t: &Turn, code: u32) -> Option<usize> {
    t.activate_from(code, Location::SpellTrapZone).filter(|_| !t.ctx.face_up_on_field(t.ctx.me, code))
}

/// Face-down monsters of ours that can be turned up now.
fn can_flip(t: &Turn, code: u32) -> Option<usize> {
    t.find_where(|c| c.kind == ChoiceKind::ChangePosition && t.view(c).is_some_and(|v| !v.position.face_up && t.ctx.is(v, code)))
}

impl Pilot {
    fn note(&self, ctx: &Ctx) {
        if self.lay.get().0 != ctx.obs.turn {
            let zones = ctx.spell_traps(ctx.me).iter().fold(0, |z, c| z | 1 << c.at.sequence);
            self.lay.set((ctx.obs.turn, zones));
        }
    }

    /// Prideful Roar lies there since before this turn.
    fn roar(&self, ctx: &Ctx) -> bool {
        let (turn, zones) = self.lay.get();
        ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, PRIDEFUL_ROAR) && (turn != ctx.obs.turn || zones & 1 << c.at.sequence != 0))
    }

    /// Our DNA Surgery stands and names this Type.
    fn labelled(&self, ctx: &Ctx, race: u32) -> bool {
        self.name.get() == race && ctx.face_up_on_field(ctx.me, DNA_SURGERY)
    }

    fn is_type(&self, ctx: &Ctx, card: &CardView, race: u32) -> bool {
        if ctx.face_up_on_field(ctx.me, DNA_SURGERY) {
            self.name.get() == race
        } else {
            ctx.view_data(card).race & race != 0
        }
    }

    /// Their monsters a card against this Type hits as things stand.
    fn hit<'a>(&self, ctx: &Ctx<'a>, race: u32) -> Vec<&'a CardView> {
        faced(ctx).into_iter().filter(|c| self.is_type(ctx, c, race)).collect()
    }

    fn bright<'a>(&self, ctx: &Ctx<'a>) -> Vec<&'a CardView> {
        let all = ctx.face_up_on_field(ctx.me, DNA_TRANSPLANT);
        faced(ctx).into_iter().filter(|c| all || ctx.view_data(c).attribute & attributes::LIGHT != 0).collect()
    }

    /// No monster of theirs may attack: the two halves of a lock stand.
    fn locked(&self, ctx: &Ctx) -> bool {
        ctx.face_up_on_field(ctx.me, INSECT_BARRIER) && self.labelled(ctx, races::INSECT)
            || ctx.face_up_on_field(ctx.me, ELEMENTAL_ABSORBER) && ctx.face_up_on_field(ctx.me, DNA_TRANSPLANT)
    }

    /// One Cyber Dragon of ours takes these with it into Chimeratech Fortress Dragon, and they are worth it.
    fn scrap(&self, t: &Turn, theirs: &[&CardView]) -> bool {
        let ctx = t.ctx;
        let head = face_up(&ctx, CYBER_DRAGON).is_some()
            || face_up(&ctx, PROTO_CYBER_DRAGON).is_some()
            || t.find(ChoiceKind::SpecialSummon, Some(CYBER_DRAGON), Some(Location::Hand)).is_some()
            || t.find(ChoiceKind::NormalSummon, Some(PROTO_CYBER_DRAGON), None).is_some();
        head && ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, CHIMERATECH_FORTRESS_DRAGON))
            && (theirs.len() >= 2 || theirs.iter().any(|c| ctx.battle_stat(c) >= 2000 || ctx.battle_proof(c) || ctx.threat(c) >= 2200))
    }

    /// System Down on these is worth a card and 1000 Life Points.
    fn down(&self, ctx: &Ctx, theirs: &[&CardView]) -> bool {
        ctx.my_lp() > 1500 && (theirs.len() >= 2 || theirs.iter().any(|c| ctx.threat(c) >= 2000 && ctx.battle_stat(c) >= ctx.my_best_attack()))
    }

    /// Which of these Electric Virus should take for the turn: the one that opens the way for a blow worth a card.
    fn borrow(&self, t: &Turn, theirs: &[&CardView]) -> Option<CardRef> {
        let ctx = t.ctx;
        if !before_battle(t) || !ctx.attack_locks().is_empty() || ctx.free_monster_zones(ctx.me) == 0 {
            return None;
        }
        let best = theirs.iter().filter(|c| ctx.reaches(c, ELECTRIC_VIRUS, true, false)).max_by_key(|c| c.attack)?;
        let mut ours = lethal::attackers(&ctx);
        ours.push(CardView { can_attack: true, ..(*best).clone() });
        if lethal::blows(&ctx, &ours, &[best.at]).is_some() {
            return Some(best.at);
        }
        let rest: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.at != best.at).collect();
        let swing: i32 = ours.iter().map(|c| c.attack.max(0)).sum();
        let pays = if rest.is_empty() {
            swing >= 2800 || best.attack >= 2300
        } else {
            rest.iter().any(|c| ctx.battle_stat(c) < best.attack && ctx.battle_stat(c) >= ctx.my_best_attack())
        };
        pays.then_some(best.at)
    }

    /// The Type DNA Surgery should name if it were turned up now, for a partner that uses it at once.
    fn label(&self, t: &Turn) -> Option<u32> {
        let ctx = t.ctx;
        let theirs = faced(&ctx);
        let mine = |code: u32| ctx.in_hand(code) || ctx.face_up_on_field(ctx.me, code);
        // The lock holds whoever comes later.
        if mine(INSECT_BARRIER) && (!theirs.is_empty() || !before_battle(t)) {
            return Some(races::INSECT);
        }
        if theirs.is_empty() {
            return None;
        }
        // What wears the Type already needs no label.
        let plain = |race: u32| theirs.iter().filter(|c| ctx.view_data(c).race & race != 0).count();
        if plain(races::MACHINE) < theirs.len() {
            let flips = can_flip(t, ELECTROMAGNETIC_BAGWORM).is_some() && theirs.iter().any(|c| c.attack >= 1500);
            let steals = ctx.in_hand(ELECTRIC_VIRUS) && face_up(&ctx, BUSTER_BLADER).is_none() && self.borrow(t, &theirs).is_some();
            if self.scrap(t, &theirs) || ctx.in_hand(SYSTEM_DOWN) && self.down(&ctx, &theirs) || flips || steals && ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, CHIMERATECH_FORTRESS_DRAGON)) {
                return Some(races::MACHINE);
            }
        }
        if ctx.in_hand(ERADICATING_AEROSOL) && self.sweeps(&ctx, &theirs, races::INSECT) {
            return Some(races::INSECT);
        }
        if plain(races::WARRIOR) < theirs.len() {
            let soldier = face_up(&ctx, CIPHER_SOLDIER).filter(|c| before_battle(t) && ctx.can_attack(c));
            let strong = theirs.iter().any(|c| ctx.view_data(c).race & races::WARRIOR == 0 && ctx.battle_stat(c) >= 1350.max(ctx.my_best_attack().min(2300)));
            let fused = ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, CHIMERATECH_FORTRESS_DRAGON));
            if soldier.is_some() && strong && !fused || ctx.in_hand(WARRIOR_ELIMINATION) && self.sweeps(&ctx, &theirs, races::WARRIOR) {
                return Some(races::WARRIOR);
            }
        }
        let blader = face_up(&ctx, BUSTER_BLADER).is_some_and(|c| ctx.can_attack(c)) && before_battle(t);
        let seeker = t.find(ChoiceKind::NormalSummon, Some(DRAGON_SEEKER), None).is_some() && theirs.iter().any(|c| ctx.threat(c) >= 2000 && ctx.battle_stat(c) >= ctx.my_best_attack());
        let steals = ctx.in_hand(ELECTRIC_VIRUS) && self.borrow(t, &theirs).is_some();
        (blader || seeker || steals).then_some(races::DRAGON)
    }

    /// A card that destroys every monster of a Type takes clearly more of theirs than of ours.
    fn sweeps(&self, ctx: &Ctx, theirs: &[&CardView], race: u32) -> bool {
        let taken: i32 = theirs.iter().map(|c| ctx.sweep_worth(c)).sum();
        let lost: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).race & race != 0).map(|c| value(self, ctx, None, Some(c))).sum();
        let beaten = theirs.len() == 1 && ctx.battle_stat(theirs[0]) < ctx.my_best_attack();
        !beaten && taken >= lost + if theirs.len() >= 2 { 900 } else { 1500 }
    }

    /// Turn DNA Surgery up, then use what it was turned up for.
    fn surgery(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !ctx.face_up_on_field(ctx.me, INSECT_BARRIER) && self.barrier(t) {
            if let Some(i) = t.activate_from(INSECT_BARRIER, Location::Hand) {
                return t.pick(i);
            }
        }
        if let (Some(i), Some(race)) = (ready(t, DNA_SURGERY), self.label(t)) {
            self.name.set(race);
            return t.pick(i);
        }
        let machines = self.hit(&ctx, races::MACHINE);
        if !machines.is_empty() && self.scrap(t, &machines) {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(CHIMERATECH_FORTRESS_DRAGON), Some(Location::Extra)) {
                return t.pick(i);
            }
            if face_up(&ctx, CYBER_DRAGON).is_none() && face_up(&ctx, PROTO_CYBER_DRAGON).is_none() {
                if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(CYBER_DRAGON), Some(Location::Hand)).or_else(|| t.find(ChoiceKind::NormalSummon, Some(PROTO_CYBER_DRAGON), None)) {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = t.activate(SYSTEM_DOWN).filter(|_| self.down(&ctx, &machines)) {
            return t.pick(i);
        }
        for (code, race) in [(ERADICATING_AEROSOL, races::INSECT), (WARRIOR_ELIMINATION, races::WARRIOR)] {
            if let Some(i) = t.activate(code).filter(|_| self.sweeps(&ctx, &self.hit(&ctx, race), race)) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(ELECTRIC_VIRUS, Location::Hand) {
            let mut wired = machines;
            wired.extend(self.hit(&ctx, races::DRAGON));
            if let Some(at) = self.borrow(t, &wired) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        // Those who take a monster as they are turned up.
        for (code, race) in [(ELECTROMAGNETIC_BAGWORM, races::MACHINE), (SHADOW_TAMER, races::FIEND), (DRAGON_MANIPULATOR, races::DRAGON)] {
            if let Some(i) = can_flip(t, code).filter(|_| self.hit(&ctx, race).iter().any(|c| ctx.reaches(c, code, true, false))) {
                return t.pick(i);
            }
        }
        // It has done its work: two cards for it.
        let waits = [CYBER_DRAGON, PROTO_CYBER_DRAGON, SYSTEM_DOWN, ELECTRIC_VIRUS].iter().any(|c| ctx.in_hand(*c));
        if let Some(surgery) = ctx.spell_traps(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, DNA_SURGERY)).filter(|_| !waits) {
            if let Some(i) = t.activate(MAGIC_PLANTER) {
                return t.pick_targeting(i, vec![surgery.at]);
            }
        }
        None
    }

    /// Insect Barrier may come down: the Trap that makes them Insects is up or can be turned up now, or they are Insects.
    fn barrier(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        self.labelled(&ctx, races::INSECT) || ready(t, DNA_SURGERY).is_some() || faced(&ctx).iter().any(|c| ctx.view_data(c).race & races::INSECT != 0 && c.attack >= 1400)
    }

    /// The LIGHT monster of the hand Elemental Absorber may take.
    fn fuel(&self, ctx: &Ctx) -> bool {
        ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).attribute & attributes::LIGHT != 0 && !ctx.is(c, HONEST))
    }

    /// Leeching the Light on the biggest LIGHT monster of theirs: it ends the duel, wins a battle we lose, or lets a second
    /// attacker through with the ATK of what the first one destroys.
    fn leech(&self, t: &Turn, bright: &[&CardView]) -> Option<CardRef> {
        let ctx = t.ctx;
        let ours = lethal::attackers(&ctx);
        if !before_battle(t) || !ctx.attack_locks().is_empty() || ours.is_empty() {
            return None;
        }
        let best = bright.iter().filter(|c| ctx.reaches(c, LEECHING_THE_LIGHT, false, false)).max_by_key(|c| c.attack)?;
        let grown: Vec<CardView> = ours.iter().map(|c| CardView { attack: c.attack + best.attack, ..c.clone() }).collect();
        let ends = lethal::blows(&ctx, &grown, &[]).is_some();
        let turns = best.attack >= ctx.my_best_attack() && best.attack >= 1500;
        (ends || turns || ours.len() > ctx.monsters(ctx.opp).len() && best.attack >= 1500).then_some(best.at)
    }

    /// Everything LIGHT: the lock first, then a blow.
    fn light(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let theirs = faced(&ctx);
        let bright = self.bright(&ctx);
        let transplant = ctx.face_up_on_field(ctx.me, DNA_TRANSPLANT);
        let absorber = ctx.face_up_on_field(ctx.me, ELEMENTAL_ABSORBER);
        let lyna = can_flip(t, LYNA_THE_LIGHT_CHARMER);
        if let Some(i) = ready(t, DNA_TRANSPLANT) {
            let locks = absorber || ready(t, ELEMENTAL_ABSORBER).is_some() && self.fuel(&ctx);
            let takes = lyna.is_some() && theirs.iter().any(|c| c.attack >= 1600);
            let blow = ctx.in_hand(LEECHING_THE_LIGHT) && self.leech(t, &theirs).is_some();
            if locks || takes || blow {
                return t.pick(i);
            }
        }
        if let Some(i) = ready(t, ELEMENTAL_ABSORBER).filter(|_| self.fuel(&ctx)) {
            let strongest = theirs.iter().max_by_key(|c| c.attack).is_some_and(|c| bright.iter().any(|b| b.at == c.at));
            if transplant || strongest && bright.iter().any(|c| c.attack >= 1500) {
                return t.pick(i);
            }
        }
        if let Some(i) = lyna.filter(|_| bright.iter().any(|c| c.attack >= 1500 && ctx.reaches(c, LYNA_THE_LIGHT_CHARMER, true, false))) {
            return t.pick(i);
        }
        if let (Some(i), Some(at)) = (t.activate(LEECHING_THE_LIGHT), self.leech(t, &bright)) {
            return t.pick_targeting(i, vec![at]);
        }
        None
    }

    /// The Skilled Magician of ours who still takes counters: the one who is nearest.
    fn student<'a>(&self, ctx: &Ctx<'a>) -> Option<&'a CardView> {
        ctx.monsters(ctx.me)
            .into_iter()
            .filter(|c| c.position.face_up && (ctx.is(c, SKILLED_WHITE_MAGICIAN) || ctx.is(c, SKILLED_DARK_MAGICIAN)) && c.counters < 3)
            .max_by_key(|c| (c.counters, ctx.is(c, SKILLED_WHITE_MAGICIAN)))
    }

    /// Counters the hand gives a Magician this turn: a Toon Table of Contents fetches the next, a Grasp counts twice.
    fn lessons(&self, ctx: &Ctx) -> u32 {
        let gone = |code: u32| (ctx.count_in(ctx.me, Location::Graveyard, code) + ctx.count_in(ctx.me, Location::Banished, code)) as u32;
        let tables = if ctx.in_hand(TOON_TABLE_OF_CONTENTS) { 3u32.saturating_sub(gone(TOON_TABLE_OF_CONTENTS)) } else { 0 };
        tables + 2 * ctx.in_hand(SPELL_POWER_GRASP) as u32 + ctx.in_hand(FUTURE_FUSION) as u32
    }

    /// Spells for the Magicians.
    fn study(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [SKILLED_WHITE_MAGICIAN, SKILLED_DARK_MAGICIAN] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(MIRACLE_RESTORING, Location::SpellTrapZone) {
            return t.pick(i);
        }
        let student = self.student(&ctx)?;
        if let Some(i) = t.activate(TOON_TABLE_OF_CONTENTS) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(SPELL_POWER_GRASP) {
            return t.pick_targeting(i, vec![student.at]);
        }
        None
    }

    /// A Skilled Magician comes with this turn's Normal Summon.
    fn enrols(&self, t: &Turn) -> bool {
        self.student(&t.ctx).is_none()
            && [SKILLED_WHITE_MAGICIAN, SKILLED_DARK_MAGICIAN].iter().any(|c| t.find(ChoiceKind::NormalSummon, Some(*c), None).is_some())
    }

    /// Which card a search should bring, `None`: any rule may say.
    fn need(&self, t: &Turn, code: u32) -> Option<f64> {
        let ctx = t.ctx;
        let theirs = faced(&ctx);
        let race = |r: u32| theirs.iter().any(|c| ctx.view_data(c).race & r != 0 && c.attack >= 1500);
        let big = theirs.iter().any(|c| ctx.battle_stat(c) >= 2200.max(ctx.my_best_attack()));
        let held = ctx.hand().iter().filter(|c| ctx.is(c, code)).count() as f64;
        let company = ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4 && !ctx.view_data(c).is_extra());
        Some(match code {
            MACHINA_FORTRESS => if held > 0.0 { 2000.0 } else { 5000.0 },
            MACHINA_PEACEKEEPER => 3000.0,
            MACHINA_GEARFRAME => 4000.0,
            CHAINSAW_INSECT => 4500.0,
            INSECT_KNIGHT => 4000.0,
            KOAKI_MEIRU_BEETLE => 3600.0,
            HOWLING_INSECT => 3000.0,
            PINCH_HOPPER => if ctx.in_hand(INSECT_QUEEN) { 3800.0 } else { 1500.0 },
            TOON_TABLE_OF_CONTENTS => 6000.0,
            TOON_GEMINI_ELF => 5000.0,
            MARAUDING_CAPTAIN => if company && !ctx.obs.summon_used { 5000.0 } else { 3000.0 },
            EXILED_FORCE if big => 4800.0,
            CIPHER_SOLDIER if race(races::WARRIOR) => 4600.0,
            SHADOW_TAMER if race(races::FIEND) => 4300.0,
            DRAGON_MANIPULATOR if race(races::DRAGON) => 4300.0,
            ZOMBYRA_THE_DARK => 2900.0,
            COMMAND_KNIGHT => 2800.0,
            DD_ASSAILANT | DD_WARRIOR_LADY => 2700.0,
            ELEMENTAL_HERO_NEOS_ALIUS => 4000.0,
            _ => return None,
        } - 900.0 * held)
    }
}

/// Our monster and theirs in the battle being fought, and by how much theirs is stronger.
fn fight<'a>(ctx: &Ctx<'a>) -> Option<(&'a CardView, &'a CardView, i32)> {
    let (attacker, target) = (ctx.battle_attacker()?, ctx.battle_target()?);
    let (ours, theirs) = if attacker.at.controller == ctx.me { (attacker, target) } else { (target, attacker) };
    (ours.at.controller == ctx.me).then_some((ours, theirs, theirs.attack - ours.attack))
}

/// Prideful Roar costs what the lost battle would have cost, and wins it.
fn proud(ctx: &Ctx) -> Response {
    let Some((ours, theirs, gap)) = fight(ctx) else { return Response::no() };
    let wins = theirs.position.attack || theirs.defense < theirs.attack + 300;
    let spare = if ctx.my_turn() { 800 } else { 0 };
    if ours.position.attack && wins && gap > 0 && gap + spare < ctx.my_lp() { Response::new(90.0) } else { Response::no() }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let (Some(code), Some(at)) = (choice.code(), choice.at()) else { return false };
        let code = ctx.canonical(code);
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        match code {
            INSECT_BARRIER => at.location == Location::Hand && (ctx.face_up_on_field(ctx.me, INSECT_BARRIER) || !self.barrier(t)),
            ERADICATING_AEROSOL => !self.sweeps(&ctx, &self.hit(&ctx, races::INSECT), races::INSECT),
            WARRIOR_ELIMINATION => !self.sweeps(&ctx, &self.hit(&ctx, races::WARRIOR), races::WARRIOR),
            SYSTEM_DOWN => !self.down(&ctx, &self.hit(&ctx, races::MACHINE)),
            LEECHING_THE_LIGHT => self.leech(t, &self.bright(&ctx)).is_none(),
            // Spells are counters, for a Magician who stands or comes now.
            SPELL_POWER_GRASP => self.student(&ctx).is_none(),
            FUTURE_FUSION => self.enrols(t),
            TOON_TABLE_OF_CONTENTS => {
                let bodies = t.has(ChoiceKind::NormalSummon) || ctx.obs.summon_used;
                self.student(&ctx).is_none() && (self.enrols(t) || bodies && ctx.hand().len() < 7)
            }
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let up = ctx.face_up_on_field(ctx.me, code);
        Some(match code {
            CHIMERATECH_FORTRESS_DRAGON => 3200,
            MACHINA_FORTRESS => 2600,
            CYBER_DRAGON => 2300,
            MACHINA_GEARFRAME => 1900,
            PROTO_CYBER_DRAGON => 1300,
            MACHINA_PEACEKEEPER => 1100,
            CARD_TROOPER => 1500,
            ELECTRIC_VIRUS => 1000,
            CIPHER_SOLDIER => 1500,
            DNA_SURGERY | DNA_TRANSPLANT => if up { 500 } else { 1600 },
            INSECT_BARRIER => if up { 300 } else { 1500 },
            ELEMENTAL_ABSORBER => 1400,
            BUSTER_BLADER | DARK_MAGICIAN => if ctx.in_hand(code) { 700 } else { 2600 },
            DRAGON_SEEKER => 300,
            SKILLED_WHITE_MAGICIAN | SKILLED_DARK_MAGICIAN => 2000,
            INSECT_QUEEN => if ctx.in_hand(PINCH_HOPPER) { 1500 } else { 500 },
            DOOM_DOZER => 2800,
            HONEST => 2500,
            MARAUDING_CAPTAIN => 1700,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        self.note(&ctx);
        // Free, and only while our field is empty.
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(CYBER_DRAGON), Some(Location::Hand)).filter(|_| !staples::hole_first(t, 2100)) {
            return t.pick(i);
        }
        if let Some(i) = self.surgery(t).or_else(|| self.light(t)).or_else(|| self.study(t)) {
            return Some(i);
        }
        if let Some(i) = t.activate_from(VERDANT_SANCTUARY, Location::Hand).filter(|_| !ctx.face_up_on_field(ctx.me, VERDANT_SANCTUARY)) {
            return t.pick(i);
        }
        // Two attacks: at the player, or at one monster and then the player.
        if let Some(i) = t.activate_from(ASSAULT_ARMOR, Location::SpellTrapZone).filter(|_| before_battle(t)) {
            let ours = lethal::attackers(&ctx);
            let theirs = ctx.monsters(ctx.opp);
            let alone = ours.first().filter(|c| !ctx.is(c, ZOMBYRA_THE_DARK) || !theirs.is_empty());
            let beats = |a: &CardView, c: &CardView| {
                let bare = CardView { attack: a.attack - 300, ..a.clone() };
                matches!(self.attack_outcome(&ctx, &bare, c).unwrap_or_else(|| tactics::default_outcome(&ctx, &bare, c, 0)), Outcome::Win { .. })
            };
            if alone.is_some_and(|a| theirs.len() <= 2 && theirs.iter().all(|c| beats(a, c))) && ctx.attack_locks().is_empty() {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        if last_blow(t, choice, code) {
            return Some(Some(9000.0 + ctx.data(code).attack as f64));
        }
        let up = choice.kind == ChoiceKind::NormalSummon;
        let threat = if self.locked(&ctx) { 0 } else { ctx.opp_best_attack() };
        let theirs = faced(&ctx);
        let bare = ctx.monsters(ctx.me).is_empty();
        let is = |race: u32| theirs.iter().any(|c| self.is_type(&ctx, c, race));
        match code {
            MACHINA_GEARFRAME if up => Some(Some(if ctx.in_hand(MACHINA_FORTRESS) { 2400.0 } else { 5000.0 })),
            // From the hand it takes a monster; on the field it is nothing.
            ELECTRIC_VIRUS => Some((!up && bare && ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster()).count() == 1 && threat > 0).then_some(100.0)),
            ELECTROMAGNETIC_BAGWORM | SHADOW_TAMER | DRAGON_MANIPULATOR | LYNA_THE_LIGHT_CHARMER => Some((!up).then_some(match code {
                LYNA_THE_LIGHT_CHARMER if !self.bright(&ctx).is_empty() || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, DNA_TRANSPLANT)) => 1950.0,
                SHADOW_TAMER if is(races::FIEND) => 2300.0,
                DRAGON_MANIPULATOR if is(races::DRAGON) => 2300.0,
                ELECTROMAGNETIC_BAGWORM if is(races::MACHINE) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, DNA_SURGERY)) => 1950.0,
                _ => 900.0,
            })),
            PROTO_CYBER_DRAGON => Some(if up { (threat < 1100 && theirs.is_empty()).then_some(1100.0) } else { Some(150.0) }),
            CIPHER_SOLDIER if up => Some(if is(races::WARRIOR) { Some(3350.0) } else { (threat < 1350).then_some(1350.0) }),
            MARAUDING_CAPTAIN if up => {
                let twin = ctx.count_in(ctx.me, Location::Hand, MARAUDING_CAPTAIN) >= 2 || face_up(&ctx, MARAUDING_CAPTAIN).is_some();
                let company = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4).count() >= 2;
                Some(Some(if twin { 5000.0 } else if company { 3500.0 } else if threat < 1200 { 1200.0 } else { return None }))
            }
            // In each End Phase it shows an Insect of the hand or goes.
            KOAKI_MEIRU_BEETLE if up => Some((ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).race & races::INSECT != 0).count() >= 2).then_some(1850.0)),
            INSECT_QUEEN => Some(None),
            SKILLED_WHITE_MAGICIAN | SKILLED_DARK_MAGICIAN if self.student(&ctx).is_none() => {
                let white = code == SKILLED_WHITE_MAGICIAN;
                let now = self.lessons(&ctx) >= 3;
                let stands = threat < if white { 1700 } else { 1900 };
                Some(match (up, now || stands) {
                    (true, true) => Some(if now { 6000.0 } else { 2600.0 } + if white { 100.0 } else { 0.0 }),
                    (false, false) => Some(1400.0),
                    _ => None,
                })
            }
            DRAGON_SEEKER => Some((up && self.labelled(&ctx, races::DRAGON) && theirs.iter().any(|c| ctx.threat(c) >= 1800)).then_some(3500.0)),
            TOON_GEMINI_ELF if up => Some(Some(1500.0)),
            BREAKER_THE_MAGICAL_WARRIOR if up && !ctx.spell_traps(ctx.opp).is_empty() => Some(Some(2550.0)),
            _ => None,
        }
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        Some(match ctx.canonical(choice.code()?) {
            CHIMERATECH_FORTRESS_DRAGON => {
                let machines = self.hit(&ctx, races::MACHINE);
                !machines.is_empty() && self.scrap(t, &machines)
            }
            // The Machines of the hand pay for it: not the ones the plan waits for.
            MACHINA_FORTRESS => {
                let spare = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).race & races::MACHINE != 0 && !ctx.is(c, CYBER_DRAGON)).map(|c| ctx.view_data(c).level).sum::<u32>();
                spare >= 8 || !before_battle(t) || ctx.monsters(ctx.me).is_empty() || ctx.opp_best_attack() > ctx.my_best_attack()
            }
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let attack = ctx.data(code).attack;
        // It comes to fight: now if there is something it beats, whatever stands beside that.
        let prey = ctx.my_turn() && ctx.main1() && ctx.obs.turn > 1 && ctx.attack_locks().is_empty() && ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) < attack && !ctx.battle_proof(c));
        (self.locked(&ctx) && attack >= 1000 || prey && attack >= 1900).then_some(Position::FACE_UP_ATTACK)
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        // Behind the lock nothing hides.
        !(self.locked(&t.ctx) && card.position.attack && card.position.face_up)
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        if !target.position.face_up {
            return None;
        }
        if ctx.is(attacker, CIPHER_SOLDIER) && !ctx.effects_drained() && self.is_type(ctx, target, races::WARRIOR) {
            let grown = CardView { attack: attacker.attack + 2000, ..attacker.clone() };
            return Some(tactics::default_outcome(ctx, &grown, target, 0));
        }
        let gap = target.attack - attacker.attack;
        let paid = target.position.attack && gap > 0 && gap <= 1500.min(ctx.my_lp() - 2500) && !ctx.battle_proof(target);
        (paid && self.roar(ctx)).then_some(Outcome::Win { trick: true })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let down = at.location == Location::SpellTrapZone && t.view(choice).is_some_and(|c| !c.position.face_up);
        let quiet = ctx.obs.chain.is_empty();
        Some(match code {
            PRIDEFUL_ROAR => proud(&ctx),
            DNA_SURGERY if down => {
                if ctx.face_up_on_field(ctx.me, DNA_SURGERY) {
                    return Some(Response::no());
                }
                // Behind the Barrier at once: nobody of theirs attacks any more.
                if ctx.face_up_on_field(ctx.me, INSECT_BARRIER) && !ctx.my_turn() && quiet && ctx.battle_attacker().is_none() {
                    self.name.set(races::INSECT);
                    return Some(Response::new(95.0));
                }
                // A battle the label turns.
                let Some((ours, theirs, _)) = fight(&ctx).filter(|(_, c, _)| c.position.face_up) else { return Some(Response::no()) };
                let loses = ctx.battle_stat(theirs) >= if ours.position.attack { ours.attack } else { ours.defense };
                let (race, gain) = if ctx.is(ours, CIPHER_SOLDIER) { (races::WARRIOR, 2000) } else if ctx.is(ours, BUSTER_BLADER) { (races::DRAGON, 500 * faced(&ctx).len() as i32) } else { return Some(Response::no()) };
                let plain = ctx.view_data(theirs).race & race == 0;
                if loses && plain && ours.position.face_up && ours.position.attack && ours.attack + gain > ctx.battle_stat(theirs) {
                    self.name.set(race);
                    Response::new(92.0)
                } else {
                    Response::no()
                }
            }
            DNA_TRANSPLANT if down => {
                let locks = ctx.face_up_on_field(ctx.me, ELEMENTAL_ABSORBER) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, ELEMENTAL_ABSORBER)) && self.fuel(&ctx) && !ctx.my_turn();
                if locks && quiet && !ctx.my_turn() && !faced(&ctx).is_empty() && ctx.battle_attacker().is_none() && !ctx.face_up_on_field(ctx.me, DNA_TRANSPLANT) { Response::new(95.0) } else { Response::no() }
            }
            ELEMENTAL_ABSORBER if down => {
                let bright = self.bright(&ctx);
                let holds = ctx.face_up_on_field(ctx.me, DNA_TRANSPLANT) || bright.iter().any(|c| c.attack >= 1500 && c.attack >= ctx.opp_best_attack());
                if holds && self.fuel(&ctx) && quiet && !ctx.my_turn() && !faced(&ctx).is_empty() && ctx.battle_attacker().is_none() && !ctx.face_up_on_field(ctx.me, ELEMENTAL_ABSORBER) { Response::new(94.0) } else { Response::no() }
            }
            // As soon as one of theirs has an effect to lose.
            SHADOW_IMPRISONING_MIRROR if down => {
                let dark = |c: &CardView| ctx.view_data(c).is_monster() && ctx.view_data(c).attribute & attributes::DARK != 0;
                let named = ctx.obs.chain.last().is_some_and(|l| l.controller == ctx.opp && ctx.data(l.code).is_monster() && ctx.data(l.code).attribute & attributes::DARK != 0 && matches!(l.source.location, Location::MonsterZone | Location::Graveyard));
                let seen = faced(&ctx).into_iter().filter(|c| dark(c)).count() + ctx.graveyard(ctx.opp).into_iter().filter(|c| dark(c)).count();
                if ctx.face_up_on_field(ctx.me, SHADOW_IMPRISONING_MIRROR) || ctx.face_up_on_field(ctx.me, DNA_TRANSPLANT) { Response::no() } else if named { Response::new(105.0) } else if seen >= 2 && quiet { Response::new(40.0) } else { Response::no() }
            }
            MIRACLE_RESTORING => Response::new(80.0),
            MARAUDING_CAPTAIN | MACHINA_GEARFRAME | VERDANT_SANCTUARY if at.location != Location::Hand && !down => Response::new(120.0),
            _ => return None,
        })
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        let named = match t.memory.last_activated.map(|c| ctx.canonical(c)) {
            Some(DNA_SURGERY) => self.name.get() as u64,
            Some(DNA_TRANSPLANT) => attributes::LIGHT as u64,
            _ => return None,
        };
        t.choices().find(|(_, c)| c.description == named).map(|(i, _)| i)
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        // Every monster of theirs goes into the Dragon.
        t.decision.hint == Hint::FusionMaterial && t.choices().any(|(_, c)| c.card.is_some_and(|m| m.at.controller == t.ctx.opp))
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let view = ctx.card(member.at);
        let mine = member.at.controller == ctx.me;
        if t.decision.hint == Hint::FusionMaterial && member.at.location == Location::MonsterZone {
            return Some(match (mine, member.code.map(|c| ctx.canonical(c))) {
                (false, _) => 5000.0 + view.map_or(0, |v| ctx.threat(v)) as f64,
                (true, Some(PROTO_CYBER_DRAGON)) => -100.0,
                (true, Some(CYBER_DRAGON)) => -200.0,
                _ => -5000.0,
            });
        }
        if !mine {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let company = |race: u32| faced(&ctx).iter().any(|c| self.is_type(&ctx, c, race));
        match t.decision.hint {
            // Eight Levels of Machines for Machina Fortress, himself among them.
            Hint::Discard if source != Some(ELECTRIC_VIRUS) && ctx.data(code).race & races::MACHINE != 0 && ctx.data(code).is_monster() => Some(match code {
                MACHINA_FORTRESS => -50.0,
                MACHINA_PEACEKEEPER => -300.0,
                CIPHER_SOLDIER => -500.0,
                PROTO_CYBER_DRAGON => -700.0,
                CARD_TROOPER => -900.0,
                MACHINA_GEARFRAME => if ctx.obs.summon_used { -600.0 } else { -1500.0 },
                _ => -(value(self, &ctx, Some(code), None) as f64),
            }),
            Hint::Banish if source == Some(ELEMENTAL_ABSORBER) => {
                let light = ctx.data(code).attribute & attributes::LIGHT != 0;
                Some(match code {
                    _ if !light => -9000.0,
                    HONEST => -5000.0,
                    ELECTRIC_VIRUS => 0.0,
                    LYNA_THE_LIGHT_CHARMER => -300.0,
                    _ => -(value(self, &ctx, Some(code), None) as f64),
                })
            }
            Hint::AddToHand => self.need(t, code),
            Hint::SpecialSummon if source == Some(MARAUDING_CAPTAIN) => Some(match code {
                MARAUDING_CAPTAIN => 6000.0,
                CIPHER_SOLDIER if company(races::WARRIOR) => 5500.0,
                ZOMBYRA_THE_DARK if !ctx.monsters(ctx.opp).is_empty() => 4500.0,
                COMMAND_KNIGHT => 4000.0,
                DD_ASSAILANT => 3800.0,
                SAMURAI_SWORD_BARON => 3000.0,
                SHADOW_TAMER | DRAGON_MANIPULATOR => 100.0,
                _ => ctx.data(code).attack as f64,
            }),
            Hint::SpecialSummon if source == Some(PINCH_HOPPER) => Some(match code {
                INSECT_QUEEN => 6000.0,
                _ => ctx.data(code).attack as f64,
            }),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        let lies = |code: u32| ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, code));
        Some(match ctx.canonical(code) {
            // One is enough, and none of them holds anything alone.
            code @ (DNA_SURGERY | DNA_TRANSPLANT | ELEMENTAL_ABSORBER | SHADOW_IMPRISONING_MIRROR) => !lies(code) && ctx.spell_traps(ctx.me).len() < 5,
            REINFORCEMENT_OF_THE_ARMY => false,
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        match t.decision.subject.map(|c| t.ctx.canonical(c))? {
            MARAUDING_CAPTAIN | MACHINA_GEARFRAME | MACHINA_PEACEKEEPER | PINCH_HOPPER | VERDANT_SANCTUARY => Some(true),
            _ => None,
        }
    }

    fn wants_battle(&self, t: &Turn) -> Option<bool> {
        // Nothing attacks into its own loss only because it can.
        (t.ctx.phase() == Some(Phase::Main1) && self.locked(&t.ctx)).then_some(true)
    }
}
