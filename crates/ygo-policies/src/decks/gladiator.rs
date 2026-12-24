//! "Fight, Gladiators!": Gladiator Beast tag-out tempo.
//!
//! A Gladiator Beast that battles shuffles itself back at the end of the
//! Battle Phase and brings the right Beast for the board from the deck
//! (Bestiari vs Spells/Traps, Murmillo vs monsters, Darius/Equeste to
//! recycle, Laquari to hit, Hoplomus to wall).  So a Beast attacks whenever it
//! survives the battle, not only when it wins it.  Contact Fusions (Gyzarus:
//! destroy 2, Heraklinos: 3000 ATK Spell/Trap negation) and War Chariot keep
//! control; Test Tiger re-buys a Beast's summon effect.

use crate::agent::{value, Outcome, Response, Strategy, Turn};
use crate::ctx::Ctx;
use crate::model::{CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Position};
use crate::tactics::default_outcome;

pub const DECK: &str = "Fight, Gladiators!";

const AIRBELLUM: u32 = 90508760;
const PRISMA: u32 = 89312388;
const EQUESTE: u32 = 57731460;
const SECUTOR: u32 = 77642288;
const DARIUS: u32 = 25924653;
const BESTIARI: u32 = 41470137;
const HOPLOMUS: u32 = 4253484;
const MURMILLO: u32 = 5975022;
const LAQUARI: u32 = 78868776;
const TEST_TIGER: u32 = 92373006;
const ENEMY_CONTROLLER: u32 = 98045062;
const PROVING_GROUND: u32 = 35224440;
const INDOMITABLE: u32 = 55136228;
const SHRINK: u32 = 55713623;
const REINFORCEMENT: u32 = 32807846;
const WAR_CHARIOT: u32 = 96216229;
const GYZARUS: u32 = 48156348;
const HERAKLINOS: u32 = 27346636;
const BLACK_ROSE: u32 = 73580471;
const RED_DRAGON_ARCHFIEND: u32 = 70902743;
const SET_GLADIATOR_BEAST: u16 = 0x1019;

#[derive(Clone, Default)]
pub struct Gladiator;

impl Gladiator {
    fn is_beast(ctx: &Ctx, card: &CardView) -> bool {
        let d = ctx.view_data(card);
        d.is_monster() && d.in_set(SET_GLADIATOR_BEAST)
    }

    fn control_beast(ctx: &Ctx) -> bool {
        ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && Self::is_beast(ctx, c))
    }

    /// Gyzarus destroys up to 2 cards on either field: only worth it when
    /// some are theirs, or it destroys our own.
    fn gyzarus_has_targets(ctx: &Ctx) -> bool {
        !ctx.monsters(ctx.opp).is_empty() || !ctx.spell_traps(ctx.opp).is_empty()
    }

    /// With a Beast in the hand for this turn's Summon, a search waits: next
    /// turn it finds what the board asks for then.  It is needed for a
    /// Summon, or for Bestiari beside a Beast that fuses with it.
    fn search_needed(ctx: &Ctx, code: u32) -> bool {
        let summon_left = !ctx.obs.summon_used;
        let in_hand = ctx.hand().into_iter().any(|c| {
            let name = ctx.canonical(c.code.unwrap_or(0));
            matches!(name, LAQUARI | DARIUS | EQUESTE | BESTIARI | HOPLOMUS)
                || (code == REINFORCEMENT && name == PRISMA)
        });
        let fuses = code == PROVING_GROUND
            && Self::control_beast(ctx)
            && Self::gyzarus_has_targets(ctx)
            && Self::left(ctx, BESTIARI, 1)
            && !ctx.face_up_on_field(ctx.me, BESTIARI)
            && !ctx.in_hand(BESTIARI);
        // Or for the Beast that beats what none of the hand's does: an attack
        // won is a Beast of our choice from the Deck.
        let best = |beasts: &[u32]| beasts.iter().filter(|b| ctx.in_hand(**b)).map(|b| ctx.data(*b).attack).max().unwrap_or(0);
        let ours = best(&[LAQUARI, DARIUS, EQUESTE, BESTIARI]).max(
            ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c) && Self::is_beast(ctx, c)).map(|c| c.attack).max().unwrap_or(0),
        );
        let weakest = ctx.monsters(ctx.opp).iter().map(|c| if c.known() { ctx.battle_stat(c) } else { 1500 }).min();
        let answers = code == PROVING_GROUND
            && ctx.main1()
            && Self::left(ctx, LAQUARI, 3)
            && weakest.map_or(false, |w| ours <= w && w < ctx.data(LAQUARI).attack);
        summon_left && (!in_hand || fuses || answers)
    }

    /// Normal Summoned now, this Beast is the other half of Gyzarus: Bestiari
    /// stands already, or it is Bestiari and another Beast stands.
    fn completes_gyzarus(t: &Turn, code: u32) -> bool {
        let ctx = t.ctx;
        ctx.data(code).in_set(SET_GLADIATOR_BEAST)
            && Self::gyzarus_pays(t)
            && ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, GYZARUS))
            && (ctx.face_up_on_field(ctx.me, BESTIARI) || code == BESTIARI && Self::control_beast(&ctx))
    }

    /// A small Beast that has a safe attack tags out for the one we want.
    fn small_attack(t: &Turn, code: u32) -> bool {
        let ctx = t.ctx;
        let attack = ctx.data(code).attack;
        let theirs = ctx.monsters(ctx.opp);
        ctx.main1() && t.has(ChoiceKind::EnterBattle)
            && (theirs.is_empty() || theirs.iter().any(|c| if code == HOPLOMUS { Self::hoplomus_bounces(&ctx, c) } else { c.known() && attack > ctx.battle_stat(c) }))
    }

    /// Is one of our `copies` of this card still unseen, in the Deck?
    fn left(ctx: &Ctx, code: u32, copies: usize) -> bool {
        let seen: usize = [Location::Hand, Location::Graveyard, Location::Banished, Location::MonsterZone]
            .into_iter()
            .map(|place| ctx.count_in(ctx.me, place, code))
            .sum();
        seen < copies
    }

    /// A Gladiator Beast card of the Graveyard that may go back to the Deck.
    fn returns(ctx: &Ctx, card: &CardView) -> bool {
        let code = ctx.canonical(card.code.unwrap_or(0));
        let last = |code| ctx.count_in(ctx.me, Location::Graveyard, code) <= 1;
        ctx.view_data(card).in_set(SET_GLADIATOR_BEAST) && code != INDOMITABLE && !(matches!(code, BESTIARI | WAR_CHARIOT) && last(code))
    }

    /// What a tag-out by Test Tiger would do now: it is a card spent, so it
    /// takes one of theirs, or brings back what fuses or what negates.
    fn tiger_pays(ctx: &Ctx) -> bool {
        let backrow = !ctx.spell_traps(ctx.opp).is_empty();
        let prey = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.threat(c) >= 1500);
        let grave = |code| ctx.count_in(ctx.me, Location::Graveyard, code) > 0;
        (backrow && Self::left(ctx, BESTIARI, 1))
            || (prey && Self::left(ctx, MURMILLO, 1))
            || (grave(BESTIARI) && Self::gyzarus_has_targets(ctx) && ctx.free_monster_zones(ctx.me) >= 2)
            || (grave(WAR_CHARIOT) && !ctx.in_hand(WAR_CHARIOT))
    }

    /// A Beast of ours has an attack to make: it tags out by itself, and Test
    /// Tiger afterwards tags a second time.
    fn swings(ctx: &Ctx) -> bool {
        let theirs = ctx.monsters(ctx.opp);
        ctx.monsters(ctx.me).into_iter().any(|c| {
            c.position.face_up && c.position.attack && Self::is_beast(ctx, c) && ctx.can_attack(c)
                && (theirs.is_empty() || theirs.iter().any(|x| if x.known() { c.attack > ctx.battle_stat(x) } else { c.attack >= 1600 }))
        })
    }

    /// Tagged out by Test Tiger now, a Beast of ours becomes Gyzarus now.
    fn tiger_fuses(ctx: &Ctx) -> bool {
        let up = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && Self::is_beast(ctx, c)).count();
        let extra = ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, GYZARUS));
        extra && Self::gyzarus_has_targets(ctx)
            && ((ctx.count_in(ctx.me, Location::Graveyard, BESTIARI) > 0 && ctx.free_monster_zones(ctx.me) >= 2)
                || (up >= 2 && (Self::left(ctx, BESTIARI, 1) || ctx.face_up_on_field(ctx.me, BESTIARI))))
    }

    /// Hoplomus Set stands up to 2,100 ATK and, once attacked, tags out for
    /// the Beast we want: the Summon for a turn without a good attack.
    fn wall_first(ctx: &Ctx) -> bool {
        let hand_best = ctx
            .hand()
            .into_iter()
            .filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4)
            .map(|c| ctx.view_data(c).attack)
            .max()
            .unwrap_or(0);
        let best = ctx.opp_best_attack();
        let no_attack = ctx.obs.turn == 1 || (best > 0 && hand_best <= best);
        no_attack && best <= 2300 && !ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.attack >= 1500)
    }

    fn gyzarus_late(t: &Turn) -> bool {
        crate::trial::on("gyzarus-two") && t.decision.kind == DecisionKind::Idle && !(t.ctx.main1() && t.has(ChoiceKind::EnterBattle))
    }

    /// Three Beasts for one body of 3,000: only over a monster none of ours
    /// beats.  Three attackers end the duel sooner, and each brings another.
    fn heraklinos_pays(ctx: &Ctx) -> bool {
        let theirs = ctx.monsters(ctx.opp).iter().filter(|c| c.known()).map(|c| ctx.battle_stat(c)).max().unwrap_or(0);
        let ours = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).map(|c| c.attack).max().unwrap_or(0);
        !crate::trial::on("heraklinos-worth") || (theirs >= ours && theirs < 3000)
    }

    /// Gyzarus needs a card of theirs to destroy.
    fn gyzarus_pays(t: &Turn) -> bool {
        let ctx = t.ctx;
        ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len() >= if Self::gyzarus_late(t) { 2 } else { 1 }
    }

    /// Hoplomus (700 ATK) attacks this and is still there to tag out, for at
    /// most 1,000 Life Points.
    fn hoplomus_bounces(ctx: &Ctx, target: &CardView) -> bool {
        target.known() && if target.position.attack { target.attack < 700 } else { ctx.battle_stat(target) <= 1700 }
    }

    /// Which Beast to bring from the deck for this board.
    fn tag_in_score(ctx: &Ctx, code: u32) -> f64 {
        let opp_backrow = ctx.spell_traps(ctx.opp).len();
        let opp_face_up = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).count();
        let graveyard_beasts = ctx.graveyard(ctx.me).iter().filter(|c| Self::is_beast(ctx, c)).count();
        let under_pressure = ctx.opp_best_attack() > 2100;
        match code {
            // A Beast or a card of theirs back in the hand is a card more,
            // every time.
            EQUESTE if crate::trial::on("equeste-more") && ctx.graveyard(ctx.me).iter().any(|c| Self::is_beast(ctx, c) || ctx.is(c, WAR_CHARIOT)) && opp_backrow <= 1 => 3150.0,
            // Bestiari at the end of their battle, with another Beast to stand
            // beside her in our turn, is Gyzarus: two cards of theirs, not one.
            BESTIARI if !ctx.my_turn()
                && ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, GYZARUS))
                && ctx.monsters(ctx.opp).len() + opp_backrow >= 2
                && (ctx.hand().into_iter().any(|c| Self::is_beast(ctx, c) && ctx.view_data(c).level <= 4) || ctx.in_hand(PROVING_GROUND)) => 3500.0,
            // Darius revives the named Gyzarus material; Equeste recycles our negate.
            DARIUS if ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, BESTIARI)) && ctx.free_monster_zones(ctx.me) >= 2
                && ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, GYZARUS)) => 3400.0,
            EQUESTE if ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, WAR_CHARIOT))
                && !ctx.in_hand(WAR_CHARIOT) => 3200.0,
            BESTIARI if opp_backrow > 0 => 3000.0,
            MURMILLO if opp_face_up > 0 => 2900.0 + ctx.opp_best_attack() as f64 / 10.0,
            HOPLOMUS if under_pressure => 2600.0,
            DARIUS if graveyard_beasts > 0 => 2300.0,
            LAQUARI => 2200.0,
            EQUESTE if graveyard_beasts > 0 => 2000.0,
            SECUTOR => 1500.0,
            BESTIARI => 1900.0, // Gyzarus material
            _ => 1000.0,
        }
    }

    /// Shrink the monster ours is battling (at declaration or in the Damage Step).
    fn shrink(ctx: &Ctx) -> f64 {
        if ctx.phase().map_or(false, |p| !p.is_battle()) {
            return 0.0;
        }
        let (Some(attacker), Some(target)) = (ctx.battle_attacker(), ctx.battle_target()) else { return 0.0 };
        let (ours, theirs) = if attacker.at.controller == ctx.me { (attacker, target) } else { (target, attacker) };
        if !ours.position.attack || !theirs.position.attack || !theirs.position.face_up {
            return 0.0;
        }
        let halved = theirs.attack - ctx.view_data(theirs).attack / 2;
        if ours.attack <= theirs.attack && ours.attack > halved { 65.0 } else { 0.0 }
    }
}

impl Strategy for Gladiator {
    fn value(&self, _ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            HERAKLINOS => 3200,
            GYZARUS => 2900,
            WAR_CHARIOT => 2000,
            LAQUARI | DARIUS => 1900,
            BESTIARI | MURMILLO => 1800,
            EQUESTE | PROVING_GROUND | REINFORCEMENT => 1700,
            HOPLOMUS => 1600,
            ENEMY_CONTROLLER | TEST_TIGER => 1500,
            AIRBELLUM | PRISMA => 1400,
            SHRINK | INDOMITABLE => 1200,
            SECUTOR => 900,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [PROVING_GROUND, REINFORCEMENT] {
            // A search kept for the turn that needs it finds the right Beast.
            if !Self::search_needed(&ctx, code) {
                continue;
            }
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        // Indomitable comes back for two Beasts that have done their work: a
        // battle won, every turn.  Bestiari and War Chariot stay for Darius
        // and Equeste.
        if ctx.my_turn() {
            let spent = ctx.graveyard(ctx.me).into_iter().filter(|c| Self::returns(&ctx, c)).count();
            if spent >= 2 {
                if let Some(i) = t.activate_from(INDOMITABLE, Location::Graveyard) {
                    return t.pick(i);
                }
            }
        }
        // Copy Bestiari when the name enables contact Fusion or Test Tiger.
        // Bestiari in the Graveyard is what Darius brings back for Gyzarus.
        let for_darius = ctx.count_in(ctx.me, Location::Graveyard, BESTIARI) == 0;
        if Self::control_beast(&ctx) || ctx.in_hand(TEST_TIGER) || for_darius {
            if let Some(i) = t.activate_from(PRISMA, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        // Resolve Gyzarus's removal before committing three bodies to Heraklinos.
        // In Main Phase 2 he cannot attack and tag back out: for one card he
        // is two Beasts spent and a target.
        if Self::gyzarus_pays(t) {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(GYZARUS), Some(Location::Extra)) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(HERAKLINOS), Some(Location::Extra)).filter(|_| Self::heraklinos_pays(&ctx)) {
            return t.pick(i);
        }
        // Hoplomus turned up attacks what cannot hurt him and tags out for the
        // Beast we want, instead of waiting to be attacked.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) {
            let theirs = ctx.monsters(ctx.opp);
            let safe = theirs.is_empty() || theirs.iter().any(|c| Self::hoplomus_bounces(&ctx, c));
            if safe {
                let turned = t.find_where(|c| {
                    c.kind == ChoiceKind::ChangePosition
                        && c.at().and_then(|at| ctx.card(at)).map_or(false, |v| ctx.is(v, HOPLOMUS) && !v.position.attack)
                });
                if let Some(i) = turned {
                    return t.pick(i);
                }
            }
        }
        // Test Tiger: re-summon a Beast "by a Gladiator Beast effect".
        if let Some(i) = t.activate_from(TEST_TIGER, Location::MonsterZone) {
            let target = ctx
                .monsters(ctx.me)
                .into_iter()
                .filter(|c| c.position.face_up && Self::is_beast(&ctx, c))
                .min_by_key(|c| c.attack);
            if let Some(target) = target {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        // Hoplomus Set before Test Tiger too: a small Beast tagged out at once
        // is two cards for one of theirs, and no wall.
        let tiger = ctx.in_hand(TEST_TIGER) && Self::tiger_pays(&ctx)
            && !(crate::trial::on("wall-over-tiger") && ctx.in_hand(HOPLOMUS) && Self::wall_first(&ctx) && !Self::tiger_fuses(&ctx));
        if choice.kind == ChoiceKind::SetMonster && code == HOPLOMUS && !tiger && Self::wall_first(&ctx) {
            return Some(Some(2300.0));
        }
        if choice.kind == ChoiceKind::NormalSummon && Self::completes_gyzarus(t, code) {
            // The one worth least of them goes back to the Deck with her.
            return Some(Some(3200.0 - value(self, &ctx, Some(code), None) as f64 / 10.0));
        }
        if choice.kind == ChoiceKind::NormalSummon && matches!(code, HOPLOMUS | MURMILLO | SECUTOR) && Self::small_attack(t, code) {
            return Some(Some(1700.0 + ctx.data(code).attack as f64 / 10.0));
        }
        Some(match (choice.kind, code) {
            // Even a small Beast is useful when Test Tiger can immediately tag it out.
            (ChoiceKind::NormalSummon, _) if tiger && !Self::control_beast(&ctx)
                && ctx.data(code).in_set(SET_GLADIATOR_BEAST) => Some(2400.0 + ctx.data(code).attack as f64 / 10.0),
            (ChoiceKind::NormalSummon, LAQUARI) => Some(2100.0),
            (ChoiceKind::NormalSummon, DARIUS) => Some(2000.0),
            (ChoiceKind::NormalSummon, EQUESTE | BESTIARI) => Some(1900.0),
            (ChoiceKind::NormalSummon, AIRBELLUM | PRISMA) => Some(1600.0),
            (ChoiceKind::SetMonster, HOPLOMUS) => Some(1500.0),
            (ChoiceKind::NormalSummon, HOPLOMUS | MURMILLO | SECUTOR | TEST_TIGER) => None,
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code().unwrap_or(0));
        Some(match code {
            BLACK_ROSE | RED_DRAGON_ARCHFIEND => false,
            // Gyzarus spends two Beasts for its removal: with nothing of
            // theirs to destroy it waits, here as in the plan.
            GYZARUS => Self::gyzarus_pays(t),
            HERAKLINOS => Self::heraklinos_pays(&ctx),
            // The attack first: it tags out by itself, and a Beast lost to it
            // does not take Test Tiger along.
            TEST_TIGER if ctx.main1() && t.has(ChoiceKind::EnterBattle)
                && Self::swings(&ctx) && !Self::tiger_fuses(&ctx) => false,
            TEST_TIGER => Self::control_beast(&ctx) && Self::tiger_pays(&ctx),
            _ => true,
        })
    }

    fn attack_trick(&self, ctx: &Ctx, attacker: &CardView) -> i32 {
        let set = ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, INDOMITABLE));
        if Self::is_beast(ctx, attacker) && (set || ctx.in_hand(INDOMITABLE)) { 500 } else { 0 }
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        if ctx.is(attacker, HOPLOMUS) && Self::hoplomus_bounces(ctx, target) {
            return Some(Outcome::Win { trick: false });
        }
        if !Self::is_beast(ctx, attacker) || ctx.is(attacker, HOPLOMUS) {
            return None;
        }
        let trick = self.attack_trick(ctx, attacker);
        if !target.position.face_up && !target.known() {
            // A surviving Beast still tags out: risk mid-sized face-downs.
            return Some(if attacker.attack >= 1600 { Outcome::Win { trick: false } } else { Outcome::Lose });
        }
        Some(match default_outcome(ctx, attacker, target, trick) {
            Outcome::Bounce if ctx.battle_stat(target) - attacker.attack <= 1000 => Outcome::Win { trick: false },
            other => other,
        })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let hostile = t.hostile_top();
        let incoming = ctx.incoming_attack();
        Some(match code {
            WAR_CHARIOT if hostile.matches(|link| ctx.data(link.code).is_monster()) => Response::new(90.0),
            HERAKLINOS if ctx.hand_size(ctx.me) >= 1 && hostile.matches(|link| !ctx.data(link.code).is_monster()) => {
                Response::new(88.0)
            }
            WAR_CHARIOT | HERAKLINOS => Response::no(),
            SHRINK => Response::new(Self::shrink(&ctx)),
            INDOMITABLE => {
                if ctx.phase().map_or(false, |p| !p.is_battle()) {
                    return Some(Response::no());
                }
                match (ctx.battle_attacker(), ctx.battle_target()) {
                    (Some(a), Some(d)) => {
                        let (ours, theirs) = if a.at.controller == ctx.me { (a, d) } else { (d, a) };
                        let stat = ctx.battle_stat(theirs);
                        if Self::is_beast(&ctx, ours) && ours.position.attack && ours.attack <= stat && ours.attack + 500 > stat {
                            Response::targeting(60.0, vec![ours.at])
                        } else {
                            Response::no()
                        }
                    }
                    _ => Response::no(),
                }
            }
            ENEMY_CONTROLLER => match incoming {
                Some((attacker, target)) if attacker.position.face_up && ctx.attack_hurts(attacker, target) => {
                    Response::targeting(60.0, vec![attacker.at])
                }
                _ => Response::no(),
            },
            TEST_TIGER | PRISMA => Response::no(),
            GYZARUS if ctx.phase().map_or(false, |p| p.is_battle()) => Response::new(60.0),
            GYZARUS if choice.description & 0xf == 0 => {
                if Self::gyzarus_has_targets(&ctx) { Response::new(60.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        // At the end of a battle Gyzarus goes back for two Beasts, each with
        // its own effect, and they may fuse again.
        if ctx.phase().map_or(false, |p| p.is_battle()) && t.decision.subject.map(|c| ctx.canonical(c)) == Some(GYZARUS) {
            return Some(true);
        }
        let destroy = t.decision.choices.iter().any(|c| c.kind == ChoiceKind::Yes && c.description & 0xf == 0);
        (t.decision.subject.map(|c| ctx.canonical(c)) == Some(GYZARUS) && destroy).then(|| Self::gyzarus_has_targets(&ctx))
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = member.code.map(|c| ctx.canonical(c))?;
        // Prisma reveals Gyzarus to send Bestiari and copy its name.
        if member.at.location == Location::Extra && t.decision.hint == Hint::Confirm
            && t.memory.last_activated.map(|c| ctx.canonical(c)) == Some(PRISMA) {
            return Some(if code == GYZARUS { 4000.0 } else { 0.0 });
        }
        if member.at.location == Location::Graveyard && t.decision.hint == Hint::SpecialSummon && code == BESTIARI
            && t.memory.last_activated.map(|c| ctx.canonical(c)) == Some(DARIUS)
            && ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, GYZARUS)) {
            return Some(4000.0);
        }
        if member.at.location == Location::Graveyard && t.decision.hint == Hint::ToDeck {
            let gone = ctx.card(member.at).map_or(false, |c| Self::returns(&ctx, c));
            let extra = matches!(code, GYZARUS | HERAKLINOS);
            return Some(if !gone { -1000.0 } else if extra { 5000.0 } else { value(self, &ctx, Some(code), None) as f64 });
        }
        let beast = ctx.data(code).in_set(SET_GLADIATOR_BEAST) && ctx.data(code).is_monster();
        // A hand search needs a playable Normal Summon, not a tag-only effect.
        if beast && member.at.location == Location::Deck && t.decision.hint == Hint::AddToHand {
            return Some(match code {
                BESTIARI if Self::control_beast(&ctx) && !ctx.face_up_on_field(ctx.me, BESTIARI) => 3500.0,
                LAQUARI => 2200.0,
                DARIUS => 2000.0,
                EQUESTE | BESTIARI => 1900.0,
                HOPLOMUS => 1500.0,
                _ => 900.0,
            });
        }
        if beast && member.at.location == Location::Deck && t.decision.hint == Hint::SpecialSummon {
            return Some(Self::tag_in_score(&ctx, code));
        }
        if t.decision.hint == Hint::FusionMaterial {
            return Some(-(value(self, &ctx, Some(code), None) as f64));
        }
        None
    }

    fn option(&self, _t: &Turn) -> Option<usize> {
        // Enemy Controller: "change battle position" is listed first.
        Some(0)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        (ctx.canonical(code) == HOPLOMUS).then_some(Position::FACE_UP_DEFENSE)
    }
}
