//! The `vampires` theme: big DARK Zombies that come back by themselves.
//!
//! What the deck wants: 2000 ATK on the field without a Tribute, from the
//! first turn. Call of the Mummy brings the biggest Zombie of the hand while
//! the field is empty, Skull Conductor sends itself for one of exactly 2000
//! ATK, Zombie Master throws one away and Book of Life or Mezuki raises it.
//! Pyramid Turtle is a Summon: he attacks into what is bigger, and the Zombie
//! he brings attacks after him. Goblin Zombie is a search: he is the Tribute.
//!
//! How each variant wins: Vampire Genesis takes a Vampire Lord's place and
//! raises a Zombie a turn; Kasha shuffles both fields away once two Zombies
//! of ours are face-up; a virus is paid with what is lost anyway; the King of
//! the Skull Servants waits for two of them in the Graveyard; Goku En comes
//! without a Tribute, under Zombie World without a price.
use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Position};
use ygo_policies::tactics;

const ARMAGEDDON: u32 = 28985331;
const BOOK: u32 = 2204140;
const MUMMY: u32 = 4861205;
const SWAP: u32 = 31036355;
const DESPAIR: u32 = 71200730;
const DOOMKAISER: u32 = 6021033;
const GOBLIN: u32 = 63665875;
const RULER: u32 = 32485518;
const KASHA: u32 = 52512994;
const KING: u32 = 36021814;
const LIGHT_END: u32 = 25132288;
const GOKU: u32 = 31571902;
const MITE: u32 = 87514539;
const MEZUKI: u32 = 92826944;
const PLASMA: u32 = 18161786;
const ONE_FOR_ONE: u32 = 2295440;
const PALADIN: u32 = 68670547;
const PATRICIAN: u32 = 19153634;
const PLAGUE: u32 = 33420078;
const TURTLE: u32 = 77044671;
const NIGHTMARE: u32 = 81191584;
const RED_EYES: u32 = 5186893;
const HA_DES: u32 = 5309481;
const SHUTENDOJI: u32 = 65422840;
const SIXTH_SENSE: u32 = 3280747;
const CONDUCTOR: u32 = 62782218;
const SERVANT: u32 = 32274490;
const TOWER: u32 = 63012333;
const REAPER: u32 = 23205979;
const TERRAFORMING: u32 = 73628505;
const LADY_IN_WIGHT: u32 = 40991587;
const THOUGHT_RULER: u32 = 70780151;
const GENESIS: u32 = 22056710;
const VAMPIRE_LADY: u32 = 26495087;
const LORD: u32 = 53839837;
const CURSE: u32 = 34294855;
const WIGHTMARE: u32 = 22339232;
const MAMMOTH: u32 = 43642620;
const MASTER: u32 = 17259470;
const WORLD: u32 = 4064256;
const ZOMBYRA: u32 = 88472456;
const VIRUS: u32 = 35027493;
const ERADICATOR: u32 = 54974237;
const GREED: u32 = 38167722;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

/// The Synchro Monsters many decks make.
fn extra_value(code: u32) -> Option<i32> {
    Some(match code {
        76774528 => 2850, // Scrap Dragon
        44508094 => 2800, // Stardust Dragon
        50321796 => 2700, // Brionac
        26593852 => 2500, // Catastor
        73580471 => 2000, // Black Rose Dragon
        _ => return None,
    })
}

/// Black Rose Dragon clears both fields: only when theirs is much the better.
fn extra_allowed(t: &Turn, c: &Choice) -> Option<bool> {
    (t.ctx.canonical(c.code()?) == 73580471).then(|| t.ctx.field_strength(t.ctx.opp) > t.ctx.field_strength(t.ctx.me) + 1800)
}

/// Synchro Material: the smallest first, a Synchro Monster last.
fn material_score(ctx: &Ctx, m: &Member, hint: Hint) -> Option<f64> {
    if m.at.controller != ctx.me || hint != Hint::SynchroMaterial {
        return None;
    }
    let d = ctx.data(m.code?);
    Some(-f64::from(d.attack.max(d.defense)) - if d.is(types::SYNCHRO) { 2000.0 } else { 0.0 })
}

/// The field changed under our attack: not into what it does not beat.
fn declined(ctx: &Ctx, m: &Member) -> Option<f64> {
    let (attacker, target) = (ctx.battle_attacker()?, ctx.card(m.at)?);
    let beaten = matches!(tactics::default_outcome(ctx, attacker, target, 0), Outcome::Win { .. });
    (attacker.at.controller == ctx.me && !beaten).then_some(-1000.0)
}

/// The theme's own monsters: any other on our side was borrowed.
fn ours(code: u32) -> bool {
    matches!(code, ARMAGEDDON | DESPAIR | GOBLIN | RULER | KASHA | KING | GOKU | MITE | MEZUKI | PALADIN | PATRICIAN | PLAGUE
        | TURTLE | RED_EYES | SHUTENDOJI | CONDUCTOR | SERVANT | TOWER | REAPER | LADY_IN_WIGHT | GENESIS | VAMPIRE_LADY | LORD
        | CURSE | WIGHTMARE | MAMMOTH | MASTER | ZOMBYRA | DOOMKAISER | HA_DES | LIGHT_END | THOUGHT_RULER)
        || extra_value(code).is_some()
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |code| ctx.canonical(code))
}

fn zombie_world(ctx: &Ctx) -> bool {
    ctx.face_up_on_field(ctx.me, WORLD) || ctx.face_up_on_field(ctx.opp, WORLD)
}

fn is_zombie(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).race & races::ZOMBIE != 0
}

/// Cards in our Graveyard that give the King of the Skull Servants 1000 ATK.
fn servants(ctx: &Ctx) -> i32 {
    ctx.graveyard(ctx.me).iter().filter(|c| matches!(code_of(ctx, c), KING | SERVANT | WIGHTMARE | LADY_IN_WIGHT)).count() as i32
}

/// Our face-up Zombies, for Kasha.
fn risen(ctx: &Ctx) -> usize {
    ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && is_zombie(ctx, c)).count()
}

/// What a Zombie is worth on the field when it comes there now.
fn body(ctx: &Ctx, code: u32, from: Location) -> f64 {
    let threat = ctx.opp_best_attack();
    let mine = ctx.my_turn();
    let raises = ctx.hand().iter().any(|c| ctx.view_data(c).is_monster());
    f64::from(match code {
        KING => (servants(ctx) - i32::from(from == Location::Graveyard)) * 1000,
        // Destroyed by an effect he returns; the Curse returns from battle.
        LORD => 2250,
        CURSE => if threat >= 2000 { 2350 } else { 2150 },
        // Destroyed at the end of our own Battle Phase only.
        CONDUCTOR => if mine && ctx.main1() { 1700 } else { 1500 },
        MASTER => if mine && raises { 2100 } else { 1800 },
        GOBLIN => if threat >= 1500 { 1500 } else { 1200 },
        TURTLE => if threat >= 1500 { 1600 } else { 1250 },
        MAMMOTH => if from == Location::Graveyard && ctx.graveyard(ctx.me).iter().filter(|c| is_zombie(ctx, c)).count() < 2 { 0 } else { 1700 },
        LADY_IN_WIGHT => if ctx.face_up_on_field(ctx.me, KING) { 2600 } else { 1500 },
        REAPER => if ctx.monsters(ctx.me).is_empty() { 1300 } else { 500 },
        TOWER => if ctx.face_up_on_field(ctx.me, TOWER) { 2400 } else { 1000 },
        _ => ctx.data(code).attack.max(0),
    })
}

/// How gladly a card of the hand is thrown away for an effect.
fn thrown(s: &Pilot, ctx: &Ctx, code: u32) -> f64 {
    let raised = ctx.in_hand(BOOK) || ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, MEZUKI));
    let twin = ctx.count_in(ctx.me, Location::Hand, code) > 1;
    let data = ctx.data(code);
    match code {
        MEZUKI => 5000.0,
        SERVANT => 4900.0,
        WIGHTMARE => 4800.0,
        LADY_IN_WIGHT => 4500.0,
        KING => if twin || ctx.face_up_on_field(ctx.me, KING) { 4600.0 } else { 1000.0 },
        DESPAIR | LORD | CURSE | RED_EYES | PATRICIAN if raised => 4400.0 + f64::from(data.attack) / 10.0,
        PLAGUE => 3500.0,
        // Without a Tribute they only wait in the hand.
        DESPAIR | CURSE | PATRICIAN | RED_EYES => 2500.0,
        LORD => if ctx.in_hand(GENESIS) && !twin { 500.0 } else { 2400.0 },
        GOKU if raised => 1500.0,
        GENESIS | KASHA => if twin { 3000.0 } else { -2500.0 },
        MUMMY | WORLD if twin || ctx.face_up_on_field(ctx.me, code) => 3200.0,
        TURTLE => 600.0,
        GOBLIN => 400.0,
        _ => -f64::from(value(s, ctx, Some(code), None)),
    }
}

/// How gladly a monster of ours leaves the field for a Tribute or a cost.
fn given(s: &Pilot, ctx: &Ctx, card: &CardView) -> f64 {
    let code = code_of(ctx, card);
    if code != 0 && !ours(code) {
        return 9000.0;
    }
    let outgrown = card.attack < ctx.opp_best_attack();
    match code {
        GOBLIN => 6000.0,
        PLAGUE | MITE | SERVANT => 5000.0,
        CONDUCTOR => 4500.0,
        ZOMBYRA => 3500.0,
        WIGHTMARE | MAMMOTH => 3000.0,
        TURTLE | TOWER | REAPER | VAMPIRE_LADY | ARMAGEDDON => 1000.0 - f64::from(card.attack) / 10.0,
        LORD | CURSE | PATRICIAN if outgrown => -1500.0,
        LORD => -2300.0,
        _ => -f64::from(value(s, ctx, None, Some(card))),
    }
}

/// What a virus takes from them, in cards, and the type to name (a Trap: true).
fn virus_takes(ctx: &Ctx, code: u32) -> (f64, bool) {
    let hand = f64::from(ctx.hand_size(ctx.opp));
    if code == VIRUS {
        let small = ctx.monsters(ctx.opp).iter().map(|c| if !c.position.face_up { 0.7 } else if c.attack <= 1500 { 1.0 } else { 0.0 }).sum::<f64>();
        return (hand * 0.45 + small + 0.8, false);
    }
    let set = ctx.set_backrow(ctx.opp).len() as f64;
    let up = |trap: bool| ctx.spell_traps(ctx.opp).iter().filter(|c| c.position.face_up && ctx.view_data(c).is_trap() == trap).count() as f64;
    let traps = set * 0.75 + up(true) + hand * 0.2;
    let spells = set * 0.2 + up(false) + hand * 0.35;
    (traps.max(spells) + 0.6, traps >= spells)
}

/// Whom a virus is paid with, and what he is worth there, in cards.
fn virus_price(t: &Turn, code: u32) -> Option<(f64, CardView)> {
    let ctx = t.ctx;
    let least = if code == VIRUS { 2000 } else { 2500 };
    let attacker = ctx.incoming_attack();
    let link = ctx.obs.chain.last().filter(|l| l.controller == ctx.opp);
    ctx.monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up && c.attack >= least && ctx.view_data(c).attribute & attributes::DARK != 0)
        .map(|c| {
            let struck = attacker.map_or(false, |(a, b)| b.map_or(false, |b| b.at == c.at) && ctx.attack_hurts(a, b));
            let aimed = link.map_or(false, |l| ygo_policies::staples::doomed(&ctx, l, c.at));
            let fought = ctx.my_turn() && c.battles > 0;
            let code = code_of(&ctx, c);
            let price: f64 = match code {
                _ if struck || aimed || !ours(code) => 0.1,
                CONDUCTOR if fought => 0.0,
                CONDUCTOR => 0.8,
                ZOMBYRA => 0.9,
                CURSE | PATRICIAN | MASTER => 1.1,
                LORD => 1.2,
                _ => 1.4,
            };
            (price, c.clone())
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

/// Is a virus worth its price at this moment? It comes after our own attack,
/// or as their turn begins, before what it takes has been played.
fn virus_now(t: &Turn, code: u32) -> Option<CardView> {
    let ctx = t.ctx;
    let (price, payer) = virus_price(t, code)?;
    let (takes, _) = virus_takes(&ctx, code);
    let waits = ctx.my_turn() && ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.can_attack(&payer)
        && (ctx.monsters(ctx.opp).is_empty() || ctx.opp_best_attack() < payer.attack);
    // Their Set cards are out of the way of our attack.
    let clears = code == ERADICATOR && ctx.set_backrow(ctx.opp).len() >= 2;
    let fights = ctx.my_turn() && !ctx.main1() && payer.battles == 0 && ctx.can_attack(&payer) && !t.has(ChoiceKind::EnterBattle) && !matches!(ctx.phase(), Some(ygo_policies::model::Phase::Main2 | ygo_policies::model::Phase::End));
    if (waits || fights) && !clears {
        return None;
    }
    (takes >= price + if price < 0.5 { 0.6 } else { 0.9 }).then_some(payer)
}

impl Pilot {
    /// What a search should add to the hand.
    fn wanted(&self, ctx: &Ctx, code: u32) -> f64 {
        let has = |code| ctx.in_hand(code);
        let two_thousand = [LORD, CURSE, PATRICIAN].iter().any(|c| has(*c));
        let big = ctx.hand().iter().filter(|c| ctx.view_data(c).tributes() > 0).count();
        if has(code) {
            return 500.0;
        }
        match code {
            KASHA if risen(ctx) >= 1 => 5200.0,
            KASHA => 3900.0,
            KING if servants(ctx) >= 2 => 5000.0,
            CONDUCTOR if two_thousand => 4800.0,
            MASTER if big > 0 => 4600.0,
            CURSE | LORD if has(CONDUCTOR) || ctx.face_up_on_field(ctx.me, MUMMY) => 4500.0,
            MASTER => 4000.0,
            CONDUCTOR => 3000.0,
            MEZUKI => 3500.0,
            WIGHTMARE => 2500.0,
            _ => 1000.0 + body(ctx, code, Location::Hand) / 10.0,
        }
    }

    /// Two Zombies of ours are face-up: is it time to shuffle all away?
    fn kasha_now(ctx: &Ctx) -> bool {
        let theirs = ctx.monsters(ctx.opp);
        let zombies = risen(ctx) as i32;
        if theirs.is_empty() || zombies < 2 {
            return zombies * 1000 >= ctx.opp_lp() && theirs.is_empty() && ctx.main1() && zombies > 0;
        }
        let best = ctx.monsters(ctx.me).iter().map(|c| c.attack).max().unwrap_or(0);
        let walls = theirs.iter().filter(|c| ctx.battle_stat(c) >= best).count();
        // Worth two of ours: a monster we do not beat, or three of theirs.
        walls >= 1 || theirs.len() >= 3 || zombies * 1000 >= ctx.opp_lp()
    }

    /// The best Zombie a revival could bring, of those that lie there.
    fn best_raised(ctx: &Ctx, controller: u8, most: u32) -> Option<(f64, u32)> {
        ctx.graveyard(controller)
            .into_iter()
            .filter(|c| ctx.view_data(c).is_monster() && (is_zombie(ctx, c) || zombie_world(ctx)) && ctx.view_data(c).level <= most)
            .map(|c| (body(ctx, code_of(ctx, c), Location::Graveyard), code_of(ctx, c)))
            .filter(|(_, code)| !matches!(*code, KASHA | GENESIS | RULER))
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            GENESIS => 3000,
            KASHA => 2700,
            KING => (servants(ctx) * 1000).clamp(1200, 5000),
            GOKU => 2300,
            LORD => 2200,
            CURSE => 2100,
            MASTER => 2200,
            CONDUCTOR => 1700,
            GOBLIN => 1300,
            TURTLE => 1400,
            MEZUKI => 1700,
            LADY_IN_WIGHT => 1600,
            WIGHTMARE | SERVANT => 400,
            MAMMOTH => 1500,
            BOOK => 2200,
            WORLD => 1700,
            MUMMY => 1500,
            DOOMKAISER => if zombie_world(ctx) { 3200 } else { 2500 },
            HA_DES => 2450,
            LIGHT_END => 2600,
            THOUGHT_RULER => 2750,
            _ => return extra_value(code),
        })
    }

    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = c.code().map(|code| ctx.canonical(code)) else { return false };
        let ours = c.at().map_or(false, |at| at.controller == ctx.me);
        if !ours {
            return false;
        }
        let from = c.at().map(|at| at.location);
        let summon = matches!(c.kind, ChoiceKind::NormalSummon | ChoiceKind::SetMonster | ChoiceKind::SpecialSummon);
        match code {
            // Destroyed at once without a Zombie in our Graveyard, for 1900.
            MAMMOTH if summon => !ctx.graveyard(ctx.me).iter().any(|c| is_zombie(&ctx, c)),
            KASHA if c.kind == ChoiceKind::SpecialSummon => !Self::kasha_now(&ctx),
            // A Lord a Trap destroys returns, Genesis does not: while he beats
            // what stands there, their Set cards may have him.
            GENESIS if c.kind == ChoiceKind::SpecialSummon => {
                let open = ctx.monsters(ctx.opp).is_empty();
                let enough = if open { ctx.opp_lp() > 3000 } else { ctx.monsters(ctx.opp).iter().all(|c| ctx.battle_stat(c) < 2000) };
                enough && ctx.main1() && !ctx.set_backrow(ctx.opp).is_empty() && ctx.opp_best_attack() < 2000
            }
            KING if summon => servants(&ctx) < 2,
            // He dies at the end of the Battle Phase: for an attack only.
            CONDUCTOR if c.kind == ChoiceKind::SetMonster => true,
            CONDUCTOR if c.kind == ChoiceKind::NormalSummon => {
                !t.has(ChoiceKind::EnterBattle) || (!ctx.monsters(ctx.opp).is_empty() && ctx.opp_best_attack() >= ctx.attack_once_up(CONDUCTOR))
            }
            PLAGUE if summon => tactics::synchro_with_tuner(self, &ctx, 2).is_none(),
            PLAGUE if c.kind == ChoiceKind::Activate => tactics::synchro_with_tuner(self, &ctx, 2).is_none() || ctx.hand().is_empty(),
            // Greed is for the monster that is lost anyway, in answer to that.
            GREED if c.kind == ChoiceKind::Activate => t.planning(),
            VIRUS | ERADICATOR if c.kind == ChoiceKind::Activate => virus_now(t, code).is_none(),
            // It makes theirs stronger too.
            PLASMA if from == Some(Location::Hand) => ctx.face_up_on_field(ctx.me, PLASMA) || {
                let dark = |c: &&CardView| ctx.view_data(c).is_monster() && ctx.view_data(c).attribute & attributes::DARK != 0;
                let theirs: Vec<_> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).chain(ctx.graveyard(ctx.opp)).filter(|c| ctx.view_data(c).is_monster()).collect();
                let many = theirs.iter().filter(|c| dark(c)).count();
                let pays = ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, ERADICATOR));
                !ctx.monsters(ctx.me).iter().any(|c| dark(c)) || (many * 2 > theirs.len() && !pays)
            },
            // His body is worth more than a second field card.
            RULER if c.kind == ChoiceKind::Activate => zombie_world(&ctx) || ctx.in_hand(WORLD) || !ctx.in_hand(GOKU),
            MITE if summon => true,
            BOOK if c.kind == ChoiceKind::Activate => {
                let best = Self::best_raised(&ctx, ctx.me, 12).map_or(0.0, |b| b.0);
                best < 1700.0 && !(ctx.monsters(ctx.me).is_empty() && best >= 1200.0)
            }
            MEZUKI if c.kind == ChoiceKind::Activate && from == Some(Location::Graveyard) => {
                Self::best_raised(&ctx, ctx.me, 12).map_or(true, |b| b.0 < 1800.0)
            }
            MUMMY if c.kind == ChoiceKind::Activate && from == Some(Location::Hand) => ctx.face_up_on_field(ctx.me, MUMMY),
            WORLD if from == Some(Location::Hand) => ctx.face_up_on_field(ctx.me, WORLD),
            // Two spent Zombies for a card, but not those that rise again.
            SHUTENDOJI if c.kind == ChoiceKind::Activate => {
                let spent = ctx.graveyard(ctx.me).iter().filter(|c| is_zombie(&ctx, c) && !matches!(code_of(&ctx, c), LORD | CURSE | MEZUKI)).count();
                spent < 2
            }
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let empty = ctx.monsters(ctx.me).is_empty();
        let room = ctx.free_monster_zones(ctx.me) > 0;
        for code in [ERADICATOR, VIRUS] {
            if let Some(i) = t.activate(code) {
                if let Some(payer) = virus_now(t, code) {
                    return t.pick_targeting(i, vec![payer.at]);
                }
            }
        }
        let zombies = ctx.hand().iter().filter(|c| is_zombie(&ctx, c)).count();
        if !zombie_world(&ctx) {
            if let Some(i) = t.activate_from(WORLD, Location::Hand) {
                return t.pick(i);
            }
            if !ctx.in_hand(WORLD) {
                if let Some(i) = t.activate(TERRAFORMING) {
                    return t.pick(i);
                }
            }
        }
        // The Mummy works on an empty field: before any other Summon.
        if empty && zombies > 0 {
            if let Some(i) = t.activate_from(MUMMY, Location::Hand) {
                return t.pick(i);
            }
            if let Some(i) = t.activate_from(MUMMY, Location::SpellTrapZone) {
                return t.pick(i);
            }
        }
        // Genesis for a Lord who is face-up, and a Zombie a turn after.
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(GENESIS), None) {
            return t.pick(i);
        }
        if room {
            if let Some(i) = t.activate_from(GENESIS, Location::MonsterZone) {
                let cost = ctx
                    .hand()
                    .into_iter()
                    .filter(|c| is_zombie(&ctx, c))
                    .map(|c| (thrown(self, &ctx, code_of(&ctx, c)), ctx.view_data(c).level))
                    .filter(|(glad, _)| *glad > 0.0)
                    .max_by_key(|(_, level)| *level);
                if let Some((_, level)) = cost {
                    if Self::best_raised(&ctx, ctx.me, level.saturating_sub(1)).map_or(false, |b| b.0 >= 1500.0) {
                        return t.pick(i);
                    }
                }
            }
            if let Some(i) = t.activate_from(CONDUCTOR, Location::Hand) {
                return t.pick(i);
            }
            // The King's food, then the King.
            if let Some(i) = t.activate(ONE_FOR_ONE) {
                let food = ctx.hand().iter().any(|c| matches!(code_of(&ctx, c), SERVANT | WIGHTMARE | LADY_IN_WIGHT | KING));
                if servants(&ctx) + i32::from(food) >= 2 && !ctx.face_up_on_field(ctx.me, KING) {
                    return t.pick(i);
                }
            }
            for code in [BOOK, MEZUKI] {
                if let Some(i) = t.activate(code) {
                    return t.pick(i);
                }
            }
            if let Some(i) = t.activate_from(MASTER, Location::MonsterZone) {
                let cost = ctx.hand().into_iter().filter(|c| ctx.view_data(c).is_monster()).map(|c| code_of(&ctx, c)).map(|c| (thrown(self, &ctx, c), c)).max_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((glad, code)) = cost {
                    let theirs = Self::best_raised(&ctx, ctx.opp, 4).map_or(0.0, |b| b.0);
                    let mine = Self::best_raised(&ctx, ctx.me, 4).map_or(0.0, |b| b.0);
                    // What is thrown away may be what comes back.
                    let same = if ctx.data(code).level <= 4 { body(&ctx, code, Location::Graveyard) } else { 0.0 };
                    let gained = mine.max(theirs).max(same);
                    if glad > 0.0 && gained >= 1200.0 {
                        return t.pick(i);
                    }
                }
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(KASHA), None) {
            // Every Zombie of ours that is face-up is 1000 ATK more.
            let hidden = t.find_where(|c| {
                c.kind == ChoiceKind::ChangePosition && c.at().and_then(|at| ctx.card(at)).map_or(false, |v| !v.position.face_up && is_zombie(&ctx, v))
            });
            return t.pick(hidden.unwrap_or(i));
        }
        if ctx.graveyard(ctx.me).iter().filter(|c| matches!(code_of(&ctx, c), CONDUCTOR | MASTER | KING)).count() >= 2 {
            if let Some(i) = t.activate(NIGHTMARE) {
                return t.pick(i);
            }
        }
        // A monster borrowed until the End Phase is this turn's Tribute.
        if ctx.main1() && !ctx.obs.summon_used && room {
            if let Some(i) = t.activate_from(MITE, Location::Hand) {
                let big = ctx.hand().iter().any(|c| matches!(code_of(&ctx, c), LORD | CURSE | RED_EYES | PATRICIAN));
                let best = ctx
                    .monsters(ctx.opp)
                    .into_iter()
                    .filter(|c| c.position.face_up && (zombie_world(&ctx) || ctx.view_data(c).race & (races::FIEND | races::ZOMBIE) != 0))
                    .max_by_key(|c| ctx.threat(c));
                if let Some(best) = best.filter(|c| big && ctx.threat(c) >= 1500) {
                    return t.pick_targeting(i, vec![best.at]);
                }
            }
        }
        if let Some(i) = t.activate(SHUTENDOJI) {
            return t.pick(i);
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        let field = ctx.monsters(ctx.me);
        let threat = ctx.opp_best_attack();
        let open = ctx.monsters(ctx.opp).is_empty();
        let battle = t.has(ChoiceKind::EnterBattle);
        // A Tribute that costs nothing: a borrowed monster, Goblin Zombie's
        // search, a small one that has done its work.
        let food = field.iter().map(|c| given(self, &ctx, c)).fold(-1.0, f64::max);
        Some(match (c.kind, code) {
            (ChoiceKind::NormalSummon, GOKU) => {
                let company = field.iter().any(|c| c.position.face_up && is_zombie(&ctx, c)) || (zombie_world(&ctx) && !(open && field.is_empty()));
                if company { Some(4200.0) } else { None }
            }
            (ChoiceKind::SetMonster, GOKU) => None,
            (ChoiceKind::NormalSummon, LORD | CURSE | PATRICIAN | RED_EYES) if food >= 900.0 => Some(3000.0 + f64::from(ctx.data(code).attack) / 2.0 + if food >= 5000.0 { 500.0 } else { 0.0 }),
            (ChoiceKind::NormalSummon, KING) => Some(f64::from(servants(&ctx)) * 1000.0 + 800.0),
            (ChoiceKind::SetMonster, KING) => None,
            (ChoiceKind::SetMonster, LADY_IN_WIGHT) => Some(2100.0),
            (ChoiceKind::NormalSummon, LADY_IN_WIGHT) => None,
            (ChoiceKind::NormalSummon, ARMAGEDDON) => Some(2700.0),
            (ChoiceKind::NormalSummon, MASTER) => {
                let big = ctx.hand().iter().any(|c| thrown(self, &ctx, code_of(&ctx, c)) > 1000.0 && ctx.view_data(c).is_monster());
                Some(if big { 3400.0 } else if threat <= 1800 || open { 2300.0 } else { 1700.0 })
            }
            (ChoiceKind::NormalSummon, CONDUCTOR) => {
                let paid = ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, VIRUS));
                Some(if paid { 3300.0 } else { 2050.0 })
            }
            // He attacks into something bigger and brings a Zombie of 2000.
            (ChoiceKind::NormalSummon, TURTLE) if battle && !open && threat >= 1200 && threat <= 2300 && ctx.my_lp() > 3000 => Some(2500.0),
            (ChoiceKind::NormalSummon, TURTLE) if battle && open => Some(1900.0),
            (ChoiceKind::SetMonster, TURTLE) => Some(1800.0),
            (ChoiceKind::NormalSummon, GOBLIN) if battle && open => Some(1800.0),
            (ChoiceKind::SetMonster, GOBLIN) => Some(1750.0),
            (ChoiceKind::SetMonster, TOWER) if !ctx.face_up_on_field(ctx.me, TOWER) => Some(1200.0),
            _ => return None,
        })
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let i = t.find(ChoiceKind::Attack, Some(TURTLE), None)?;
        let turtle = t.view(t.choice(i))?;
        if ctx.free_monster_zones(ctx.me) == 0 && !ctx.my_turn() {
            return None;
        }
        // The smallest that destroys him: what he brings attacks it next.
        let bigger = ctx
            .monsters(ctx.opp)
            .into_iter()
            .filter(|c| c.position.face_up && c.position.attack && c.attack >= turtle.attack)
            .min_by_key(|c| c.attack)?;
        let cost = bigger.attack - turtle.attack;
        if cost <= 1200 && ctx.my_lp() - cost >= 2000 {
            return t.pick_targeting(i, vec![bigger.at]);
        }
        None
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(i);
        let from = choice.at().map(|at| at.location);
        Some(match ctx.canonical(choice.code()?) {
            TURTLE | GOBLIN | PALADIN | ARMAGEDDON | RED_EYES | DOOMKAISER => Response::new(130.0),
            code @ (VIRUS | ERADICATOR) => virus_now(t, code).map_or_else(Response::no, |c| Response::targeting(105.0, vec![c.at])),
            KING if servants(&ctx) >= 2 => Response::new(130.0),
            KING => Response::no(),
            LORD if from == Some(Location::Graveyard) => Response::new(125.0),
            CURSE if from == Some(Location::Graveyard) => if ctx.my_lp() > 1500 { Response::new(124.0) } else { Response::no() },
            CONDUCTOR | MASTER | MEZUKI | GENESIS | SHUTENDOJI | MITE | PLAGUE if !matches!(from, Some(Location::Graveyard)) => Response::no(),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(m.code?);
        let by = t.memory.last_activated.map(|c| ctx.canonical(c)).unwrap_or(0);
        let mine = m.at.controller == ctx.me;
        let hint = t.decision.hint;
        if hint == Hint::AttackTarget && !mine {
            return declined(&ctx, m);
        }
        match hint {
            Hint::SpecialSummon | Hint::Target if matches!(by, TURTLE | BOOK | MEZUKI | MASTER | GENESIS | MUMMY | ONE_FOR_ONE | CONDUCTOR) && ctx.data(code).is_monster() => {
                if m.at.location == Location::MonsterZone {
                    return None;
                }
                if by == MUMMY {
                    // What no Normal Summon brings comes this way.
                    let waits = matches!(code, LORD | CURSE | PATRICIAN | RED_EYES | DESPAIR) || ctx.data(code).tributes() > 0;
                    let king = if code == KING { f64::from(servants(&ctx)) * 1000.0 } else { f64::from(ctx.data(code).attack) };
                    return Some(king + if waits && code != GOKU { 3000.0 } else { 0.0 });
                }
                if by == TURTLE {
                    return Some(self.recruit(&ctx, code));
                }
                return Some(body(&ctx, code, m.at.location));
            }
            _ => {}
        }
        if !mine {
            return None;
        }
        match hint {
            Hint::AddToHand if m.at.location == Location::Deck || by == NIGHTMARE => return Some(self.wanted(&ctx, code)),
            Hint::ToGraveyard if m.at.location == Location::Deck => {
                let lies = ctx.graveyard(ctx.me).iter().any(|c| matches!(code_of(&ctx, c), LORD | CURSE | RED_EYES | DESPAIR));
                return Some(match code {
                    MEZUKI if lies => 5500.0,
                    SERVANT => 5000.0,
                    WIGHTMARE => 4900.0,
                    LORD | RED_EYES if ctx.in_hand(BOOK) => 4850.0,
                    LADY_IN_WIGHT => 4800.0,
                    MEZUKI => 4700.0,
                    LORD => 4000.0,
                    CURSE => 3500.0,
                    _ => 0.0,
                });
            }
            Hint::Discard | Hint::ToGraveyard if m.at.location == Location::Hand => return Some(thrown(self, &ctx, code)),
            Hint::Release | Hint::Tribute => {
                let card = ctx.card(m.at)?;
                if matches!(by, VIRUS | ERADICATOR | GREED) && hint == Hint::Release {
                    return Some(match code {
                        CONDUCTOR => 5000.0,
                        ZOMBYRA => 4500.0,
                        _ if !ours(code) => 6000.0,
                        _ => -f64::from(value(self, &ctx, None, Some(card))),
                    });
                }
                return Some(given(self, &ctx, card));
            }
            Hint::Banish if m.at.location == Location::Graveyard => {
                return Some(match code {
                    KING => 1000.0,
                    SERVANT => 3000.0,
                    WIGHTMARE => 2500.0,
                    LADY_IN_WIGHT => 2000.0,
                    TURTLE | GOBLIN | MAMMOTH | TOWER | PALADIN => 2000.0,
                    LORD | CURSE | MEZUKI | RED_EYES => -3000.0,
                    _ => -f64::from(ctx.data(code).attack),
                });
            }
            Hint::ToDeck => return Some(match code {
                LORD | CURSE | PATRICIAN | RED_EYES => 2000.0,
                _ => thrown(self, &ctx, code).min(1500.0),
            }),
            _ => {}
        }
        if by == SWAP && m.at.location == Location::MonsterZone {
            return Some(match code {
                MAMMOTH => 9000.0,
                GOBLIN => 5000.0,
                TURTLE => 4800.0,
                _ => -f64::from(value(self, &ctx, None, ctx.card(m.at))),
            });
        }
        material_score(&ctx, m, hint)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let threat = ctx.opp_best_attack();
        let fights = ctx.my_turn() && ctx.main1();
        match ctx.canonical(code) {
            LADY_IN_WIGHT | TOWER | REAPER | WIGHTMARE | SERVANT => Some(Position::FACE_UP_DEFENSE),
            KING if servants(&ctx) * 1000 >= threat => Some(Position::FACE_UP_ATTACK),
            // In their turn the Curse falls without a loss of Life Points.
            LORD | CURSE | PATRICIAN | TURTLE | GOBLIN if !fights && threat > ctx.data(code).attack => Some(Position::FACE_UP_DEFENSE),
            CONDUCTOR | KASHA | GOKU => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        extra_allowed(t, c)
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        // Two numbers of the die: the most cards.
        if t.memory.last_activated.map(|c| t.ctx.canonical(c)) != Some(SIXTH_SENSE) {
            return None;
        }
        t.choices().filter(|(_, c)| c.kind == ChoiceKind::Announce).max_by_key(|(_, c)| c.description).map(|(i, _)| i)
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        // Spell or Trap, for the virus.
        if t.memory.last_activated.map(|c| t.ctx.canonical(c)) != Some(ERADICATOR) {
            return None;
        }
        let trap = virus_takes(&t.ctx, ERADICATOR).1;
        t.choices().filter(|(_, c)| c.kind == ChoiceKind::Option).nth(usize::from(trap)).map(|(i, _)| i)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        // Nothing of ours is DARK and big enough: a virus waits as well Set.
        (ctx.canonical(code) == PLASMA).then_some(false)
    }
}

impl Pilot {
    /// Whom Pyramid Turtle brings.
    fn recruit(&self, ctx: &Ctx, code: u32) -> f64 {
        // Attackers they still have this Battle Phase: Turtles take a blow
        // each, and the last one leaves a big Zombie standing.
        let blows = if ctx.my_turn() { 0 } else {
            ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up && c.position.attack && c.battles == 0 && c.attack > 2000).count()
        };
        match code {
            TURTLE if blows > 0 => 4000.0,
            CURSE if blows > 0 => 3500.0,
            KING => f64::from(servants(ctx)) * 1000.0 + 50.0,
            GOKU => 2500.0,
            RED_EYES => 2450.0,
            LORD if ctx.in_hand(GENESIS) => 2700.0,
            MASTER if ctx.in_hand(KASHA) && ctx.my_turn() => 2300.0,
            TOWER if ctx.face_up_on_field(ctx.me, TOWER) => 2350.0,
            _ => {
                let dark = ctx.data(code).attribute & attributes::DARK != 0;
                body(ctx, code, Location::Deck) + if dark { 10.0 } else { 0.0 }
            }
        }
    }
}
