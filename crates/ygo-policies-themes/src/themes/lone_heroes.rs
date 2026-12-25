//! Lone heroes: Elemental HEROes that never fuse.
//!
//! Every list searches Stratos first, who searches again; what comes after
//! him is the HERO the hand is waiting for ([`Pilot::fetch`]): the one whose
//! own card is held, Bladedge once Necroshade lies in the Graveyard, Knospe
//! once a partner stands, Alius otherwise. Then the list's own engine:
//! Skyscraper under which each of them attacks something bigger; Prisma who
//! buries Necroshade or Neos for a Summon without Tributes or O - Oversoul;
//! the four letters for Hero Flash!!, after which all Normal HEROes attack
//! directly; three Hero Kids in the opponent's End Phase and a Tuner next
//! turn; Knospe attacking past everything behind a partner. Alius is never
//! Summoned a second time: he would only lose what makes him useful.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{staples, tactics};
use crate::common::battle::before_battle;
use crate::common::heroes::{count, elemental, normal_hero};
use crate::common::naturia::denies;
use crate::common::synchro::{best_synchro, bodies, synchro_value, Body, Synchro};

const STRATOS: u32 = 40044918;
const ALIUS: u32 = 69884162;
const WILDHEART: u32 = 86188410;
const SPARKMAN: u32 = 20721928;
const CLAYMAN: u32 = 84327329;
const CAPTAIN_GOLD: u32 = 80908502;
const AVIAN: u32 = 21844576;
const OCEAN: u32 = 37195861;
const HONEST: u32 = 37742478;
const EMERGENCY_CALL: u32 = 213326;
const REINFORCEMENT: u32 = 32807846;
const WARRIOR_RETURNING: u32 = 95281259;
const OVERSOUL: u32 = 63703130;
const RIGHTEOUS_JUSTICE: u32 = 37318031;
const HEATED_HEART: u32 = 74825788;
const HERO_FLASH: u32 = 191749;
const SKYSCRAPER: u32 = 63035430;
const CYCLONE_BOOMERANG: u32 = 29612557;
const SPARK_BLASTER: u32 = 97362768;
const HERO_HEART: u32 = 67951831;
const CLAY_CHARGE: u32 = 22479888;
const FEATHER_WIND: u32 = 71060915;
const HERO_BLAST: u32 = 37412656;
const HERO_SIGNAL: u32 = 22020907;
const HERO_BARRIER: u32 = 44676200;
const BLADEDGE: u32 = 59793705;
const NECROSHADE: u32 = 89252153;
const PRISMA: u32 = 89312388;
const BUBBLEMAN: u32 = 79979666;
const BUBBLE_SHUFFLE: u32 = 61968753;
const GEMINI_SPARK: u32 = 33846209;
const HERO_COUNTERATTACK: u32 = 19024706;
const EDGE_HAMMER: u32 = 84361420;
const DARK_CORE: u32 = 70231910;
const NEOS: u32 = 89943723;
const DIAMOND_DUDE: u32 = 13093792;
const HERO_MASK: u32 = 75141056;
const BIRTHRIGHT: u32 = 35539880;
const MONSTER_REBORN: u32 = 83764718;
const HERO_KID: u32 = 32679370;
const MARAUDING_CAPTAIN: u32 = 2460565;
const TUNE_WARRIOR: u32 = 74093656;
const ATTACK_GAINER: u32 = 31175914;
const GIANT_RAT: u32 = 97017120;
const GILFORD: u32 = 36354007;
const REINFORCE_TRUTH: u32 = 10118318;
const KID_GUARD: u32 = 10759529;
const MIRACLE_KIDS: u32 = 55985014;
const GRACEFUL_REVIVAL: u32 = 98273947;
const UNITED_WE_STAND: u32 = 56747793;
const KNOSPE: u32 = 62107981;
const POISON_ROSE: u32 = 51085303;
const EXILED_FORCE: u32 = 74131780;
const A_HERO_LIVES: u32 = 8949584;
const GAIA_POWER: u32 = 56594520;
const TERRAFORMING: u32 = 73628505;
const ROSE_BUD: u32 = 25090294;
const ROBBIN_GOBLIN: u32 = 88279736;
const ELEMENTAL_RECHARGE: u32 = 36586443;
const NECROID_SHAMAN: u32 = 81003500;
const RAINBOW_NEOS: u32 = 86346643;
const SHINING_FLARE_WINGMAN: u32 = 25366484;
const SET_HERO: u16 = 0x8;

/// Cards written for one HERO alone.
const OWN: &[(u32, u32)] = &[(CYCLONE_BOOMERANG, WILDHEART), (SPARK_BLASTER, SPARKMAN), (CLAY_CHARGE, CLAYMAN), (FEATHER_WIND, AVIAN)];
/// What Hero Flash!! banishes.
const LETTERS: &[u32] = &[HEATED_HEART, EMERGENCY_CALL, RIGHTEOUS_JUSTICE, OVERSOUL];

#[derive(Clone, Default)]
pub struct Pilot {
    synchro: Option<Synchro>,
    /// Summons without a Tribute already had from the Necroshades.
    called: usize,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

/// Our face-up Elemental HEROes.
fn standing<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.code.map_or(false, |k| elemental(ctx, k))).collect()
}

/// In the hand, or Set on our field.
fn ready(ctx: &Ctx, code: u32) -> bool {
    ctx.in_hand(code) || ctx.count_in(ctx.me, Location::SpellTrapZone, code) > 0
}

/// Copies of a card of three we have not seen yet.
fn unseen(ctx: &Ctx, code: u32) -> usize {
    let seen: usize = [Location::Hand, Location::MonsterZone, Location::Graveyard, Location::Banished].into_iter().map(|l| ctx.count_in(ctx.me, l, code)).sum();
    3usize.saturating_sub(seen)
}

fn skyscraper(ctx: &Ctx) -> bool {
    [ctx.me, ctx.opp].into_iter().any(|p| ctx.face_up_on_field(p, SKYSCRAPER))
}

/// The ATK an Elemental HERO attacks this monster with.
fn lifted(ctx: &Ctx, attack: i32, target: &CardView) -> i32 {
    if skyscraper(ctx) && target.position.face_up && target.attack > attack { attack + 1000 } else { attack }
}

/// Would an attack with this ATK destroy it?
fn beats(ctx: &Ctx, attack: i32, target: &CardView) -> bool {
    lifted(ctx, attack, target) > ctx.battle_stat(target) && !ctx.battle_proof(target)
}

/// Their strongest monster that nothing of ours on the field beats.
fn unbeaten<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    let ours: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).collect();
    ctx.monsters(ctx.opp)
        .into_iter()
        .filter(|c| c.position.face_up && !ours.iter().any(|o| {
            let attack = if o.code.map_or(false, |k| elemental(ctx, k)) { lifted(ctx, o.attack, c) } else { o.attack };
            attack > ctx.battle_stat(c) && !ctx.battle_proof(c)
        }))
        .max_by_key(|c| ctx.threat(c))
}

impl Pilot {
    /// A Necroshade in the Graveyard that has not been answered yet.
    fn call(&self, ctx: &Ctx) -> bool {
        ctx.count_in(ctx.me, Location::Graveyard, NECROSHADE) > self.called
    }

    /// How much we want this monster in the hand now.
    fn fetch(&self, ctx: &Ctx, code: u32) -> f64 {
        let held = ctx.count_in(ctx.me, Location::Hand, code) as f64;
        let ours = standing(ctx).len();
        let in_hand = |f: &dyn Fn(u32) -> bool| ctx.hand_codes().iter().any(|c| f(ctx.canonical(*c)));
        let other_hero = ours > 0 || in_hand(&|c| c != KNOSPE && c != POISON_ROSE && elemental(ctx, c) && ctx.data(c).level <= 4);
        let big = in_hand(&|c| c == BLADEDGE || c == NEOS);
        let kids = ctx.count_in(ctx.me, Location::MonsterZone, HERO_KID);
        let tuner = in_hand(&|c| ctx.data(c).is_tuner()) || ctx.monsters(ctx.me).iter().any(|c| ctx.view_data(c).is_tuner());
        let mut score = match code {
            STRATOS => 6000.0,
            BLADEDGE if self.call(ctx) && !big => 5200.0,
            BLADEDGE | NEOS | NECROSHADE | POISON_ROSE => 300.0,
            KNOSPE if other_hero && ctx.count_in(ctx.me, Location::MonsterZone, KNOSPE) < 2 => 4200.0,
            KNOSPE => 1500.0,
            TUNE_WARRIOR if kids > 0 && !tuner => 6500.0,
            TUNE_WARRIOR => 2200.0,
            MARAUDING_CAPTAIN if ctx.in_hand(HERO_KID) && unseen(ctx, HERO_KID) > 0 => 6300.0,
            MARAUDING_CAPTAIN => 2300.0,
            HERO_KID | ATTACK_GAINER => 200.0,
            EXILED_FORCE => if unbeaten(ctx).map_or(false, |c| ctx.threat(c) >= 2200) { 5000.0 } else { 900.0 },
            ALIUS => 3000.0,
            PRISMA => 2700.0 + if self.buries(ctx) >= 2000.0 { 700.0 } else { 0.0 },
            DIAMOND_DUDE => if ctx.obs.turn <= 4 { 2500.0 } else { 1400.0 },
            CAPTAIN_GOLD if skyscraper(ctx) => 3200.0,
            CAPTAIN_GOLD if ctx.in_hand(SKYSCRAPER) => 2400.0,
            CAPTAIN_GOLD => 1800.0,
            BUBBLEMAN if ready(ctx, BUBBLE_SHUFFLE) && big => 4500.0,
            BUBBLEMAN if ctx.hand_size(ctx.me) == 0 => 2600.0,
            BUBBLEMAN => 700.0,
            WILDHEART => 2500.0,
            SPARKMAN => 2100.0,
            OCEAN => 2000.0,
            CLAYMAN => 1500.0,
            AVIAN => 600.0,
            _ => ctx.data(code).attack as f64,
        };
        let stands = ctx.count_in(ctx.me, Location::MonsterZone, code) > 0;
        if OWN.iter().any(|(own, who)| *who == code && ready(ctx, *own)) && held == 0.0 && !stands {
            score += if code == AVIAN { 600.0 } else { 1300.0 };
        }
        score - 1100.0 * held
    }

    /// What is best in the Graveyard: Necroshade for a Summon without
    /// Tributes, Neos for O - Oversoul.
    fn bury(&self, ctx: &Ctx, code: u32) -> f64 {
        let back = [OVERSOUL, MONSTER_REBORN, BIRTHRIGHT, HERO_BLAST].iter().filter(|c| ready(ctx, **c)).count() as f64;
        match code {
            NECROSHADE if !self.call(ctx) => 4000.0,
            NECROSHADE => 900.0,
            NEOS if ctx.count_in(ctx.me, Location::Graveyard, NEOS) == 0 => 2500.0 + 900.0 * back,
            NEOS => 1200.0,
            ALIUS => 1500.0,
            SPARKMAN => 1000.0 + 300.0 * back,
            BLADEDGE | POISON_ROSE => 800.0,
            _ => 100.0,
        }
    }

    /// The best of what Prisma or Hero Mask can bury now.
    fn buries(&self, ctx: &Ctx) -> f64 {
        let shows = |code: u32| ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, code));
        let left = |code: u32, copies: usize| [Location::Hand, Location::MonsterZone, Location::Graveyard, Location::Banished].into_iter().map(|l| ctx.count_in(ctx.me, l, code)).sum::<usize>() < copies;
        [(NECROID_SHAMAN, NECROSHADE, 2), (RAINBOW_NEOS, NEOS, 2), (SHINING_FLARE_WINGMAN, SPARKMAN, 2)]
            .iter()
            .filter(|(fusion, part, copies)| shows(*fusion) && left(*part, *copies))
            .map(|(_, part, _)| self.bury(ctx, *part))
            .fold(0.0, f64::max)
    }

    /// The Synchro Monster our field makes, with one more monster or as it
    /// stands.
    fn plan(&self, ctx: &Ctx, more: Option<u32>) -> Option<Synchro> {
        let mut pool = bodies(ctx);
        for body in &mut pool {
            if body.code == HERO_KID {
                body.cost = 150.0;
            }
        }
        if let Some(code) = more {
            pool.push(Body::new(ctx, code, 200.0 + 0.2 * ctx.data(code).attack as f64));
        }
        let ask = |chosen: &[Body]| more.is_none() || chosen.iter().any(|b| b.at.is_none());
        let value = |code: u32, used: &[Body]| {
            let weakens = used.iter().any(|b| b.code == ATTACK_GAINER) && ctx.opp_best_attack() >= 1000;
            Some(synchro_value(ctx, code, used) + if weakens { 500.0 } else { 0.0 })
        };
        best_synchro(ctx, &pool, &ask, &value).filter(|plan| plan.worth > 700.0)
    }

    /// As many Spells and Traps go as we have Elemental HEROes: theirs must
    /// be enough.
    fn justice(ctx: &Ctx) -> bool {
        let n = standing(ctx).len();
        let theirs = ctx.spell_traps(ctx.opp).len();
        n >= 1 && theirs >= n
    }

    /// 500 ATK that win a battle, or more damage when the letter is wanted.
    fn heated(t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        if !before_battle(t) {
            return None;
        }
        let ours: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).collect();
        let theirs = ctx.monsters(ctx.opp);
        let best = ours.iter().max_by_key(|c| c.attack)?;
        if theirs.is_empty() {
            let buried = LETTERS.iter().filter(|c| ctx.count_in(ctx.me, Location::Graveyard, **c) > 0).count();
            let letter = ctx.in_hand(HERO_FLASH) || buried >= 2 || best.attack + 500 >= ctx.opp_lp();
            return letter.then_some(best.at);
        }
        let won = theirs.iter().filter(|c| c.known() && !ours.iter().any(|o| beats(&ctx, o.attack, c))).filter_map(|c| {
            ours.iter().filter(|o| beats(&ctx, o.attack + 500, c)).min_by_key(|o| o.attack).map(|o| (ctx.threat(c), o.at))
        });
        won.max_by_key(|(threat, _)| *threat).map(|(_, at)| at)
    }

    /// Hero Heart under Skyscraper: half the ATK, 1000 more against what is
    /// bigger, twice.
    fn heart(t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        if !before_battle(t) || ctx.monsters(ctx.opp).len() < 2 {
            return None;
        }
        let ours: Vec<&CardView> = standing(&ctx).into_iter().filter(|c| ctx.can_attack(c)).collect();
        let theirs = ctx.monsters(ctx.opp);
        let alone = ours.len();
        ours.iter()
            .map(|o| (theirs.iter().filter(|c| c.position.face_up && beats(&ctx, o.attack / 2, c)).count(), o.at))
            .filter(|(wins, _)| *wins >= 2 && alone < theirs.len())
            .max_by_key(|(wins, _)| *wins)
            .map(|(_, at)| at)
    }

    /// Spark Blaster: a monster too strong as it stands is turned to the
    /// side we beat.
    fn spark(t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        if !before_battle(t) {
            return None;
        }
        let ours: Vec<i32> = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).collect();
        let best = ours.into_iter().max()?;
        ctx.monsters(ctx.opp)
            .into_iter()
            .filter(|c| c.position.face_up && !ctx.battle_proof(c) && !beats(&ctx, best, c))
            .filter(|c| if c.position.attack { c.defense < best } else { c.attack < best })
            .max_by_key(|c| ctx.threat(c))
            .map(|c| c.at)
    }

    /// Bubble Shuffle: Bubbleman makes place for a stronger HERO of the hand,
    /// who takes what was turned to Defense; Bladedge pierces it.
    fn shuffle(ctx: &Ctx, field: bool) -> Option<Vec<CardRef>> {
        let hero = ctx.hand().into_iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).filter(|c| elemental(ctx, *c) && !matches!(*c, BUBBLEMAN | POISON_ROSE | CAPTAIN_GOLD)).map(|c| ctx.data(c).attack).max().filter(|attack| *attack >= 1800)?;
        let man = ctx.monsters(ctx.me).into_iter().find(|c| ctx.is(c, BUBBLEMAN) && c.position.face_up && c.position.attack).map(|c| c.at);
        let strongest = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).map(|c| c.attack).max().unwrap_or(0);
        let target = ctx
            .monsters(ctx.opp)
            .into_iter()
            .filter(|c| c.position.face_up && c.position.attack && c.defense < hero && (hero >= 2500 || c.attack >= hero.max(strongest)))
            .max_by_key(|c| ctx.threat(c) - c.defense / 4)?;
        match man {
            Some(at) => Some(vec![at, target.at]),
            None => (!field).then(|| vec![target.at]),
        }
    }

    /// Diamond Dude's Spells and those of the hand that do their work in the
    /// Main Phase, whatever follows.
    fn free(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [EMERGENCY_CALL, REINFORCEMENT, HERO_FLASH, OVERSOUL, MONSTER_REBORN, DARK_CORE, RIGHTEOUS_JUSTICE] {
            if let Some(i) = t.activate_from(code, Location::Graveyard) {
                let good = match code {
                    RIGHTEOUS_JUSTICE => Self::justice(&ctx),
                    DARK_CORE => ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.threat(c) >= 1400),
                    _ => true,
                };
                if good {
                    return t.pick(i);
                }
            }
        }
        for code in [EMERGENCY_CALL, REINFORCEMENT] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        None
    }

    /// The Kid, or the HERO, that comes with Marauding Captain.
    fn brought(&self, ctx: &Ctx, code: u32) -> f64 {
        let data = ctx.data(code);
        match code {
            HERO_KID => if unseen(ctx, HERO_KID) > 0 { 6000.0 } else { 300.0 },
            STRATOS => 5500.0,
            KNOSPE => if standing(ctx).is_empty() { 700.0 } else { 4500.0 },
            HONEST | BUBBLEMAN | CAPTAIN_GOLD => 0.0,
            _ if data.is_tuner() => self.plan(ctx, Some(code)).map_or(data.attack as f64 * 0.8, |plan| 2600.0 + plan.worth),
            _ => data.attack.max(data.defense / 2) as f64,
        }
    }

    /// Hero Blast: back to the hand with a Normal HERO, and what is no
    /// stronger than he goes.
    fn blast(t: &Turn) -> Response {
        let ctx = t.ctx;
        let Some(hero) = ctx.graveyard(ctx.me).into_iter().filter(|c| c.code.map_or(false, |k| normal_hero(&ctx, k))).max_by_key(|c| ctx.view_data(c).attack) else { return Response::no() };
        let most = ctx.view_data(hero).attack;
        let hit = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.attack <= most && ctx.reaches(c, HERO_BLAST, false, true)).max_by_key(|c| ctx.sweep_worth(c));
        let attacked = ctx.incoming_attack().map_or(false, |(a, b)| ctx.attack_hurts(a, b) && a.attack <= most);
        let closing = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
        match hit {
            Some(c) if attacked || ctx.sweep_worth(c) >= 1400 || closing && ctx.sweep_worth(c) >= 1000 => Response::targeting(74.0, vec![hero.at, c.at]),
            _ if closing && ctx.hand_size(ctx.me) <= 2 => Response::targeting(22.0, vec![hero.at]),
            _ => Response::no(),
        }
    }

    /// An Alius about to fall pays for the best of their cards.
    fn gemini_spark(t: &Turn) -> Option<Vec<CardRef>> {
        let ctx = t.ctx;
        let alius: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, ALIUS)).collect();
        let struck = ctx.incoming_attack().and_then(|(a, b)| b.filter(|b| ctx.attack_hurts(a, Some(*b))).map(|b| (b.at, a.at)));
        let aimed = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp).map(|l| (l.targets.clone(), l.source));
        let best = |least: i32| {
            ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, GEMINI_SPARK, true, true) && ctx.threat(c) >= least).max_by_key(|c| ctx.threat(c)).map(|c| c.at)
        };
        for man in &alius {
            if let Some((_, by)) = struck.filter(|(at, _)| *at == man.at) {
                return Some(vec![man.at, by]);
            }
            if aimed.as_ref().map_or(false, |(targets, _)| targets.contains(&man.at)) {
                return best(900).map(|at| vec![man.at, at]);
            }
        }
        // Nothing of ours beats it: one for one, and a card.
        let man = alius.first()?;
        let wall = unbeaten(&ctx).filter(|c| ctx.threat(c) >= 2000 && ctx.reaches(c, GEMINI_SPARK, true, true))?;
        (ctx.my_turn() && ctx.main1() || ctx.incoming_attack().map_or(false, |(a, b)| a.at == wall.at && ctx.attack_hurts(a, b))).then(|| vec![man.at, wall.at])
    }

    /// Bladedge thrown at a monster: for the last damage, or when he would
    /// fall anyway.
    fn hammer(t: &Turn) -> Option<Vec<CardRef>> {
        let ctx = t.ctx;
        let man = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.is(c, BLADEDGE)).min_by_key(|c| c.attack)?;
        let target = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, EDGE_HAMMER, true, true)).max_by_key(|c| ctx.view_data(c).attack)?;
        let damage = ctx.view_data(target).attack;
        let falls = ctx.incoming_attack().map_or(false, |(a, b)| b.map_or(false, |b| b.at == man.at && ctx.attack_hurts(a, Some(b))))
            || ctx.obs.chain.last().map_or(false, |l| l.controller == ctx.opp && l.targets.contains(&man.at));
        let huge = target.attack >= 2600 && ctx.incoming_attack().map_or(false, |(a, _)| a.at == target.at);
        (damage >= ctx.opp_lp() || falls && damage >= 1000 || huge).then(|| vec![man.at, target.at])
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        // Awake he is no Normal Monster any more, and the Summon is spent.
        if choice.kind == ChoiceKind::NormalSummon && code == ALIUS && choice.at().map_or(false, |at| at.location == Location::MonsterZone) {
            return true;
        }
        if choice.kind != ChoiceKind::Activate || !ctx.my_turn() {
            return false;
        }
        let from = choice.at().map(|at| at.location);
        let up = |code: u32| ctx.face_up_on_field(ctx.me, code);
        match code {
            CAPTAIN_GOLD => up(SKYSCRAPER) || ctx.in_hand(SKYSCRAPER),
            SKYSCRAPER if from == Some(Location::Hand) => up(SKYSCRAPER),
            GAIA_POWER if from == Some(Location::Hand) => up(GAIA_POWER),
            TERRAFORMING => up(GAIA_POWER) || ctx.in_hand(GAIA_POWER),
            RIGHTEOUS_JUSTICE => !Self::justice(ctx),
            HEATED_HEART => Self::heated(t).is_none(),
            HERO_HEART => Self::heart(t).is_none(),
            HERO_FLASH => !before_battle(t),
            SPARK_BLASTER if from == Some(Location::SpellTrapZone) => Self::spark(t).is_none(),
            BUBBLE_SHUFFLE => Self::shuffle(ctx, true).is_none(),
            GEMINI_SPARK => Self::gemini_spark(t).is_none(),
            EDGE_HAMMER => Self::hammer(t).is_none(),
            PRISMA => self.buries(ctx) < 700.0,
            HERO_MASK => self.buries(ctx) < 1000.0 && ctx.count_in(ctx.me, Location::Graveyard, NEOS) > 0,
            A_HERO_LIVES => !self.lives(t),
            ROSE_BUD => !(standing(ctx).len() == 1 && up(KNOSPE) || standing(ctx).len() >= 3),
            // No Battle Phase in the turn it is used.
            REINFORCE_TRUTH => true,
            GRACEFUL_REVIVAL => !self.graceful(ctx),
            MIRACLE_KIDS | ELEMENTAL_RECHARGE => true,
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            STRATOS => 2400,
            EMERGENCY_CALL | REINFORCEMENT => 1900,
            HONEST => 1900,
            KNOSPE => 1700,
            POISON_ROSE => if ctx.obs.phase.is_some() && ctx.count_in(ctx.me, Location::MonsterZone, POISON_ROSE) > 0 { 1900 } else { 100 },
            HERO_KID => 400,
            TUNE_WARRIOR => 1700,
            ATTACK_GAINER => 800,
            BLADEDGE => if self.call(ctx) { 2600 } else { 900 },
            NEOS => if ctx.count_in(ctx.me, Location::Graveyard, NEOS) == 0 { 200 } else { 700 },
            NECROSHADE => if self.call(ctx) { 500 } else { 100 },
            HERO_FLASH => 1800,
            OVERSOUL => 1500,
            RIGHTEOUS_JUSTICE => 900,
            HEATED_HEART => 600,
            HERO_HEART => 500,
            SKYSCRAPER => if ctx.count_in(ctx.me, Location::SpellTrapZone, SKYSCRAPER) > 0 && ctx.in_hand(SKYSCRAPER) { 200 } else { 1300 },
            GAIA_POWER | TERRAFORMING => if ctx.face_up_on_field(ctx.me, GAIA_POWER) && ctx.in_hand(code) { 200 } else { 1100 },
            BUBBLEMAN => 700,
            AVIAN => 500,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if ctx.obs.turn <= 2 && ctx.count_in(ctx.me, Location::Graveyard, NECROSHADE) == 0 {
            self.called = 0;
        }
        if let Some(i) = self.free(t) {
            return Some(i);
        }
        if let Some(i) = t.activate_from(CAPTAIN_GOLD, Location::Hand) {
            return t.pick(i);
        }
        // Back to the hand with whoever searches or attacks best.
        if let Some(i) = t.activate(WARRIOR_RETURNING) {
            if ctx.count_in(ctx.me, Location::Graveyard, STRATOS) > 0 || !ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0) {
                return t.pick(i);
            }
        }
        for code in [DIAMOND_DUDE, PRISMA] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(HERO_MASK, Location::Hand) {
            return t.pick(i);
        }
        // One of them costs half our Life Points: Stratos, and what he brings.
        if let Some(i) = t.activate(A_HERO_LIVES) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(OVERSOUL, Location::Hand) {
            let best = ctx.graveyard(ctx.me).into_iter().filter(|c| c.code.map_or(false, |k| normal_hero(&ctx, k))).map(|c| ctx.view_data(c).attack).max().unwrap_or(0);
            if best >= 1600 || ctx.monsters(ctx.me).is_empty() {
                return t.pick(i);
            }
        }
        if self.call(&ctx) {
            let big = t.find_where(|c| c.kind == ChoiceKind::NormalSummon && c.at().map(|a| a.location) == Some(Location::Hand) && matches!(c.code().map(|k| ctx.canonical(k)), Some(BLADEDGE | NEOS)));
            if let Some(i) = big {
                self.called += 1;
                return t.pick(i);
            }
        }
        if let Some(i) = t.find(ChoiceKind::NormalSummon, Some(STRATOS), Some(Location::Hand)) {
            // Beside the Captain he comes for nothing.
            let captain = t.find(ChoiceKind::NormalSummon, Some(MARAUDING_CAPTAIN), Some(Location::Hand)).filter(|_| ctx.free_monster_zones(ctx.me) >= 2);
            return t.pick(captain.unwrap_or(i));
        }
        if let Some(i) = t.activate_from(RIGHTEOUS_JUSTICE, Location::Hand) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(GRACEFUL_REVIVAL) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(BUBBLE_SHUFFLE) {
            if let Some(targets) = Self::shuffle(&ctx, true) {
                return t.pick_targeting(i, targets);
            }
        }
        // Knospe stands up behind her partner.
        if before_battle(t) {
            let turned = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at().and_then(|at| ctx.card(at)).map_or(false, |c| ctx.is(c, KNOSPE) && !c.position.attack && standing(&ctx).iter().any(|o| o.at != c.at)));
            if let Some(i) = turned {
                return t.pick(i);
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(plan) = self.plan(&ctx, None) {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(plan.code), Some(Location::Extra)) {
                self.synchro = Some(plan);
                return t.pick(i);
            }
        }
        let attackers = |code: u32| ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, code)).max_by_key(|c| (ctx.can_attack(c), c.attack)).map(|c| c.at);
        for &(own, who) in &OWN[..2] {
            if let (Some(i), Some(at)) = (t.activate_from(own, Location::Hand), attackers(who)) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate_from(SKYSCRAPER, Location::Hand) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(SPARK_BLASTER, Location::SpellTrapZone) {
            if let Some(at) = Self::spark(t) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        // The one who attacks past everything grows by it.
        if standing(&ctx).len() >= 2 || standing(&ctx).len() == 1 && ctx.monsters(ctx.opp).is_empty() {
            if let (Some(i), Some(at)) = (t.activate_from(UNITED_WE_STAND, Location::Hand), attackers(KNOSPE)) {
                if before_battle(t) {
                    return t.pick_targeting(i, vec![at]);
                }
            }
            if let (Some(i), Some(_)) = (t.activate_from(ROBBIN_GOBLIN, Location::SpellTrapZone), attackers(KNOSPE)) {
                if before_battle(t) && ctx.hand_size(ctx.opp) > 0 {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = t.activate(ROSE_BUD) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(HERO_FLASH, Location::Hand) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(HERO_HEART, Location::Hand) {
            if let Some(at) = Self::heart(t) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate(HEATED_HEART) {
            if let Some(at) = Self::heated(t) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate(GEMINI_SPARK) {
            if let Some(targets) = Self::gemini_spark(t) {
                return t.pick_targeting(i, targets);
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
        let ours = ctx.monsters(ctx.me);
        let heroes = standing(&ctx).len();
        let data = ctx.data(code);
        // A Tuner, or the body a Tuner waits for.
        if up && data.tributes() == 0 {
            if let Some(plan) = self.plan(&ctx, Some(code)) {
                return Some(Some(4000.0 + plan.worth));
            }
        }
        let sky = skyscraper(&ctx) || ctx.in_hand(SKYSCRAPER);
        Some(match code {
            STRATOS => up.then_some(6000.0),
            GILFORD if up => {
                let mut costs: Vec<i32> = ours.iter().map(|c| if ctx.is(c, HERO_KID) { 200 } else { c.attack.max(400) }).collect();
                costs.sort_unstable();
                let price: i32 = costs.iter().take(3).sum();
                (costs.len() >= 3 && price <= 2600 && !open).then_some(5000.0)
            }
            BLADEDGE | NEOS if ours.len() < 2 && !self.call(&ctx) => return None,
            NECROSHADE => None,
            MARAUDING_CAPTAIN if up => {
                let best = ctx.hand().iter().filter(|c| Some(c.at) != choice.at()).filter_map(|c| c.code).map(|c| ctx.canonical(c)).filter(|c| ctx.data(*c).is_monster() && ctx.data(*c).level <= 4).map(|c| self.brought(&ctx, c)).fold(0.0, f64::max);
                if best >= 1000.0 { Some(1800.0 + best / 2.0) } else { return None }
            }
            HERO_KID => (!up && ours.is_empty() && !open).then_some(60.0),
            ATTACK_GAINER => (!up && ours.is_empty() && !open).then_some(50.0),
            KNOSPE if heroes > 0 => up.then_some(3800.0),
            KNOSPE => (!up && ours.is_empty()).then_some(250.0),
            CAPTAIN_GOLD => (up && sky).then_some(3000.0),
            PRISMA if up && (open || threat <= 1700) => Some(1750.0 + if self.buries(&ctx) >= 2000.0 { 900.0 } else { 0.0 }),
            DIAMOND_DUDE if up => (open || threat <= 1400).then_some(if ctx.obs.turn <= 3 { 1950.0 } else { 1750.0 }),
            BUBBLEMAN => {
                let alone = ctx.hand_size(ctx.me) == 1 && ours.is_empty() && ctx.spell_traps(ctx.me).is_empty();
                if up && alone {
                    Some(5000.0)
                } else if up && ready(&ctx, BUBBLE_SHUFFLE) && Self::shuffle(&ctx, false).is_some() {
                    Some(4800.0)
                } else {
                    (!up && ours.is_empty() && !open).then_some(300.0)
                }
            }
            // 2000 DEF hold a turn, 800 ATK nothing.
            CLAYMAN if ready(&ctx, CLAY_CHARGE) => (!up).then_some(2400.0),
            CLAYMAN if threat >= 800 || ours.is_empty() => (!up).then_some(if ours.is_empty() { 1700.0 } else { 900.0 }),
            AVIAN if up && ctx.count_in(ctx.me, Location::SpellTrapZone, FEATHER_WIND) > 0 && threat <= 1000 => Some(1700.0),
            AVIAN => (!up && ours.is_empty() && !open).then_some(100.0),
            WILDHEART if up && ctx.in_hand(CYCLONE_BOOMERANG) && (threat < 2000 || sky) => Some(2300.0),
            SPARKMAN if up && ctx.in_hand(SPARK_BLASTER) && ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.position.attack && c.attack >= 1600 && c.defense < 1600) => Some(2700.0),
            _ if up && skyscraper(&ctx) && elemental(&ctx, code) && data.tributes() == 0 && data.attack + 1000 > threat => Some(data.attack as f64 + 250.0),
            _ => return None,
        })
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        if !ctx.data(code).is(types::SYNCHRO) {
            return None;
        }
        // Only the one that was counted.
        Some(self.plan(&ctx, None).filter(|plan| plan.code == code).map(|plan| plan.worth))
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            KNOSPE => Some(if standing(&ctx).iter().any(|c| !ctx.is(c, KNOSPE)) || ctx.count_in(ctx.me, Location::MonsterZone, KNOSPE) >= 2 { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE }),
            HERO_KID | ATTACK_GAINER => Some(Position::FACE_UP_DEFENSE),
            _ if ctx.my_turn() && ctx.main1() && skyscraper(&ctx) && elemental(&ctx, code) && ctx.data(code).attack + 1000 > ctx.opp_best_attack() => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = t.ctx;
        // Nobody can attack her there; and a Kid holds nothing standing up.
        let kept = ctx.is(card, KNOSPE) && card.position.attack && standing(&ctx).iter().any(|c| c.at != card.at);
        let kid = ctx.is(card, HERO_KID) && !card.position.attack && ctx.opp_lp() > 1200;
        !(kept || kid)
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let code = attacker.code.map(|c| ctx.canonical(c))?;
        if attacker.at.controller != ctx.me || !target.position.face_up || !elemental(ctx, code) || !skyscraper(ctx) {
            return None;
        }
        // Skyscraper lifts whoever attacks something bigger.
        if target.attack <= attacker.attack || ctx.battle_proof(target) {
            return None;
        }
        let attack = attacker.attack + 1000;
        let grown = CardView { attack, ..attacker.clone() };
        // Their own effects at the battle still count.
        Some(match tactics::default_outcome(ctx, &grown, target, 0) {
            Outcome::Trade if attack == ctx.battle_stat(target) => Outcome::Trade,
            other => other,
        })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        if let Some(response) = denies(t, code) {
            return Some(response);
        }
        let struck = ctx.incoming_attack().filter(|(a, b)| ctx.attack_hurts(a, *b));
        let closing = !ctx.my_turn() && ctx.phase() == Some(Phase::End) && ctx.obs.chain.is_empty();
        Some(match code {
            STRATOS | HERO_KID | MARAUDING_CAPTAIN | ATTACK_GAINER | GILFORD | BUBBLEMAN => Response::new(120.0),
            OCEAN => Response::new(if ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).in_set(SET_HERO)) || ctx.face_up_on_field(ctx.me, STRATOS) { 100.0 } else { 0.0 }),
            HERO_SIGNAL => Response::new(95.0),
            HERO_BLAST => Self::blast(t),
            HERO_BARRIER => if struck.is_some() && !standing(&ctx).is_empty() { Response::new(85.0) } else { Response::no() },
            CLAY_CHARGE => match ctx.incoming_attack() {
                Some((a, Some(b))) if ctx.is(b, CLAYMAN) && ctx.threat(a) >= 1200 => Response::new(96.0),
                _ => Response::no(),
            },
            FEATHER_WIND => if ctx.obs.chain.last().map_or(false, |l| l.controller == ctx.opp) { Response::new(98.0) } else { Response::no() },
            HERO_COUNTERATTACK => {
                let good = count(&ctx, ctx.me, Location::Hand, |ctx, c| elemental(ctx, c) && c != POISON_ROSE);
                Response::new(if good * 2 >= ctx.hand_size(ctx.me).max(1) as usize { 94.0 } else { 0.0 })
            }
            EDGE_HAMMER => Self::hammer(t).map_or(Response::no(), |targets| Response::targeting(93.0, targets)),
            GEMINI_SPARK => Self::gemini_spark(t).map_or(Response::no(), |targets| Response::targeting(92.0, targets)),
            BUBBLE_SHUFFLE => match struck.and_then(|(a, _)| Self::shuffle(&ctx, true).map(|targets| (a, targets))) {
                Some((a, mut targets)) if a.position.attack => {
                    targets[1] = a.at;
                    Response::targeting(90.0, targets)
                }
                _ => Response::no(),
            },
            REINFORCE_TRUTH => {
                if ctx.my_turn() || ctx.free_monster_zones(ctx.me) == 0 {
                    return Some(Response::no());
                }
                let bare = struck.map_or(false, |(a, b)| b.is_none() && (a.attack >= 1500 || staples::at_stake(&ctx, Some(a))));
                Response::new(if closing || bare && unseen(&ctx, HERO_KID) >= 2 { 80.0 } else { 0.0 })
            }
            GRACEFUL_REVIVAL => Response::new(if ctx.my_turn() || closing && unseen(&ctx, HERO_KID) > 0 && ctx.count_in(ctx.me, Location::Graveyard, HERO_KID) > 0 { 40.0 } else { 0.0 }),
            MIRACLE_KIDS => {
                let less = 400 * ctx.count_in(ctx.me, Location::Graveyard, HERO_KID) as i32;
                let turned = match struck {
                    Some((a, Some(b))) => a.attack - less < ctx.battle_stat(b),
                    Some((a, None)) => a.attack.min(less) >= 1200 || a.attack >= ctx.my_lp(),
                    None => false,
                };
                match struck {
                    Some((a, _)) if turned && less > 0 => Response::targeting(75.0, vec![a.at]),
                    _ => Response::no(),
                }
            }
            ELEMENTAL_RECHARGE => {
                let n = standing(&ctx).len();
                let stake = struck.map_or(false, |(a, _)| staples::at_stake(&ctx, Some(a)));
                Response::new(if n > 0 && stake || n >= 2 && closing { 30.0 } else { 0.0 })
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let mine = member.at.controller == ctx.me;
        let code = ctx.canonical(member.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let hint = t.decision.hint;
        let data = ctx.data(code);
        if !mine {
            return None;
        }
        if hint == Hint::SynchroMaterial {
            let plan = self.synchro.as_ref()?;
            return Some(if plan.uses(member.at) { 20_000.0 } else { -(data.attack as f64) - 500.0 });
        }
        if member.at.location == Location::Extra {
            // What Prisma shows.
            return (source == Some(PRISMA)).then(|| match code {
                NECROID_SHAMAN => 100.0 + self.bury(&ctx, NECROSHADE),
                RAINBOW_NEOS => 100.0 + self.bury(&ctx, NEOS),
                SHINING_FLARE_WINGMAN => self.bury(&ctx, SPARKMAN),
                _ => 0.0,
            });
        }
        match hint {
            Hint::ToGraveyard if member.at.location == Location::Deck => Some(self.bury(&ctx, code)),
            Hint::AddToHand | Hint::Target | Hint::ReturnToHand if matches!(source, Some(EMERGENCY_CALL | REINFORCEMENT | WARRIOR_RETURNING | STRATOS | KID_GUARD)) || source == Some(OCEAN) && member.at.location == Location::Graveyard => {
                Some(if data.is_extra() { -1000.0 } else { self.fetch(&ctx, code) })
            }
            Hint::ReturnToHand | Hint::Target if source == Some(OCEAN) => Some(if code == STRATOS { 5500.0 } else { -2000.0 }),
            Hint::SpecialSummon if matches!(source, Some(HERO_SIGNAL | A_HERO_LIVES)) => {
                let partner = standing(&ctx).iter().any(|c| !ctx.is(c, KNOSPE));
                let deck = if member.at.location == Location::Deck { 300.0 } else { 0.0 };
                let follows = !ctx.obs.summon_used && ctx.my_turn();
                Some(deck + match code {
                    STRATOS => 6000.0,
                    KNOSPE if partner => 5500.0,
                    KNOSPE => 400.0,
                    WILDHEART | CLAYMAN if ctx.in_hand(KNOSPE) && follows => 3500.0,
                    BUBBLEMAN if ctx.hand_size(ctx.me) == 0 && ctx.spell_traps(ctx.me).is_empty() => 5000.0,
                    CAPTAIN_GOLD if !skyscraper(&ctx) => -500.0,
                    _ => data.attack.max(data.defense) as f64,
                })
            }
            Hint::SpecialSummon if source == Some(MARAUDING_CAPTAIN) => Some(self.brought(&ctx, code)),
            Hint::SpecialSummon if source == Some(GIANT_RAT) => match code {
                HERO_KID if unseen(&ctx, HERO_KID) >= 2 => Some(5000.0),
                HERO_KID => Some(300.0),
                KNOSPE => Some(if standing(&ctx).is_empty() { 800.0 } else { 4000.0 }),
                WILDHEART if ctx.in_hand(KNOSPE) => Some(3000.0),
                _ => None,
            },
            Hint::SpecialSummon if source == Some(REINFORCE_TRUTH) => Some(match code {
                HERO_KID => 1000.0 + 1000.0 * unseen(&ctx, HERO_KID) as f64,
                ATTACK_GAINER => if ctx.count_in(ctx.me, Location::MonsterZone, HERO_KID) >= 2 { 5000.0 } else { 500.0 },
                _ => data.attack as f64,
            }),
            Hint::SpecialSummon if source == Some(HERO_KID) => Some(500.0),
            Hint::Target | Hint::SpecialSummon if source == Some(GRACEFUL_REVIVAL) => Some(match code {
                HERO_KID => 1000.0 + 500.0 * unseen(&ctx, HERO_KID) as f64,
                ATTACK_GAINER => self.plan(&ctx, Some(code)).map_or(100.0, |plan| 1500.0 + plan.worth),
                _ => data.attack as f64,
            }),
            // Three Kids for Gilford.
            Hint::Tribute | Hint::Release if member.at.location == Location::MonsterZone => {
                let card = ctx.card(member.at)?;
                Some(match code {
                    HERO_KID => -50.0,
                    ATTACK_GAINER => -100.0,
                    _ => -(card.attack.max(data.defense / 2) as f64),
                })
            }
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        // A Summon asked how: without a Tribute by Necroshade, with three
        // for Gilford.
        let of = |code: u32| t.choices().find(|(_, c)| c.description >> 20 == code as u64 || c.description >> 4 == code as u64).map(|(i, _)| i);
        if let Some(i) = of(NECROSHADE).or_else(|| of(GILFORD)) {
            return Some(i);
        }
        if t.decision.subject.or(t.memory.last_activated).map(|c| ctx.canonical(c)) != Some(STRATOS) {
            return None;
        }
        // Stratos: destroy as many Spells and Traps as there are other
        // HEROes, or fetch one.
        let others = count(&ctx, ctx.me, Location::MonsterZone, |ctx, c| ctx.data(c).in_set(SET_HERO)).saturating_sub(1);
        let hits = others.min(ctx.spell_traps(ctx.opp).len());
        let held = count(&ctx, ctx.me, Location::Hand, |ctx, c| ctx.data(c).is_monster());
        let wanted = if hits >= 2 || (hits >= 1 && held >= 2) { 1 } else { 2 };
        t.choices().find(|(_, c)| c.description & 0xf == wanted).map(|(i, _)| i)
    }
}

impl Pilot {
    /// A Hero Lives: early, while half of our Life Points is worth a card and
    /// a Summon, and the Normal Summon can follow.
    fn lives(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let follows = !ctx.obs.summon_used;
        ctx.my_lp() >= 3000 && follows && ctx.obs.turn <= 6 && (unseen(&ctx, STRATOS) == 3 || ctx.in_hand(KNOSPE))
    }

    /// Graceful Revival for a Kid that brings another, or the Tuner a
    /// Synchro Summon lacks.
    fn graceful(&self, ctx: &Ctx) -> bool {
        let lies = |code: u32| ctx.count_in(ctx.me, Location::Graveyard, code) > 0;
        lies(HERO_KID) && unseen(ctx, HERO_KID) > 0 && ctx.free_monster_zones(ctx.me) >= 2 || lies(ATTACK_GAINER) && self.plan(ctx, Some(ATTACK_GAINER)).is_some() || lies(HERO_KID) && self.plan(ctx, Some(HERO_KID)).is_some()
    }
}
