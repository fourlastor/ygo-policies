//! Changed sides: monsters that go over to the other player, and his that come to us.
//!
//! What is taken is used up in the same turn, for it goes home in the End Phase: it attacks, then it is the Tribute, the
//! Synchro Material, Cannon Soldier's shot or the price of Altar for Tribute; with nothing of that at hand Vengeful
//! Servant burns its owner as it returns. What is given is given only when it hurts him who has it: Ameba goes over with
//! Creature Swap, Mystic Box or Shien's Spy at once (2000 damage) and is attacked there; Invader of the Throne lies Set
//! until something worth his place stands on the other side. A Golem is Summoned to the other side only when he comes home
//! the same turn (Remove Brainwashing, Owner's Seal, Creature Swap with the Golem as the only monster there, Enemy
//! Controller with a Token as its price), when the attack he will make runs into Magic Cylinder, Dimension Wall or
//! Nightmare Wheel, or when he eats two monsters we could not have survived. Bodies are put on the other side to be run
//! over: Ojama Trio, Nightmare Archfiends with Token Feastevil ready, the brothers of Nimble Musasabi.
use std::cell::Cell;

use ygo_policies::agent::{value, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::lethal;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::tactics;
use crate::common::battle::before_battle;

const ABYSS_SOLDIER: u32 = 18318842;
const ALTAR_FOR_TRIBUTE: u32 = 21070956;
const AMEBA: u32 = 95174353;
const AUTONOMOUS_ACTION_UNIT: u32 = 71453557;
const BERSERK_GORILLA: u32 = 39168895;
const BRAIN_CONTROL: u32 = 87910978;
const CAIUS: u32 = 9748752;
const CANNON_SOLDIER: u32 = 11384280;
const CATAPULT_TURTLE: u32 = 95727991;
const CONSCRIPTION: u32 = 31000575;
const CREATURE_SWAP: u32 = 31036355;
const DARK_HOLE: u32 = 53129443;
const DARK_RESONATOR: u32 = 97021916;
const DIMENSION_WALL: u32 = 67095270;
const ENEMY_CONTROLLER: u32 = 98045062;
const ENRAGED_BATTLE_OX: u32 = 76909279;
const EXILED_FORCE: u32 = 74131780;
const FIEND_MEGACYBER: u32 = 66362965;
const GAIA_POWER: u32 = 56594520;
const GIANT_RAT: u32 = 97017120;
const GIFT_OF_THE_MARTYR: u32 = 98792570;
const GRINDER_GOLEM: u32 = 75732622;
const GYAKU_GIRE_PANDA: u32 = 9817927;
const INVADER_OF_THE_THRONE: u32 = 3056267;
const KREBONS: u32 = 59575539;
const LAVA_GOLEM: u32 = 102380;
const MAGIC_CYLINDER: u32 = 62279055;
const MAGIC_PLANTER: u32 = 1073952;
const MARSHMALLON: u32 = 31305911;
const MIND_CONTROL: u32 = 37520316;
const MOBIUS: u32 = 4929256;
const MOTHER_GRIZZLY: u32 = 57839750;
const MYSTIC_BOX: u32 = 25774450;
const MYSTIC_TOMATO: u32 = 83011277;
const NEWDORIA: u32 = 4335645;
const NIGHTMARE_ARCHFIENDS: u32 = 42956963;
const NIGHTMARE_WHEEL: u32 = 54704216;
const NIMBLE_MUSASABI: u32 = 57844634;
const OWNERS_SEAL: u32 = 9720537;
const PENGUIN_SOLDIER: u32 = 93920745;
const PINEAPPLE_BLAST: u32 = 90669991;
const PLAGUESPREADER_ZOMBIE: u32 = 33420078;
const POWER_INVADER: u32 = 18842395;
const REMOVE_BRAINWASHING: u32 = 94739788;
const SHIENS_SPY: u32 = 7672244;
const SOUL_EXCHANGE: u32 = 68005187;
const SPIRIT_REAPER: u32 = 23205979;
const TERRAFORMING: u32 = 73628505;
const TOKEN_FEASTEVIL: u32 = 83675475;
const TOKEN_THANKSGIVING: u32 = 57182235;
const TORRENTIAL_TRIBUTE: u32 = 53582587;
const TUNERS_SCHEME: u32 = 70284332;
const UMIIRUKA: u32 = 82999629;
const VENGEFUL_SERVANT: u32 = 21702241;
const VOLCANIC_QUEEN: u32 = 63014935;
const ZABORG: u32 = 51945556;

/// The giants that are Summoned to the other side.
const GOLEMS: &[u32] = &[LAVA_GOLEM, VOLCANIC_QUEEN, GRINDER_GOLEM];
/// What the list of thieves plays itself: any other monster of ours is somebody else's.
const THIEVES: &[u32] = &[
    26202165, CANNON_SOLDIER, MARSHMALLON, MYSTIC_TOMATO, NEWDORIA, SPIRIT_REAPER, CAIUS, DARK_RESONATOR, KREBONS, PLAGUESPREADER_ZOMBIE, ZABORG, 26593852, 73580471, 30757396, 50321796, 23693634, 97204936, 19974580,
    87259077, 43385557, 70902743, 45298492, 76774528, 43366227, 44508094,
];

#[derive(Clone, Default)]
pub struct Pilot {
    /// The turn in which Ameba last cost them 2000.
    burnt: Cell<u32>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

/// Their field is empty and this body more ends the duel.
fn last_blow(t: &Turn, choice: &Choice, code: u32) -> bool {
    let ctx = &t.ctx;
    let ours: i32 = lethal::attackers(ctx).iter().map(|c| c.attack.max(0)).sum();
    choice.kind == ChoiceKind::NormalSummon && before_battle(t) && ctx.obs.turn > 1 && ctx.monsters(ctx.opp).is_empty() && ctx.data(code).tributes() == 0
        && ours < ctx.opp_lp() && ours + ctx.data(code).attack >= ctx.opp_lp()
}

fn face_up<'a>(ctx: &Ctx<'a>, player: u8, code: u32) -> Option<&'a CardView> {
    ctx.monsters(player).into_iter().find(|c| c.position.face_up && ctx.is(c, code))
}

fn faced<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).collect()
}

fn token(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).is(types::TOKEN)
}

fn tokens(ctx: &Ctx, player: u8) -> usize {
    ctx.monsters(player).into_iter().filter(|c| token(ctx, c)).count()
}

/// A Set card of ours that can be turned up now.
fn ready(t: &Turn, code: u32) -> Option<usize> {
    t.activate_from(code, Location::SpellTrapZone).filter(|_| !t.ctx.face_up_on_field(t.ctx.me, code))
}

/// It lies among our Spells and Traps, or still in the hand.
fn holds(ctx: &Ctx, code: u32) -> bool {
    ctx.in_hand(code) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, code))
}

fn turn_up(t: &Turn, code: u32) -> Option<usize> {
    t.find_where(|c| c.kind == ChoiceKind::ChangePosition && t.view(c).is_some_and(|v| !v.position.face_up && t.ctx.is(v, code)))
}

/// A Golem of ours on their side.
fn abroad<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().find(|c| GOLEMS.iter().any(|g| ctx.is(c, *g)))
}

/// The monster lent to us until the End Phase.
fn borrowed<'a>(t: &Turn<'a>) -> Option<&'a CardView> {
    let ctx = t.ctx;
    let lent = ctx.my_turn() && t.memory.activated.iter().any(|c| matches!(ctx.canonical(*c), BRAIN_CONTROL | MIND_CONTROL));
    ctx.monsters(ctx.me).into_iter().filter(|c| lent && c.position.face_up && c.code.is_some_and(|k| !THIEVES.contains(&ctx.canonical(k)))).max_by_key(|c| c.attack)
}

/// The weakest of ours, for a Spell that gives one away or eats it.
fn least<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().min_by_key(|c| if ctx.is(c, AMEBA) && c.position.face_up { -1000 } else { c.attack })
}

/// Their monsters, the best first.
fn prizes<'a>(ctx: &Ctx<'a>, by: u32, destroys: bool) -> Vec<&'a CardView> {
    let mut all: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, by, true, destroys)).collect();
    all.sort_by_key(|c| -ctx.threat(c));
    all
}

impl Pilot {
    /// A Golem who goes over now is ours again before the battle; `left`: what stands beside him there. The engine offers
    /// Owner's Seal only once somebody stands on the wrong side.
    fn homecoming(&self, t: &Turn, code: u32, left: usize) -> bool {
        let ctx = t.ctx;
        let gift = code == GRINDER_GOLEM || least(&ctx).is_some_and(|c| c.attack <= 1400);
        ctx.face_up_on_field(ctx.me, REMOVE_BRAINWASHING)
            || ready(t, REMOVE_BRAINWASHING).is_some()
            || ctx.in_hand(OWNERS_SEAL)
            || left == 0 && gift && ctx.in_hand(CREATURE_SWAP)
            || code == GRINDER_GOLEM && holds(&ctx, ENEMY_CONTROLLER)
    }

    /// The attack of a Golem there will cost them.
    fn trapped(&self, ctx: &Ctx) -> bool {
        [MAGIC_CYLINDER, DIMENSION_WALL, NIGHTMARE_WHEEL].iter().any(|c| holds(ctx, *c)) && ctx.spell_traps(ctx.me).len() < 5
    }

    /// This Golem goes over now.
    fn goes(&self, t: &Turn, code: u32) -> bool {
        let ctx = t.ctx;
        let theirs = ctx.monsters(ctx.opp);
        let price = match code { LAVA_GOLEM => 2, VOLCANIC_QUEEN => 1, _ => 0 };
        let mut threats: Vec<i32> = theirs.iter().map(|c| ctx.threat(c)).collect();
        threats.sort_unstable_by(|a, b| b.cmp(a));
        let eaten: i32 = threats.iter().take(price).sum();
        let home = self.homecoming(t, code, theirs.len().saturating_sub(price));
        // Behind these nobody gets through but with a second attacker.
        let wall = [MARSHMALLON, SPIRIT_REAPER].iter().any(|c| ctx.monsters(ctx.me).iter().any(|m| ctx.is(m, *c)));
        let doomed = ctx.opp_attack_potential() >= ctx.my_lp() && theirs.len() >= 2;
        match code {
            LAVA_GOLEM => home || eaten >= 2800 && (self.trapped(&ctx) || wall) || eaten >= 4400 || doomed && eaten >= 3200,
            VOLCANIC_QUEEN => home || eaten >= 1700 && self.trapped(&ctx) || eaten >= 2600 && wall,
            _ => home || self.trapped(&ctx) && ctx.my_lp() > 3000 && !holds(&ctx, REMOVE_BRAINWASHING),
        }
    }

    /// The gifts for Ameba, and whether one can be played at once.
    fn gift(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let theirs = ctx.monsters(ctx.opp);
        let weakest = theirs.iter().map(|c| ctx.threat(c)).min().unwrap_or(0);
        ctx.in_hand(MYSTIC_BOX) && !theirs.is_empty() || ctx.in_hand(CREATURE_SWAP) && weakest >= 1100 || ctx.in_hand(SHIENS_SPY) && (ctx.my_best_attack() >= 1400 || ctx.opp_lp() <= 2000)
    }

    /// Ameba goes over: the 2000 first, then a body of 300 ATK stands there.
    fn give(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let ameba = face_up(&ctx, ctx.me, AMEBA);
        if let Some(i) = t.activate(MYSTIC_BOX) {
            let best = prizes(&ctx, MYSTIC_BOX, true).first().copied();
            let gift = ameba.or_else(|| ctx.monsters(ctx.me).into_iter().filter(|c| c.attack <= 1400 && !ctx.is(c, INVADER_OF_THE_THRONE)).min_by_key(|c| c.attack));
            if let (Some(best), Some(gift)) = (best, gift) {
                if ameba.is_some() || ctx.threat(best) >= 1900.max(gift.attack + 900) {
                    self.burnt.set(ctx.obs.turn);
                    return t.pick_targeting(i, vec![best.at, gift.at]);
                }
            }
        }
        let ameba = ameba?;
        if let Some(i) = t.activate(CREATURE_SWAP) {
            self.burnt.set(ctx.obs.turn);
            return t.pick(i);
        }
        let hits = lethal::attackers(&ctx).iter().any(|c| c.at != ameba.at && c.attack >= 1400);
        if let Some(i) = t.activate(SHIENS_SPY).filter(|_| self.burnt.get() != ctx.obs.turn && (hits && before_battle(t) || ctx.opp_lp() <= 2000)) {
            self.burnt.set(ctx.obs.turn);
            return t.pick_targeting(i, vec![ameba.at]);
        }
        None
    }

    /// The Tuner who makes a Synchro Monster out of what a Spell of the hand takes this turn.
    fn tunes(&self, t: &Turn, tuner: u32) -> bool {
        let ctx = t.ctx;
        let lends = ctx.in_hand(MIND_CONTROL) || ctx.in_hand(BRAIN_CONTROL) && ctx.my_lp() > 1600;
        lends && ctx.main1() && faced(&ctx).iter().any(|c| !ctx.view_data(c).is_tuner() && ctx.threat(c) >= 1400 && tactics::synchro_worth(self, &ctx, c.level + ctx.data(tuner).level).is_some())
    }

    /// The last points: how much our bodies are worth under Cannon Soldier and Catapult Turtle.
    fn shots(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        let bodies = ctx.monsters(ctx.me);
        if let Some(i) = t.activate_from(CANNON_SOLDIER, Location::MonsterZone) {
            if 500 * bodies.len() as i32 >= ctx.opp_lp() {
                return Some(i);
            }
            // What goes home tonight is thrown after its attack; one under Mind Control cannot be.
            let mind = t.memory.activated.iter().any(|c| ctx.canonical(*c) == MIND_CONTROL);
            if borrowed(t).is_some_and(|c| !mind && (!before_battle(t) || !c.can_attack)) && !t.has(ChoiceKind::EnterBattle) {
                return Some(i);
            }
        }
        if let Some(i) = t.activate_from(CATAPULT_TURTLE, Location::MonsterZone) {
            let best = bodies.iter().map(|c| c.attack / 2).max().unwrap_or(0);
            // A Golem lent for a turn goes the same way.
            let lent = t.memory.activated.iter().any(|c| ctx.canonical(*c) == ENEMY_CONTROLLER) && bodies.iter().any(|c| GOLEMS.iter().any(|g| ctx.is(c, *g)));
            if best >= ctx.opp_lp() || lent && !t.has(ChoiceKind::EnterBattle) {
                return Some(i);
            }
        }
        None
    }

    /// Three soft bodies for them, and what bursts them at once.
    fn archfiends(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let cheap = least(&ctx).is_some_and(|c| c.attack <= 1500);
        let feast = ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, TOKEN_FEASTEVIL));
        let bursts = feast || ctx.my_turn() && ctx.main1() && (ctx.in_hand(TOKEN_THANKSGIVING) || ctx.in_hand(DARK_HOLE));
        let ends = ctx.opp_lp() <= 2400 + if feast { 900 } else { 0 };
        ctx.monsters(ctx.opp).len() <= 2 && (bursts && (cheap || ends))
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let (Some(code), Some(at)) = (choice.code(), choice.at()) else { return false };
        let code = ctx.canonical(code);
        if choice.kind == ChoiceKind::SpecialSummon && at.location == Location::Hand {
            return GOLEMS.contains(&code) && !self.goes(t, code);
        }
        if choice.kind != ChoiceKind::Activate || !matches!(at.location, Location::Hand | Location::SpellTrapZone) {
            return false;
        }
        let standing = ctx.card(at).is_some_and(|c| c.position.face_up) && at.location == Location::SpellTrapZone;
        match code {
            // Beside a law that sends everyone home nothing is taken or given.
            CREATURE_SWAP | MIND_CONTROL | BRAIN_CONTROL => ctx.face_up_on_field(ctx.me, REMOVE_BRAINWASHING),
            VENGEFUL_SERVANT => borrowed(t).is_none(),
            GIFT_OF_THE_MARTYR | SHIENS_SPY => self.martyr(t).is_none() && code == GIFT_OF_THE_MARTYR || code == SHIENS_SPY && face_up(&ctx, ctx.me, AMEBA).is_none(),
            OWNERS_SEAL => abroad(&ctx).is_none(),
            AUTONOMOUS_ACTION_UNIT => self.raised(t).is_none(),
            NIGHTMARE_ARCHFIENDS => !self.archfiends(t),
            REMOVE_BRAINWASHING if !standing => ctx.face_up_on_field(ctx.me, code),
            TOKEN_THANKSGIVING => {
                let theirs = tokens(&ctx, ctx.opp);
                let archfiends = faced(&ctx).iter().filter(|c| token(&ctx, c) && c.attack >= 2000).count();
                archfiends < 2 && !(theirs >= 2 && (ctx.my_lp() <= 2500 || ctx.opp_lp() <= 300 * theirs as i32))
            }
            MAGIC_PLANTER => GOLEMS.iter().any(|g| ctx.in_hand(*g)) && !ctx.in_hand(REMOVE_BRAINWASHING) && ctx.count_in(ctx.me, Location::SpellTrapZone, REMOVE_BRAINWASHING) < 2,
            GAIA_POWER | UMIIRUKA => {
                let attribute = if code == GAIA_POWER { attributes::EARTH } else { attributes::WATER };
                let of = |c: &CardView| ctx.view_data(c).is_monster() && ctx.view_data(c).attribute & attribute != 0;
                let ours = ctx.monsters(ctx.me).into_iter().filter(|c| of(c)).count() + (!ctx.obs.summon_used && ctx.hand().into_iter().any(|c| of(c))) as usize;
                ctx.face_up_on_field(ctx.me, code) || ours <= faced(&ctx).into_iter().filter(|c| of(c)).count()
            }
            TERRAFORMING => ctx.in_hand(GAIA_POWER) || ctx.face_up_on_field(ctx.me, GAIA_POWER),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            AMEBA => 350,
            LAVA_GOLEM => 1900,
            VOLCANIC_QUEEN | GRINDER_GOLEM => 1600,
            REMOVE_BRAINWASHING => if ctx.face_up_on_field(ctx.me, code) { 500 } else { 1700 },
            OWNERS_SEAL => 1500,
            CREATURE_SWAP | MYSTIC_BOX => 2000,
            BRAIN_CONTROL | MIND_CONTROL => 2300,
            SOUL_EXCHANGE => 1700,
            VENGEFUL_SERVANT | GIFT_OF_THE_MARTYR | SHIENS_SPY | TOKEN_THANKSGIVING => 700,
            GAIA_POWER | UMIIRUKA => if ctx.face_up_on_field(ctx.me, code) { 200 } else { 1500 },
            FIEND_MEGACYBER | POWER_INVADER => 2100,
            GYAKU_GIRE_PANDA => 1500 + 200 * ctx.monsters(ctx.opp).len() as i32,
            INVADER_OF_THE_THRONE => 1700,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = self.shots(t) {
            return t.pick(i);
        }
        for code in [TERRAFORMING, GAIA_POWER, UMIIRUKA] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        // The Golems: the law that sends them home first, then they, then the Spells that fetch them.
        let going: Vec<(usize, u32)> = GOLEMS.iter().filter_map(|g| t.find(ChoiceKind::SpecialSummon, Some(*g), Some(Location::Hand)).map(|i| (i, *g))).filter(|(_, g)| self.goes(t, *g)).collect();
        if let Some(i) = ready(t, REMOVE_BRAINWASHING).filter(|_| !going.is_empty() || abroad(&ctx).is_some()) {
            return t.pick(i);
        }
        if let Some((i, _)) = going.first() {
            return t.pick(*i);
        }
        if let Some(golem) = abroad(&ctx) {
            if let Some(i) = t.activate(OWNERS_SEAL) {
                return t.pick(i);
            }
            if ctx.monsters(ctx.opp).len() == 1 && least(&ctx).is_some_and(|c| c.attack <= 1800) {
                if let Some(i) = t.activate(CREATURE_SWAP) {
                    return t.pick(i);
                }
            }
            if let Some(i) = t.activate(ENEMY_CONTROLLER).filter(|_| before_battle(t) && least(&ctx).is_some_and(|c| c.attack <= 500)) {
                return t.pick_targeting(i, vec![golem.at]);
            }
        }
        if let Some(i) = t.activate(MAGIC_PLANTER) {
            return t.pick(i);
        }
        // Tokens and what has done its work, a thousand each turn.
        if let Some(i) = t.activate_from(VOLCANIC_QUEEN, Location::MonsterZone) {
            let spent = tokens(&ctx, ctx.me) > 0 || ctx.spell_traps(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, REMOVE_BRAINWASHING)) && ctx.hand().iter().all(|c| !GOLEMS.iter().any(|g| ctx.is(c, *g)));
            if spent || ctx.opp_lp() <= 1000 {
                return t.pick(i);
            }
        }
        // Our gifts.
        if let Some(i) = turn_up(t, INVADER_OF_THE_THRONE) {
            if prizes(&ctx, INVADER_OF_THE_THRONE, false).first().is_some_and(|c| c.attack >= 1500 || ctx.view_data(c).is_extra()) {
                return t.pick(i);
            }
        }
        if let Some(i) = self.give(t) {
            return Some(i);
        }
        if let Some(i) = turn_up(t, PENGUIN_SOLDIER) {
            let sent: i32 = prizes(&ctx, PENGUIN_SOLDIER, false).iter().take(2).map(|c| if ctx.view_data(c).is_extra() { ctx.threat(c) } else { ctx.threat(c) / 2 }).sum();
            if sent >= 1800 || sent > 0 && ctx.opp_best_attack() > ctx.my_best_attack() {
                return t.pick(i);
            }
        }
        // Home comes Ameba, to be given away again.
        if let (Some(i), Some(ameba)) = (t.activate_from(ABYSS_SOLDIER, Location::MonsterZone), face_up(&ctx, ctx.opp, AMEBA)) {
            let water = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).attribute & attributes::WATER != 0).count();
            if water >= 1 && !ctx.obs.summon_used && [MYSTIC_BOX, CREATURE_SWAP, SHIENS_SPY].iter().any(|c| ctx.in_hand(*c)) {
                return t.pick_targeting(i, vec![ameba.at]);
            }
        }
        // The thieves: from the Graveyard, from the Deck, and the shot as the loot goes home.
        if let Some(i) = ready(t, CONSCRIPTION).filter(|_| ctx.main1() && ctx.free_monster_zones(ctx.me) > 1) {
            return t.pick(i);
        }
        if let (Some(i), Some(at)) = (t.activate_from(AUTONOMOUS_ACTION_UNIT, Location::Hand), self.raised(t)) {
            return t.pick_targeting(i, vec![at]);
        }
        if let (Some(i), Some(loot)) = (t.activate(VENGEFUL_SERVANT), borrowed(t)) {
            let bought = !ctx.obs.summon_used && [CAIUS, ZABORG].iter().any(|c| ctx.in_hand(*c));
            let tuned = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner() && tactics::synchro_worth(self, &ctx, c.level + loot.level).is_some());
            if ctx.view_data(loot).attack >= 1300 && !bought && !tuned {
                return t.pick_targeting(i, vec![loot.at]);
            }
        }
        if let (Some(i), Some(targets)) = (t.activate(GIFT_OF_THE_MARTYR), self.martyr(t)) {
            return t.pick_targeting(i, targets);
        }
        // Three attackers for them only with what bursts them.
        if let Some(i) = ready(t, NIGHTMARE_ARCHFIENDS).filter(|_| self.archfiends(t)) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(TOKEN_THANKSGIVING) {
            return t.pick(i);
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
        let theirs = ctx.monsters(ctx.opp);
        let threat = ctx.opp_best_attack();
        // A Golem who waits for tomorrow wants no other Summon only when he goes today: he has gone already.
        Some(match code {
            AMEBA => {
                if up { self.gift(t).then_some(5000.0) } else { (ctx.monsters(ctx.me).is_empty() && threat > 0).then_some(150.0) }
            }
            INVADER_OF_THE_THRONE => (!up).then_some(if theirs.is_empty() { 1700.0 } else { 2300.0 }),
            PENGUIN_SOLDIER => (!up).then_some(if threat >= 1900 { 2100.0 } else { 700.0 }),
            // A Beast that must attack, and falls when it lies in Defense.
            BERSERK_GORILLA => up.then_some(if threat > ctx.data(code).attack { 900.0 } else { 2100.0 }),
            GYAKU_GIRE_PANDA => {
                let grown = 800 + 500 * theirs.len() as i32 + if ctx.face_up_on_field(ctx.me, GAIA_POWER) { 500 } else { 0 };
                let beats = theirs.iter().any(|c| ctx.battle_stat(c) < grown);
                if up { (theirs.len() >= 2 && beats && grown >= threat).then_some(grown as f64 + 500.0) } else { (theirs.len() < 2).then_some(900.0) }
            }
            POWER_INVADER if up && theirs.len() >= 2 => Some(2600.0),
            ENRAGED_BATTLE_OX if up && threat < 1700 && theirs.iter().any(|c| !c.position.attack) => Some(1950.0),
            DARK_RESONATOR | KREBONS | PLAGUESPREADER_ZOMBIE if up && self.tunes(t, code) => Some(4800.0),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let code = t.ctx.canonical(choice.code()?);
        GOLEMS.contains(&code).then(|| self.goes(t, code))
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        // He falls when he lies down; the Invader waits for somebody worth his place.
        !(t.ctx.is(card, BERSERK_GORILLA) && card.position.attack || t.ctx.is(card, INVADER_OF_THE_THRONE) && !card.position.face_up)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        if GOLEMS.contains(&code) || code == BERSERK_GORILLA {
            return Some(Position::FACE_UP_ATTACK);
        }
        let attack = ctx.data(code).attack;
        let prey = ctx.my_turn() && ctx.main1() && ctx.obs.turn > 1 && ctx.attack_locks().is_empty() && ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) < attack && !ctx.battle_proof(c));
        (prey && attack >= 1900).then_some(Position::FACE_UP_ATTACK)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let down = at.location == Location::SpellTrapZone && t.view(choice).is_some_and(|c| !c.position.face_up);
        let quiet = ctx.obs.chain.is_empty();
        let theirs = ctx.monsters(ctx.opp);
        Some(match code {
            TUNERS_SCHEME if down => Response::new(98.0),
            TOKEN_FEASTEVIL => {
                let fierce = faced(&ctx).iter().any(|c| token(&ctx, c) && c.attack >= 2000);
                let run_over = ctx.face_up_on_field(ctx.me, GYAKU_GIRE_PANDA) || ctx.face_up_on_field(ctx.me, ENRAGED_BATTLE_OX);
                if fierce || tokens(&ctx, ctx.opp) >= 2 && !run_over { Response::new(97.0) } else { Response::no() }
            }
            NIGHTMARE_ARCHFIENDS => {
                // In their End Phase the Tokens burst before anybody attacks.
                let hour = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
                if hour && quiet && self.archfiends(t) && ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, TOKEN_FEASTEVIL)) { Response::new(70.0) } else { Response::no() }
            }
            PINEAPPLE_BLAST => {
                let ours = ctx.monsters(ctx.me).len();
                let mut threats: Vec<i32> = theirs.iter().map(|c| ctx.threat(c)).collect();
                threats.sort_unstable_by(|a, b| b.cmp(a));
                let lost: i32 = threats.iter().skip(ours).sum();
                if lost >= 1300 { Response::new(74.0) } else { Response::no() }
            }
            REMOVE_BRAINWASHING if down => {
                let turned = ctx.incoming_attack().is_some_and(|(attacker, _)| GOLEMS.iter().any(|g| ctx.is(attacker, *g)));
                let stolen = quiet && !ctx.my_turn() && ctx.phase() == Some(Phase::End) && abroad(&ctx).is_some();
                if (turned || stolen) && !ctx.face_up_on_field(ctx.me, code) { Response::new(76.0) } else { Response::no() }
            }
            // The loot goes to the Graveyard instead of home.
            ALTAR_FOR_TRIBUTE => match borrowed(t) {
                Some(loot) if quiet && (ctx.phase() == Some(Phase::End) || ctx.phase() == Some(Phase::Main2)) => Response::targeting(82.0, vec![loot.at]),
                _ => Response::no(),
            },
            CONSCRIPTION => Response::no(),
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        match t.decision.subject.map(|c| ctx.canonical(c))? {
            // Another monster for her at the end of the turn, or 1000 of our Life Points.
            VOLCANIC_QUEEN => Some(ctx.my_lp() <= 1000 || least(&ctx).is_some_and(|c| c.attack <= 1000)),
            // Two more to be run over.
            NIMBLE_MUSASABI => Some(true),
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        // The second of its uses: control for a Tribute.
        let taking = source == Some(ENEMY_CONTROLLER) && ctx.my_turn() && abroad(&ctx).is_some() && least(&ctx).is_some_and(|c| c.attack <= 500);
        (taking && t.decision.choices.len() == 2).then_some(1)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let ours = member.at.controller == ctx.me;
        let card = ctx.card(member.at);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let hint = t.decision.hint;
        if !ours && member.at.location == Location::MonsterZone {
            return match hint {
                Hint::Control | Hint::Release | Hint::Tribute => card.map(|c| 1000.0 + ctx.threat(c) as f64),
                _ => None,
            };
        }
        if !ours {
            return None;
        }
        if member.at.location == Location::MonsterZone {
            let card = card?;
            let lent = borrowed(t).is_some_and(|c| c.at == card.at);
            let price = value(self, &ctx, None, Some(card)) as f64;
            return match hint {
                // Given away: Ameba, a Token, the weakest.
                Hint::Control => Some(if ctx.is(card, AMEBA) && card.position.face_up { 5000.0 } else if token(&ctx, card) { 4000.0 } else { 3000.0 - card.attack as f64 - if ctx.is(card, INVADER_OF_THE_THRONE) { 1500.0 } else { 0.0 } }),
                Hint::Release | Hint::Tribute if source == Some(CATAPULT_TURTLE) && t.decision.minimum == 1 => Some(-(4000.0 - card.attack as f64).max(0.0)),
                Hint::Release | Hint::Tribute | Hint::ToGraveyard => Some(if lent { 0.0 } else if token(&ctx, card) { -20.0 } else { -price }),
                _ => None,
            };
        }
        let code = ctx.canonical(member.code?);
        if member.at.location == Location::SpellTrapZone && hint == Hint::ToGraveyard && matches!(source, Some(VOLCANIC_QUEEN | MAGIC_PLANTER)) {
            let up = card.is_some_and(|c| c.position.face_up);
            return Some(if code == REMOVE_BRAINWASHING && up { -30.0 } else { -(value(self, &ctx, None, card) as f64) });
        }
        if member.at.location != Location::Deck {
            return None;
        }
        let crowd = ctx.monsters(ctx.opp).len();
        let behind = ctx.opp_best_attack() > ctx.my_best_attack();
        let steals = [BRAIN_CONTROL, MIND_CONTROL].iter().any(|c| ctx.in_hand(*c));
        Some(match (source?, code) {
            (NIMBLE_MUSASABI, _) => 100.0,
            (GIANT_RAT, GYAKU_GIRE_PANDA) => if crowd >= 2 { 4000.0 } else { 1400.0 },
            (GIANT_RAT, EXILED_FORCE) => if ctx.opp_best_attack() >= 2300 { 4500.0 } else { 1500.0 },
            (GIANT_RAT, GIANT_RAT) => 2500.0,
            (GIANT_RAT, NIMBLE_MUSASABI) => 1600.0,
            (MOTHER_GRIZZLY, AMEBA) => if [CREATURE_SWAP, MYSTIC_BOX, SHIENS_SPY].iter().any(|c| ctx.in_hand(*c)) { 4000.0 } else { 300.0 },
            (MOTHER_GRIZZLY, MOTHER_GRIZZLY) => 2500.0,
            (MOTHER_GRIZZLY, CATAPULT_TURTLE) => if ctx.in_hand(MOBIUS) { 2600.0 } else { 1800.0 },
            (MOTHER_GRIZZLY, PENGUIN_SOLDIER) => 700.0,
            (MYSTIC_TOMATO, CANNON_SOLDIER) if ctx.opp_lp() <= 500 * (1 + ctx.monsters(ctx.me).len() as i32) => 6000.0,
            (MYSTIC_TOMATO, DARK_RESONATOR | KREBONS) => if steals { 3500.0 } else { 1300.0 },
            (MYSTIC_TOMATO, NEWDORIA) => if behind { 3200.0 } else { 1500.0 },
            (MYSTIC_TOMATO, SPIRIT_REAPER) => if behind { 2700.0 } else { 1200.0 },
            (MYSTIC_TOMATO, MYSTIC_TOMATO) => 2500.0,
            _ => return None,
        })
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        Some(match ctx.canonical(code) {
            REMOVE_BRAINWASHING => !ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, REMOVE_BRAINWASHING)),
            // They do nothing on the other player's turn.
            VENGEFUL_SERVANT | GIFT_OF_THE_MARTYR | SHIENS_SPY | OWNERS_SEAL | TOKEN_THANKSGIVING | MAGIC_PLANTER | AUTONOMOUS_ACTION_UNIT => false,
            TORRENTIAL_TRIBUTE if tokens(&ctx, ctx.me) > 1 => false,
            _ => return None,
        })
    }
}

impl Pilot {
    /// The best of their Graveyard, for 1500 Life Points: it attacks this turn and stays.
    fn raised(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        let best = ctx.graveyard(ctx.opp).into_iter().filter(|c| ctx.view_data(c).is_monster()).max_by_key(|c| ctx.view_data(c).attack)?;
        let attack = ctx.view_data(best).attack;
        let wins = ctx.monsters(ctx.opp).iter().all(|c| ctx.battle_stat(c) < attack);
        let ends = before_battle(t) && ctx.monsters(ctx.opp).is_empty() && attack + lethal::attackers(&ctx).iter().map(|c| c.attack).sum::<i32>() >= ctx.opp_lp();
        (ends && ctx.my_lp() > 1500 || ctx.my_lp() >= 3500 && before_battle(t) && attack >= 1900 && wins).then_some(best.at)
    }

    /// One of ours goes for the ATK of another: only when it ends the duel.
    fn martyr(&self, t: &Turn) -> Option<Vec<CardRef>> {
        let ctx = t.ctx;
        if !before_battle(t) {
            return None;
        }
        let ours = lethal::attackers(&ctx);
        if lethal::blows(&ctx, &ours, &[]).is_some() {
            return None;
        }
        let open = ctx.monsters(ctx.opp).is_empty();
        let ends = |all: &[CardView]| if open { all.iter().map(|c| c.attack).sum::<i32>() >= ctx.opp_lp() } else { lethal::blows(&ctx, all, &[]).is_some() };
        for sent in ctx.monsters(ctx.me) {
            for taker in ours.iter().filter(|c| c.at != sent.at) {
                let grown: Vec<CardView> = ours
                    .iter()
                    .filter(|c| c.at != sent.at)
                    .map(|c| if c.at == taker.at { CardView { attack: c.attack + ctx.view_data(sent).attack, ..c.clone() } } else { c.clone() })
                    .collect();
                if ends(&grown) {
                    return Some(vec![sent.at, taker.at]);
                }
            }
        }
        None
    }
}
