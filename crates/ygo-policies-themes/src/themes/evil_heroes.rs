//! Evil Heroes: Fiends that are Fused, and the turn on which they attack
//! twice.
//!
//! Dark Gaia is worth the two printed ATK of a Fiend and a Rock, so the
//! largest of each go to the Graveyard (Trade-In, Foolish Burial, Rock
//! Bombardment), where Dark Calling takes them for nothing; Dark Fusion takes
//! what is dead in the hand or has attacked.  Infernal Gainer comes after the
//! Fusion and gives the big Fiend a second attack.  Prodigy waits in the hand
//! for Malicious Edge, who is Summoned over him and draws him back.  Prisma
//! becomes one half of Lightning Golem and buries it, or buries both, one
//! after the other.

use ygo_policies::agent::{value, Response, Strategy, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Position};
use ygo_policies::staples;

const GAINER: u32 = 95943058;
const PRODIGY: u32 = 50304345;
const EDGE: u32 = 58554959;
const STRATOS: u32 = 40044918;
const PRISMA: u32 = 89312388;
const SPARKMAN: u32 = 20721928;
const CLAYMAN: u32 = 84327329;
const BURSTINATRIX: u32 = 58932615;
const VERSAGO: u32 = 50259460;
const HEX: u32 = 52101615;
const VALAFAR: u32 = 72258771;
const GRINDER: u32 = 75732622;
const PLATE: u32 = 14258627;
const GOBLINS: u32 = 85306040;
const SENTRY: u32 = 52323207;
const STATUE: u32 = 75209824;
const MEDUSA: u32 = 2694423;
const AZTECS: u32 = 31812496;
const CAIUS: u32 = 9748752;
const HELPOEMER: u32 = 76052811;
const PHANTOM: u32 = 24103628;
const FADER: u32 = 19665973;
const SANGAN: u32 = 26202165;
const GORZ: u32 = 44330098;
const TRAGOEDIA: u32 = 98777036;

const GAIA: u32 = 58332301;
const MALICIOUS_FIEND: u32 = 86676862;
const LIGHTNING_GOLEM: u32 = 21947653;
const SNIPER: u32 = 50282757;
const INFERNO_WING: u32 = 22160245;

const FUSION: u32 = 94820406;
const CALLING: u32 = 12071500;
const TRADE_IN: u32 = 38120068;
const HAND_DESTRUCTION: u32 = 74519184;
const BOMBARDMENT: u32 = 20781762;
const FOOLISH: u32 = 81439173;
const SOUL_EXCHANGE: u32 = 68005187;
const TRUNADE: u32 = 42703248;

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

fn buried(ctx: &Ctx, code: u32) -> bool {
    ctx.count_in(ctx.me, Location::Graveyard, code) > 0
}

/// Dead in the hand for as long as nothing Fuses it.
fn dead(code: u32) -> bool {
    matches!(code, VALAFAR | GRINDER | PLATE)
}

/// Our attack this turn is still to come.
fn attack_to_come(t: &Turn) -> bool {
    t.ctx.main1() && t.ctx.obs.turn > 1 && t.ctx.my_turn() && t.ctx.attack_locks().is_empty()
}

/// What we lose with this card as Fusion Material.
fn price(ctx: &Ctx, card: &CardView) -> f64 {
    let code = code_of(ctx, card);
    match card.at.location {
        Location::Graveyard => 0.0,
        Location::Hand if dead(code) => 100.0,
        Location::Hand if code == EDGE => 700.0,
        Location::Hand if matches!(code, TRAGOEDIA | HELPOEMER | GORZ) => 600.0,
        Location::Hand => 900.0,
        _ if ctx.view_data(card).is_extra() => card.attack as f64 + 900.0,
        _ if ctx.can_attack(card) => card.attack.max(800) as f64,
        // It has attacked, or lies face-down.
        _ => 400.0,
    }
}

/// The cards this Fusion Spell can use.
fn pool<'a>(ctx: &Ctx<'a>, spell: u32) -> Vec<&'a CardView> {
    let more = if spell == CALLING { ctx.graveyard(ctx.me) } else { ctx.monsters(ctx.me) };
    ctx.hand().into_iter().chain(more).filter(|c| c.code.is_some() && ctx.view_data(c).is_monster()).collect()
}

/// How well a card does as one half of Dark Gaia.
fn half(ctx: &Ctx, card: &CardView) -> f64 {
    ctx.view_data(card).attack.max(0) as f64 - 0.8 * price(ctx, card)
}

/// Dark Gaia as this spell makes it: its ATK, and what its halves cost.
fn dark_gaia(ctx: &Ctx, spell: u32) -> Option<(f64, f64)> {
    let best = |race: u32| {
        pool(ctx, spell)
            .into_iter()
            .filter(|c| ctx.view_data(c).race & race != 0)
            .max_by(|a, b| half(ctx, a).total_cmp(&half(ctx, b)))
    };
    let (fiend, rock) = (best(races::FIEND)?, best(races::ROCK)?);
    let attack = ctx.view_data(fiend).attack.max(0) + ctx.view_data(rock).attack.max(0);
    Some((attack as f64, price(ctx, fiend) + price(ctx, rock)))
}

/// Malicious Edge and another large Fiend: what they cost.
fn malicious_fiend(ctx: &Ctx, spell: u32) -> Option<f64> {
    let pool = pool(ctx, spell);
    let cheapest = |pred: &dyn Fn(&CardView) -> bool, skip: Option<&CardView>| {
        pool.iter()
            .filter(|c| pred(c) && skip.map_or(true, |s| s.at != c.at))
            .min_by(|a, b| price(ctx, a).total_cmp(&price(ctx, b)))
            .copied()
    };
    let edge = cheapest(&|c| code_of(ctx, c) == EDGE, None).or_else(|| cheapest(&|c| code_of(ctx, c) == VERSAGO, None))?;
    let other = cheapest(&|c| ctx.view_data(c).race & races::FIEND != 0 && ctx.view_data(c).level >= 6, Some(edge))?;
    Some(price(ctx, edge) + price(ctx, other))
}

/// The two halves of an Elemental Fusion: named, or replaced once.
fn golem(t: &Turn, spell: u32, halves: [u32; 2]) -> Option<f64> {
    let ctx = t.ctx;
    let pool = pool(&ctx, spell);
    let named = |code: u32| pool.iter().filter(|c| code_of(&ctx, c) == code).map(|c| price(&ctx, c)).reduce(f64::min);
    let changed = spell == FUSION && t.memory.activated.contains(&PRISMA);
    let stand_in = pool
        .iter()
        .filter(|c| matches!(code_of(&ctx, c), VERSAGO | HEX) || changed && code_of(&ctx, c) == PRISMA && c.at.location == Location::MonsterZone)
        .map(|c| price(&ctx, c))
        .reduce(f64::min);
    match (named(halves[0]), named(halves[1])) {
        (Some(a), Some(b)) => Some(a + b),
        (Some(a), None) | (None, Some(a)) => Some(a + stand_in?),
        _ => None,
    }
}

/// The best Fusion this spell makes now, and what it is worth to us.
fn best_fusion(t: &Turn, spell: u32) -> Option<(u32, f64)> {
    let ctx = t.ctx;
    let attacks = attack_to_come(t);
    let theirs = ctx.opp_best_attack() as f64;
    let prey = ctx.monsters(ctx.opp).iter().map(|c| ctx.threat(c)).max().unwrap_or(0) as f64;
    let open = ctx.monsters(ctx.opp).is_empty();
    let mut found: Vec<(u32, f64)> = Vec::new();
    if let Some((attack, cost)) = dark_gaia(&ctx, spell) {
        let ends = attacks && open && attack >= ctx.opp_lp() as f64;
        if attacks && (attack >= 3300.0 && attack > theirs || ends) {
            found.push((GAIA, attack - cost + if ends { 4000.0 } else { 0.0 }));
        }
    }
    if let Some(cost) = malicious_fiend(&ctx, spell) {
        found.push((MALICIOUS_FIEND, 3500.0 - cost));
    }
    if let Some(cost) = golem(t, spell, [SPARKMAN, CLAYMAN]) {
        found.push((LIGHTNING_GOLEM, 2400.0 + prey - cost));
    }
    if let Some(cost) = golem(t, spell, [CLAYMAN, BURSTINATRIX]) {
        found.push((SNIPER, 2700.0 - cost));
    }
    found.into_iter().max_by(|a, b| a.1.total_cmp(&b.1))
}

/// Is a large Fiend ready to attack a second time?
fn champion<'a>(t: &Turn<'a>) -> Option<&'a CardView> {
    let ctx = t.ctx;
    let theirs = ctx.opp_best_attack();
    if !attack_to_come(t) {
        return None;
    }
    ctx.monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up && c.position.attack && ctx.can_attack(c) && ctx.view_data(c).race & races::FIEND != 0 && !ctx.is(c, GAINER))
        .filter(|c| c.attack >= 2000 && c.attack > theirs)
        .max_by_key(|c| c.attack)
}

fn body_cost(ctx: &Ctx, card: &CardView, hero: bool) -> f64 {
    let data = ctx.view_data(card);
    if data.is(types::TOKEN) {
        return 0.0;
    }
    match code_of(ctx, card) {
        // Drawn back at the end of the turn.
        PRODIGY => if hero { -900.0 } else { 0.0 },
        FADER => -200.0,
        PHANTOM => 300.0,
        SANGAN => 100.0,
        GAINER => 1100.0,
        _ => {
            let attack = card.attack.max(data.attack).max(0) as f64;
            let done = !ctx.can_attack(card) || ctx.opp_best_attack() > card.attack;
            if done { attack * 0.6 } else { attack }
        }
    }
}

impl Pilot {
    /// A HERO of the Deck for our hand.
    fn wanted(&self, ctx: &Ctx, code: u32) -> Option<f64> {
        let spell = hand_has(ctx, |c| matches!(c, FUSION | CALLING));
        let body = ctx.in_hand(PRODIGY) || ctx.monsters(ctx.me).len() > 1;
        let again = |yes: f64, no: f64| if ctx.in_hand(code) { no } else { yes };
        Some(match code {
            PRISMA => again(3200.0, 1500.0),
            STRATOS => again(3400.0, 1500.0),
            EDGE => again(if body { 3100.0 } else { 2700.0 }, 900.0),
            PRODIGY => again(if ctx.in_hand(EDGE) { 3000.0 } else { 1500.0 }, 500.0),
            GAINER => again(if ctx.in_hand(EDGE) || spell { 2800.0 } else { 2200.0 }, 800.0),
            SPARKMAN | CLAYMAN => again(if spell { 2000.0 } else { 1000.0 }, 300.0),
            BURSTINATRIX => 600.0,
            _ => return None,
        })
    }

    /// What we lack in the Graveyard for Dark Calling, and what lies well
    /// there.
    fn burial(&self, ctx: &Ctx, code: u32) -> Option<f64> {
        let data = ctx.data(code);
        let ready = |race: u32| {
            let near = ctx.graveyard(ctx.me).into_iter().chain(ctx.hand());
            near.filter(|c| c.code.is_some() && ctx.view_data(c).race & race != 0 && ctx.view_data(c).is_monster()).map(|c| ctx.view_data(c).attack).max().unwrap_or(0)
        };
        if matches!(code, SPARKMAN | CLAYMAN | BURSTINATRIX) {
            let here = buried(ctx, code);
            return Some(match code {
                BURSTINATRIX => 500.0,
                _ if here => 300.0,
                _ if ctx.in_hand(code) => 1500.0,
                _ => 3000.0,
            });
        }
        if data.race & (races::FIEND | races::ROCK) == 0 || !data.is_monster() {
            return None;
        }
        let better = data.attack - ready(data.race);
        let attack = data.attack.max(0) as f64;
        Some(if better > 0 { attack + 1500.0 } else { attack * 0.3 })
    }

    fn exchange<'a>(&self, t: &Turn<'a>) -> Option<&'a CardView> {
        let ctx = t.ctx;
        let ready = !ctx.obs.summon_used && hand_has(&ctx, |c| matches!(c, EDGE | CAIUS));
        let best = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, SOUL_EXCHANGE, true, false)).max_by_key(|c| ctx.threat(c))?;
        (ready && ctx.threat(best) >= 1500).then_some(best)
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            CALLING => 2000,
            FUSION => 1500,
            EDGE => if ctx.in_hand(EDGE) && !ctx.in_hand(PRODIGY) { 1700 } else { 2600 },
            PRODIGY => 1200,
            GAINER => 1800,
            STRATOS => 2100,
            PRISMA => 2000,
            LIGHTNING_GOLEM => 3000,
            MALICIOUS_FIEND => 3500,
            SNIPER => 2700,
            INFERNO_WING => 2200,
            VALAFAR | GRINDER => 300,
            PLATE => 700,
            VERSAGO | HEX => 1100,
            SPARKMAN | CLAYMAN => 1000,
            MEDUSA => 1700,
            SENTRY | STATUE => 1700,
            TRADE_IN => if hand_has(ctx, |c| dead(c)) { 1600 } else { 700 },
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        let hand = choice.at().is_some_and(|at| at.location == Location::Hand);
        match (choice.kind, code) {
            // A Fusion that is worth its cards, or none.
            (ChoiceKind::Activate, FUSION | CALLING) => {
                !best_fusion(t, code).is_some_and(|(made, worth)| worth >= if matches!(made, SNIPER | MALICIOUS_FIEND) { 1800.0 } else { 2000.0 })
            }
            // 300 ATK alone: he comes to be Tributed at once.
            (ChoiceKind::SpecialSummon, PRODIGY) if hand => {
                let cards = !ctx.monsters(ctx.opp).is_empty() || !ctx.spell_traps(ctx.opp).is_empty();
                let edge = ctx.in_hand(EDGE) && !ctx.monsters(ctx.opp).is_empty();
                // Two bodies for Edge while nothing stands against us.
                let pair = ctx.in_hand(EDGE) && ctx.monsters(ctx.opp).is_empty() && ctx.obs.turn > 1 && hand_has(&ctx, |c| matches!(c, GAINER | STRATOS | SANGAN | GOBLINS));
                !(!ctx.obs.summon_used && (edge || pair || cards && ctx.in_hand(CAIUS)))
            }
            (ChoiceKind::SpecialSummon, GRINDER) => true,
            (ChoiceKind::Activate, SOUL_EXCHANGE) => self.exchange(t).is_none(),
            (ChoiceKind::Activate, GAINER) => champion(t).is_none(),
            // It destroys one of ours when there is none of theirs.
            (ChoiceKind::Activate, LIGHTNING_GOLEM) => !ctx.monsters(ctx.opp).iter().any(|c| ctx.reaches(c, LIGHTNING_GOLEM, true, true)),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Fuel for Dark Calling, and two cards.
        if let Some(i) = t.activate(TRADE_IN) {
            return t.pick(i);
        }
        if hand_has(&ctx, |c| matches!(c, CALLING)) {
            if let Some(i) = t.activate(FOOLISH) {
                return t.pick(i);
            }
        }
        if ctx.hand().iter().filter(|c| dead(code_of(&ctx, c))).count() >= 1 && ctx.hand().len() >= 3 {
            if let Some(i) = t.activate(HAND_DESTRUCTION) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(LIGHTNING_GOLEM, Location::MonsterZone) {
            let prey = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, LIGHTNING_GOLEM, true, true)).max_by_key(|c| ctx.threat(c));
            if let Some(prey) = prey {
                return t.pick_targeting(i, vec![prey.at]);
            }
        }
        if let Some(i) = t.activate_from(PRISMA, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(best) = self.exchange(t) {
            if let Some(i) = t.activate(SOUL_EXCHANGE) {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        for spell in [CALLING, FUSION] {
            if let Some(i) = t.activate(spell) {
                return t.pick(i);
            }
        }
        if let Some(fiend) = champion(t) {
            // Nothing Set may meet the attacks that are to end the duel.
            let backrow = ctx.set_backrow(ctx.opp).len();
            if fiend.attack >= 2500 && (backrow >= 2 || backrow == 1 && fiend.attack * 2 >= ctx.opp_lp()) && ctx.spell_traps(ctx.me).len() <= 1 {
                if let Some(i) = t.activate(TRUNADE) {
                    return t.pick(i);
                }
            }
            if let Some(i) = t.activate_from(GAINER, Location::MonsterZone) {
                return t.pick_targeting(i, vec![fiend.at]);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let open = ctx.monsters(ctx.opp).is_empty();
        let exchanged = t.memory.activated.contains(&SOUL_EXCHANGE);
        // Prodigy comes to an empty field only: he and Edge wait a turn for
        // the monster that lets Edge come for one Tribute.
        if ctx.obs.turn <= 2 && open && ctx.monsters(ctx.me).is_empty() && ctx.in_hand(EDGE) && ctx.in_hand(PRODIGY) {
            return Some(None);
        }
        Some(match code {
            EDGE if !up => None,
            EDGE if exchanged => Some(8500.0),
            EDGE => {
                let bodies = ctx.monsters(ctx.me);
                let mut costs: Vec<f64> = bodies.iter().map(|c| body_cost(&ctx, c, true)).collect();
                costs.sort_by(f64::total_cmp);
                let wanted = if open { 2 } else { 1 };
                let cost: f64 = costs.iter().take(wanted).sum();
                (costs.len() >= wanted && 2600.0 - cost >= 1200.0).then_some(3000.0 + 2600.0 - cost)
            }
            CAIUS if exchanged => Some(if up { 8800.0 } else { 0.0 }),
            GAINER if up => Some(if champion(t).is_some() { 4200.0 } else if open || ctx.opp_best_attack() <= 1600 { 1900.0 } else { return Some(None) }),
            GAINER => hand_has(&ctx, |c| matches!(c, EDGE | CAIUS)).then_some(1300.0),
            STRATOS if up => Some(3600.0),
            PRISMA if up => Some(3300.0),
            PRISMA | STRATOS => None,
            VALAFAR | GRINDER | GORZ | TRAGOEDIA | FADER => None,
            PLATE => None,
            // He is worth his Summon only over a body that is spent.
            HELPOEMER if up => (ctx.monsters(ctx.me).iter().any(|c| body_cost(&ctx, c, false) <= 300.0) && !hand_has(&ctx, |c| matches!(c, EDGE | CAIUS))).then_some(2200.0),
            HELPOEMER => None,
            PRODIGY => (!up && !open && ctx.monsters(ctx.me).is_empty() && !hand_has(&ctx, |c| matches!(c, EDGE | CAIUS))).then_some(500.0),
            PHANTOM => (!up).then_some(if ctx.obs.turn == 1 || !open { 2300.0 } else { 1200.0 }),
            // Turned up, each takes a monster away, turn after turn.
            SENTRY | STATUE | MEDUSA => (!up).then_some(2500.0 + if code == SENTRY { 150.0 } else { 0.0 }),
            AZTECS => (!up).then_some(2000.0),
            CLAYMAN if !up => Some(1500.0),
            SPARKMAN | CLAYMAN | BURSTINATRIX | VERSAGO | HEX => {
                let spell = hand_has(&ctx, |c| matches!(c, FUSION | CALLING));
                // Halves wait in the hand for their spell.
                if spell && !ctx.monsters(ctx.me).is_empty() { None } else { return None }
            }
            GOBLINS if up => Some(2300.0),
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        match t.ctx.canonical(code) {
            // He burns from Defense Position only.
            SNIPER => Some(Position::FACE_UP_DEFENSE),
            PRODIGY | FADER => Some(Position::FACE_UP_DEFENSE),
            GAIA | MALICIOUS_FIEND => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        !(card.position.face_up && !card.position.attack && t.ctx.is(card, SNIPER))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let code = ctx.canonical(t.choice(index).code()?);
        Some(match code {
            GAIA => {
                let hidden = ctx.monsters(ctx.opp).iter().any(|c| !c.position.attack);
                if hidden { Response::new(60.0) } else { Response::no() }
            }
            STRATOS | PRODIGY | HELPOEMER | PHANTOM => Response::new(115.0),
            // 600 ATK for each card of the hand he leaves, or a last wall.
            TRAGOEDIA if t.choice(index).at().is_some_and(|at| at.location == Location::Hand) => {
                if ctx.hand().len() >= 3 || ctx.monsters(ctx.me).is_empty() { Response::new(96.0) } else { Response::no() }
            }
            // At the end of their turn, or before it is destroyed.
            BOMBARDMENT if ctx.my_turn() && !ctx.main1() => Response::no(),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let hint = t.decision.hint;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        if member.at.controller != ctx.me {
            return matches!(hint, Hint::Tribute | Hint::Release).then_some(9000.0);
        }
        let code = ctx.canonical(member.code?);
        let spell = source.filter(|c| matches!(*c, FUSION | CALLING));
        // Which Fusion Monster: the one the spell was played for.
        if member.at.location == Location::Extra {
            if let Some(spell) = spell {
                let best = best_fusion(t, spell).map(|(made, _)| made);
                return Some(if best == Some(code) { 9000.0 } else { ctx.data(code).attack.max(0) as f64 });
            }
            if source == Some(PRISMA) {
                let halves = [SPARKMAN, CLAYMAN];
                return Some(match code {
                    LIGHTNING_GOLEM => 5000.0,
                    SNIPER if halves.iter().all(|c| buried(&ctx, *c)) => 5500.0,
                    _ => 1000.0,
                });
            }
            return None;
        }
        if hint == Hint::FusionMaterial || spell.is_some() && matches!(hint, Hint::Banish | Hint::ToGraveyard) {
            let card = ctx.card(member.at)?;
            let made = t.memory.fusion_selection.as_ref().map(|f| f.destination);
            return Some(if made == Some(GAIA) { half(&ctx, card) } else { -price(&ctx, card) - 1.0 });
        }
        match (hint, member.at.location) {
            (Hint::Tribute | Hint::Release, Location::MonsterZone) => {
                Some(-body_cost(&ctx, ctx.card(member.at)?, !hand_has(&ctx, |c| c == CAIUS) || hand_has(&ctx, |c| c == EDGE)) - 1000.0)
            }
            (Hint::ToGraveyard, Location::Deck) if source == Some(PRISMA) => {
                // The half he becomes must be the one our hand has not.
                let other = |c: u32| if c == SPARKMAN { CLAYMAN } else { SPARKMAN };
                let ready = hand_has(&ctx, |c| c == other(code)) && ctx.in_hand(FUSION);
                Some(if ready { 4000.0 } else { self.burial(&ctx, code).unwrap_or(0.0) })
            }
            (Hint::ToGraveyard, Location::Deck) => self.burial(&ctx, code),
            (Hint::AddToHand, Location::Deck) => self.wanted(&ctx, code),
            (Hint::Discard | Hint::ToGraveyard, Location::Hand) if dead(code) => Some(self.burial(&ctx, code).unwrap_or(0.0)),
            (Hint::Discard | Hint::ToGraveyard, Location::Hand) if code == EDGE && ctx.in_hand(CALLING) => Some(-900.0),
            (Hint::SpecialSummon, Location::Deck) if source == Some(PHANTOM) => Some(if code == PRODIGY { 2000.0 } else { 1000.0 }),
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        (t.decision.subject.map(|c| t.ctx.canonical(c)) == Some(STRATOS)).then_some(true)
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        // Stratos searches, but for the attack that Set cards could stop.
        if t.memory.last_activated.map(|c| t.ctx.canonical(c)) != Some(STRATOS) {
            return None;
        }
        let ctx = t.ctx;
        let heroes = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && ctx.view_data(c).in_set(0x8)).count();
        let clears = heroes >= 2 && ctx.set_backrow(ctx.opp).len() >= 2;
        let line = |n: u64| t.choices().find(|(_, c)| c.description & 0xf_ffff == n).map(|(i, _)| i);
        if clears { line(1) } else { line(2) }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        // Fast, but no answer to anything: it stays where it does its work.
        (t.ctx.canonical(code) == HAND_DESTRUCTION).then_some(false)
    }

    fn allow_staple(&self, t: &Turn, code: u32) -> bool {
        code != staples::DARK_HOLE || value(self, &t.ctx, None, t.ctx.monsters(t.ctx.me).into_iter().max_by_key(|c| c.attack)) < 3000
    }
}
