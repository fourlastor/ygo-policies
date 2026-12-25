//! The `homeward` theme: everything goes back to the hand, Spirits by
//! themselves in the End Phase, the opponent's cards by ours.
//!
//! What the deck wants: a Spirit whose Summon does something each turn, the
//! opponent's Set cards or monsters gone before the attack, and an answer to the
//! empty field that a Spirit leaves behind.
//!
//! How the pilot goes about it: Yaksha is Summoned when they have a Spell or a
//! Trap, Asura Priest when there are several monsters he beats, Izanami when a
//! Spirit lies in the Graveyard and a card is spare. A Spirit that has fought
//! would go home anyway, so in Main Phase 2 he pays: for Genex Ally Birdman, who
//! stands in his place, for Mist Valley Falcon's attack, or by Creature Swap for
//! a monster of theirs. Izanagi and the Mirror of Yata keep Spirits on the field:
//! asked whether they return, the answer is no. Flip monsters are turned by hand
//! as soon as they send somebody home (`turns`), before the Normal Summon and the
//! attack; Golem Sentry, Guardian Sphinx and Stealth Bird, who act only when Flip
//! Summoned, are turned down again afterwards and never by a card.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase};
use crate::common::battle::before_battle;
use crate::common::choices::{asker, card_of};
use crate::common::field::faces;

const YAKSHA: u32 = 94215860;
const ASURA_PRIEST: u32 = 2134346;
const IZANAMI: u32 = 43543777;
const MAHARAGHI: u32 = 40695128;
const GUNDARI: u32 = 38975369;
const YAMATO: u32 = 82841979;
const DARK_DUST_SPIRIT: u32 = 89111398;
const KELBEK: u32 = 54878498;
const BIRDMAN: u32 = 64034255;
const FALCON: u32 = 82199284;
const MIST_VALLEY_SOLDIER: u32 = 22837504;
const SONIC_SHOOTER: u32 = 40384720;
const BYSER_SHOCK: u32 = 17597059;
const TORNADO_BIRD: u32 = 71283180;
const IZANAGI: u32 = 6544078;
const GELLENDUO: u32 = 11662742;
const PENGUIN_SOLDIER: u32 = 93920745;
const GOLEM_SENTRY: u32 = 52323207;
const GUARDIAN_SPHINX: u32 = 40659562;
const DARK_CAT: u32 = 8634636;
const HANE_HANE: u32 = 7089711;
const MYSTERIOUS_GUARD: u32 = 1347977;
const SNOWMAN_EATER: u32 = 91133740;
const STEALTH_BIRD: u32 = 3510565;
const WARWOLF: u32 = 69247929;
const MORPHING_JAR: u32 = 33508719;
const CREATURE_SWAP: u32 = 31036355;
const SPIRITS_INVITATION: u32 = 92394653;
const BEGONE_KNAVE: u32 = 20374520;
const SPIRITUALISM: u32 = 15866454;
const SOLIDARITY: u32 = 86780027;
const MIRROR_OF_YATA: u32 = 1200843;
const SETTLE_MACHINE: u32 = 99173029;
const BOOK_OF_TAIYOU: u32 = 38699854;
const DESERT_SUNLIGHT: u32 = 93747864;
const ARCHLORD_KRISTYA: u32 = 59509952;

const SPIRITS: [u32; 7] = [YAKSHA, ASURA_PRIEST, IZANAMI, MAHARAGHI, GUNDARI, YAMATO, DARK_DUST_SPIRIT];
/// They act however they are turned face-up.
const FLIPS: [u32; 7] = [PENGUIN_SOLDIER, DARK_CAT, HANE_HANE, MYSTERIOUS_GUARD, SNOWMAN_EATER, MORPHING_JAR, TORNADO_BIRD];
/// They act only when Flip Summoned, and turn themselves down again.
const TURNERS: [u32; 3] = [GUARDIAN_SPHINX, GOLEM_SENTRY, STEALTH_BIRD];

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn one_of(ctx: &Ctx, c: &CardView, codes: &[u32]) -> bool {
    c.code.is_some_and(|k| codes.contains(&ctx.canonical(k)))
}

/// Our Spirits that go home this turn.
fn leaving<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    let held = faces(ctx, ctx.me).iter().any(|c| ctx.is(c, IZANAGI)) || ctx.face_up_on_field(ctx.me, SETTLE_MACHINE);
    if held { Vec::new() } else { faces(ctx, ctx.me).into_iter().filter(|c| one_of(ctx, c, &SPIRITS)).collect() }
}

/// Turned face-up now, this one does what it is there for.
fn turns(ctx: &Ctx, code: u32) -> bool {
    let theirs = ctx.monsters(ctx.opp).len();
    match code {
        GUARDIAN_SPHINX | GOLEM_SENTRY | PENGUIN_SOLDIER | HANE_HANE => theirs >= 1,
        DARK_CAT => theirs >= 2,
        MYSTERIOUS_GUARD | SNOWMAN_EATER => !faces(ctx, ctx.opp).is_empty(),
        STEALTH_BIRD => true,
        MORPHING_JAR => ctx.hand_size(ctx.me) <= 2,
        TORNADO_BIRD => ctx.spell_traps(ctx.opp).len() >= 2,
        _ => true,
    }
}

/// What it is worth that this one of theirs goes home: those of the Extra Deck
/// do not come back, those that were Tribute Summoned cost another monster.
fn sent_home(ctx: &Ctx, c: &CardView) -> f64 {
    let d = ctx.view_data(c);
    ctx.threat(c) as f64 + if d.is_extra() { 1500.0 } else if d.tributes() > 0 { 500.0 } else { 0.0 }
}

fn spirits_in(ctx: &Ctx, cards: Vec<&CardView>) -> usize {
    cards.into_iter().filter(|c| one_of(ctx, c, &SPIRITS)).count()
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = card_of(t, c) else { return false };
        let from = c.at().map(|a| a.location);
        if c.kind == ChoiceKind::Attack && code == FALCON {
            // The others first: a Spirit that has attacked pays for her.
            let least = ctx.monsters(ctx.opp).into_iter().map(|c| ctx.battle_stat(c)).min().unwrap_or(-1);
            return t.choices().any(|(_, x)| x.kind == ChoiceKind::Attack && card_of(t, x) != Some(FALCON) && t.view(x).is_some_and(|v| v.attack > least));
        }
        if c.kind != ChoiceKind::Activate || !matches!(t.decision.kind, DecisionKind::Idle) && !(ctx.my_turn() && ctx.obs.chain.is_empty() && ctx.phase() != Some(Phase::End)) {
            return false;
        }
        match code {
            // Down again after they have attacked, or where they cannot.
            GUARDIAN_SPHINX | GOLEM_SENTRY | STEALTH_BIRD if from == Some(Location::MonsterZone) => {
                before_battle(t) && ctx.monsters(ctx.opp).iter().all(|m| t.view(c).is_some_and(|v| v.attack > ctx.battle_stat(m)))
            }
            BIRDMAN if from == Some(Location::Hand) => before_battle(t) || leaving(&ctx).is_empty(),
            BOOK_OF_TAIYOU => !ctx.monsters(ctx.me).iter().any(|c| !c.position.face_up && one_of(&ctx, c, &FLIPS) && c.code.is_some_and(|k| turns(&ctx, ctx.canonical(k)))),
            SETTLE_MACHINE => leaving(&ctx).is_empty() || ctx.hand_size(ctx.me) < 3,
            SPIRITS_INVITATION | BEGONE_KNAVE => ctx.my_turn() && !(code == SPIRITS_INVITATION && !before_battle(t) && !leaving(&ctx).is_empty() && !ctx.monsters(ctx.opp).is_empty()),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let twice = ctx.count_in(ctx.me, Location::Hand, code) >= 2;
        Some(match code {
            YAKSHA => 2100,
            ASURA_PRIEST => 1900,
            IZANAMI => if twice { 700 } else { 1300 },
            IZANAGI => 2000,
            MAHARAGHI => 600,
            GUNDARI => 800,
            YAMATO => 1500,
            DARK_DUST_SPIRIT => 1200,
            BIRDMAN => 1500,
            STEALTH_BIRD | GOLEM_SENTRY => 1500,
            PENGUIN_SOLDIER => 1700,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !matches!(t.decision.kind, DecisionKind::Idle) {
            return None;
        }
        let fight = before_battle(t);
        let theirs = ctx.monsters(ctx.opp);
        // Those that lie there first: who they send home stops no attack.
        for code in TURNERS.into_iter().chain(FLIPS) {
            if turns(&ctx, code) {
                if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && card_of(t, c) == Some(code) && t.view(c).is_some_and(|v| !v.position.face_up)) {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = t.activate(BOOK_OF_TAIYOU) {
            let down = ctx.monsters(ctx.me).into_iter().find(|c| !c.position.face_up && one_of(&ctx, c, &FLIPS) && c.code.is_some_and(|k| turns(&ctx, ctx.canonical(k))));
            if let Some(down) = down {
                return t.pick_targeting(i, vec![down.at]);
            }
        }
        for code in TURNERS {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        // Their Set card before the attack.
        let attackers = faces(&ctx, ctx.me).iter().any(|c| ctx.can_attack(c) && c.attack >= 1300) || !ctx.obs.summon_used;
        if let (Some(i), true) = (t.activate(SPIRITUALISM), fight && attackers) {
            if let Some(c) = ctx.set_backrow(ctx.opp).into_iter().max_by_key(|c| ctx.threat(c)) {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        // One Type in the Graveyard: every monster of it is 800 larger.
        if let Some(i) = t.activate_from(SOLIDARITY, Location::Hand) {
            let races: Vec<u32> = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).is_monster()).map(|c| ctx.view_data(c).race).collect();
            if races.windows(2).all(|w| w[0] == w[1]) {
                return t.pick(i);
            }
        }
        let going = leaving(&ctx);
        // Where nobody has to go she still saves one from a lost battle.
        let kept: Vec<&CardView> = faces(&ctx, ctx.me).into_iter().filter(|c| one_of(&ctx, c, &SPIRITS)).collect();
        if let (Some(i), Some(c)) = (t.activate(MIRROR_OF_YATA), going.iter().max_by_key(|c| c.attack).or(kept.iter().max_by_key(|c| c.attack))) {
            return t.pick_targeting(i, vec![c.at]);
        }
        // A Spirit goes home from their side to our hand: what they give stays.
        if let (Some(i), Some(c)) = (t.activate(CREATURE_SWAP), going.iter().min_by_key(|c| c.attack)) {
            let least = theirs.iter().map(|c| ctx.threat(c)).min().unwrap_or(0);
            if (!fight || theirs.len() == 1 && ctx.opp_best_attack() >= c.attack) && least >= 1300 {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        if !fight {
            if let Some(i) = t.activate(SPIRITS_INVITATION) {
                return t.pick(i);
            }
            if let (Some(i), Some(c)) = (t.activate_from(BIRDMAN, Location::Hand), going.iter().max_by_key(|c| !ctx.can_attack(c))) {
                return t.pick_targeting(i, vec![c.at]);
            }
        }
        None
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match card_of(t, c)? {
            // He is paid with a Spirit of the hand, never with the last one.
            IZANAGI => Some(spirits_in(&ctx, ctx.hand()) >= 2 || ctx.in_hand(IZANAMI) || ctx.monsters(ctx.me).is_empty() && spirits_in(&ctx, ctx.hand()) >= 1),
            YAMATO => Some(true),
            _ => None,
        }
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let up = c.kind == ChoiceKind::NormalSummon;
        let theirs = ctx.monsters(ctx.opp);
        let n = theirs.len();
        let beaten = |attack: i32| theirs.iter().filter(|c| ctx.battle_stat(c) < attack).count();
        let empty = ctx.monsters(ctx.me).is_empty();
        let lent = ctx.face_up_on_field(ctx.me, SOLIDARITY) as i32 * 800;
        Some(match code {
            YAKSHA if up => Some(1900.0 + if ctx.spell_traps(ctx.opp).is_empty() { 0.0 } else { 450.0 }),
            ASURA_PRIEST if up => Some(1600.0 + 400.0 * beaten(1700 + lent).min(3) as f64),
            IZANAMI if up => (spirits_in(&ctx, ctx.graveyard(ctx.me)) >= 1 && ctx.hand_size(ctx.me) >= 3).then_some(2050.0),
            GUNDARI if up => faces(&ctx, ctx.opp).iter().any(|c| ctx.view_data(c).is(types::SYNCHRO)).then_some(2400.0),
            DARK_DUST_SPIRIT if up => {
                let sum = |p: u8| faces(&ctx, p).iter().map(|c| ctx.threat(c)).sum::<i32>();
                (sum(ctx.opp) - sum(ctx.me) >= 1500).then_some(2500.0)
            }
            MAHARAGHI if up => None,
            // Set, a Spirit stays until he is turned.
            IZANAMI => empty.then_some(1250.0),
            MAHARAGHI => empty.then_some(1150.0),
            YAKSHA | ASURA_PRIEST | GUNDARI | DARK_DUST_SPIRIT => None,
            KELBEK if !up => empty.then_some(1550.0),
            GELLENDUO if !up => empty.then_some(1450.0),
            // Gellenduo is both of his Tributes.
            ARCHLORD_KRISTYA if up => faces(&ctx, ctx.me).iter().any(|c| ctx.is(c, GELLENDUO)).then_some(3400.0),
            BYSER_SHOCK if up => (ctx.set_backrow(ctx.opp).len() >= 2).then_some(2300.0),
            BYSER_SHOCK => None,
            SONIC_SHOOTER if up => Some(if ctx.spell_traps(ctx.opp).is_empty() { 1900.0 } else { 900.0 }),
            BIRDMAN if up => Some(700.0),
            PENGUIN_SOLDIER | HANE_HANE | DARK_CAT | MYSTERIOUS_GUARD | SNOWMAN_EATER | STEALTH_BIRD | GOLEM_SENTRY | MORPHING_JAR | TORNADO_BIRD if up => None,
            PENGUIN_SOLDIER => Some(if n >= 1 { 1900.0 } else { 1600.0 }),
            GOLEM_SENTRY => Some(if n >= 1 { 1850.0 } else { 1700.0 }),
            STEALTH_BIRD => Some(1750.0),
            SNOWMAN_EATER => Some(1720.0),
            HANE_HANE => Some(if n >= 1 { 1500.0 } else { 1200.0 }),
            DARK_CAT => Some(if n >= 2 { 1950.0 } else { 900.0 }),
            MYSTERIOUS_GUARD => Some(if n >= 1 { 1550.0 } else { 1100.0 }),
            MORPHING_JAR => Some(if ctx.hand_size(ctx.me) <= 3 { 1800.0 } else { 500.0 }),
            TORNADO_BIRD => Some(1000.0),
            GUARDIAN_SPHINX if up => None,
            GUARDIAN_SPHINX => {
                // A flip monster that has done its work is his Tribute.
                let used = faces(&ctx, ctx.me).iter().any(|c| one_of(&ctx, c, &FLIPS));
                used.then_some(2200.0)
            }
            WARWOLF if up => Some(if n == 0 && before_battle(t) { 2600.0 } else if beaten(2000) > 0 { 2000.0 } else { 1300.0 }),
            _ => return None,
        })
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = t.ctx;
        card.position.face_up && !one_of(&ctx, card, &TURNERS) || !card.position.face_up && !one_of(&ctx, card, &TURNERS) && !one_of(&ctx, card, &FLIPS) && !one_of(&ctx, card, &SPIRITS)
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Sonic Shooter goes past their monsters.
        if !ctx.monsters(ctx.opp).is_empty() {
            let past = t.find_where(|c| c.kind == ChoiceKind::Attack && c.card.is_some_and(|m| m.value == 1) && card_of(t, c) == Some(SONIC_SHOOTER));
            if let Some(i) = past {
                return t.pick_targeting(i, Vec::new());
            }
        }
        None
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        if attacker.negated {
            return None;
        }
        match attacker.code.map(|k| ctx.canonical(k))? {
            GUNDARI if target.position.face_up && ctx.view_data(target).is(types::SYNCHRO) => Some(Outcome::Bounce),
            MIST_VALLEY_SOLDIER if target.position.face_up && !target.position.attack && target.defense >= attacker.attack => Some(Outcome::Bounce),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        Some(match card_of(t, t.choice(index))? {
            BEGONE_KNAVE => {
                let hit = ctx.incoming_attack().is_some_and(|(a, target)| target.is_none() && a.attack >= 1000);
                if hit { Response::new(45.0) } else { Response::no() }
            }
            // In their turn, once somebody stands there to be sent home or attacks.
            DESERT_SUNLIGHT => {
                let asleep = ctx.monsters(ctx.me).into_iter().filter(|c| !c.position.face_up && one_of(&ctx, c, &FLIPS)).filter(|c| c.code.is_some_and(|k| turns(&ctx, ctx.canonical(k)))).count();
                let late = ctx.incoming_attack().is_some() || ctx.phase() == Some(Phase::End);
                if asleep > 0 && !ctx.my_turn() && (late || asleep > 1) { Response::new(60.0) } else { Response::no() }
            }
            SPIRITS_INVITATION => Response::no(),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let hint = t.decision.hint;
        let mine = m.at.controller == ctx.me;
        let view = ctx.card(m.at);
        let code = m.code.map(|c| ctx.canonical(c));
        let spirit = code.is_some_and(|k| SPIRITS.contains(&k));
        match (asker(t), hint) {
            (Some(CREATURE_SWAP), _) if mine && m.at.location == Location::MonsterZone => {
                let c = view?;
                Some(if spirit && c.position.face_up { 5000.0 } else { -ctx.threat(c) as f64 })
            }
            (_, Hint::ReturnToHand) => {
                let c = view?;
                if !mine {
                    return Some(sent_home(&ctx, c));
                }
                let home: i32 = match code? {
                    _ if spirit && c.position.face_up && !ctx.can_attack(c) => 5000,
                    k if FLIPS.contains(&k) && c.position.face_up => 4000,
                    FALCON | IZANAGI | BIRDMAN => -4000,
                    _ if m.at.location == Location::SpellTrapZone => if c.position.face_up { 800 } else { 1500 },
                    _ => -c.attack,
                };
                // Among theirs, one of ours only where it must be.
                let forced = t.decision.choices.iter().filter_map(|x| x.at()).all(|a: CardRef| a.controller == ctx.me);
                Some(home as f64 - if forced { 0.0 } else { 9000.0 })
            }
            (Some(IZANAGI) | None, Hint::Banish) if mine && m.at.location == Location::Hand => Some(match code? {
                IZANAMI => 1000.0,
                MAHARAGHI | GUNDARI => 1200.0,
                k if ctx.count_in(ctx.me, Location::Hand, k) >= 2 => 900.0,
                ASURA_PRIEST => 500.0,
                _ => 100.0,
            }),
            (Some(IZANAMI), Hint::AddToHand) if mine => Some(match code? {
                YAKSHA => 2500.0,
                ASURA_PRIEST => 2300.0,
                k => ctx.data(k).attack as f64,
            }),
            (_, Hint::Release | Hint::Tribute) if mine => {
                let c = view?;
                let used = c.position.face_up && (one_of(&ctx, c, &FLIPS) || ctx.is(c, GELLENDUO) && ctx.in_hand(ARCHLORD_KRISTYA));
                Some(if used { 3000.0 } else { -(c.attack.max(ctx.view_data(c).attack) as f64) - if one_of(&ctx, c, &TURNERS) { 1500.0 } else { 0.0 } })
            }
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        let code = t.decision.subject.map(|c| ctx.canonical(c))?;
        match code {
            // Izanagi or the Mirror lets a Spirit stay.
            _ if SPIRITS.contains(&code) && ctx.phase() == Some(Phase::End) => Some(false),
            SPIRITS_INVITATION => Some(ctx.my_lp() > 1500),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        t.ctx.data(code).is_trap().then_some(true)
    }
}
