//! Do not touch: decks that want to be attacked.
//!
//! Everything turns on the lightning rod, the monster of ours that an attack should hit: Yubel in Attack Position (the
//! attacker's controller takes his ATK), Cat's Ear Tribe under Gaia Power (every attacker has 200 ATK against her 700),
//! Amazoness Swords Woman, or simply the strongest of ours. The Traps that make him attack are held until the rod stands
//! and their attacks can go nowhere else: Staunch Defender names it, Patrician of Darkness and Ring of Magnetism leave no
//! choice, Battle Mania alone does. Yubel wants another body in each of our End Phases, a Token first; with several
//! monsters of his on the field, or nothing left to pay with, we destroy her ourselves in Main Phase 2 and Terror
//! Incarnate sweeps the field. The list that burns stands behind Spirit Barrier and Astral Barrier: with both every attack
//! becomes a direct one that does nothing.
use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::lethal;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use crate::common::battle::before_battle;
use crate::common::burners;

const ALL_OUT_ATTACKS: u32 = 30834988;
const AMAZONESS_SWORDS_WOMAN: u32 = 94004268;
const ARMAGEDDON_KNIGHT: u32 = 28985331;
const ASTRAL_BARRIER: u32 = 37053871;
const BATTLE_MANIA: u32 = 31245780;
const BERSERK_GORILLA: u32 = 39168895;
const CAIUS: u32 = 9748752;
const CALL_OF_THE_EARTHBOUND: u32 = 65743242;
const CALL_OF_THE_HAUNTED: u32 = 97077563;
const CATS_EAR_TRIBE: u32 = 95841282;
const CYBER_SHADOW_GARDNA: u32 = 90440725;
const DARK_GREPHER: u32 = 14536035;
const DARK_HOLE: u32 = 53129443;
const DESTRUCT_POTION: u32 = 18739764;
const DIMENSION_WALL: u32 = 67095270;
const EXILED_FORCE: u32 = 74131780;
const FIRES_OF_DOOMSDAY: u32 = 46173679;
const FOOLISH_BURIAL: u32 = 81439173;
const GAIA_POWER: u32 = 56594520;
const GIANT_RAT: u32 = 97017120;
const LAVA_GOLEM: u32 = 102380;
const LIMIT_REVERSE: u32 = 27551;
const METABO_GLOBSTER: u32 = 49808196;
const MONSTER_REBORN: u32 = 83764718;
const MORPHING_JAR: u32 = 33508719;
const MYSTIC_TOMATO: u32 = 83011277;
const NEWDORIA: u32 = 4335645;
const PATRICIAN_OF_DARKNESS: u32 = 19153634;
const PHYSICAL_DOUBLE: u32 = 63442604;
const RAIGEKI_BREAK: u32 = 4178474;
const RAINBOW_LIFE: u32 = 34002992;
const RAREGOLD_ARMOR: u32 = 7625614;
const RING_OF_MAGNETISM: u32 = 20436034;
const SHIFT: u32 = 59560625;
const SNIPE_HUNTER: u32 = 84290642;
const SPIRIT_BARRIER: u32 = 53239672;
const SPIRIT_REAPER: u32 = 23205979;
const STAUNCH_DEFENDER: u32 = 92854392;
const TERRAFORMING: u32 = 73628505;
const TRIBUTE_TO_THE_DOOMED: u32 = 79759861;
const VENGEFUL_SHINOBI: u32 = 26046205;
const WAVE_MOTION_CANNON: u32 = 38992735;
const YUBEL: u32 = 78371393;
const YUBEL_TERROR: u32 = 4779091;
const YUBEL_NIGHTMARE: u32 = 31764700;

const HER: &[u32] = &[YUBEL, YUBEL_TERROR, YUBEL_NIGHTMARE];

#[derive(Clone, Default)]
pub struct Pilot;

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

fn face_up<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, code))
}

fn stands(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

fn holds(ctx: &Ctx, code: u32) -> bool {
    ctx.in_hand(code) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, code))
}

fn is_her(ctx: &Ctx, card: &CardView) -> bool {
    HER.iter().any(|c| ctx.is(card, *c))
}

fn token(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).is(types::TOKEN)
}

/// The first form, ready to be attacked.
fn yubel<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    face_up(ctx, YUBEL).filter(|c| c.position.attack && !c.negated)
}

/// Their monsters that can be driven into an attack, the strongest first.
fn driven<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    let mut all: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).collect();
    all.sort_by_key(|c| -c.attack);
    all
}

/// Our other bodies, for the price of each End Phase.
fn bodies<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| !is_her(ctx, c)).collect()
}

/// What it brings us that this one of theirs attacks that one of ours.
fn gain(ctx: &Ctx, attacker: &CardView, rod: &CardView) -> i32 {
    let attack = attacker.attack;
    if is_her(ctx, rod) {
        return if rod.position.attack && !rod.negated { attack } else { 0 };
    }
    let printed = ctx.view_data(attacker).attack;
    let drained = ctx.effects_drained() || rod.negated;
    if ctx.is(rod, CATS_EAR_TRIBE) && rod.position.face_up && !drained && !ctx.my_turn() {
        // Only the printed ATK falls to 200: what was added to it stays.
        let left = 200 + (attack - printed);
        let stat = ctx.battle_stat(rod);
        return if left < stat { ctx.threat(attacker) + stat - left } else if left == stat { ctx.threat(attacker) - 300 } else { -300 };
    }
    let stat = ctx.battle_stat(rod);
    if ctx.is(rod, AMAZONESS_SWORDS_WOMAN) && rod.position.attack && !drained && attack > stat {
        return attack - stat - 700;
    }
    if attack < stat {
        if rod.position.attack { ctx.threat(attacker) + stat - attack } else { stat - attack }
    } else if attack == stat && rod.position.attack {
        ctx.threat(attacker) - stat
    } else {
        -stat.max(500)
    }
}

/// The monster of ours that all of theirs should run into, and what that brings; the first loss of it ends the rest.
fn rod<'a>(ctx: &Ctx<'a>, attackers: &[&CardView]) -> Option<(&'a CardView, i32)> {
    let total = |rod: &CardView| {
        let mut all: Vec<i32> = attackers.iter().map(|c| gain(ctx, c, rod)).collect();
        all.sort_unstable_by(|a, b| b.cmp(a));
        let lost = all.iter().any(|g| *g < 0);
        all.iter().filter(|g| **g > 0).sum::<i32>() - if lost { value_of(ctx, rod) } else { 0 }
    };
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).map(|c| (c, total(c))).max_by_key(|(_, g)| *g)
}

fn value_of(ctx: &Ctx, card: &CardView) -> i32 {
    ctx.view_data(card).attack.max(600)
}

/// Their attacks can go nowhere but into it.
fn forced(t: &Turn, rod: &CardView) -> bool {
    let ctx = t.ctx;
    ctx.monsters(ctx.me).len() == 1
        || stands(&ctx, PATRICIAN_OF_DARKNESS) && !ctx.effects_drained()
        || is_her(&ctx, rod) && stands(&ctx, RING_OF_MAGNETISM)
        || stands(&ctx, RAREGOLD_ARMOR) && (ctx.is(rod, CATS_EAR_TRIBE) || ctx.is(rod, AMAZONESS_SWORDS_WOMAN) || rod.attack == ctx.my_best_attack())
}

/// With both nothing in battle hurts us or ours.
fn barriers(ctx: &Ctx) -> bool {
    stands(ctx, SPIRIT_BARRIER) && stands(ctx, ASTRAL_BARRIER)
}

impl Pilot {
    /// Yubel can be paid for: a body is there, or one will be by the End Phase.
    fn kept(&self, ctx: &Ctx) -> bool {
        let coming = ctx.hand().iter().any(|c| ctx.is(c, FIRES_OF_DOOMSDAY) || ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0 && !HER.iter().any(|h| ctx.is(c, *h)));
        !bodies(ctx).is_empty() || coming || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, FIRES_OF_DOOMSDAY))
    }

    /// This deck plays her: one of her cards has been seen among ours.
    fn hers(&self, ctx: &Ctx) -> bool {
        [YUBEL, YUBEL_TERROR, CAIUS, SNIPE_HUNTER, MYSTIC_TOMATO, ARMAGEDDON_KNIGHT, DARK_GREPHER].iter().any(|c| holds(ctx, *c) || stands(ctx, *c) || ctx.graveyard(ctx.me).iter().any(|g| ctx.is(g, *c)))
    }

    /// What brings her back from the Graveyard.
    fn revives(&self, ctx: &Ctx) -> bool {
        [LIMIT_REVERSE, CALL_OF_THE_HAUNTED].iter().any(|c| holds(ctx, *c)) || ctx.in_hand(MONSTER_REBORN)
    }

    /// Her second form is still to be had.
    fn terror(&self, ctx: &Ctx) -> bool {
        !ctx.banished(ctx.me).iter().any(|c| ctx.is(c, YUBEL_TERROR)) && !stands(ctx, YUBEL_TERROR)
    }

    /// We destroy her ourselves: he has more than we, or there is nobody left to pay with.
    fn ripens(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let theirs = ctx.monsters(ctx.opp);
        let strong = theirs.iter().map(|c| ctx.threat(c)).sum::<i32>();
        let after = !before_battle(t);
        after && self.terror(&ctx) && (theirs.len() >= 2 || strong >= 2300 || bodies(&ctx).is_empty() && !self.kept(&ctx))
    }

    /// Their two best for a giant whose attacks do nothing to us.
    fn golem(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let mut threats: Vec<i32> = ctx.monsters(ctx.opp).iter().map(|c| ctx.threat(c)).collect();
        threats.sort_unstable_by(|a, b| b.cmp(a));
        let eaten: i32 = threats.iter().take(2).sum();
        let shielded = stands(&ctx, SPIRIT_BARRIER) && !ctx.monsters(ctx.me).is_empty();
        shielded && eaten >= 2000 || eaten >= 2800 && (barriers(&ctx) || [burners::GRAVITY_BIND, DIMENSION_WALL, burners::NIGHTMARE_WHEEL, 62279055].iter().any(|c| holds(&ctx, *c))) || eaten >= 4000
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let (Some(code), Some(at)) = (choice.code(), choice.at()) else { return false };
        let code = ctx.canonical(code);
        if choice.kind == ChoiceKind::SpecialSummon && at.location == Location::Hand && code == LAVA_GOLEM {
            return !self.golem(t);
        }
        if choice.kind != ChoiceKind::Activate || !matches!(at.location, Location::Hand | Location::SpellTrapZone) {
            return false;
        }
        match code {
            RING_OF_MAGNETISM => yubel(&ctx).is_none(),
            RAREGOLD_ARMOR => self.armoured(&ctx).is_none(),
            GAIA_POWER => {
                let earth = |c: &CardView| ctx.view_data(c).is_monster() && ctx.view_data(c).attribute & attributes::EARTH != 0;
                let ours = ctx.monsters(ctx.me).into_iter().filter(|c| earth(c)).count() + (!ctx.obs.summon_used && ctx.hand().into_iter().any(|c| earth(c))) as usize;
                stands(&ctx, code) || ours <= ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && earth(c)).count()
            }
            TERRAFORMING => ctx.in_hand(GAIA_POWER) || stands(&ctx, GAIA_POWER),
            SPIRIT_BARRIER | ASTRAL_BARRIER => stands(&ctx, code),
            // In his End Phase, for both Tokens on our turn; before that only as her price.
            FIRES_OF_DOOMSDAY => ctx.my_turn() && !(yubel(&ctx).is_some() && bodies(&ctx).is_empty()),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            YUBEL => if stands(ctx, YUBEL) { 3200 } else if self.revives(ctx) || [RAIGEKI_BREAK, SNIPE_HUNTER, DARK_GREPHER, TRIBUTE_TO_THE_DOOMED].iter().any(|c| holds(ctx, *c) || stands(ctx, *c)) { 1900 } else { 900 },
            YUBEL_TERROR => if stands(ctx, YUBEL_TERROR) { 3500 } else { 800 },
            YUBEL_NIGHTMARE => if stands(ctx, YUBEL_NIGHTMARE) { 3500 } else { 300 },
            METABO_GLOBSTER => 1500,
            PATRICIAN_OF_DARKNESS => 2100,
            BATTLE_MANIA | STAUNCH_DEFENDER | ALL_OUT_ATTACKS | RING_OF_MAGNETISM => if yubel(ctx).is_some() { 2300 } else { 1000 },
            CATS_EAR_TRIBE => if stands(ctx, GAIA_POWER) { 1900 } else { 1100 },
            GAIA_POWER => if stands(ctx, GAIA_POWER) { 200 } else { 1600 },
            SPIRIT_BARRIER | ASTRAL_BARRIER => if stands(ctx, code) { 300 } else { 1900 },
            VENGEFUL_SHINOBI => 900,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [TERRAFORMING, GAIA_POWER, WAVE_MOTION_CANNON] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        for code in [SPIRIT_BARRIER, ASTRAL_BARRIER] {
            let second = code == SPIRIT_BARRIER || stands(&ctx, SPIRIT_BARRIER);
            if let Some(i) = t.activate_from(code, Location::SpellTrapZone).filter(|_| !stands(&ctx, code) && second && !ctx.monsters(ctx.me).is_empty()) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(LAVA_GOLEM), Some(Location::Hand)).filter(|_| self.golem(t)) {
            return t.pick(i);
        }
        if let Some(i) = burners::play(t, burners::locked(&ctx) || barriers(&ctx)) {
            return Some(i);
        }
        if let Some(i) = burners::turn_up(t, MORPHING_JAR).filter(|_| ctx.hand().len() <= 1 && ctx.hand_size(ctx.opp) >= 1) {
            return t.pick(i);
        }
        if let Some(her) = yubel(&ctx) {
            if let Some(i) = t.activate(RING_OF_MAGNETISM).filter(|_| self.kept(&ctx) && !stands(&ctx, PATRICIAN_OF_DARKNESS)) {
                return t.pick_targeting(i, vec![her.at]);
            }
            if self.ripens(t) {
                for code in [DESTRUCT_POTION, RAIGEKI_BREAK, TRIBUTE_TO_THE_DOOMED, SNIPE_HUNTER] {
                    if let Some(i) = t.activate(code) {
                        return t.pick_targeting(i, vec![her.at]);
                    }
                }
                if let Some(i) = t.activate(DARK_HOLE) {
                    return t.pick(i);
                }
            }
        }
        if let (Some(i), Some(bearer)) = (t.activate(RAREGOLD_ARMOR), self.armoured(&ctx)) {
            return t.pick_targeting(i, vec![bearer]);
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Two bodies to pay for her tonight.
        let bare = yubel(&ctx).is_some() && bodies(&ctx).is_empty() && !t.has(ChoiceKind::NormalSummon) && !t.has(ChoiceKind::SetMonster);
        if let Some(i) = t.activate(FIRES_OF_DOOMSDAY).filter(|_| bare && !before_battle(t)) {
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
        let calm = burners::locked(&ctx) || barriers(&ctx);
        let theirs = driven(&ctx);
        let threat = ctx.opp_best_attack();
        if burners::is_burner(code) {
            return burners::score(t, code, up, calm);
        }
        let tokens = ctx.monsters(ctx.me).into_iter().filter(|c| token(&ctx, c)).count();
        Some(match code {
            YUBEL => (up && tokens >= 3).then_some(2500.0),
            // While he stands we choose the target of every attack of theirs.
            PATRICIAN_OF_DARKNESS if up && yubel(&ctx).is_some() => Some(3600.0),
            METABO_GLOBSTER => {
                let master = ctx.in_hand(CAIUS) || ctx.in_hand(PATRICIAN_OF_DARKNESS);
                if up { None } else { Some(if master { 2300.0 } else { 900.0 }) }
            }
            BERSERK_GORILLA => up.then_some(if threat > 2000 + if stands(&ctx, GAIA_POWER) { 500 } else { 0 } { 900.0 } else { 2100.0 }),
            CATS_EAR_TRIBE => {
                let strong = theirs.iter().filter(|c| c.attack >= 1500 && ctx.view_data(c).attribute & attributes::EARTH == 0).count();
                if !up { None } else if stands(&ctx, GAIA_POWER) && strong > 0 { Some(2400.0) } else if threat >= 2000 { Some(1400.0) } else { None }
            }
            VENGEFUL_SHINOBI => if barriers(&ctx) { up.then_some(2600.0) } else { (!up).then_some(500.0) },
            MORPHING_JAR => (!up).then_some(if ctx.hand().len() <= 3 { 2500.0 } else { 900.0 }),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        match t.ctx.canonical(choice.code()?) {
            LAVA_GOLEM => Some(self.golem(t)),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let rod = is_her(&t.ctx, card) || [CATS_EAR_TRIBE, BERSERK_GORILLA].iter().any(|c| t.ctx.is(card, *c)) || t.ctx.is(card, VENGEFUL_SHINOBI) && barriers(&t.ctx);
        !(rod && card.position.attack)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        if HER.contains(&code) || matches!(code, BERSERK_GORILLA | CATS_EAR_TRIBE | CYBER_SHADOW_GARDNA | LAVA_GOLEM) {
            return Some(Position::FACE_UP_ATTACK);
        }
        let attack = ctx.data(code).attack;
        let prey = ctx.my_turn() && ctx.main1() && ctx.obs.turn > 1 && ctx.attack_locks().is_empty() && ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) < attack && !ctx.battle_proof(c));
        (prey && attack >= 1900).then_some(Position::FACE_UP_ATTACK)
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // Whatever she fights is destroyed, and burns for its ATK.
        let last = ctx.is(attacker, YUBEL_NIGHTMARE) && !attacker.negated && !ctx.effects_drained();
        (last && target.position.face_up).then_some(Outcome::Win { trick: false })
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let her = face_up(&ctx, YUBEL_NIGHTMARE).filter(|c| c.position.attack && !c.negated)?.at;
        let prey = driven(&ctx).first()?.at;
        let i = t.find_where(|c| c.kind == ChoiceKind::Attack && c.at() == Some(her))?;
        t.pick_targeting(i, vec![prey])
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let down = at.location == Location::SpellTrapZone && t.view(choice).is_some_and(|c| !c.position.face_up);
        let quiet = ctx.obs.chain.is_empty();
        let theirs = driven(&ctx);
        let incoming = ctx.incoming_attack();
        Some(match code {
            // She comes back before he attacks, and Battle Mania may follow in the same phase.
            LIMIT_REVERSE | CALL_OF_THE_HAUNTED if down => {
                let Some(her) = ctx.graveyard(ctx.me).into_iter().find(|c| ctx.is(c, YUBEL)) else {
                    let gone = ctx.banished(ctx.me).iter().filter(|c| ctx.is(c, YUBEL)).count() >= 2 || stands(&ctx, YUBEL) || stands(&ctx, YUBEL_TERROR);
                    return (code == LIMIT_REVERSE && !gone && self.hers(&ctx)).then(Response::no);
                };
                let hour = !ctx.my_turn() && quiet && matches!(ctx.phase(), Some(Phase::Standby | Phase::Draw)) || incoming.is_some_and(|(_, target)| target.is_none());
                if stands(&ctx, YUBEL) || !self.kept(&ctx) { return None }
                if hour { Response::targeting(88.0, vec![her.at]) } else { Response::no() }
            }
            BATTLE_MANIA => {
                let Some((rod, brought)) = rod(&ctx, &theirs) else { return Some(Response::no()) };
                let lowest = ctx.monsters(ctx.me).into_iter().map(|c| if c.position.attack { ctx.battle_stat(c) } else { 0 }).min().unwrap_or(0);
                let all_fall = theirs.first().is_some_and(|c| c.attack < lowest);
                if forced(t, rod) && brought >= 1200 || all_fall { Response::new(96.0) } else { Response::no() }
            }
            STAUNCH_DEFENDER => {
                // Those that have attacked already do not come again.
                let left: Vec<&CardView> = theirs.iter().filter(|c| c.battles == 0).copied().collect();
                match rod(&ctx, &left) {
                    Some((rod, brought)) if brought >= 1500 || brought > 0 && incoming.is_some_and(|(a, target)| target.is_none() && a.attack >= 1500) => Response::targeting(92.0, vec![rod.at]),
                    _ => Response::no(),
                }
            }
            CALL_OF_THE_EARTHBOUND | SHIFT => {
                let Some((attacker, target)) = incoming else { return if code == SHIFT { None } else { Some(Response::no()) } };
                let best = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && target.map_or(true, |x| x.at != c.at)).map(|c| (gain(&ctx, attacker, c), c.at)).max_by_key(|(g, _)| *g);
                let now = target.map_or(-attacker.attack, |c| gain(&ctx, attacker, c));
                match best {
                    Some((g, at)) if g >= 700 && g > now => Response::targeting(86.0, vec![at]),
                    _ => Response::no(),
                }
            }
            ALL_OUT_ATTACKS if down => {
                if yubel(&ctx).is_some() && !ctx.my_turn() && quiet { Response::new(60.0) } else { Response::no() }
            }
            // The attacker falls with it, whoever he is.
            CYBER_SHADOW_GARDNA if down => {
                let worth = theirs.iter().any(|c| c.attack >= 1500 && !ctx.battle_proof(c));
                if worth && !ctx.my_turn() && ctx.main1() && quiet { Response::new(58.0) } else { Response::no() }
            }
            PHYSICAL_DOUBLE => match incoming {
                Some((attacker, target)) if attacker.attack >= 1500 && target.map_or(true, |c| gain(&ctx, attacker, c) < 0) => Response::targeting(56.0, vec![attacker.at]),
                _ => Response::no(),
            },
            DESTRUCT_POTION => {
                // What falls anyway gives its ATK first; and she, for her second form, is ours to choose the hour of.
                match incoming {
                    Some((attacker, Some(target))) if !is_her(&ctx, target) && target.attack >= 1400 && gain(&ctx, attacker, target) < 0 => Response::targeting(48.0, vec![target.at]),
                    _ => Response::no(),
                }
            }
            SPIRIT_BARRIER if down => {
                let hurt = incoming.is_some() && !ctx.monsters(ctx.me).is_empty();
                if stands(&ctx, code) { Response::no() } else if hurt || !ctx.my_turn() && quiet && !ctx.monsters(ctx.me).is_empty() { Response::new(78.0) } else { Response::no() }
            }
            ASTRAL_BARRIER if down => {
                let ready = stands(&ctx, SPIRIT_BARRIER) && !ctx.monsters(ctx.me).is_empty();
                if ready && !stands(&ctx, code) && quiet && !ctx.my_turn() { Response::new(77.0) } else { Response::no() }
            }
            // Every attack a direct one: with the other Barrier it does nothing, with the Wall it is theirs.
            ASTRAL_BARRIER => {
                let wall = ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, DIMENSION_WALL)) && incoming.is_some_and(|(a, _)| a.attack >= 1300);
                if stands(&ctx, SPIRIT_BARRIER) || wall { Response::new(94.0) } else { Response::no() }
            }
            RAINBOW_LIFE => {
                let blow = incoming.map_or(0, |(a, target)| target.map_or(a.attack, |c| if c.position.attack { a.attack - c.attack } else { 0 }));
                let shielded = stands(&ctx, SPIRIT_BARRIER) && !ctx.monsters(ctx.me).is_empty();
                if !shielded && (blow >= 2300 || blow >= ctx.my_lp()) { Response::new(66.0) } else { Response::no() }
            }
            // A Spell or Trap that has done what it does is not worth two cards.
            RAIGEKI_BREAK if ctx.obs.chain.last().is_some_and(|l| { let d = ctx.data(l.code); !d.is_monster() && !d.is(types::CONTINUOUS | types::EQUIP | types::FIELD) }) => Response::no(),
            RAIGEKI_BREAK if yubel(&ctx).is_some() && ctx.my_turn() && ctx.phase() == Some(Phase::Main2) && self.ripens(t) => Response::targeting(70.0, vec![yubel(&ctx)?.at]),
            _ => return None,
        })
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        // The price of the End Phase: another body, unless she is worth less than the only one there.
        let hers = t.decision.subject.map(|c| ctx.canonical(c)) == Some(YUBEL) || ctx.my_turn() && ctx.phase() == Some(Phase::End) && stands(&ctx, YUBEL);
        let dear = bodies(&ctx).into_iter().map(|c| value(self, &ctx, None, Some(c))).min().unwrap_or(0);
        (hers && t.decision.choices.len() == 2).then_some(if dear >= 2300 { 1 } else { 0 })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        match t.decision.subject.map(|c| t.ctx.canonical(c))? {
            YUBEL | YUBEL_TERROR => Some(true),
            _ => None,
        }
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let ours = member.at.controller == ctx.me;
        let card = ctx.card(member.at);
        let hint = t.decision.hint;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        if !ours {
            // The Golem eats the two best.
            let eaten = member.at.location == Location::MonsterZone && matches!(hint, Hint::Release | Hint::Tribute);
            return card.filter(|_| eaten).map(|c| 1000.0 + ctx.threat(c) as f64);
        }
        if member.at.location == Location::MonsterZone {
            let card = card?;
            return match hint {
                // Patrician of Darkness, Call of the Earthbound: whom they hit.
                Hint::AttackTarget => {
                    let attacker = ctx.incoming_attack().map(|(a, _)| a)?;
                    Some(5000.0 + gain(&ctx, attacker, card) as f64)
                }
                Hint::Release | Hint::Tribute => {
                    let tonight = ctx.phase() == Some(Phase::End);
                    Some(if is_her(&ctx, card) {
                        -9000.0
                    } else if ctx.is(card, METABO_GLOBSTER) {
                        if tonight || ctx.monsters(ctx.me).len() > 3 { -900.0 } else { -10.0 }
                    } else if token(&ctx, card) {
                        -20.0
                    } else {
                        -(value(self, &ctx, None, Some(card)) as f64)
                    })
                }
                _ => None,
            };
        }
        let code = ctx.canonical(member.code?);
        if member.at.location == Location::Hand && hint == Hint::Discard {
            return Some(match code {
                YUBEL if self.revives(&ctx) => -5.0,
                YUBEL_TERROR => -10.0,
                YUBEL => -40.0,
                YUBEL_NIGHTMARE => -20.0,
                _ => return None,
            });
        }
        if member.at.location != Location::Deck {
            return None;
        }
        let behind = ctx.opp_best_attack() > ctx.my_best_attack();
        let lies = ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, YUBEL)) || stands(&ctx, YUBEL) || stands(&ctx, YUBEL_TERROR);
        Some(match (source?, code) {
            (MYSTIC_TOMATO, YUBEL) if !stands(&ctx, YUBEL) && !stands(&ctx, YUBEL_TERROR) && self.kept(&ctx) => 6000.0,
            (MYSTIC_TOMATO, YUBEL) => 100.0,
            (MYSTIC_TOMATO, SNIPE_HUNTER) => if stands(&ctx, YUBEL) || ctx.hand().len() >= 3 { 3500.0 } else { 2000.0 },
            (MYSTIC_TOMATO, MYSTIC_TOMATO) => 2500.0,
            (MYSTIC_TOMATO, NEWDORIA) if behind => 3000.0,
            (MYSTIC_TOMATO, SPIRIT_REAPER) if behind => 2700.0,
            (ARMAGEDDON_KNIGHT | DARK_GREPHER | FOOLISH_BURIAL, YUBEL) => if lies { 100.0 } else if self.revives(&ctx) { 6000.0 } else { 3000.0 },
            (GIANT_RAT, CATS_EAR_TRIBE) if stands(&ctx, GAIA_POWER) && !stands(&ctx, CATS_EAR_TRIBE) => 4200.0,
            (GIANT_RAT, EXILED_FORCE) if ctx.opp_best_attack() >= 2400 => 4000.0,
            (GIANT_RAT, AMAZONESS_SWORDS_WOMAN) if behind => 3500.0,
            (GIANT_RAT, GIANT_RAT) => 2500.0,
            _ => return None,
        })
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        let lies = |code: u32| ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, code));
        Some(match ctx.canonical(code) {
            RING_OF_MAGNETISM | RAREGOLD_ARMOR => false,
            code @ (SPIRIT_BARRIER | ASTRAL_BARRIER | ALL_OUT_ATTACKS) => !lies(code),
            // They wait for her: two at a time are enough, and the rest of the row is for what helps before she comes.
            code @ (BATTLE_MANIA | STAUNCH_DEFENDER) => !lies(code),
            _ => return None,
        })
    }
}

impl Pilot {
    /// Who wears the Armor: the Cat under Gaia Power, else who beats what stands there, else the Woman who hands it back.
    fn armoured(&self, ctx: &Ctx) -> Option<ygo_policies::model::CardRef> {
        if stands(ctx, RAREGOLD_ARMOR) {
            return None;
        }
        if let Some(cat) = face_up(ctx, CATS_EAR_TRIBE).filter(|_| stands(ctx, GAIA_POWER)) {
            return Some(cat.at);
        }
        let best = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.position.attack).max_by_key(|c| c.attack)?;
        let threat = ctx.opp_best_attack();
        if threat > 0 && best.attack > threat {
            return Some(best.at);
        }
        face_up(ctx, AMAZONESS_SWORDS_WOMAN).filter(|c| c.position.attack && threat >= c.attack + 700).map(|c| c.at)
    }
}
