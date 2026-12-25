//! Monsters of no one theme, the Extra Deck's among them, that many themes share.
use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{races, CardData};
use ygo_policies::ctx::Ctx;
use ygo_policies::generic::Generic;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Position};
use ygo_policies::{staples, tactics};

use super::{spells, traps};

const EXILED_FORCE: u32 = 74131780;
const COMMAND_KNIGHT: u32 = 10375182;
const DD_WARRIOR_LADY: u32 = 7572887;
const GRAND_MOLE: u32 = 80344569;
const SNIPE_HUNTER: u32 = 84290642;
const MARAUDING_CAPTAIN: u32 = 2460565;
const TRIDENT_WARRIOR: u32 = 20474741;
const SANGAN: u32 = 26202165;
const MARSHMALLON: u32 = 31305911;
const SPIRIT_REAPER: u32 = 23205979;
const ARMAGEDDON_KNIGHT: u32 = 28985331;
const DARK_GREPHER: u32 = 14536035;
const SUMMONER_MONK: u32 = 423585;
const LONEFIRE_BLOSSOM: u32 = 48686504;
const RESCUE_CAT: u32 = 14878871;
const ABYSS_SOLDIER: u32 = 18318842;
const TIME_WIZARD: u32 = 71625222;
const FORTRESS_DRAGON: u32 = 79229522;
const TRAGOEDIA: u32 = 98777036;
const DARKNESS_NEOSPHERE: u32 = 60417395;
const MANTICORE_OF_DARKNESS: u32 = 77121851;

/// Destroyed by battle, they take the monster that did it with them.
const NEWDORIA: u32 = 4335645;
const YOMI_SHIP: u32 = 51534754;
const EXPLODER_DRAGON: u32 = 20586572;
const AVENGERS: [u32; 3] = [NEWDORIA, YOMI_SHIP, EXPLODER_DRAGON];

/// Destroyed by battle, they bring another monster from the Deck.
const RECRUITERS: [u32; 10] = [
    83011277, // Mystic Tomato
    97017120, // Giant Rat
    95956346, // Shining Angel
    57839750, // Mother Grizzly
    84834865, // Flying Kamakiri #1
    60806437, // UFO Turtle
    39191307, // Masked Dragon
    93107608, // Howling Insect
    77044671, // Pyramid Turtle
    5438492,  // Warrior Lady of the Wasteland
];

/// So do these, face-down and as many as there are.
const SWARMS: [u32; 2] = [
    22567609, // Nimble Momonga
    95178994, // Giant Germ
];

/// Hand cards that answer an attack: Summoned, they are wasted.
const BATTLE_FADER: u32 = 19665973;
const HONEST: u32 = 37742478;

const ZABORG: u32 = 51945556;
const GRANMARG: u32 = 60229110;
const MOBIUS: u32 = 4929256;
const SWIFT_SCARECROW: u32 = 18964575;
const THESTALOS: u32 = 26205777;
const CAIUS: u32 = 9748752;
const RAIZA: u32 = 73125233;

#[derive(Clone, Default)]
pub struct Monsters;

/// Their monster most worth an effect of `by`, of those no attacker of ours
/// takes in battle.
fn problem<'a>(t: &Turn<'a>, by: u32, least: i32, aimed: bool, destroys: bool) -> Option<&'a CardView> {
    let ctx = t.ctx;
    if ctx.effects_drained() || ctx.wasted(by) {
        return None;
    }
    let theirs = ctx
        .monsters(ctx.opp)
        .into_iter()
        .filter(|c| ctx.threat(c) >= least && ctx.reaches(c, by, aimed, destroys) && !staples::battle_takes(t, c))
        .map(|c| (ctx.threat(c) as f64, c));
    t.memory.ties.best(theirs).map(|(_, c)| c)
}

/// The monster of ours whose effect this choice activates.
fn effect_of(t: &Turn, choice: &Choice) -> Option<u32> {
    let on_field = choice.kind == ChoiceKind::Activate && choice.at().is_some_and(|at| at.location == Location::MonsterZone);
    choice.code().filter(|_| on_field).map(|code| t.ctx.canonical(code))
}

/// The last monster before attackers of ours that end the duel, without the
/// ATK of `less`, which is spent on it.
fn last_blocker<'a>(t: &Turn<'a>, by: u32, less: Option<u32>, destroys: bool) -> Option<&'a CardView> {
    let ctx = t.ctx;
    let theirs = ctx.monsters(ctx.opp);
    let attack: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c) && !less.is_some_and(|code| ctx.is(c, code))).map(|c| c.attack).sum();
    let opens = theirs.len() == 1 && ctx.main1() && attack >= ctx.opp_lp() && !ctx.wasted(by) && !ctx.effects_drained();
    theirs.into_iter().next().filter(|c| opens && ctx.reaches(c, by, true, destroys))
}

/// What the effect of a monster of ours, once offered, goes for; `None`: it
/// is not worth its price now.
fn aim<'a>(t: &Turn<'a>, code: u32) -> Option<&'a CardView> {
    let ctx = t.ctx;
    match code {
        EXILED_FORCE => last_blocker(t, code, Some(code), true).or_else(|| problem(t, code, 1000, true, true)),
        // A card for two throws of three.
        SNIPE_HUNTER => {
            let price = ctx.hand().into_iter().filter_map(|c| c.code).map(|c| spare(&ctx, c)).min()?;
            last_blocker(t, code, None, true).or_else(|| problem(t, code, 1500, true, true).filter(|c| ctx.threat(c) * 2 / 3 >= price))
        }
        // What goes back to the hand comes again: a card is paid for what does
        // not, or for the way to the last attack.
        ABYSS_SOLDIER => last_blocker(t, code, None, false)
            .or_else(|| problem(t, code, 1500, true, false).filter(|c| ctx.view_data(c).is_extra() || ctx.view_data(c).level >= 5)),
        _ => None,
    }
}

/// What a card of the hand is worth as a price: a monster that waits for
/// Tributes we do not have is the first to go.
fn spare(ctx: &Ctx, code: u32) -> i32 {
    let data = ctx.data(code);
    let worth = value(&Monsters, ctx, Some(code), None);
    if data.is_monster() && data.tributes() as usize > ctx.monsters(ctx.me).len() { worth / 3 } else { worth }
}

/// One throw for the whole field: theirs, or ours with half its ATK.
fn gamble(ctx: &Ctx) -> bool {
    let theirs: i32 = ctx.monsters(ctx.opp).into_iter().map(|c| ctx.threat(c)).sum();
    let ours: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.is(c, TIME_WIZARD)).map(|c| c.attack.max(0)).sum();
    theirs >= 2000 && theirs >= ours * 2 && ours < ctx.my_lp() && !ctx.effects_drained()
}

/// The engine's question whether an attack of ours goes on, once their field
/// has changed under it: a monster more, or the one we attacked gone.
const GOES_ON: u64 = 30;

/// Our monster whose attack is in question.
fn our_attacker<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.battle_attacker().filter(|c| c.at.controller == ctx.me)
}

/// What this blow brings us; nothing or less: it is better not struck.
fn blow(ctx: &Ctx, attacker: &CardView, target: &CardView) -> f64 {
    let trick = [Generic.attack_trick(ctx, attacker), spells::Spells.attack_trick(ctx, attacker), traps::Traps.attack_trick(ctx, attacker)];
    let outcome = Monsters
        .attack_outcome(ctx, attacker, target)
        .or_else(|| Generic.attack_outcome(ctx, attacker, target))
        .unwrap_or_else(|| tactics::default_outcome(ctx, attacker, target, trick.into_iter().max().unwrap_or(0)));
    let (ours, theirs) = (value(&Monsters, ctx, None, Some(attacker)) as f64, ctx.threat(target) as f64);
    match outcome {
        Outcome::Win { trick } => theirs + if trick { 400.0 } else { 1000.0 },
        Outcome::Trade => theirs - ours,
        Outcome::Bounce => 0.0f64.min((attacker.attack - ctx.battle_stat(target)) as f64),
        Outcome::Lose => -ours - (ctx.battle_stat(target) - attacker.attack) as f64,
    }
}

/// Of the monsters offered, the Tuner and the other that make the best
/// Synchro Monster together.
fn synchro_pair(t: &Turn) -> Option<(u32, u32)> {
    let ctx = t.ctx;
    let mut offered: Vec<u32> = t.choices().flat_map(|(_, c)| c.card.iter().chain(c.members.iter())).filter_map(|m| m.code).map(|c| ctx.canonical(c)).collect();
    offered.sort_unstable();
    offered.dedup();
    let of = |code: &u32| -> &CardData { ctx.data(*code) };
    let tuners = offered.iter().filter(|c| of(c).is_tuner());
    tuners
        .flat_map(|a| offered.iter().filter(|b| !of(b).is_tuner()).map(move |b| (*a, *b)))
        .filter_map(|(a, b)| tactics::synchro_worth(&Monsters, &ctx, of(&a).level + of(&b).level).map(|worth| (worth + of(&b).attack / 10, (a, b))))
        .max_by_key(|(worth, _)| *worth)
        .map(|(_, pair)| pair)
}

/// With no battle left this turn, a monster that loses to what stands before
/// it does so without the damage, unless a smaller one of theirs, which it
/// holds off as it is, gains by it, or one that pierces a lower DEF.
fn withdraws(t: &Turn, card: &CardView) -> bool {
    let ctx = t.ctx;
    if !card.position.attack || !card.position.face_up || (ctx.main1() && t.has(ChoiceKind::EnterBattle)) {
        return false;
    }
    let theirs = ctx.monsters(ctx.opp);
    let pierced = card.defense < card.attack && theirs.iter().any(|c| c.position.face_up && c.attack > card.defense && ctx.facts(c).striking.piercing);
    card.attack < ctx.opp_best_attack() && !pierced && !theirs.iter().any(|c| c.position.face_up && c.attack <= card.attack && c.attack > card.defense)
}

/// What a Monarch takes as he comes, with one of our monsters gone for him.
/// `None`: he would have to take a card of ours.
fn monarch(ctx: &Ctx, code: u32) -> Option<f64> {
    let theirs = |monsters_only: bool| {
        ctx.monsters(ctx.opp)
            .into_iter()
            .chain(ctx.spell_traps(ctx.opp).into_iter().filter(move |_| !monsters_only))
            .filter(|c| ctx.reaches(c, code, true, !matches!(code, CAIUS | RAIZA)))
            .map(|c| ctx.threat(c))
            .max()
    };
    let hidden = |player: u8| ctx.monsters(player).into_iter().filter(|c| !c.position.face_up).count() + ctx.set_backrow(player).len();
    match code {
        ZABORG => theirs(true).map(|worth| worth as f64 * 0.7),
        CAIUS | RAIZA => theirs(false).map(|worth| worth as f64 * 0.7),
        GRANMARG if hidden(ctx.opp) > 0 => Some(900.0),
        GRANMARG => (ctx.set_backrow(ctx.me).is_empty()).then_some(0.0),
        MOBIUS => Some(600.0 * ctx.spell_traps(ctx.opp).len().min(2) as f64),
        THESTALOS => Some(if ctx.hand_size(ctx.opp) > 0 { 500.0 } else { 0.0 }),
        _ => None,
    }
}

/// What a recruiter brings, by the moment: in our Battle Phase what rids us
/// of the monster it died to, or attacks still; in theirs what holds the
/// attacks to come; else the best body for our next turn.
fn recruited(t: &Turn, code: u32) -> f64 {
    let ctx = t.ctx;
    let data = ctx.data(code);
    let attack = data.attack.max(0) as f64;
    let works = !ctx.effects_drained() && !ctx.wasted(code);
    if ctx.my_turn() {
        let best = ctx.monsters(ctx.opp).into_iter().filter(|c| !staples::battle_takes(t, c)).map(|c| ctx.threat(c)).max().unwrap_or(0);
        if works && best >= 1500 {
            match code {
                DD_WARRIOR_LADY => return 9000.0,
                EXILED_FORCE => return 8800.0,
                GRAND_MOLE => return 8500.0,
                EXPLODER_DRAGON | NEWDORIA | YOMI_SHIP => return 8000.0,
                SNIPE_HUNTER if ctx.hand_size(ctx.me) > 0 => return 7500.0,
                _ => {}
            }
        }
        return attack + if attack > ctx.opp_best_attack() as f64 { 800.0 } else { 0.0 };
    }
    let coming = ctx
        .monsters(ctx.opp)
        .into_iter()
        .filter(|c| c.position.face_up && c.position.attack && c.battles == 0 && ctx.obs.battle_attacker != Some(c.at))
        .map(|c| c.attack)
        .max();
    if let Some(coming) = coming {
        if works && matches!(code, MARSHMALLON | SPIRIT_REAPER) {
            return 9000.0 - coming as f64 / 10.0;
        }
        if works && coming >= 1500 && (code == DD_WARRIOR_LADY || AVENGERS.contains(&code)) {
            return 8500.0;
        }
        if works && RECRUITERS.contains(&code) {
            return 8000.0 + attack / 10.0;
        }
    }
    let partner = tactics::synchro_with_tuner(&Monsters, &ctx, data.level).filter(|_| data.is_tuner()).unwrap_or(0);
    attack.max(data.defense as f64 * 0.8) + if partner > 0 { 900.0 } else { 0.0 }
}

/// What a card sent from the Deck to the Graveyard does there. One that asks
/// to be sent from the field (Sangan) does nothing; with a revival in the hand
/// a big monster is brought back.
fn dumped(t: &Turn, code: u32) -> f64 {
    const GRAVEYARD: u16 = 0x10;
    const TRIGGER: u16 = 0x80 | 0x200;
    let ctx = t.ctx;
    let data = ctx.data(code);
    let there = |lasting: bool| ctx.db.effects(code).iter().any(|e| e.range & GRAVEYARD != 0 && (e.effect_type & TRIGGER == 0) == lasting);
    let works = if there(true) { 3000.0 } else if there(false) { 1000.0 } else { 0.0 };
    let revived = ctx.hand().into_iter().chain(ctx.spell_traps(ctx.me)).filter_map(|c| c.code).any(|c| staples::is_revival(ctx.canonical(c)));
    let body = if revived { data.attack.max(0) as f64 } else { data.tributes() as f64 * 100.0 };
    works + body - 600.0 * ctx.count_in(ctx.me, Location::Graveyard, code) as f64
}

/// What a search takes before a mere body: the answer to a monster we cannot
/// beat, or what stops an attack when nothing of ours stands.
fn searched(t: &Turn, code: u32) -> Option<f64> {
    let ctx = t.ctx;
    if code == BATTLE_FADER {
        let bare = ctx.monsters(ctx.me).is_empty() && ctx.opp_attack_potential() >= 1500;
        return (bare && !ctx.in_hand(BATTLE_FADER)).then_some(9000.0);
    }
    if !matches!(code, EXILED_FORCE | DD_WARRIOR_LADY | GRAND_MOLE | SNIPE_HUNTER) || ctx.in_hand(code) {
        return None;
    }
    let threat = ctx.threat(problem(t, code, 1500, code == EXILED_FORCE || code == SNIPE_HUNTER, code == EXILED_FORCE || code == SNIPE_HUNTER)?);
    Some(if code == SNIPE_HUNTER { 4000.0 } else { 6000.0 } + threat as f64 / 10.0)
}

impl Strategy for Monsters {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        // A card given up for nothing much of theirs is lost.
        match effect_of(t, choice) {
            Some(code @ (EXILED_FORCE | SNIPE_HUNTER | ABYSS_SOLDIER)) => aim(t, code).is_none(),
            Some(TIME_WIZARD) => !gamble(&t.ctx),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        // A Beast alone gives way to two.
        for code in [RESCUE_CAT, TIME_WIZARD] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        for code in [EXILED_FORCE, SNIPE_HUNTER, ABYSS_SOLDIER] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                let target = aim(t, code).map(|c| c.at);
                if let Some(at) = target {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let index = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && t.view(c).is_some_and(|card| withdraws(t, card)))?;
        t.pick(index)
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let ours = ctx.monsters(ctx.me);
        let threat = ctx.opp_best_attack();
        let open = ctx.monsters(ctx.opp).is_empty();
        match code {
            // It waits for a monster that no attacker of ours takes; before
            // that it is a body for want of any other.
            EXILED_FORCE if !ctx.effects_drained() => {
                if !up {
                    return Some(None);
                }
                Some(match problem(t, code, 1500, true, true) {
                    Some(card) => Some(1500.0 + ctx.threat(card) as f64),
                    None if ours.is_empty() => Some(300.0),
                    None => None,
                })
            }
            // Beside another monster nothing can attack him, and each Warrior
            // strikes for 400 more; alone he is a wall.
            COMMAND_KNIGHT if !ctx.effects_drained() => {
                let stands = !ours.is_empty() || open || threat < 1600;
                if !stands {
                    return None;
                }
                let warriors = ours.iter().filter(|c| ctx.can_attack(c) && ctx.view_data(c).race & races::WARRIOR != 0).count();
                Some(up.then_some(2000.0 + 400.0 * warriors as f64))
            }
            // She takes what we cannot beat with her.
            DD_WARRIOR_LADY if up => {
                let card = problem(t, code, 1800, false, false)?;
                Some(Some(800.0 + ctx.threat(card) as f64))
            }
            // Back to the hand with it, and again next turn: an Extra Deck
            // monster does not come back.
            GRAND_MOLE if up => {
                let card = problem(t, code, 1500, false, false)?;
                Some(Some(ctx.threat(card) as f64 + if ctx.view_data(card).is_extra() { 1500.0 } else { 200.0 }))
            }
            // Set, they wait for the attack that sets them off.
            NEWDORIA | YOMI_SHIP | EXPLODER_DRAGON if !up => {
                problem(t, code, 1500, false, true)?;
                Some(Some(1900.0))
            }
            // Their Summon is for the monster they bring: before all a partner
            // for a Synchro Summon.
            MARAUDING_CAPTAIN | TRIDENT_WARRIOR if !ctx.effects_drained() => {
                let own = ctx.data(code);
                let brought: Vec<&CardData> = ctx
                    .hand()
                    .into_iter()
                    .filter(|c| Some(c.at) != choice.at())
                    .map(|c| ctx.view_data(c))
                    .filter(|d| d.is_monster() && if code == TRIDENT_WARRIOR { d.level == 3 } else { d.level <= 4 })
                    .collect();
                if let Some(worth) = brought.iter().filter(|d| d.is_tuner()).filter_map(|d| tactics::synchro_worth(self, &ctx, own.level + d.level)).max() {
                    return Some(up.then_some(2000.0 + worth as f64));
                }
                if code == TRIDENT_WARRIOR || !brought.is_empty() {
                    return None;
                }
                Some(match up {
                    true => (open || threat < own.attack).then_some(1000.0),
                    false => ours.is_empty().then_some(-100.0),
                })
            }
            // Set, it holds a turn and is replaced from the Deck: before a
            // body that only falls to what stands there.
            _ if !up && (RECRUITERS.contains(&code) || SWARMS.contains(&code)) && !ctx.wasted(code) => {
                let beaten = t.choices().any(|(_, c)| {
                    c.kind == ChoiceKind::NormalSummon && c.code().is_some_and(|k| ctx.data(k).tributes() == 0 && ctx.attack_once_up(k) > threat)
                });
                (!open && !beaten).then_some(Some(2600.0))
            }
            // What he sends to the Graveyard is his work, not his body.
            ARMAGEDDON_KNIGHT if !ctx.effects_drained() => Some(up.then_some(2900.0)),
            SUMMONER_MONK if !ctx.effects_drained() && ctx.hand().into_iter().any(|c| ctx.view_data(c).is_spell()) => Some(up.then_some(3000.0)),
            RESCUE_CAT | LONEFIRE_BLOSSOM if !ctx.effects_drained() && !ctx.wasted(code) => Some(up.then_some(3300.0)),
            TIME_WIZARD if up => Some(gamble(&ctx).then_some(2500.0)),
            BATTLE_FADER => Some(None),
            HONEST => {
                let other = t.choices().any(|(_, c)| {
                    matches!(c.kind, ChoiceKind::NormalSummon | ChoiceKind::SetMonster) && c.code().map(|k| ctx.canonical(k)) != Some(HONEST)
                });
                if other || !ours.is_empty() {
                    return Some(None);
                }
                Some((!up).then_some(500.0))
            }
            ZABORG | GRANMARG | MOBIUS | THESTALOS | CAIUS | RAIZA if up => {
                // The Tribute is our least monster: not one that fights as
                // well as he does.
                let least = ours.iter().map(|c| c.attack.max(0)).min()?;
                let takes = if ctx.effects_drained() || ctx.wasted(code) { Some(0.0) } else { monarch(&ctx, code) };
                Some(takes.filter(|takes| least < 2000 || *takes >= 1500.0).map(|takes| 2750.0 + takes - least as f64 / 2.0))
            }
            _ => None,
        }
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        // It comes for their Machines; of ours it takes several attackers for
        // one.
        (ctx.canonical(choice.code()?) == FORTRESS_DRAGON)
            .then(|| ctx.monsters(ctx.opp).into_iter().any(|c| c.position.face_up && ctx.view_data(c).race & races::MACHINE != 0))
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        (t.ctx.canonical(code) == FORTRESS_DRAGON).then_some(Position::FACE_UP_ATTACK)
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // Our own go down with what destroys them, for the damage.
        let code = ctx.canonical(attacker.code?);
        if !AVENGERS.contains(&code) || attacker.at.controller != ctx.me || ctx.effectless(attacker) || ctx.wasted(code) || !target.position.face_up {
            return None;
        }
        let outcome = tactics::default_outcome(ctx, attacker, target, 0);
        let damage = if code == EXPLODER_DRAGON { 0 } else { target.attack - attacker.attack };
        let affordable = damage <= 1500 && damage * 3 <= ctx.my_lp();
        (outcome == Outcome::Lose && target.position.attack && affordable && ctx.reaches(target, code, code == NEWDORIA, true)).then_some(Outcome::Trade)
    }

    /// An attack goes on only where it still wins something.
    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        if !t.choices().any(|(_, c)| c.description == GOES_ON && c.card.is_none()) {
            return None;
        }
        let attacker = our_attacker(&ctx)?;
        let theirs = ctx.monsters(ctx.opp);
        Some(theirs.is_empty() || theirs.into_iter().any(|c| blow(&ctx, attacker, c) > 0.0))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let from = choice.at()?.location;
        match code {
            // It ends their Battle Phase and leaves a body to Tribute.
            BATTLE_FADER if from == Location::Hand => {
                let (attacker, target) = ctx.incoming_attack()?;
                if target.is_some() || t.own_top() || ctx.wasted(code) {
                    return Some(Response::no());
                }
                let hurts = attacker.attack >= 1000 || ctx.attack_hurts(attacker, None) || staples::at_stake(&ctx, Some(attacker));
                Some(if hurts { Response::new(90.0) } else { Response::no() })
            }
            // Nothing gained when she stands and it is nothing much.
            DD_WARRIOR_LADY if from == Location::MonsterZone || from == Location::Graveyard => {
                let (attacker, target) = (ctx.battle_attacker()?, ctx.battle_target()?);
                let (she, enemy) = if attacker.at.controller == ctx.me { (attacker, target) } else { (target, attacker) };
                let falls = if she.position.attack { enemy.position.attack && enemy.attack >= she.attack } else { enemy.attack > she.defense };
                Some(if falls || ctx.threat(enemy) > 1800 || ctx.battle_proof(enemy) { Response::new(110.0) } else { Response::no() })
            }
            // As large as the hand he leaves behind, or the only one between
            // us and the attacks to come.
            TRAGOEDIA if from == Location::Hand => {
                let stands = ctx.hand_size(ctx.me) >= 4 || ctx.monsters(ctx.me).is_empty();
                Some(if stands { Response::new(85.0) } else { Response::no() })
            }
            // It ends their Battle Phase, for the blow that would end the
            // duel or for a heavy turn.
            SWIFT_SCARECROW if from == Location::Hand => {
                let (attacker, _) = ctx.incoming_attack()?;
                let yet = |c: &&CardView| c.position.face_up && c.position.attack && (c.battles == 0 || c.at == attacker.at);
                let coming: i32 = ctx.monsters(ctx.opp).into_iter().filter(yet).map(|c| c.attack).sum();
                Some(if coming >= ctx.my_lp() || coming >= 2400 { Response::new(64.0) } else { Response::no() })
            }
            // With nothing of theirs to destroy he would take one of ours.
            MOBIUS if ctx.spell_traps(ctx.opp).is_empty() => Some(Response::no()),
            // Always worth the two Fiends it costs.
            DARKNESS_NEOSPHERE if from == Location::Hand => Some(Response::new(88.0)),
            // Two of them would bring each other back for ever.
            MANTICORE_OF_DARKNESS if from == Location::Graveyard && t.memory.activated.iter().any(|c| ctx.canonical(*c) == code) => Some(Response::no()),
            _ => None,
        }
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if t.decision.hint == Hint::AttackTarget && member.at.controller == ctx.opp {
            // The attack goes on, and what it was meant for is gone.
            return Some(blow(&ctx, our_attacker(&ctx)?, ctx.card(member.at)?));
        }
        if member.at.controller != ctx.me {
            return None;
        }
        let source = ctx.canonical(t.memory.last_activated?);
        if source == MOBIUS && member.at.location == Location::SpellTrapZone {
            return Some(-1000.0);
        }
        let code = ctx.canonical(member.code?);
        if member.at.location == Location::Hand && matches!(source, SNIPE_HUNTER | ABYSS_SOLDIER) {
            return Some(-spare(&ctx, code) as f64);
        }
        if member.at.location != Location::Deck {
            return None;
        }
        match t.decision.hint {
            Hint::ToGraveyard if matches!(source, ARMAGEDDON_KNIGHT | DARK_GREPHER) => Some(dumped(t, code)),
            Hint::SpecialSummon if source == RESCUE_CAT => {
                // The Tuner first, and then its partner, not another copy.
                let first = t.decision.selected.is_empty();
                let pair = synchro_pair(t);
                if first && pair.is_none() {
                    return None;
                }
                Some(match pair {
                    Some((tuner, _)) if first && code == tuner => 6000.0,
                    Some((_, other)) if code == other => 5000.0,
                    _ if ctx.data(code).is_tuner() => 0.0,
                    _ => ctx.data(code).attack as f64,
                })
            }
            Hint::SpecialSummon if RECRUITERS.contains(&source) => Some(recruited(t, code)),
            Hint::AddToHand if source == SANGAN => searched(t, code),
            _ => None,
        }
    }
}
