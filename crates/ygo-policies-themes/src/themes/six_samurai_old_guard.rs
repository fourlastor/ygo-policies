//! The `six-samurai-old-guard` theme: bodies of different names, two or three
//! a turn, and the cards that ask for a full table.
//!
//! The hand-made pilot of the Legendary Six Samurai stands under this one: it
//! knows Kageki, the counters, Kagemusha's Synchro Monster and who pays for
//! whom. Written here is what the old guard adds. Six Strike - Triple Impact
//! is a plan of the turn: when three Samurai can stand, they come first, in
//! Attack Position, no Synchro Monster takes two of them, and it clears what
//! stops the attack. Backs to the Wall ends the duel with the names in the
//! Graveyard, or saves it when the last Life Points were lost anyway.
//! Breakthrough! sends everybody past the blockers once one has fallen, The
//! Six Samurai - Zanji and Irou attack what they destroy without beating it,
//! Shien's Footsoldier runs into a bigger monster for a Samurai of the Deck,
//! and those who leave in the End Phase pay for the others. Fighters are
//! Normal Summoned and never Set; Kamon and Yaichi come first when there is a
//! card for them to destroy.
//!
//! Over both stands the shared planner with what it must know of them
//! ([`Guard`]): who brings whom, the Traps that raise Samurai for an evening,
//! Triple Impact as a step of the turn.
use ygo_policies::agent::{Hostile, Outcome, Response, Strategy, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::six_samurai::SixSamurai;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::lethal;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::cards::CardData;
use ygo_policies::{staples, tactics};

use crate::shared::planner::{self, distinct, Body, By, Card, Deck, Gain, State, Step, World};
use crate::common::choices::{asker, card_of};

const ASCETICISM: u32 = 27821104;
const BACKS_TO_THE_WALL: u32 = 32603633;
const BREAKTHROUGH: u32 = 96218085;
const CARD_TROOPER: u32 = 85087012;
const CHAMBERLAIN: u32 = 44430454;
const CHANCELLOR: u32 = 38280762;
const DOUBLE_EDGED_SWORD: u32 = 21007444;
const ENISHI: u32 = 75116619;
const FOOLISH_BURIAL: u32 = 81439173;
const FOOTSOLDIER: u32 = 99675356;
const GATEWAY: u32 = 27970830;
const GRANDMASTER: u32 = 83039729;
const GREAT_SHOGUN_SHIEN: u32 = 63176202;
const HAND: u32 = 78792195;
const HAND_DESTRUCTION: u32 = 74519184;
const IROU: u32 = 27782503;
const KAGEKI: u32 = 2511717;
const KAGEMUSHA: u32 = 1498130;
const KAMON: u32 = 90397998;
const KIZAN: u32 = 49721904;
const NISASHI: u32 = 31904181;
const RETURN: u32 = 46874015;
const SCHEME: u32 = 77847678;
const SHI_EN: u32 = 29981921;
const SIX_SCROLLS: u32 = 54913680;
const SMOKE_SIGNAL: u32 = 54031490;
const STORM: u32 = 71934924;
const SWIFTSTRIKE_ARMOR: u32 = 84613836;
const TEMPLE: u32 = 53819808;
const TRIPLE_IMPACT: u32 = 81426505;
const UNITED: u32 = 72345736;
const UNITED_WE_STAND: u32 = 56747793;
const YAICHI: u32 = 64398890;
const YARIZA: u32 = 69025477;
const ZANJI: u32 = 95519486;
const SAMURAI: u16 = 0x3d;

/// Codes of the Samurai here for the turn only, and the turn.
#[derive(Clone, Default)]
pub struct Pilot {
    guests: Vec<u32>,
    since: u32,
    /// The one Breakthrough! sends ahead, and what he attacks.
    ahead: Option<(u32, CardRef, CardRef)>,
    /// Cards Brionac pays for the attack that ends the duel.
    sent: usize,
}

pub fn pilot() -> Box<dyn Layer> {
    planner::planned(Guard, Layers(vec![Box::<Pilot>::default(), Box::<SixSamurai>::default()]))
}

/// The deck as the planner of the turn knows it.
#[derive(Clone)]
struct Guard;

fn samurai(d: &CardData) -> bool {
    d.is_monster() && d.in_set(SAMURAI)
}

const CARDS: &[Card] = &[
    Card::new(KAGEKI, By::Summon).gives(Gain::Calls(Location::Hand, |d| samurai(d) && d.level <= 4)),
    Card::new(KIZAN, By::Hand).when(|w, s| s.field.iter().any(|b| b.code != KIZAN && samurai(w.ctx.data(b.code)))),
    Card::new(GRANDMASTER, By::Hand).when(|w, s| !s.stands(GRANDMASTER) && s.field.iter().any(|b| samurai(w.ctx.data(b.code)))),
    Card::new(SMOKE_SIGNAL, By::Spell).gives(Gain::Fetches(|d| samurai(d) && d.level <= 3)),
];

impl Deck for Guard {
    fn cards(&self) -> &'static [Card] {
        CARDS
    }

    /// The Traps that raise Samurai lie Set.
    fn begins(&self, t: &Turn, _: &World, s: &mut State) {
        for code in [DOUBLE_EDGED_SWORD, RETURN] {
            if t.activate(code).is_some() {
                s.spells.push(code);
            }
        }
    }

    fn first(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [GATEWAY, UNITED, TEMPLE] {
            if code == UNITED || !ctx.face_up_on_field(ctx.me, code) {
                if let Some(i) = t.activate_from(code, Location::Hand) {
                    return t.pick(i);
                }
            }
        }
        let counters = ctx.spell_traps(ctx.me).iter().find(|c| c.position.face_up && ctx.is(c, UNITED)).map_or(0, |c| c.counters);
        if counters >= 2 {
            if let Some(i) = t.activate_from(UNITED, Location::SpellTrapZone) {
                return t.pick(i);
            }
        }
        None
    }

    fn stands(&self, w: &World, s: &State, b: &Body) -> Option<f64> {
        let d = w.ctx.data(b.code);
        if b.code == SHI_EN {
            return Some(900.0 + 0.5 * d.attack as f64 + if s.field.iter().filter(|o| o.code == SHI_EN).count() == 1 { 600.0 } else { 0.0 });
        }
        // For nothing to clear the Rose is a plain body, and two cards.
        if b.code == planner::BLACK_ROSE && w.foes.is_empty() {
            return Some(1300.0);
        }
        if !samurai(d) {
            return None;
        }
        if b.evening {
            // He falls tonight, and his ATK is our damage.
            let tonight: i32 = s.field.iter().filter(|o| o.evening).map(|o| w.ctx.data(o.code).attack).sum();
            return Some(if tonight >= w.ctx.my_lp() - s.life { -9000.0 } else { -0.15 * d.attack as f64 });
        }
        let others = s.field.iter().filter(|o| samurai(w.ctx.data(o.code))).count().saturating_sub(1);
        Some(150.0 + 0.2 * once_there(&w.ctx, b.code, others) as f64)
    }

    /// Two of different names for a turn, or one.
    fn steps(&self, w: &World, s: &State, out: &mut Vec<(Step, State)>) {
        let back: Vec<u32> = distinct(&s.grave).into_iter().filter(|c| samurai(w.ctx.data(*c)) && !w.ctx.data(*c).is_extra() && *c != CHANCELLOR).collect();
        let mut raise = |trap: u32, codes: &[u32]| {
            if !s.spells.contains(&trap) || s.zones < codes.len() {
                return;
            }
            let mut next = s.clone();
            next.spells.retain(|c| *c != trap);
            let mut step = Step::new(trap, By::Spell);
            for code in codes {
                next.take_grave(*code);
                w.enter(&mut next, *code, true);
                if let Some(b) = next.field.last_mut() {
                    b.evening = true;
                }
                step = step.takes(*code).with(w.lies(*code));
            }
            out.push((step, next));
        };
        for (i, a) in back.iter().enumerate() {
            raise(RETURN, &[*a]);
            for b in &back[i + 1..] {
                raise(DOUBLE_EDGED_SWORD, &[*a, *b]);
            }
        }
        // Three stand: the blow that takes all their face-up monsters.
        let left = w.foes.len() - s.gone.min(w.foes.len());
        let three = s.field.iter().filter(|b| samurai(w.ctx.data(b.code))).count() >= 3;
        if three && left > 0 && (s.hand.contains(&TRIPLE_IMPACT) || s.spells.contains(&TRIPLE_IMPACT)) {
            let mut next = s.clone();
            if !next.take_hand(TRIPLE_IMPACT) {
                next.spells.retain(|c| *c != TRIPLE_IMPACT);
            }
            next.bonus += 550.0 * left as f64;
            next.gone = w.foes.len();
            out.push((Step::new(TRIPLE_IMPACT, By::Spell), next));
        }
    }
}

fn code_of(ctx: &Ctx, c: &CardView) -> u32 {
    c.code.map_or(0, |code| ctx.canonical(code))
}

fn is_samurai(ctx: &Ctx, c: &CardView) -> bool {
    let d = ctx.view_data(c);
    d.is_monster() && d.in_set(SAMURAI)
}

/// Our face-up Samurai.
fn table<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && is_samurai(ctx, c)).collect()
}

/// A face-up Samurai of ours under another name than this one's.
fn another(ctx: &Ctx, code: u32) -> bool {
    table(ctx).iter().any(|c| code_of(ctx, c) != code)
}

/// We can still attack this turn.
fn before_battle(t: &Turn) -> bool {
    t.ctx.my_turn() && t.ctx.main1() && t.has(ChoiceKind::EnterBattle) && t.ctx.attack_locks().is_empty()
}

/// Our attacks of this turn are over, or there are none.
fn after_battle(t: &Turn) -> bool {
    let ctx = t.ctx;
    ctx.my_turn() && (ctx.phase() == Some(Phase::Main2) || (t.decision.kind == DecisionKind::Idle && !t.has(ChoiceKind::EnterBattle)))
}

/// Our own turn, with attacks still to come, whatever is asked just now.
fn attacks_to_come(ctx: &Ctx) -> bool {
    ctx.my_turn() && ctx.obs.turn > 1 && (ctx.main1() || ctx.phase().map_or(false, |p| p.is_battle())) && ctx.attack_locks().is_empty()
}

/// The ATK of a Samurai once he stands beside `others` more.
fn once_there(ctx: &Ctx, code: u32, others: usize) -> i32 {
    ctx.data(code).attack + match code {
        KAGEKI if others >= 1 => 1500,
        KIZAN if others >= 2 => 300,
        ENISHI if others >= 2 => 500,
        _ => 0,
    }
}

/// How many Samurai can stand this turn with what the hand holds, before any
/// of them is spent.
fn reach(t: &Turn) -> usize {
    let ctx = t.ctx;
    let mut names: Vec<u32> = table(&ctx).iter().map(|c| code_of(&ctx, c)).collect();
    let mut hand: Vec<u32> = ctx.hand().into_iter().filter(|c| is_samurai(&ctx, c)).map(|c| code_of(&ctx, c)).collect();
    let small = |code: &u32| ctx.data(*code).tributes() == 0 && *code != CHANCELLOR;
    if !ctx.obs.summon_used {
        // Kageki and the one he brings, best one that does not come by himself.
        let kageki = hand.iter().position(|c| *c == KAGEKI);
        let first = kageki.or_else(|| hand.iter().position(|c| small(c) && *c != KIZAN)).or_else(|| hand.iter().position(small));
        if let Some(i) = first {
            names.push(hand.remove(i));
            if kageki.is_some() {
                if let Some(k) = hand.iter().position(|c| small(c) && *c != KIZAN).or_else(|| hand.iter().position(small)) {
                    names.push(hand.remove(k));
                }
            }
        }
    }
    for code in hand {
        match code {
            KIZAN if names.iter().any(|n| *n != KIZAN) => names.push(KIZAN),
            GRANDMASTER if !names.is_empty() && !names.contains(&GRANDMASTER) => names.push(GRANDMASTER),
            _ => {}
        }
    }
    if ctx.in_hand(ASCETICISM) && !names.is_empty() {
        names.push(0);
    }
    names.len().min(ctx.free_monster_zones(ctx.me) + table(&ctx).len())
}

/// A copy of a card as it would stand among our monsters.
fn standing(card: &CardView, attack: i32, place: u32) -> CardView {
    CardView {
        at: CardRef { location: Location::MonsterZone, sequence: 100 + place, ..card.at },
        position: Position::FACE_UP_ATTACK,
        attack,
        can_attack: true,
        battles: 0,
        ..card.clone()
    }
}

/// Our attackers of this turn, two entries for one who attacks twice.
fn fighters(ctx: &Ctx) -> Vec<CardView> {
    let mut ours = lethal::attackers(ctx);
    let twice: Vec<CardView> = ours.iter().filter(|c| ctx.is(c, NISASHI) && another(ctx, NISASHI)).map(|c| standing(c, c.attack, 50 + c.at.sequence)).collect();
    ours.extend(twice);
    ours
}

/// These attackers end the duel this turn, with those cards of theirs gone.
fn ends_it(ctx: &Ctx, ours: &[CardView], gone: &[CardRef]) -> bool {
    lethal::blows(ctx, ours, gone).is_some()
}

/// What Triple Impact would do best: the option, its worth, and whether the
/// attack ends the duel after it.
fn impact(ctx: &Ctx, ours: &[CardView]) -> Option<(u64, f64, bool)> {
    let faces: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, TRIPLE_IMPACT, false, true)).collect();
    let gone: Vec<CardRef> = faces.iter().map(|c| c.at).collect();
    let set = ctx.set_backrow(ctx.opp).len();
    let shown: Vec<&CardView> = ctx.spell_traps(ctx.opp).into_iter().filter(|c| c.position.face_up).collect();
    let best = ours.iter().map(|c| c.attack).max().unwrap_or(0);
    let already = ends_it(ctx, ours, &[]);
    let wins = !faces.is_empty() && !already && ends_it(ctx, ours, &gone);
    let monsters: f64 = faces.iter().map(|c| {
        let beaten = c.position.attack && c.attack < best || !c.position.attack && c.defense < best;
        ctx.threat(c) as f64 * if beaten { 0.6 } else { 1.1 }
    }).sum();
    let traps = set as f64 * 1000.0 + if already && set > 0 { 6000.0 } else { 0.0 };
    let others: f64 = shown.iter().map(|c| ctx.threat(c) as f64 * 0.8).sum();
    [(0u64, monsters + if wins { 20_000.0 } else { 0.0 }), (2, traps), (1, others)]
        .into_iter()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .filter(|best| best.1 > 0.0)
        .map(|(option, worth)| (option, worth, wins || already))
}

/// Triple Impact is held, three can stand this turn and it is worth it.
fn impact_planned(t: &Turn) -> bool {
    let ctx = t.ctx;
    (ctx.in_hand(TRIPLE_IMPACT) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, TRIPLE_IMPACT)))
        && ctx.my_turn()
        && table(&ctx).len() < 3
        && reach(t) >= 3
        && impact(&ctx, &fighters(&ctx)).map_or(false, |(_, worth, _)| worth >= 1800.0)
}

/// The Samurai Backs to the Wall would bring, the strongest of each name.
fn at_the_wall(ctx: &Ctx) -> Vec<CardView> {
    let mut back: Vec<&CardView> = Vec::new();
    for c in ctx.graveyard(ctx.me) {
        let code = code_of(ctx, c);
        let up = |player: u8| ctx.monsters(player).iter().chain(&ctx.spell_traps(player)).any(|k| k.position.face_up && code_of(ctx, k) == code);
        if is_samurai(ctx, c) && code != CHANCELLOR && !up(ctx.me) && !up(ctx.opp) && !back.iter().any(|k| code_of(ctx, k) == code) {
            back.push(c);
        }
    }
    let others = back.len().min(ctx.free_monster_zones(ctx.me)) + table(ctx).len();
    let mut back: Vec<CardView> = back.iter().enumerate().map(|(i, c)| standing(c, once_there(ctx, code_of(ctx, c), others.saturating_sub(1)), i as u32)).collect();
    back.sort_by_key(|c| std::cmp::Reverse(c.attack));
    back.truncate(ctx.free_monster_zones(ctx.me));
    back
}

/// Backs to the Wall ends the duel this turn (or the coming one of ours).
fn wall_wins(ctx: &Ctx) -> bool {
    let back = at_the_wall(ctx);
    if back.len() < 2 {
        return false;
    }
    let mut ours: Vec<CardView> = if ctx.my_turn() {
        fighters(ctx)
    } else {
        ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).cloned().collect()
    };
    ours.extend(back.iter().filter(|c| ctx.is(c, NISASHI)).cloned().map(|mut c| { c.at.sequence += 50; c }));
    let three = table(ctx).len() + back.len() >= 3 && ctx.in_hand(TRIPLE_IMPACT);
    ours.extend(back);
    let gone: Vec<CardRef> = if three { ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).map(|c| c.at).collect() } else { Vec::new() };
    ctx.attack_locks().is_empty() && ends_it(ctx, &ours, &gone)
}

/// What Breakthrough! asks for: the one who destroys the weakest blocker, and
/// that blocker, when the others then do real damage past the rest.
fn breakthrough(ctx: &Ctx) -> Option<(CardRef, CardRef)> {
    let ours = lethal::attackers(ctx);
    let theirs = ctx.monsters(ctx.opp);
    if theirs.len() < 2 || ours.len() < 2 {
        return None;
    }
    let mut best: Option<(i32, CardRef, CardRef)> = None;
    for a in ours.iter().filter(|c| is_samurai(ctx, c)) {
        for b in &theirs {
            if !b.position.face_up || !matches!(tactics::default_outcome(ctx, a, b, 0), Outcome::Win { trick: false }) || ctx.attack_negatable(b) {
                continue;
            }
            let rest: i32 = ours.iter().filter(|c| c.at != a.at).map(|c| c.attack).sum::<i32>() + if ctx.is(a, NISASHI) { a.attack } else { 0 };
            let score = rest + ctx.threat(b) / 10;
            if rest >= 1500 && best.map_or(true, |k| score > k.0) {
                best = Some((score, a.at, b.at));
            }
        }
    }
    best.map(|b| (b.1, b.2))
}

/// The face-up Spell or Trap of theirs for Kamon.
fn face_up_prey<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.spell_traps(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.threat(c) >= 700 && ctx.reaches(c, KAMON, true, true)).max_by_key(|c| ctx.threat(c))
}

/// The Set Spell or Trap of theirs for Yaichi.
fn set_prey<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.set_backrow(ctx.opp).into_iter().filter(|c| ctx.reaches(c, YAICHI, true, true)).max_by_key(|c| ctx.threat(c))
}

/// Kamon and Yaichi take a card for nothing in the turn they come, beside
/// another name that stands or comes by itself.
fn takes_a_card(ctx: &Ctx, code: u32, company: bool) -> bool {
    let company = company || another(ctx, code) || ctx.in_hand(KIZAN) || ctx.in_hand(GRANDMASTER);
    company && match code {
        KAMON => face_up_prey(ctx).is_some(),
        YAICHI => set_prey(ctx).is_some(),
        _ => false,
    }
}

impl Pilot {
    /// He leaves in the End Phase anyway.
    fn guest(&self, ctx: &Ctx, code: u32) -> bool {
        self.since == ctx.obs.turn && self.guests.contains(&code)
    }

    fn invite(&mut self, ctx: &Ctx, codes: &[u32]) {
        if self.since != ctx.obs.turn {
            self.guests.clear();
            self.since = ctx.obs.turn;
        }
        self.guests.extend(codes);
    }

    /// What a Samurai of ours on the field is worth now.
    fn price(&self, ctx: &Ctx, c: &CardView) -> i32 {
        let code = code_of(ctx, c);
        if self.guest(ctx, code) {
            return 0;
        }
        let spent = ctx.my_turn() && !ctx.can_attack(c);
        c.attack.max(c.defense * 3 / 4) + if code == SHI_EN { 1500 } else { 0 } - if spent { 200 } else { 0 }
    }

    /// The pair Double-Edged Sword Technique brings, and why.
    fn pair(&self, t: &Turn) -> Option<Vec<CardRef>> {
        let ctx = t.ctx;
        if ctx.free_monster_zones(ctx.me) < 2 || ctx.valley() {
            return None;
        }
        let mut gone: Vec<&CardView> = ctx.graveyard(ctx.me).into_iter().filter(|c| is_samurai(&ctx, c) && !ctx.is(c, CHANCELLOR) && !ctx.view_data(c).is_extra()).collect();
        let standing_gm = ctx.face_up_on_field(ctx.me, GRANDMASTER);
        gone.retain(|c| !(ctx.is(c, GRANDMASTER) && standing_gm));
        let names = table(&ctx).len();
        gone.sort_by_key(|c| std::cmp::Reverse(once_there(&ctx, code_of(&ctx, c), names + 1)));
        let first = *gone.first()?;
        let second = *gone.iter().find(|c| code_of(&ctx, c) != code_of(&ctx, first))?;
        let price = ctx.view_data(first).attack + ctx.view_data(second).attack;
        let up = |c: &CardView, k: u32| standing(c, once_there(&ctx, code_of(&ctx, c), names + 1), k);
        let mut ours = fighters(&ctx);
        ours.push(up(first, 0));
        ours.push(up(second, 1));
        let gone_after: Vec<CardRef> = if ctx.in_hand(TRIPLE_IMPACT) && names >= 1 {
            ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).map(|c| c.at).collect()
        } else {
            Vec::new()
        };
        let wins = before_battle(t) && (ends_it(&ctx, &ours, &[]) || ends_it(&ctx, &ours, &gone_after));
        if wins && !ends_it(&ctx, &fighters(&ctx), &[]) {
            return Some(vec![first.at, second.at]);
        }
        // They pay for a Shogun after their attack.
        let scrolls = ctx.in_hand(SIX_SCROLLS) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, SIX_SCROLLS));
        if scrolls && before_battle(t) && ctx.my_lp() > 2500 && ctx.count_in(ctx.me, Location::Graveyard, GREAT_SHOGUN_SHIEN) + ctx.count_in(ctx.me, Location::Hand, GREAT_SHOGUN_SHIEN) < 2 {
            return Some(vec![first.at, second.at]);
        }
        // A Tuner and a partner for the best Synchro Monster.
        let tuner = gone.iter().find(|c| ctx.is(c, KAGEMUSHA)).copied();
        if let Some(tuner) = tuner.filter(|_| ctx.my_lp() > 1500) {
            let partner = gone.iter().copied().filter(|c| !ctx.is(c, KAGEMUSHA) && matches!(ctx.view_data(c).level, 3 | 4)).max_by_key(|c| (ctx.view_data(c).level == 3) as i32);
            let left = ctx.pile(ctx.me, Location::Extra).into_iter().any(|c| matches!(ctx.view_data(c).level, 5 | 6));
            if let Some(partner) = partner.filter(|_| left && ctx.main1()) {
                return Some(vec![tuner.at, partner.at]);
            }
        }
        // Two attacks that take two cards, for Life Points we can spare.
        let opens = |attack: i32| ctx.monsters(ctx.opp).iter().filter(|c| c.known() && ctx.battle_stat(c) < attack).count();
        let strong = once_there(&ctx, code_of(&ctx, second), names + 1);
        let pays = ctx.monsters(ctx.opp).is_empty() && ctx.opp_lp() <= 5000 || opens(strong) >= 2;
        (pays && before_battle(t) && ctx.my_lp() > price + 3000).then(|| vec![first.at, second.at])
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let wall = ctx.in_hand(BACKS_TO_THE_WALL) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, BACKS_TO_THE_WALL));
        let twice = ctx.count_in(ctx.me, Location::Hand, code) >= 2;
        Some(match code {
            TRIPLE_IMPACT => 2300,
            BACKS_TO_THE_WALL => if ctx.graveyard(ctx.me).iter().filter(|c| is_samurai(ctx, c)).count() >= 2 { 2200 } else { 1200 },
            GRANDMASTER if ctx.in_hand(code) && (twice || ctx.face_up_on_field(ctx.me, code)) => 700,
            ZANJI => if wall { 1500 } else { 1850 },
            IROU => if wall { 1400 } else { 1750 },
            NISASHI => if wall { 1300 } else { 1700 },
            KAMON => 1600,
            YAICHI | YARIZA => if wall { 1100 } else { 1450 },
            CHAMBERLAIN => 900,
            FOOTSOLDIER => 1100,
            CARD_TROOPER => 1500,
            SIX_SCROLLS => 1500,
            STORM | BREAKTHROUGH => 1000,
            HAND_DESTRUCTION => 800,
            SCHEME => 1300,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = card_of(t, c) else { return false };
        let extra = c.at().map(|a| a.location) == Some(Location::Extra);
        match (c.kind, code) {
            // Three first, then the Synchro Monster.
            (ChoiceKind::SpecialSummon, _) if extra => impact_planned(t),
            (ChoiceKind::Activate, HAND) => impact_planned(t),
            (ChoiceKind::SpecialSummon, CHANCELLOR) => {
                let wall = ctx.in_hand(BACKS_TO_THE_WALL) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, BACKS_TO_THE_WALL));
                wall && at_the_wall(&ctx).len() < 5
            }
            // One more for this turn, one less after it.
            (ChoiceKind::Activate, ASCETICISM) => {
                let tuner = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner());
                let open = ctx.monsters(ctx.opp).is_empty() || ctx.my_best_attack() > ctx.opp_best_attack();
                let third = impact_planned(t) && table(&ctx).len() == 2;
                !(tuner || (before_battle(t) && (open || third)))
            }
            (ChoiceKind::Activate, BACKS_TO_THE_WALL) if t.planning() => !wall_wins(&ctx) && !(ctx.my_lp() <= 1200 && at_the_wall(&ctx).len() >= 2),
            (ChoiceKind::Activate, DOUBLE_EDGED_SWORD) if ctx.my_turn() => self.pair(t).is_none(),
            (ChoiceKind::Activate, UNITED_WE_STAND) => {
                !before_battle(t) || t.choices().any(|(_, k)| matches!(k.kind, ChoiceKind::SpecialSummon | ChoiceKind::NormalSummon) && k.at().map(|a| a.location) == Some(Location::Hand) && card_of(t, k).map_or(false, |code| ctx.data(code).in_set(SAMURAI)))
            }
            (ChoiceKind::Activate, SIX_SCROLLS) if ctx.my_turn() => {
                let guests = table(&ctx).iter().filter(|c| self.guest(&ctx, code_of(&ctx, c))).count();
                !(guests >= 2 && after_battle(t))
            }
            // Neither turns against our own cards.
            (ChoiceKind::Activate, KAMON) => face_up_prey(&ctx).is_none(),
            (ChoiceKind::Activate, YAICHI) => set_prey(&ctx).is_none(),
            // Two cards that wait anyway, once the turn has been played.
            (ChoiceKind::Activate, HAND_DESTRUCTION) => {
                let waits = ctx.hand().iter().filter(|c| !ctx.is(c, HAND_DESTRUCTION) && !ctx.view_data(c).is_trap()).count();
                !(ctx.obs.summon_used && waits >= 2)
            }
            _ => false,
        }
    }

    fn times(&self, t: &Turn, c: &Choice) -> bool {
        c.kind == ChoiceKind::Activate && card_of(t, c) == Some(HAND_DESTRUCTION)
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        self.sent = 0;
        if let Some(i) = t.activate_from(TEMPLE, Location::Hand).or_else(|| t.activate_from(TEMPLE, Location::SpellTrapZone)) {
            if !ctx.face_up_on_field(ctx.me, TEMPLE) {
                return t.pick(i);
            }
        }
        // Brionac opens the field for the attack that ends the duel.
        if let Some(i) = t.activate_from(staples::BRIONAC, Location::MonsterZone) {
            let gone: Vec<CardRef> = ctx.monsters(ctx.opp).iter().filter(|c| ctx.reaches(c, staples::BRIONAC, true, false)).map(|c| c.at).collect();
            let ours = fighters(&ctx);
            if before_battle(t) && !gone.is_empty() && gone.len() <= ctx.hand().len() && !ends_it(&ctx, &ours, &[]) && ends_it(&ctx, &ours, &gone) {
                self.sent = gone.len();
                return t.pick_targeting(i, gone);
            }
        }
        // The clearing blow, once everybody is there.
        if let Some(i) = t.activate(TRIPLE_IMPACT) {
            let more = t.choices().any(|(_, c)| c.kind == ChoiceKind::SpecialSummon && matches!(card_of(t, c), Some(KIZAN | GRANDMASTER)));
            if let Some((_, worth, wins)) = impact(&ctx, &fighters(&ctx)) {
                if !more && (wins || worth >= 1800.0) {
                    return t.pick(i);
                }
            }
        }
        // Kamon and Yaichi take a card before the attack.
        for (code, prey) in [(YAICHI, set_prey(&ctx)), (KAMON, face_up_prey(&ctx))] {
            if let (Some(i), Some(prey)) = (t.activate_from(code, Location::MonsterZone), prey) {
                return t.pick_targeting(i, vec![prey.at]);
            }
        }
        if let Some(i) = t.activate(BACKS_TO_THE_WALL) {
            let low = ctx.my_lp() <= 1200 && at_the_wall(&ctx).len() >= 2;
            let already = ends_it(&ctx, &fighters(&ctx), &[]);
            if !already && ((before_battle(t) && wall_wins(&ctx)) || low) {
                return t.pick(i);
            }
        }
        if let (Some(i), Some(pair)) = (t.activate(DOUBLE_EDGED_SWORD), self.pair(t)) {
            let codes: Vec<u32> = pair.iter().filter_map(|at| ctx.card(*at)).map(|c| code_of(&ctx, c)).collect();
            self.invite(&ctx, &codes);
            return t.pick_targeting(i, pair);
        }
        if let Some(i) = t.activate(SIX_SCROLLS) {
            let guests: Vec<CardRef> = table(&ctx).iter().filter(|c| self.guest(&ctx, code_of(&ctx, c))).map(|c| c.at).collect();
            if guests.len() >= 2 && after_battle(t) {
                return t.pick_targeting(i, guests);
            }
        }
        if let Some(i) = t.activate(UNITED_WE_STAND) {
            let ours: Vec<&CardView> = table(&ctx).into_iter().filter(|c| ctx.can_attack(c)).collect();
            let blocked = !ctx.monsters(ctx.opp).is_empty();
            let rider = ours.iter().max_by_key(|c| {
                let twice = ctx.is(c, NISASHI) && another(&ctx, NISASHI);
                let past = blocked && ctx.is(c, YARIZA) && another(&ctx, YARIZA);
                c.attack + if twice { 3000 } else { 0 } + if past { 1500 } else { 0 }
            });
            if let Some(rider) = rider {
                return t.pick_targeting(i, vec![rider.at]);
            }
        }
        // Counters of the Gateway for the attack they decide.
        let counters: u32 = ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && matches!(code_of(&ctx, c), GATEWAY)).map(|c| c.counters).sum();
        if before_battle(t) && counters >= 2 {
            let ours = fighters(&ctx);
            let best = ours.iter().filter(|c| is_samurai(&ctx, c)).max_by_key(|c| c.attack);
            if let Some(best) = best.filter(|c| c.at.sequence < 50) {
                let mut raised = ours.clone();
                for c in raised.iter_mut().filter(|c| c.at == best.at) {
                    c.attack += 500 * (counters / 2) as i32;
                }
                let wins = !ends_it(&ctx, &ours, &[]) && ends_it(&ctx, &raised, &[]);
                let wall = ctx.monsters(ctx.opp).iter().filter(|c| c.known()).map(|c| ctx.battle_stat(c)).max().unwrap_or(0);
                let beats = counters < 4 && wall >= best.attack && wall < best.attack + 500;
                if wins || beats {
                    if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::Activate && c.code().map(|k| ctx.canonical(k)) == Some(GATEWAY) && c.description & 0xf == 0) {
                        return t.pick_targeting(i, vec![best.at]);
                    }
                }
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate(STORM) {
            if table(&ctx).len() >= 2 {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(HAND_DESTRUCTION) {
            return t.pick(i);
        }
        if before_battle(t) && !ends_it(&ctx, &fighters(&ctx), &[]) {
            if let (Some(i), Some((ours, theirs))) = (t.activate(BREAKTHROUGH), breakthrough(&ctx)) {
                self.ahead = Some((ctx.obs.turn, ours, theirs));
                return t.pick_targeting(i, vec![ours]);
            }
        }
        None
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        (ctx.canonical(code) == TRIPLE_IMPACT).then(|| after_battle(t) && !ctx.in_hand(HAND_DESTRUCTION) && ctx.spell_traps(ctx.me).len() <= 2)
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let normal = c.kind == ChoiceKind::NormalSummon;
        let bigger = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.position.attack && c.attack > ctx.data(FOOTSOLDIER).attack);
        // Face-up he fills the counters, stands by the next one and attacks:
        // Set he only falls a turn later.
        let stands = matches!(code, NISASHI | YARIZA | KAMON | YAICHI | ZANJI | IROU | ENISHI | HAND) || code == KAGEKI && !table(&ctx).is_empty();
        if stands && !normal {
            return Some(None);
        }
        if takes_a_card(&ctx, code, false) {
            return Some(Some(2450.0));
        }
        if stands && table(&ctx).is_empty() && ctx.my_lp() - (ctx.opp_best_attack() - ctx.data(code).attack).max(0) >= 1500 && !ctx.in_hand(KAGEKI) {
            return Some(Some(1400.0 + ctx.data(code).attack as f64 / 5.0));
        }
        Some(match code {
            // He falls on their monster and a Samurai of the Deck follows.
            FOOTSOLDIER => {
                let falls = before_battle(t) && bigger && ctx.my_lp() - (ctx.opp_best_attack() - 700) >= 2500;
                if normal { falls.then_some(1750.0) } else { (!falls).then_some(700.0) }
            }
            // Alone he is a wall of 2000, or waits for another.
            KAGEKI if table(&ctx).is_empty() && !ctx.hand().iter().any(|c| is_samurai(&ctx, c) && !ctx.is(c, KAGEKI) && !ctx.is(c, CHANCELLOR)) && ctx.count_in(ctx.me, Location::Hand, KAGEKI) < 2 => {
                if normal { None } else { (!ctx.monsters(ctx.opp).is_empty() || ctx.obs.turn == 1 || ctx.my_lp() <= 4000).then_some(1200.0) }
            }
            CHAMBERLAIN if !normal => Some(1500.0),
            // Beside a partner for the Synchro Monster, or as the third; else Set.
            KAGEMUSHA if !impact_planned(t) => {
                let pair = tactics::synchro_with_tuner(&SixSamurai, &ctx, 2).is_some();
                if normal { pair.then_some(2500.0) } else { (!pair).then_some(900.0) }
            }
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        if !ctx.data(code).in_set(SAMURAI) && code != GREAT_SHOGUN_SHIEN {
            // A Synchro Monster comes to attack where there is something to beat.
            let attack = ctx.data(code).attack;
            let prey = ctx.monsters(ctx.opp).iter().any(|c| !c.known() || ctx.battle_stat(c) < attack);
            let clears = code == staples::BRIONAC && ctx.hand_size(ctx.me) >= 1;
            return (attacks_to_come(&ctx) && attack >= 2000 && (prey || clears)).then_some(Position::FACE_UP_ATTACK);
        }
        let there = table(&ctx).len();
        let attack = once_there(&ctx, code, there);
        let theirs = ctx.monsters(ctx.opp);
        if attacks_to_come(&ctx) {
            let clears = (ctx.in_hand(TRIPLE_IMPACT) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, TRIPLE_IMPACT))) && there + 1 + ctx.hand().iter().filter(|c| matches!(code_of(&ctx, c), KIZAN | GRANDMASTER)).count() >= 3;
            let beats = theirs.iter().any(|c| c.known() && ctx.battle_stat(c) < attack || !c.known() && attack >= 1300);
            let past = code == YARIZA || code == ZANJI && there >= 1;
            if attack >= 1000 && (theirs.is_empty() || clears || beats || past) {
                return Some(Position::FACE_UP_ATTACK);
            }
            return Some(if ctx.data(code).defense >= 1000 || attack < ctx.opp_best_attack() { Position::FACE_UP_DEFENSE } else { Position::FACE_UP_ATTACK });
        }
        if !ctx.my_turn() && ctx.phase() == Some(Phase::End) && attack >= 1000 {
            return Some(Position::FACE_UP_ATTACK);
        }
        Some(if attack > ctx.opp_best_attack() && attack >= 1500 { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE })
    }

    fn attack_outcome(&self, ctx: &Ctx, a: &CardView, b: &CardView) -> Option<Outcome> {
        let code = code_of(ctx, a);
        match code {
            IROU if another(ctx, IROU) && !b.position.face_up && !b.position.attack => Some(Outcome::Win { trick: false }),
            ZANJI if another(ctx, ZANJI) => {
                let usual = tactics::default_outcome(ctx, a, b, 0);
                if matches!(usual, Outcome::Win { .. }) || !b.position.face_up || !ctx.reaches(b, ZANJI, false, true) {
                    return None;
                }
                let hurt = (ctx.battle_stat(b) - a.attack).max(0);
                if hurt + 500 >= ctx.my_lp() {
                    return Some(Outcome::Lose);
                }
                // His fall may be another's: one who leaves tonight, or a small one.
                let pays = table(ctx).iter().any(|c| c.at != a.at && self.price(ctx, c) < 1000);
                Some(if usual == Outcome::Bounce || pays { Outcome::Win { trick: false } } else { Outcome::Trade })
            }
            FOOTSOLDIER => {
                let falls = b.position.face_up && b.position.attack && b.attack > a.attack && ctx.my_lp() - (b.attack - a.attack) >= 2500;
                falls.then_some(Outcome::Win { trick: false })
            }
            _ => None,
        }
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Breakthrough!: the chosen one first, the others past what is left.
        if let Some((turn, ours, theirs)) = self.ahead {
            if turn != ctx.obs.turn {
                self.ahead = None;
            } else if ctx.card(ours).map_or(false, |c| c.battles == 0) && ctx.card(theirs).is_some() {
                if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::Attack && c.at() == Some(ours)) {
                    return t.pick_targeting(i, vec![theirs]);
                }
            } else if let Some(i) = tactics::direct_attack(t) {
                return t.pick(i);
            }
        }
        // Yariza goes past them, unless he takes something worth more.
        if !ctx.monsters(ctx.opp).is_empty() {
            let past = t.choices().find(|(i, c)| c.kind == ChoiceKind::Attack && t.fresh(*i) && card_of(t, c) == Some(YARIZA) && c.card.map_or(false, |m| m.value == 1));
            if let Some((i, _)) = past {
                return t.pick(i);
            }
        }
        None
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        let code = card_of(t, c)?;
        let hostile = t.hostile_top();
        Some(match code {
            SCHEME => Response::new(if ctx.hand().iter().any(|c| is_samurai(&ctx, c)) { 92.0 } else { 0.0 }),
            FOOTSOLDIER => Response::new(110.0),
            SWIFTSTRIKE_ARMOR => {
                let up = ctx.spell_traps(ctx.me).iter().any(|k| Some(k.at) == c.at() && k.position.face_up);
                Response::new(if up || ctx.deck_size(ctx.me) > 5 { 60.0 } else { 0.0 })
            }
            STORM => Response::new(if ctx.incoming_attack().is_some() && table(&ctx).len() >= 2 { 30.0 } else { 0.0 }),
            BACKS_TO_THE_WALL => {
                let back = at_the_wall(&ctx).len();
                let lost = ctx.incoming_attack().map_or(false, |(a, b)| {
                    let hit = match b {
                        None => a.attack,
                        Some(b) if b.position.attack => (a.attack - b.attack).max(0),
                        _ => 0,
                    };
                    hit >= ctx.my_lp()
                });
                let last = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
                let low = ctx.my_lp() <= 1200 && back >= 2;
                if back >= 1 && lost {
                    Response::new(96.0)
                } else if last && (wall_wins(&ctx) || low) {
                    Response::new(70.0)
                } else {
                    Response::no()
                }
            }
            // Two that fall anyway bring the Shogun.
            SIX_SCROLLS => match hostile {
                Hostile::Link(link) => {
                    let mut lost: Vec<&CardView> = table(&ctx).into_iter().filter(|c| staples::doomed(&ctx, link, c.at)).collect();
                    lost.sort_by_key(|c| self.price(&ctx, c));
                    if lost.len() >= 2 { Response::targeting(93.0, lost.iter().map(|c| c.at).collect()) } else { Response::no() }
                }
                _ => Response::no(),
            },
            RETURN if !ctx.my_turn() => {
                let wall = ctx.incoming_attack().map_or(false, |(a, b)| b.is_none() && ctx.monsters(ctx.me).is_empty() && (a.attack >= 1500 || a.attack >= ctx.my_lp()));
                Response::new(if wall { 45.0 } else { 0.0 })
            }
            DOUBLE_EDGED_SWORD if !ctx.my_turn() => {
                // Before a blow that would end it, two bodies for one turn.
                let ends = ctx.incoming_attack().map_or(false, |(a, b)| b.is_none() && a.attack >= ctx.my_lp());
                Response::new(if ends && ctx.my_lp() > 0 { 40.0 } else { 0.0 })
            }
            BREAKTHROUGH => Response::no(),
            _ => return None,
        })
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        asker(t) == Some(staples::BRIONAC) && t.decision.hint == Hint::Discard && t.decision.selected.len() < self.sent
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        let code = ctx.canonical(t.decision.subject?);
        // Another Samurai falls in his place: only one worth less.
        if t.decision.kind == DecisionKind::YesNo && matches!(code, ZANJI | IROU | NISASHI | YARIZA | KAMON | YAICHI | SHI_EN | GREAT_SHOGUN_SHIEN) {
            let own = table(&ctx);
            let mine = own.iter().filter(|c| code_of(&ctx, c) == code).map(|c| self.price(&ctx, c)).max().unwrap_or(1500);
            let other = own.iter().filter(|c| code_of(&ctx, c) != code).map(|c| self.price(&ctx, c)).min();
            if let Some(other) = other {
                return Some(other < mine);
            }
        }
        None
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        if asker(t) != Some(TRIPLE_IMPACT) {
            return None;
        }
        let (best, _, _) = impact(&ctx, &fighters(&ctx))?;
        t.choices().find(|(_, c)| c.description & 0xf == best && c.description >> 20 == TRIPLE_IMPACT as u64).map(|(i, _)| i)
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let samurai = ctx.data(code).in_set(SAMURAI);
        let by = asker(t);
        let view = ctx.card(m.at);
        let in_grave = ctx.count_in(ctx.me, Location::Graveyard, code) > 0;
        let planned = ctx.in_hand(TRIPLE_IMPACT);
        match t.decision.hint {
            Hint::Discard if by == Some(staples::BRIONAC) && self.sent > 0 => {
                Some(if t.decision.selected.len() < self.sent { 9000.0 - self.value(&ctx, code).unwrap_or(1500) as f64 } else { -1.0 })
            }
            // Whoever comes by himself is not the one Kageki brings.
            Hint::SpecialSummon if by == Some(KAGEKI) && m.at.location == Location::Hand => {
                let extra = ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, SHI_EN));
                Some(match code {
                    KAGEMUSHA if extra && !planned => 4000.0,
                    KAMON | YAICHI if takes_a_card(&ctx, code, true) => 3500.0,
                    KAGEMUSHA => 1500.0,
                    KIZAN => 600.0,
                    KAGEKI => 700.0,
                    _ => 2000.0 + ctx.data(code).attack as f64 / 10.0,
                })
            }
            Hint::SpecialSummon if by == Some(FOOTSOLDIER) => {
                let tuner = table(&ctx).iter().any(|c| matches!(c.level, 3 | 4) && !ctx.view_data(c).is_tuner());
                let mine = ctx.my_turn();
                Some(match code {
                    KAGEMUSHA if mine && tuner => 4000.0,
                    HAND => 3000.0,
                    KAMON => 2900.0,
                    KAGEKI if another(&ctx, KAGEKI) || !mine => 3100.0,
                    YAICHI => 2500.0,
                    _ => 1000.0 + ctx.data(code).attack as f64,
                })
            }
            Hint::SpecialSummon if by == Some(BACKS_TO_THE_WALL) || by == Some(SCHEME) => Some(once_there(&ctx, code, 2) as f64 + if code == NISASHI { 900.0 } else { 0.0 }),
            // A name more for Backs to the Wall.
            Hint::ToGraveyard if by == Some(FOOLISH_BURIAL) && m.at.location == Location::Deck => {
                Some(if samurai && !in_grave && code != CHANCELLOR { 3000.0 + once_there(&ctx, code, 2) as f64 } else { 100.0 })
            }
            Hint::ToGraveyard if by == Some(HAND_DESTRUCTION) => Some(if samurai && !in_grave && code != CHANCELLOR {
                3000.0
            } else {
                -(self.value(&ctx, code).unwrap_or(1500) as f64)
            }),
            Hint::Discard if samurai && ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, BACKS_TO_THE_WALL)) && !in_grave && code != CHANCELLOR => Some(-300.0),
            // Those who leave tonight pay first.
            Hint::Release | Hint::Tribute | Hint::Destroy if m.at.location == Location::MonsterZone && samurai => view.map(|c| -(self.price(&ctx, c) as f64)),
            Hint::Other(_) if m.at.location == Location::MonsterZone && samurai && !ctx.my_turn() => view.map(|c| -(self.price(&ctx, c) as f64)),
            Hint::AddToHand if by == Some(SMOKE_SIGNAL) => {
                let open = ctx.my_turn() && !ctx.obs.summon_used;
                let has = |code: u32| ctx.in_hand(code) || ctx.face_up_on_field(ctx.me, code);
                Some(match code {
                    KAGEKI if open && !ctx.in_hand(KAGEKI) => 4500.0,
                    KAGEMUSHA if !has(KAGEMUSHA) && !planned => 4000.0,
                    HAND if ctx.opp_best_attack() >= 2300 && !has(HAND) => 3900.0,
                    KAMON if !has(KAMON) && !staples::key_spell_traps(&ctx).is_empty() => 3800.0,
                    YAICHI if !has(code) && ctx.set_backrow(ctx.opp).len() >= 2 => 3700.0,
                    KAGEKI => 3000.0,
                    HAND | KAMON if !has(code) => 2800.0,
                    _ => 1000.0 + ctx.data(code).attack as f64 / 2.0,
                })
            }
            _ => None,
        }
    }
}
