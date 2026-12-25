//! Archfiends: Fiends of Level 4 with 1900 to 2100 ATK whose strength has a
//! price, and the cards that take the price away.
//!
//! Pandemonium comes first: nothing is paid, General stays, and Mist
//! Archfiend, Summoned without a Tribute, attacks for 2400 and fetches the
//! next attacker as he goes.  Under Skill Drain he stays instead.  The
//! monster taken by Falling Down attacks before it is Tributed, tokens and
//! what has fought pay for Gofer, Caius and the Skull, and Soul Exchange waits
//! until one of them is in the hand.  Neosphere comes whenever they attack a
//! field with a Fiend on it.

use ygo_policies::agent::{value, Response, Strategy, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Phase};

const ARCHFIEND: u16 = 0x45;

const GENERAL: u32 = 48675364;
const TERRORKING: u32 = 35975813;
const DESROOK: u32 = 72192100;
const INFERNALQUEEN: u32 = 8581705;
const SHADOWKNIGHT: u32 = 9603356;
const DARKBISHOP: u32 = 35798491;
const SOLDIER: u32 = 49881766;
const MIST: u32 = 28601770;
const SKULL: u32 = 61370518;
const GILFER: u32 = 50287060;
const MAD: u32 = 94664694;
const ORC: u32 = 73698349;
const SKYBLASTER: u32 = 12958919;
const SQUIRMER: u32 = 48343627;
const GOFER: u32 = 41224658;
const CAIUS: u32 = 9748752;
const NEOSPHERE: u32 = 60417395;
const FALLING_DOWN: u32 = 32919136;
const GORZ: u32 = 44330098;
const FADER: u32 = 19665973;
const SUMMONED_SKULL: u32 = 70781052;
const PATROL: u32 = 13521194;
const APE: u32 = 41098335;
const RED_EYES: u32 = 74677422;
const VICE: u32 = 54343893;
const KNIGHT: u32 = 28985331;
const PLAGUESPREADER: u32 = 33420078;
const HIGHLANDER: u32 = 75326861;

const PANDEMONIUM: u32 = 94585852;
const TERRAFORMING: u32 = 73628505;
const SOUL_EXCHANGE: u32 = 68005187;
const MAKIU: u32 = 27827272;
const HIDDEN_SOLDIERS: u32 = 2047519;
const SKILL_DRAIN: u32 = 82732705;
const JUSTI_BREAK: u32 = 62271284;
const BARK: u32 = 41925941;
const CREATURE_SWAP: u32 = 31036355;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |code| ctx.canonical(code))
}

fn hand_has(ctx: &Ctx, pred: impl Fn(u32) -> bool) -> bool {
    ctx.hand().iter().any(|c| pred(code_of(ctx, c)))
}

/// The large Fiends that come for one Tribute.
fn lord(code: u32) -> bool {
    matches!(code, SKULL | GILFER | GOFER | CAIUS)
}

fn pandemonium(ctx: &Ctx) -> bool {
    ctx.face_up_on_field(ctx.me, PANDEMONIUM) || ctx.face_up_on_field(ctx.opp, PANDEMONIUM)
}

/// Mist Archfiend may come for nothing: his end is a search, or does not come.
fn mist_is_free(ctx: &Ctx) -> bool {
    pandemonium(ctx) || ctx.effects_drained()
}

/// Without an Archfiend card of ours, face-up, Falling Down destroys itself.
fn archfiend_stands(ctx: &Ctx) -> bool {
    let cards = ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me));
    cards.filter(|c| c.position.face_up && c.code.is_some()).any(|c| ctx.view_data(c).in_set(0x45))
}

/// A monster of theirs that we hold: none of our lists plays it.
fn taken(ctx: &Ctx, card: &CardView) -> bool {
    let data = ctx.view_data(card);
    let known = matches!(code_of(ctx, card), 0 | APE | RED_EYES | VICE | KNIGHT | PLAGUESPREADER);
    !(known || data.race & races::FIEND != 0 || data.is(types::TOKEN) || data.is_extra())
}

/// What we lose with this monster when it is Tributed.
fn body_cost(t: &Turn, card: &CardView) -> f64 {
    let ctx = t.ctx;
    let data = ctx.view_data(card);
    let fought = !ctx.main1() || !ctx.can_attack(card);
    if data.is(types::TOKEN) {
        return 0.0;
    }
    if taken(&ctx, card) {
        return if fought { -600.0 } else { 300.0 };
    }
    let attack = card.attack.max(data.attack).max(0) as f64;
    match code_of(&ctx, card) {
        FADER => 0.0,
        SKYBLASTER => 500.0,
        // He falls at the end of the turn anyway.
        MIST if !mist_is_free(&ctx) => 200.0,
        _ if fought || ctx.opp_best_attack() > card.attack => attack * 0.6,
        _ => attack,
    }
}

fn cheapest(t: &Turn) -> Option<f64> {
    t.ctx.monsters(t.ctx.me).iter().map(|c| body_cost(t, c)).reduce(f64::min)
}

/// What a large Fiend does as he arrives, or in the same turn.
fn arrival(ctx: &Ctx, code: u32) -> f64 {
    let threats = |by: u32, destroys: bool, monsters: bool| {
        let backrow = if monsters { Vec::new() } else { ctx.spell_traps(ctx.opp) };
        let mut all: Vec<f64> = ctx
            .monsters(ctx.opp)
            .into_iter()
            .chain(backrow)
            .filter(|c| ctx.reaches(c, by, true, destroys))
            .map(|c| ctx.threat(c) as f64)
            .collect();
        all.sort_by(|a, b| b.total_cmp(a));
        all
    };
    if ctx.effects_drained() {
        return 0.0;
    }
    match code {
        GOFER => threats(GOFER, true, true).iter().take(2).sum::<f64>() * 0.8,
        CAIUS => threats(CAIUS, false, false).first().copied().unwrap_or(-2000.0),
        SKULL => if pandemonium(ctx) { 200.0 } else { -200.0 },
        GILFER => 200.0,
        _ => 0.0,
    }
}

/// A large Fiend over the least of our monsters: what we have after it.
fn worth_now(t: &Turn, code: u32) -> Option<f64> {
    Some(t.ctx.data(code).attack as f64 + arrival(&t.ctx, code) - cheapest(t)?)
}

/// The gap a monster of ours in this battle is short of, when it is.
fn short_by(ctx: &Ctx) -> Option<i32> {
    let (attacker, target) = (ctx.battle_attacker()?, ctx.battle_target()?);
    let (ours, theirs) = if attacker.at.controller == ctx.me { (attacker, target) } else { (target, attacker) };
    let own = if ours.position.attack { ours.attack } else { ours.defense };
    let gap = ctx.battle_stat(theirs) - own;
    (ours.position.attack && gap >= 0).then_some(gap)
}

impl Pilot {
    /// Soul Exchange is the Tribute of a Fiend that waits in the hand.
    fn exchange<'a>(&self, t: &Turn<'a>) -> Option<&'a CardView> {
        let ctx = t.ctx;
        let ready = !ctx.obs.summon_used && hand_has(&ctx, |c| lord(c) || c == MIST);
        let best = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, SOUL_EXCHANGE, true, false)).max_by_key(|c| ctx.threat(c))?;
        (ready && ctx.threat(best) >= 1500).then_some(best)
    }

    /// The taken monster, or what else can still attack, does so first: it is
    /// Tributed in Main Phase 2.
    fn tribute_later(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        ctx.main1()
            && t.has(ChoiceKind::EnterBattle)
            && ctx.obs.turn > 1
            && ctx.attack_locks().is_empty()
            && hand_has(&ctx, lord)
            && ctx.monsters(ctx.me).iter().any(|c| taken(&ctx, c) && ctx.can_attack(c))
            && !ctx.monsters(ctx.me).iter().any(|c| ctx.view_data(c).is(types::TOKEN))
    }

    /// Which Archfiend is wanted from the Deck.
    fn wanted(&self, ctx: &Ctx, code: u32) -> Option<f64> {
        let archfiend = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).in_set(ARCHFIEND));
        let spare = |code: u32, first: f64, again: f64| if ctx.in_hand(code) { again } else { first };
        Some(match code {
            GENERAL if pandemonium(ctx) => spare(code, 3300.0, 2300.0),
            GENERAL if !ctx.in_hand(PANDEMONIUM) => spare(code, 3200.0, 500.0),
            GENERAL => 700.0,
            MIST if mist_is_free(ctx) => spare(code, 3500.0, 2600.0),
            MIST => 1500.0,
            TERRORKING => spare(code, if archfiend { 3100.0 } else { 2200.0 }, 1200.0),
            SOLDIER => spare(code, 2900.0, 2000.0),
            SHADOWKNIGHT => 2400.0,
            SKULL => 1800.0,
            DESROOK => if ctx.face_up_on_field(ctx.me, TERRORKING) || ctx.in_hand(TERRORKING) { spare(code, 2500.0, 900.0) } else { 1100.0 },
            INFERNALQUEEN | DARKBISHOP => 800.0,
            _ => return None,
        })
    }
}

impl Strategy for Pilot {
    fn flips_for_synchro(&self) -> bool {
        true
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let copies = || ctx.count_in(ctx.me, Location::Hand, code) + usize::from(ctx.face_up_on_field(ctx.me, code));
        Some(match code {
            PANDEMONIUM => if copies() > 1 { 100 } else { 2200 },
            TERRAFORMING => if copies() > 1 || ctx.in_hand(PANDEMONIUM) || ctx.face_up_on_field(ctx.me, PANDEMONIUM) { 150 } else { 1900 },
            GENERAL => if pandemonium(ctx) { 2100 } else { 1100 },
            MIST => if mist_is_free(ctx) { 2400 } else { 1300 },
            GOFER => 2500,
            CAIUS => 2500,
            NEOSPHERE => 2600,
            GORZ => 2400,
            SKYBLASTER => 1600,
            SQUIRMER => 1100,
            DESROOK => 1000,
            INFERNALQUEEN | DARKBISHOP => 700,
            SOUL_EXCHANGE => 1300,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        let hand = choice.at().is_some_and(|at| at.location == Location::Hand);
        match (choice.kind, code) {
            (ChoiceKind::Activate | ChoiceKind::SetSpellTrap, PANDEMONIUM) => hand && ctx.face_up_on_field(ctx.me, PANDEMONIUM),
            (ChoiceKind::Activate, GENERAL | TERRAFORMING) => {
                hand && (ctx.in_hand(PANDEMONIUM) || ctx.face_up_on_field(ctx.me, PANDEMONIUM))
            }
            (ChoiceKind::Activate, SOUL_EXCHANGE) => self.exchange(t).is_none(),
            (ChoiceKind::Activate, FALLING_DOWN) => !archfiend_stands(&ctx),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [PANDEMONIUM, TERRAFORMING, GENERAL] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(GOFER, Location::MonsterZone) {
            let mut prey: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, GOFER, true, true)).collect();
            prey.sort_by_key(|c| -ctx.threat(c));
            if !prey.is_empty() {
                return t.pick_targeting(i, prey.iter().take(2).map(|c| c.at).collect());
            }
        }
        if let Some(best) = self.exchange(t) {
            if let Some(i) = t.activate(SOUL_EXCHANGE) {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        // The mist costs the attack of the turn: for what the Skull does not
        // beat alone, or for several at once.
        if let Some(i) = t.activate(MAKIU) {
            let skull = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.is(c, SUMMONED_SKULL) && c.position.face_up).map(|c| (c.attack, c.at)).max_by_key(|c| c.0);
            if let Some((attack, at)) = skull {
                let gone: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.defense <= attack || !c.known()).collect();
                let worth: i32 = gone.iter().map(|c| ctx.threat(c)).sum();
                if worth >= 2000 && (gone.len() >= 2 || ctx.opp_best_attack() >= attack) {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        // A Tuner out of the hand and the Normal Summon make a Synchro.
        if !ctx.obs.summon_used {
            if let Some(i) = t.activate_from(PATROL, Location::Graveyard) {
                let tuner = hand_has(&ctx, |c| ctx.data(c).is_tuner());
                let other = hand_has(&ctx, |c| ctx.data(c).is_monster() && !ctx.data(c).is_tuner() && ctx.data(c).tributes() == 0);
                if tuner && other {
                    return t.pick(i);
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let threat = ctx.opp_best_attack();
        let open = ctx.monsters(ctx.opp).is_empty();
        let court = pandemonium(&ctx);
        if self.tribute_later(t) {
            return Some(None);
        }
        // The Archfiend first, then the monster in his way changes sides.
        let falls = || {
            let prey = ctx.monsters(ctx.opp).into_iter().any(|c| c.position.face_up && ctx.reaches(c, FALLING_DOWN, true, false) && ctx.threat(c) >= 1900);
            prey && ctx.in_hand(FALLING_DOWN) && !archfiend_stands(&ctx)
        };
        if up && ctx.data(code).tributes() == 0 && ctx.data(code).in_set(0x45) && !matches!(code, GENERAL | MIST | DESROOK) && falls() {
            return Some(Some(3700.0 + ctx.data(code).attack.max(0) as f64 / 10.0));
        }
        if lord(code) {
            if t.memory.activated.contains(&SOUL_EXCHANGE) {
                return Some(up.then(|| 9000.0 + arrival(&ctx, code)));
            }
            return Some(worth_now(t, code).filter(|worth| up && *worth >= 2000.0).map(|worth| 2000.0 + worth));
        }
        Some(match code {
            MIST if !up => None,
            MIST if mist_is_free(&ctx) => Some(3600.0),
            MIST => {
                let over = cheapest(t).filter(|cost| *cost <= 700.0).map(|cost| 3000.0 - cost);
                let ends = open && ctx.main1() && ctx.obs.turn > 1 && 2400 >= ctx.opp_lp();
                let others = hand_has(&ctx, |c| matches!(c, SOLDIER | MAD | ORC | APE | SHADOWKNIGHT));
                let beats = ctx.obs.turn > 1 && ctx.main1() && ctx.my_lp() > 3000 && threat < 2400 && threat >= if others { 1900 } else { 1000 };
                over.or(if ends { Some(5000.0) } else if beats { Some(2500.0) } else { None })
            }
            GENERAL if up => (court || open && ctx.opp_lp() <= 2100 && ctx.obs.turn > 1).then_some(3300.0),
            GENERAL => None,
            TERRORKING if up => Some(if court || ctx.my_lp() >= 4000 { 3200.0 } else { 2100.0 }),
            TERRORKING => None,
            SHADOWKNIGHT if up => Some(if court { 2800.0 } else { 2300.0 }),
            DESROOK if up => None,
            DESROOK => (!ctx.in_hand(TERRORKING) && !ctx.face_up_on_field(ctx.me, TERRORKING)).then_some(1300.0),
            INFERNALQUEEN if up => (court && open).then_some(900.0),
            DARKBISHOP | INFERNALQUEEN => (!up && !open).then_some(700.0),
            SKYBLASTER if up => {
                let ready = hand_has(&ctx, |c| lord(c) || c == CREATURE_SWAP);
                (ctx.free_monster_zones(ctx.me) >= 2).then_some(if ready { 3400.0 } else { 2500.0 })
            }
            SQUIRMER => (!up && !open).then_some(2300.0),
            GORZ | FADER | NEOSPHERE => None,
            _ => return None,
        })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let hand = choice.at().is_some_and(|at| at.location == Location::Hand);
        Some(match code {
            NEOSPHERE if hand => Response::new(96.0),
            DESROOK if hand => Response::new(115.0),
            PANDEMONIUM => Response::new(120.0),
            // Their Normal Summon: our attacker stands before their attack.
            HIDDEN_SOLDIERS => {
                let best = ctx.hand().iter().map(|c| ctx.view_data(c)).filter(|d| d.is_monster() && d.tributes() == 0).map(|d| d.attack).max().unwrap_or(0);
                if best >= 1500 && !t.own_top() { Response::new(60.0) } else { Response::no() }
            }
            BARK => match short_by(&ctx) {
                Some(gap) if gap + 100 <= 1500 && ctx.my_lp() > gap + 1100 => Response::new(85.0),
                _ => Response::no(),
            },
            JUSTI_BREAK => {
                let normal = |c: &CardView| ctx.view_data(c).is(types::NORMAL) && c.position.attack && c.position.face_up;
                let theirs: i32 = ctx.monsters(ctx.opp).iter().filter(|c| !normal(c)).map(|c| ctx.threat(c)).sum();
                let ours: i32 = ctx.monsters(ctx.me).iter().filter(|c| !normal(c)).map(|c| value(self, &ctx, None, Some(c))).sum();
                if theirs > ours + 800 { Response::new(90.0) } else { Response::no() }
            }
            // Mist Archfiend is not destroyed when his effect is switched off
            // before it resolves.
            SKILL_DRAIN if ctx.my_turn() && ctx.my_lp() > 1500 && !ctx.effects_drained() => {
                let mist = ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, MIST) && c.position.face_up);
                let late = ctx.phase() == Some(Phase::End);
                if mist && late { Response::new(125.0) } else { return None }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let hint = t.decision.hint;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        if member.at.controller != ctx.me {
            // The monster Soul Exchange named is the Tribute.
            return matches!(hint, Hint::Tribute | Hint::Release).then_some(9000.0);
        }
        let code = ctx.canonical(member.code?);
        match (hint, member.at.location) {
            (Hint::Tribute | Hint::Release, Location::MonsterZone) => Some(-body_cost(t, ctx.card(member.at)?) - 700.0),
            (Hint::AddToHand, Location::Deck) => self.wanted(&ctx, code),
            (Hint::SpecialSummon, Location::Hand) if source == Some(PATROL) => {
                let tuner = ctx.data(code).is_tuner();
                Some(ctx.data(code).attack as f64 + if tuner { 3000.0 } else { 0.0 })
            }
            (Hint::SpecialSummon, Location::Hand) if source == Some(HIDDEN_SOLDIERS) => {
                Some(ctx.data(code).attack as f64 + if code == TERRORKING { 300.0 } else { 0.0 })
            }
            _ => None,
        }
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        t.decision.hint == Hint::Destroy && t.memory.last_activated.map(|c| t.ctx.canonical(c)) == Some(GOFER)
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        if ctx.canonical(choice.code()?) != HIGHLANDER {
            return None;
        }
        // Under him nobody Synchro Summons, we neither: not beside a Tuner
        // that makes another one next.
        let more = ctx.monsters(ctx.me).len() >= 3 && ctx.monsters(ctx.me).iter().filter(|c| ctx.view_data(c).is_tuner()).count() >= 2;
        let theirs = ctx.graveyard(ctx.opp).iter().chain(ctx.monsters(ctx.opp).iter()).any(|c| c.code.is_some() && ctx.view_data(c).is(types::SYNCHRO | types::TUNER));
        Some(Some(if more { 1500.0 } else if theirs { 3100.0 } else { 2750.0 }))
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let free = (MIST as u64) << 20;
        let (i, _) = t.choices().find(|(_, c)| c.description == free)?;
        let cheap = cheapest(t).is_some_and(|cost| cost <= 700.0);
        if mist_is_free(&t.ctx) || !cheap {
            return Some(i);
        }
        t.choices().find(|(_, c)| c.description != free).map(|(i, _)| i)
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        if t.memory.last_activated.map(|c| ctx.canonical(c)) != Some(BARK) {
            return None;
        }
        let gap = short_by(&ctx)?;
        t.choices().filter(|(_, c)| c.description as i32 > gap).min_by_key(|(_, c)| c.description).map(|(i, _)| i)
    }
}
