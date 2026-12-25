//! Edicts: laws for both sides in decks they do not hurt.
//!
//! The law buys time and a body of 1900 is the clock, so the attacker comes first and the law beside him: one copy of
//! each at a time (Deck Lockdown falls by itself after two turns, the second follows it), and none that shuts a card of
//! ours that is on its way. Laws on legs (the Statues, Fossil Dyna Pachycephalo, Vanity's Fiend) stand up only beside
//! somebody who wins their battles, else they lie face-down. Non Aggression Area is for the turn after our attackers have
//! taken the field: it costs a card and gives a whole turn. Discord waits for a Tuner of theirs. The list that taxes does
//! not attack: Stealth Bird is turned up and down every turn, Bowganian and Solar Flare Dragon stand while a lock holds,
//! and Chain Energy comes down last, when the hand has been played.
//!
//! Normal Monsters of one and the same ATK stand under Pixie Ring: the lowest of two cannot be attacked, and among equals
//! that is both, so the second comes down in Attack Position whatever stands opposite.
//!
//! [`burners`] is the part of that list which other decks of burn and walls use as well.
use std::cell::Cell;

use ygo_policies::agent::{value, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{lethal, staples, tactics};
use crate::common::battle::before_battle;
use crate::common::burners;

const BANISHER_OF_THE_RADIANCE: u32 = 94853057;
const BANNER_OF_COURAGE: u32 = 10012614;
const BARRIER_STATUE_OF_THE_DROUGHT: u32 = 19740112;
const BARRIER_STATUE_OF_THE_HEAVENS: u32 = 46145256;
const BEAST_KING_BARBAROS: u32 = 78651105;
const BLINDLY_LOYAL_GOBLIN: u32 = 35215622;
const BURDEN_OF_THE_MIGHTY: u32 = 44947065;
const CHAIN_ENERGY: u32 = 79323590;
const CHIRON_THE_MAGE: u32 = 16956455;
const CORRIDOR_OF_AGONY: u32 = 26257572;
const CYBER_DRAGON: u32 = 70095154;
const DD_ASSAILANT: u32 = 70074904;
const DD_WARRIOR_LADY: u32 = 7572887;
const DARKFALL: u32 = 30127518;
const DECK_LOCKDOWN: u32 = 1149109;
const DIMENSION_FORTRESS_WEAPON: u32 = 1596508;
const DISCORD: u32 = 46480475;
const DOOMCALIBER_KNIGHT: u32 = 78700060;
const EXILED_FORCE: u32 = 74131780;
const FORBIDDEN_CHALICE: u32 = 25789292;
const FOSSIL_DYNA_PACHYCEPHALO: u32 = 42009836;
const GAIA_POWER: u32 = 56594520;
const GB_HUNTER: u32 = 4130270;
const GEMINI_ELF: u32 = 69140098;
const GIANT_RAT: u32 = 97017120;
const GIANT_TRAP_HOLE: u32 = 80723580;
const GIGANTES: u32 = 47606319;
const GOBLIN_OF_GREED: u32 = 425934;
const GUARD_DOG: u32 = 57346400;
const HEAT_WAVE: u32 = 45141013;
const HONEST: u32 = 37742478;
const IMPERIAL_IRON_WALL: u32 = 30459350;
const INFINITE_DISMISSAL: u32 = 54109233;
const JOWGEN_THE_SPIRITUALIST: u32 = 41855169;
const JUSTI_BREAK: u32 = 62271284;
const KING_TIGER_WANGHU: u32 = 83986578;
const KOTODAMA: u32 = 19406822;
const LIFE_ABSORBING_MACHINE: u32 = 14318794;
const LIGHT_OF_INTERVENTION: u32 = 62867251;
const LUMINOUS_SPARK: u32 = 81777047;
const MASK_OF_RESTRICT: u32 = 29549364;
const MINIATURIZE: u32 = 34815282;
const MIRROR_OF_OATHS: u32 = 46656406;
const MY_BODY_AS_A_SHIELD: u32 = 69279219;
const NON_AGGRESSION_AREA: u32 = 76848240;
const PIXIE_RING: u32 = 46502013;
const POWER_FILTER: u32 = 19844995;
const POWERSINK_STONE: u32 = 67234805;
const PROTECTOR_OF_THE_SANCTUARY: u32 = 24221739;
const SHINING_ANGEL: u32 = 95956346;
const SUMMONING_CURSE: u32 = 61650133;
const TERMINAL_WORLD: u32 = 54631834;
const THE_EMPERORS_HOLIDAY: u32 = 68400115;
const TERRAFORMING: u32 = 73628505;
const THUNDER_KING_RAI_OH: u32 = 71564252;
const THUNDER_NYAN_NYAN: u32 = 70797118;
const TOLL: u32 = 82003859;
const VANITYS_FIEND: u32 = 47084486;
const WITCH_DOCTOR_OF_SPARTA: u32 = 30525991;

#[derive(Clone, Default)]
pub struct Pilot {
    /// The last turn in which we gave them a day off.
    rest: Cell<u32>,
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

fn mine(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

/// Their face-up monsters that surely came by a Special Summon and are worth being rid of.
fn special(ctx: &Ctx) -> i32 {
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).is_extra()).map(|c| ctx.sweep_worth(c)).max().unwrap_or(0)
}

/// Everything of theirs both players have seen lie open.
fn known<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    let mut all = ctx.monsters(ctx.opp);
    all.extend(ctx.graveyard(ctx.opp));
    all.extend(ctx.banished(ctx.opp));
    all.into_iter().filter(|c| c.known() && ctx.view_data(c).is_monster()).collect()
}

/// They play Synchro Monsters: one has been seen, or a Tuner.
fn tunes(ctx: &Ctx) -> bool {
    known(ctx).iter().any(|c| ctx.view_data(c).is(types::SYNCHRO | types::TUNER))
}

/// Ours that stand in Attack Position.
fn upright(ctx: &Ctx) -> usize {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.position.attack).count()
}

/// The Ring lies there, up or ready to be.
fn ringed(ctx: &Ctx) -> bool {
    ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, PIXIE_RING))
}

impl Pilot {
    /// This deck burns and does not attack.
    fn taxes(&self, ctx: &Ctx) -> bool {
        [CHAIN_ENERGY, TOLL, SUMMONING_CURSE, burners::DARK_ROOM_OF_NIGHTMARE, burners::STEALTH_BIRD, burners::BOWGANIAN, burners::SOLAR_FLARE_DRAGON]
            .iter()
            .any(|c| ctx.in_hand(*c) || [Location::SpellTrapZone, Location::MonsterZone, Location::Graveyard].iter().any(|l| ctx.count_in(ctx.me, *l, *c) > 0))
    }

    /// This law is worth its card now, and does not shut one of ours.
    fn wise(&self, t: &Turn, code: u32) -> bool {
        let ctx = t.ctx;
        let up = mine(&ctx, code);
        match code {
            // It falls in our second Standby Phase: the next one follows it.
            DECK_LOCKDOWN => !up && (ctx.obs.turn <= 3 || ctx.my_best_attack() >= 1500),
            CORRIDOR_OF_AGONY | SUMMONING_CURSE if up => false,
            SUMMONING_CURSE => ctx.my_lp() >= 3500,
            // It would keep our own Angel from calling the Statue.
            POWER_FILTER => !up && !mine(&ctx, SHINING_ANGEL),
            TOLL => self.taxes(&ctx) && ctx.my_lp() > 2000,
            // Last: what the hand still plays this turn would cost us too.
            CHAIN_ENERGY => {
                let summons = !ctx.obs.summon_used && (t.has(ChoiceKind::NormalSummon) || t.has(ChoiceKind::SetMonster));
                let sets = t.choices().any(|(_, c)| c.kind == ChoiceKind::SetSpellTrap && c.code().is_some_and(|k| ctx.data(k).is_trap()));
                let spells = t.choices().any(|(_, c)| c.kind == ChoiceKind::Activate && c.at().is_some_and(|a| a.location == Location::Hand) && c.code().is_some_and(|k| ctx.canonical(k) != CHAIN_ENERGY && ctx.data(k).is(types::CONTINUOUS)));
                !up && !summons && !sets && !spells && ctx.my_lp() > 2500
            }
            GAIA_POWER | LUMINOUS_SPARK => {
                let attribute = if code == GAIA_POWER { attributes::EARTH } else { attributes::LIGHT };
                let of = |c: &CardView| ctx.view_data(c).is_monster() && ctx.view_data(c).attribute & attribute != 0;
                let ours = ctx.monsters(ctx.me).into_iter().filter(|c| of(c)).count() + (!ctx.obs.summon_used && ctx.hand().into_iter().any(|c| of(c))) as usize;
                let theirs = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && of(c)).count();
                !up && ours > theirs
            }
            TERRAFORMING => !ctx.in_hand(GAIA_POWER) && !mine(&ctx, GAIA_POWER),
            TERMINAL_WORLD => !up,
            _ => true,
        }
    }

    /// The monster Giant Rat should call: a law that hurts this opponent, or the end of one big monster.
    fn council(&self, ctx: &Ctx, code: u32) -> f64 {
        let seen = known(ctx);
        let big = ctx.opp_best_attack() >= 2200.max(ctx.my_best_attack());
        let count = |f: &dyn Fn(&CardView) -> bool| seen.iter().filter(|c| f(c)).count();
        let gaia = if mine(ctx, GAIA_POWER) { 500 } else { 0 };
        match code {
            EXILED_FORCE if big => 5000.0,
            BARRIER_STATUE_OF_THE_DROUGHT if tunes(ctx) && ctx.opp_best_attack() <= 1000 + gaia => 4500.0,
            GB_HUNTER if count(&|c| ctx.view_data(c).in_set(0x19)) > 0 => 4600.0,
            KOTODAMA if count(&|c| ctx.view_data(c).is(types::TOKEN)) >= 2 => 4400.0,
            WITCH_DOCTOR_OF_SPARTA => 2300.0,
            PROTECTOR_OF_THE_SANCTUARY => 2600.0,
            GIANT_RAT => 2500.0,
            GOBLIN_OF_GREED => 2200.0,
            EXILED_FORCE => 2000.0,
            _ => ctx.data(code).attack as f64,
        }
    }

    /// Our Set monsters of these names that destroy what was Special Summoned, or stop it.
    fn dyna(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Our own Knight would answer the flip, and both would be lost.
        let shut = mine(&ctx, DOOMCALIBER_KNIGHT) || ctx.effects_drained();
        burners::turn_up(t, FOSSIL_DYNA_PACHYCEPHALO).filter(|_| !shut && special(&ctx) >= 1500)
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let (Some(code), Some(at)) = (choice.code(), choice.at()) else { return false };
        let code = ctx.canonical(code);
        match choice.kind {
            ChoiceKind::Activate if at.location == Location::Hand => !self.wise(t, code),
            // Under our own toll only an attack that is worth it.
            ChoiceKind::Attack if mine(&ctx, TOLL) => {
                let attack = ctx.card(at).map_or(0, |c| c.attack);
                attack < ctx.opp_lp() && (attack < 1000 || ctx.my_lp() <= 2500)
            }
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let up = mine(ctx, code);
        Some(match code {
            THUNDER_KING_RAI_OH => 2100,
            DOOMCALIBER_KNIGHT => 2100,
            BEAST_KING_BARBAROS => 2300,
            KING_TIGER_WANGHU => 1900,
            VANITYS_FIEND => 2400,
            CYBER_DRAGON => 2300,
            DIMENSION_FORTRESS_WEAPON => 1500,
            BANISHER_OF_THE_RADIANCE => 1500,
            GUARD_DOG => 700,
            JOWGEN_THE_SPIRITUALIST => 700,
            BARRIER_STATUE_OF_THE_DROUGHT | BARRIER_STATUE_OF_THE_HEAVENS => 1200,
            FOSSIL_DYNA_PACHYCEPHALO => 1400,
            GAIA_POWER | LUMINOUS_SPARK => if up { 200 } else { 1500 },
            DECK_LOCKDOWN => if up { 900 } else { 1100 },
            CORRIDOR_OF_AGONY | POWER_FILTER | TERMINAL_WORLD | SUMMONING_CURSE | CHAIN_ENERGY => if up { 200 } else { 900 },
            TERRAFORMING => if up || ctx.in_hand(GAIA_POWER) || mine(ctx, GAIA_POWER) { 200 } else { 1300 },
            HONEST => 2500,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Only as the Main Phase begins; it holds through his next turn, and ours are Normal Monsters.
        if let Some(i) = t.activate(HEAT_WAVE).filter(|_| ctx.monsters(ctx.me).into_iter().chain(ctx.hand()).any(|c| ctx.view_data(c).is(types::NORMAL) && ctx.view_data(c).is_monster())) {
            return t.pick(i);
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(CYBER_DRAGON), Some(Location::Hand)).filter(|_| !staples::hole_first(t, 2100)) {
            return t.pick(i);
        }
        let calm = burners::locked(&ctx);
        if let Some(i) = burners::play(t, calm) {
            return Some(i);
        }
        if let Some(i) = self.dyna(t) {
            return t.pick(i);
        }
        // One card thrown away for everything they Special Summoned.
        if let Some(i) = t.activate_from(JOWGEN_THE_SPIRITUALIST, Location::MonsterZone).filter(|_| special(&ctx) >= 1800) {
            return t.pick(i);
        }
        for code in [TERRAFORMING, GAIA_POWER, LUMINOUS_SPARK, DECK_LOCKDOWN, CORRIDOR_OF_AGONY, POWER_FILTER, BURDEN_OF_THE_MIGHTY] {
            if let Some(i) = t.activate_from(code, Location::Hand).filter(|_| self.wise(t, code)) {
                return t.pick(i);
            }
        }
        if before_battle(t) {
            let ours = lethal::attackers(&ctx);
            let best = ours.iter().map(|c| c.attack).max().unwrap_or(0);
            // Without his effect Barbaros has his 3000 ATK back, and 400 more.
            if let (Some(i), Some(king)) = (t.activate(FORBIDDEN_CHALICE), ours.iter().find(|c| ctx.is(c, BEAST_KING_BARBAROS) && c.attack < 2500)) {
                let grown: Vec<CardView> = ours.iter().map(|c| if c.at == king.at { CardView { attack: c.attack + 1500, ..c.clone() } } else { c.clone() }).collect();
                let wall = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && (best..3400).contains(&ctx.battle_stat(c)) && ctx.threat(c) >= 1700 && !ctx.battle_proof(c));
                if wall || lethal::blows(&ctx, &grown, &[]).is_some() && lethal::blows(&ctx, &ours, &[]).is_none() {
                    return t.pick_targeting(i, vec![king.at]);
                }
            }
            // A thousand ATK less, and our attacker wins.
            if let Some(i) = t.activate_from(MINIATURIZE, Location::SpellTrapZone) {
                let prey = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack && c.attack >= best && c.attack - 1000 < best && ctx.reaches(c, MINIATURIZE, true, false)).max_by_key(|c| ctx.threat(c));
                if let Some(prey) = prey {
                    return t.pick_targeting(i, vec![prey.at]);
                }
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Set first what must be Set before a card that taxes it, or that ends the turn after the battle.
        let hurried = ctx.in_hand(CHAIN_ENERGY) && !mine(&ctx, CHAIN_ENERGY) || before_battle(t) && [ctx.me, ctx.opp].iter().any(|p| ctx.face_up_on_field(*p, TERMINAL_WORLD));
        if hurried && ctx.spell_traps(ctx.me).len() < 4 {
            if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::SetSpellTrap && c.code().is_some_and(|k| ctx.data(k).is_trap())) {
                return t.pick(i);
            }
        }
        for code in [TOLL, SUMMONING_CURSE, CHAIN_ENERGY] {
            if let Some(i) = t.activate_from(code, Location::Hand).filter(|_| self.wise(t, code)) {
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
        let threat = ctx.opp_best_attack();
        let best = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && c.position.attack).map(|c| c.attack).max().unwrap_or(0);
        let open = ctx.monsters(ctx.opp).is_empty();
        let led = best >= 1700 && best > threat;
        if burners::is_burner(code) {
            return burners::score(t, code, up, burners::locked(&ctx));
        }
        match code {
            // The first two turns are theirs to search in: he comes before them.
            THUNDER_KING_RAI_OH if up && (open || threat < 1900) => Some(Some(2150.0)),
            DOOMCALIBER_KNIGHT if up && (open || threat < 1900) => Some(Some(2100.0)),
            KING_TIGER_WANGHU if up && open => Some(Some(2050.0)),
            FOSSIL_DYNA_PACHYCEPHALO => {
                let knight = mine(&ctx, DOOMCALIBER_KNIGHT);
                Some(if up { (led && threat < 1200 && !mine(&ctx, code)).then_some(1650.0) } else { Some(if !knight && special(&ctx) >= 1500 { 2400.0 } else { 900.0 }) })
            }
            JOWGEN_THE_SPIRITUALIST => {
                let clears = special(&ctx) >= 2000 && ctx.hand().len() >= 2 && !ctx.effects_drained();
                Some(if up { clears.then_some(4000.0) } else { Some(200.0) })
            }
            VANITYS_FIEND if up => {
                let spare = ctx.monsters(ctx.me).into_iter().any(|c| value(self, &ctx, None, Some(c)) <= 1700 || c.attack < threat && tactics::has_done_its_work(t, c));
                Some((spare && threat < 2400).then_some(3500.0))
            }
            // Turned up by an attack she ends their Special Summons for that turn.
            GUARD_DOG => Some((!up).then_some(if threat >= 1900 { 1500.0 } else { 1000.0 })),
            WITCH_DOCTOR_OF_SPARTA if self.taxes(&ctx) => Some((!up).then_some(2400.0)),
            // The second of them, and neither can be attacked.
            _ if up && ctx.data(code).is(types::NORMAL) && ringed(&ctx) && upright(&ctx) >= 1 => Some(Some(2600.0)),
            THUNDER_NYAN_NYAN if ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).attribute & attributes::LIGHT == 0) => Some(None),
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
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
            MIRROR_OF_OATHS => Response::new(105.0),
            // Before he attacks, or as he does.
            PIXIE_RING if down => {
                let hour = ctx.incoming_attack().is_some() || quiet && !ctx.my_turn();
                if upright(&ctx) >= 2 && hour && !mine(&ctx, code) { Response::new(83.0) } else { Response::no() }
            }
            // Laws that take what we never use.
            LIGHT_OF_INTERVENTION | INFINITE_DISMISSAL | POWERSINK_STONE | IMPERIAL_IRON_WALL if down => {
                if !ctx.my_turn() && quiet && !mine(&ctx, code) { Response::new(41.0) } else { Response::no() }
            }
            THE_EMPERORS_HOLIDAY if down => {
                let worn = ctx.spell_traps(ctx.opp).into_iter().any(|c| c.position.face_up && ctx.view_data(c).is(types::EQUIP));
                if worn { Response::new(52.0) } else { Response::no() }
            }
            DARKFALL => Response::new(91.0),
            GIANT_TRAP_HOLE | JUSTI_BREAK => {
                // The Break leaves our Normal Monsters in Attack Position where they are.
                let stays = |c: &CardView| code == JUSTI_BREAK && c.position.face_up && c.position.attack && ctx.view_data(c).is(types::NORMAL);
                let ours: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| !stays(c)).map(|c| value(self, &ctx, None, Some(c))).sum();
                let lost: i32 = theirs.iter().filter(|c| !stays(c)).map(|c| ctx.threat(c)).sum();
                if lost >= ours + 1200 { Response::new(89.0) } else { Response::no() }
            }
            DISCORD if down => {
                // Three of our turns long: from the moment the Tuner lies there.
                let tuner = theirs.iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner());
                let known = tunes(&ctx) && theirs.len() >= 2;
                if mine(&ctx, DISCORD) || ctx.my_turn() || !quiet { Response::no() } else if tuner { Response::new(72.0) } else if known && ctx.phase() != Some(Phase::End) { Response::new(45.0) } else { Response::no() }
            }
            MASK_OF_RESTRICT if down => {
                let tributes = known(&ctx).iter().any(|c| !ctx.view_data(c).is_extra() && ctx.view_data(c).tributes() > 0);
                if tributes && !ctx.my_turn() && quiet && !mine(&ctx, MASK_OF_RESTRICT) { Response::new(42.0) } else { Response::no() }
            }
            // A turn in which nobody of theirs comes: worth a card while ours attack.
            NON_AGGRESSION_AREA => {
                let ours: Vec<i32> = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).map(|c| c.attack).collect();
                let best = ours.iter().max().copied().unwrap_or(0);
                let beaten = theirs.iter().all(|c| ctx.battle_stat(c) < best);
                let spare = ctx.hand().iter().any(|c| value(self, &ctx, None, Some(c)) <= 1900);
                let leads = best >= 1500 && beaten && theirs.len() <= ours.len();
                if leads && spare && self.rest.get() != ctx.obs.turn {
                    self.rest.set(ctx.obs.turn);
                    Response::new(80.0)
                } else {
                    Response::no()
                }
            }
            MINIATURIZE => {
                let Some((attacker, target)) = ctx.incoming_attack() else { return Some(Response::no()) };
                let stat = target.map_or(0, |c| ctx.battle_stat(c));
                let turns = target.is_some_and(|c| c.position.face_up && attacker.attack >= stat && attacker.attack - 1000 < stat) || target.is_none() && attacker.attack >= 1500;
                if turns && ctx.reaches(attacker, MINIATURIZE, true, false) { Response::targeting(64.0, vec![attacker.at]) } else { Response::no() }
            }
            MY_BODY_AS_A_SHIELD => {
                let lost: i32 = ctx.obs.chain.last().map_or(0, |link| ctx.monsters(ctx.me).into_iter().filter(|c| staples::destroys(&ctx, link, c.at)).map(|c| value(self, &ctx, None, Some(c))).sum());
                if lost >= 1700 && ctx.my_lp() > 2500 { Response::new(85.0) } else { Response::no() }
            }
            // It gives half of what our own taxes take.
            LIFE_ABSORBING_MACHINE if down => {
                let paid = [CHAIN_ENERGY, TOLL, SUMMONING_CURSE].iter().any(|c| mine(&ctx, *c));
                if paid && quiet && !mine(&ctx, LIFE_ABSORBING_MACHINE) { Response::new(35.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn attack_trick(&self, ctx: &Ctx, _: &CardView) -> i32 {
        // The Banner adds its 200 only once the Battle Phase has begun.
        let begun = ctx.phase().is_some_and(|p| p.is_battle());
        let banners = ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, BANNER_OF_COURAGE)).count() as i32;
        if ctx.my_turn() && !begun { 200 * banners } else { 0 }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        // Under the Ring those who stand upright stay so.
        !(card.position.attack && ringed(&t.ctx) && upright(&t.ctx) >= 2)
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        match t.decision.subject.map(|c| t.ctx.canonical(c))? {
            // 500 Life Points to keep it.
            SUMMONING_CURSE => Some(t.ctx.my_lp() > 2000),
            _ => None,
        }
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let worth = || value(self, &ctx, Some(code), None) as f64;
        match t.decision.hint {
            Hint::Discard if source == Some(NON_AGGRESSION_AREA) => Some(match code {
                GUARD_DOG => 0.0,
                TERMINAL_WORLD if mine(&ctx, TERMINAL_WORLD) => 100.0,
                // Gigantes comes for an EARTH monster in the Graveyard.
                _ if ctx.data(code).attribute & attributes::EARTH != 0 && code != GIGANTES && ctx.in_hand(GIGANTES) => 600.0 - worth(),
                _ => -worth(),
            }),
            Hint::Discard if source == Some(CHIRON_THE_MAGE) => Some(-worth()),
            Hint::SpecialSummon if source == Some(GIANT_RAT) => Some(self.council(&ctx, code)),
            Hint::SpecialSummon if source == Some(SHINING_ANGEL) => {
                let stands = ctx.my_best_attack() >= 1900;
                Some(match code {
                    BARRIER_STATUE_OF_THE_HEAVENS if stands && !mine(&ctx, code) => 4000.0,
                    DD_WARRIOR_LADY => 3500.0,
                    SHINING_ANGEL => 3000.0,
                    HONEST => -100.0,
                    _ => ctx.data(code).attack as f64,
                })
            }
            // Banished for Gigantes: the law that has fallen, never an attacker who may come back.
            Hint::Banish if member.at.location == Location::Graveyard => Some(match code {
                GEMINI_ELF | BLINDLY_LOYAL_GOBLIN | GIGANTES | BEAST_KING_BARBAROS | DD_ASSAILANT => -(ctx.data(code).attack as f64),
                _ => -100.0,
            }),
            // For Vanity's Fiend the weakest, or who would fall anyway.
            Hint::Tribute | Hint::Release => Some(match code {
                DIMENSION_FORTRESS_WEAPON => -300.0,
                _ => -(ctx.card(member.at).map_or(worth(), |c| value(self, &ctx, None, Some(c)) as f64)),
            }),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        let lies = |code: u32| ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, code));
        Some(match ctx.canonical(code) {
            code @ (DISCORD | MASK_OF_RESTRICT | LIFE_ABSORBING_MACHINE | NON_AGGRESSION_AREA | PIXIE_RING | LIGHT_OF_INTERVENTION) => !lies(code),
            _ => return None,
        })
    }
}
