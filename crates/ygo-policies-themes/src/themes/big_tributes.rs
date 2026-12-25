//! The `big-tributes` theme: monsters of Level 7 and more, Summoned the
//! normal way, beside small ones that fight alone.
//!
//! A king alone in the hand is a dead card, so everything here turns on who
//! pays for him. One monster that counts as two (Double Coston, Kaiser Sea
//! Horse, Gellenduo, The Trojan Horse, Unshaven Angler) is put down first and
//! kept, brought back from the Graveyard for a king who waits, or the
//! opponent's own monster is taken (Soul Exchange); under Mausoleum of the
//! Emperor Life Points pay. The second king of a hand is what costs are paid
//! with. Beside Light and Darkness Dragon we play nothing, for he negates
//! our cards too.
use ygo_policies::agent::{value, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};

const ABYSS_SOLDIER: u32 = 18318842;
const ANGEL_O7: u32 = 56784842;
const BEAST_KING_BARBAROS: u32 = 78651105;
const BEHEMOTH_THE_KING_OF_ALL_ANIMALS: u32 = 22996376;
const BIRTHRIGHT: u32 = 35539880;
const BLIZZARD_PRINCESS: u32 = 28348537;
const BLUE_EYES_WHITE_DRAGON: u32 = 89631139;
const BOOK_OF_LIFE: u32 = 2204140;
const CALL_OF_THE_HAUNTED: u32 = 97077563;
const COSMO_QUEEN: u32 = 38999506;
const DIABOLOS_KING_OF_THE_ABYSS: u32 = 29424328;
const DOUBLE_COSTON: u32 = 44436472;
const FIRES_OF_DOOMSDAY: u32 = 46173679;
const GELLENDUO: u32 = 11662742;
const GOGIGA_GAGAGIGO: u32 = 39674352;
const KAISER_SEA_HORSE: u32 = 17444133;
const LIGHT_AND_DARKNESS_DRAGON: u32 = 47297616;
const MAUSOLEUM_OF_THE_EMPEROR: u32 = 80921533;
const MOBIUS_THE_FROST_MONARCH: u32 = 4929256;
const MONSTER_REBORN: u32 = 83764718;
const MOTHER_GRIZZLY: u32 = 57839750;
const PYRAMID_TURTLE: u32 = 77044671;
const RED_EYES_ZOMBIE_DRAGON: u32 = 5186893;
const RED_OGRE: u32 = 68722455;
const RYU_KOKKI: u32 = 57281778;
const SENGENJIN: u32 = 76232340;
const SORCIERE_DE_FLEUR: u32 = 36405256;
const SOUL_EXCHANGE: u32 = 68005187;
const SPIRAL_SERPENT: u32 = 32626733;
const SWING_OF_MEMORIES: u32 = 96765646;
const TERRAFORMING: u32 = 73628505;
const THE_TROJAN_HORSE: u32 = 38479725;
const THE_TYRANT_NEPTUNE: u32 = 88071625;
const TRI_HORNED_DRAGON: u32 = 39111158;
const UNSHAVEN_ANGLER: u32 = 92084010;
const VANITYS_RULER: u32 = 72634965;
const ZOMBIE_MASTER: u32 = 17259470;

/// The Life Points we keep when the Mausoleum is paid.
const LEFT: i32 = 1500;

#[derive(Clone, Default)]
pub struct Pilot {
    /// The king the Mausoleum is paid for.
    called: Option<u32>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

/// A monster of the hand that asks for Tributes.
fn is_king(ctx: &Ctx, code: u32) -> bool {
    let data = ctx.data(code);
    data.is_monster() && !data.is_extra() && data.tributes() > 0
}

/// Tributes he asks for, by his cheapest way.
fn needs(ctx: &Ctx, king: u32) -> u32 {
    match king {
        RED_EYES_ZOMBIE_DRAGON | THE_TYRANT_NEPTUNE => 1,
        _ => ctx.data(king).tributes(),
    }
}

/// Tributes a monster counts as for him; none where he does not take it.
fn pays(ctx: &Ctx, tribute: u32, king: u32) -> u32 {
    let (k, d) = (ctx.data(king), ctx.data(tribute));
    let of = |attribute: u32| k.attribute & attribute != 0;
    let double = match tribute {
        DOUBLE_COSTON => of(attributes::DARK),
        KAISER_SEA_HORSE => of(attributes::LIGHT),
        THE_TROJAN_HORSE => of(attributes::EARTH),
        UNSHAVEN_ANGLER => of(attributes::WATER),
        GELLENDUO => of(attributes::LIGHT) && k.race & races::FAIRY != 0,
        _ => false,
    };
    let taken = match king {
        DIABOLOS_KING_OF_THE_ABYSS => d.attribute & attributes::DARK != 0,
        RED_EYES_ZOMBIE_DRAGON => d.race & races::ZOMBIE != 0,
        _ => true,
    };
    if !taken { 0 } else if double { 2 } else { 1 }
}

fn is_payer(code: u32) -> bool {
    matches!(code, DOUBLE_COSTON | KAISER_SEA_HORSE | THE_TROJAN_HORSE | UNSHAVEN_ANGLER | GELLENDUO)
}

/// What he does as he comes, over his ATK.
fn worth(ctx: &Ctx, king: u32) -> f64 {
    let data = ctx.data(king);
    let theirs = ctx.monsters(ctx.opp).len() as i32 + ctx.spell_traps(ctx.opp).len() as i32;
    let more = match king {
        LIGHT_AND_DARKNESS_DRAGON => 700,
        VANITYS_RULER => 800,
        ANGEL_O7 => 500,
        BLIZZARD_PRINCESS => 400,
        DIABOLOS_KING_OF_THE_ABYSS => 200,
        RED_OGRE => 300 * theirs.min(ctx.hand().len() as i32 - 1).max(0),
        MOBIUS_THE_FROST_MONARCH => 600 * ctx.spell_traps(ctx.opp).len().min(2) as i32,
        SORCIERE_DE_FLEUR => {
            let best = ctx.graveyard(ctx.opp).iter().map(|c| ctx.view_data(c).attack).max().unwrap_or(0);
            if best >= 1800 && !ctx.monsters(ctx.opp).is_empty() { 600 } else { 0 }
        }
        _ => 0,
    };
    f64::from(data.attack + more)
}

/// What a Tribute of ours costs us, for him.
fn body(ctx: &Ctx, card: &CardView, king: u32) -> f64 {
    let data = ctx.view_data(card);
    let Some(code) = card.code.map(|c| ctx.canonical(c)) else { return 1000.0 };
    if data.is(types::TOKEN) {
        100.0
    } else if data.tributes() > 0 {
        4000.0
    } else if pays(ctx, code, king) == 2 && needs(ctx, king) == 2 {
        300.0
    } else {
        f64::from(card.attack.max(data.attack)) * 0.7
    }
}

/// The least he costs with what lies on our field.
fn price(ctx: &Ctx, king: u32) -> Option<f64> {
    let needed = needs(ctx, king);
    let mut ones = Vec::new();
    let mut least: Option<f64> = None;
    for card in ctx.monsters(ctx.me) {
        let Some(code) = card.code.map(|c| ctx.canonical(c)) else { continue };
        let cost = body(ctx, card, king);
        match pays(ctx, code, king) {
            0 => continue,
            n if n >= needed => least = Some(least.map_or(cost, |l: f64| l.min(cost))),
            _ => {}
        }
        ones.push(cost);
    }
    if needed == 2 && ones.len() >= 2 {
        ones.sort_by(f64::total_cmp);
        let pair = ones[0] + ones[1];
        least = Some(least.map_or(pair, |l| l.min(pair)));
    }
    least
}

fn kings_in_hand(ctx: &Ctx) -> Vec<u32> {
    ctx.hand_codes().into_iter().map(|c| ctx.canonical(c)).filter(|c| is_king(ctx, *c)).collect()
}

/// The payer of ours on the field that alone brings a king of the hand.
fn payer_ready(ctx: &Ctx) -> bool {
    kings_in_hand(ctx).into_iter().any(|king| {
        needs(ctx, king) == 2
            && ctx.monsters(ctx.me).iter().any(|c| c.code.map_or(false, |c| pays(ctx, ctx.canonical(c), king) == 2))
    })
}

/// How gladly this card of the hand is thrown away: over 0 for one that waits
/// for nothing that will come.
fn junk(t: &Turn, code: u32) -> f64 {
    let ctx = &t.ctx;
    let code = ctx.canonical(code);
    let kings = kings_in_hand(ctx);
    let revived = ctx.in_hand(BOOK_OF_LIFE) || ctx.in_hand(BIRTHRIGHT) || ctx.in_hand(SWING_OF_MEMORIES)
        || [BIRTHRIGHT, CALL_OF_THE_HAUNTED].iter().any(|c| ctx.spell_traps(ctx.me).iter().any(|s| ctx.is(s, *c) && !s.position.face_up));
    match code {
        RED_EYES_ZOMBIE_DRAGON | RYU_KOKKI if ctx.in_hand(BOOK_OF_LIFE) => 1500.0,
        BLUE_EYES_WHITE_DRAGON | GOGIGA_GAGAGIGO | COSMO_QUEEN | TRI_HORNED_DRAGON | SPIRAL_SERPENT | SENGENJIN if revived => 1500.0 + f64::from(ctx.data(code).attack) / 10.0,
        MAUSOLEUM_OF_THE_EMPEROR | TERRAFORMING if ctx.face_up_on_field(ctx.me, MAUSOLEUM_OF_THE_EMPEROR) => 900.0,
        _ if is_king(ctx, code) => {
            let best = kings.iter().map(|k| worth(ctx, *k)).fold(0.0, f64::max);
            if kings.len() >= 2 && (worth(ctx, code) < best || kings.iter().filter(|k| **k == code).count() >= 2) {
                1000.0 + (best - worth(ctx, code)) / 10.0
            } else if price(ctx, code).is_none() && ctx.my_lp() < 3000 {
                400.0
            } else {
                -1500.0
            }
        }
        _ => -f64::from(value(&Pilot::default(), ctx, Some(code), None).max(600)),
    }
}

/// The king to pay for at the Mausoleum.
fn king_to_call(ctx: &Ctx) -> Option<u32> {
    let lp = ctx.my_lp();
    kings_in_hand(ctx)
        .into_iter()
        .filter(|k| {
            let cost = ctx.data(*k).tributes() as i32 * 1000;
            let stands = ctx.data(*k).attack >= ctx.opp_best_attack();
            lp - cost >= LEFT || (stands && lp > cost && ctx.monsters(ctx.me).is_empty())
        })
        .max_by(|a, b| worth(ctx, *a).total_cmp(&worth(ctx, *b)))
}

/// Soul Exchange: their monster that goes, for the king who comes.
fn exchange(t: &Turn) -> Option<CardRef> {
    let ctx = &t.ctx;
    if ctx.obs.summon_used || payer_ready(ctx) {
        return None;
    }
    let target = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.targetable(c, true)).max_by_key(|c| ctx.threat(c))?;
    // What battle takes needs no card.
    let fights = ctx.main1() && ctx.monsters(ctx.me).iter().any(|c| ctx.can_attack(c) && c.attack > ctx.battle_stat(target));
    if fights || ctx.threat(target) < 1300 {
        return None;
    }
    let comes = kings_in_hand(ctx).into_iter().any(|king| {
        if king == THE_TYRANT_NEPTUNE {
            return target.known() && ctx.view_data(target).attack >= 2000;
        }
        let taken = target.code.map_or(king != DIABOLOS_KING_OF_THE_ABYSS && king != RED_EYES_ZOMBIE_DRAGON, |c| pays(ctx, ctx.canonical(c), king) > 0);
        let second = ctx.monsters(ctx.me).iter().any(|c| c.code.map_or(false, |x| pays(ctx, ctx.canonical(x), king) > 0) && body(ctx, c, king) < 1600.0);
        taken && (needs(ctx, king) == 1 || second)
    });
    comes.then_some(target.at)
}

/// A payer of our Graveyard for a king of the hand, this turn.
fn payer_below(ctx: &Ctx, zombies: bool) -> Option<CardRef> {
    if ctx.obs.summon_used || ctx.free_monster_zones(ctx.me) == 0 || payer_ready(ctx) {
        return None;
    }
    let kings: Vec<u32> = kings_in_hand(ctx).into_iter().filter(|k| needs(ctx, *k) == 2 && ctx.data(*k).attack >= ctx.opp_best_attack()).collect();
    ctx.graveyard(ctx.me)
        .into_iter()
        .filter(|c| c.code.map_or(false, |c| {
            let code = ctx.canonical(c);
            (!zombies || code == DOUBLE_COSTON) && is_payer(code) && kings.iter().any(|k| pays(ctx, code, *k) == 2)
        }))
        .map(|c| c.at)
        .next()
}

/// The dragon negates whatever is activated, ours as theirs.
fn dragon_reigns(ctx: &Ctx) -> bool {
    ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, LIGHT_AND_DARKNESS_DRAGON) && c.position.face_up && !c.negated && c.attack >= 500 && c.defense >= 500)
}

/// The Normal Monster of our Graveyard that Birthright and its like bring back.
fn sleeper<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.graveyard(ctx.me)
        .into_iter()
        .filter(|c| ctx.view_data(c).is(types::NORMAL) && ctx.view_data(c).is_monster())
        .max_by_key(|c| ctx.view_data(c).attack)
}

impl Strategy for Pilot {
    fn saves_reborn(&self) -> bool {
        true
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        let ours = choice.at().map_or(false, |at| at.controller == ctx.me);
        match (choice.kind, code) {
            (ChoiceKind::Activate, LIGHT_AND_DARKNESS_DRAGON) => false,
            (ChoiceKind::Activate, _) if ours && dragon_reigns(ctx) => true,
            (ChoiceKind::Activate, SOUL_EXCHANGE) => exchange(t).is_none(),
            // The Tokens come in their End Phase, or before an attack: in our
            // turn they forbid every other Summon.
            (ChoiceKind::Activate, FIRES_OF_DOOMSDAY) => ctx.my_turn(),
            // Without a king to call it serves only them.
            (ChoiceKind::Activate, MAUSOLEUM_OF_THE_EMPEROR) => {
                king_to_call(ctx).is_none() || ctx.obs.summon_used || payer_ready(ctx)
            }
            // At full size, for Life Points.
            (ChoiceKind::NormalSummon | ChoiceKind::SetMonster, BEAST_KING_BARBAROS | BEHEMOTH_THE_KING_OF_ALL_ANIMALS) => {
                !payer_ready(ctx)
                    && (ctx.face_up_on_field(ctx.me, MAUSOLEUM_OF_THE_EMPEROR) || ctx.in_hand(MAUSOLEUM_OF_THE_EMPEROR))
                    && king_to_call(ctx).is_some()
            }
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Life Points for a king.
        if !ctx.obs.summon_used && !payer_ready(&ctx) {
            if let Some(king) = king_to_call(&ctx) {
                if let Some(i) = t.activate(MAUSOLEUM_OF_THE_EMPEROR) {
                    self.called = Some(king);
                    return t.pick(i);
                }
                if !ctx.in_hand(MAUSOLEUM_OF_THE_EMPEROR) && !ctx.face_up_on_field(ctx.me, MAUSOLEUM_OF_THE_EMPEROR) {
                    if let Some(i) = t.activate(TERRAFORMING) {
                        return t.pick(i);
                    }
                }
            }
        }
        // The payer comes back for the king who waits.
        let borrowed = ctx.graveyard(ctx.opp).into_iter().filter(|c| ctx.view_data(c).is_monster()).max_by_key(|c| ctx.view_data(c).attack).map(|c| c.at);
        if let Some(at) = payer_below(&ctx, true) {
            if let Some(i) = t.activate(BOOK_OF_LIFE) {
                return t.pick_targeting(i, std::iter::once(at).chain(borrowed).collect());
            }
        }
        if let Some(at) = payer_below(&ctx, false) {
            for card in [MONSTER_REBORN, CALL_OF_THE_HAUNTED] {
                if let Some(i) = t.activate(card) {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        if let Some(target) = exchange(t) {
            if let Some(i) = t.activate(SOUL_EXCHANGE) {
                return t.pick_targeting(i, vec![target]);
            }
        }
        // A second king of the hand for the best card of theirs.
        if let Some(i) = t.activate(ABYSS_SOLDIER) {
            let spare = ctx.hand().iter().any(|c| {
                c.code.map_or(false, |x| ctx.data(x).attribute & attributes::WATER != 0 && ctx.data(x).is_monster() && junk(t, x) > 0.0)
            });
            let target = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, ABYSS_SOLDIER, true, false)).max_by_key(|c| ctx.threat(c));
            if let Some(target) = target.filter(|c| ctx.threat(c) >= if spare { 900 } else { 2000 }) {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        // A giant back from the Graveyard, for this turn's attack.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) {
            if let Some(giant) = sleeper(&ctx) {
                let attack = ctx.view_data(giant).attack;
                let hits = ctx.monsters(ctx.opp).is_empty() || ctx.monsters(ctx.opp).iter().any(|c| attack > ctx.battle_stat(c));
                if attack >= 1800 && hits {
                    for card in [BIRTHRIGHT, SWING_OF_MEMORIES] {
                        if let Some(i) = t.activate(card) {
                            return t.pick_targeting(i, vec![giant.at]);
                        }
                    }
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        let threat = ctx.opp_best_attack();
        if is_king(ctx, code) {
            // Set, he is a body of 2000 DEF for two cards.
            if choice.kind == ChoiceKind::SetMonster {
                return Some(None);
            }
            if code == BEAST_KING_BARBAROS && price(ctx, code).is_none() {
                return None;
            }
            // Theirs is among the Tributes where ours do not suffice.
            let cost = price(ctx, code).unwrap_or(0.0);
            let attack = f64::from(ctx.data(code).attack);
            let does = worth(ctx, code) - attack;
            let paid = ctx.monsters(ctx.me).iter().any(|c| c.code.map_or(false, |x| pays(ctx, ctx.canonical(x), code) == 2)) || needs(ctx, code) == 1;
            if code == THE_TYRANT_NEPTUNE {
                let taken = t.memory.activated.iter().any(|c| ctx.canonical(*c) == SOUL_EXCHANGE);
                return Some(taken.then_some(7000.0));
            }
            let stands = ctx.data(code).attack >= threat || does >= 500.0;
            // Two that fight are not given for one, unless they are outgrown.
            let outgrown = threat >= ctx.my_best_attack() && threat > 0;
            let good = stands && worth(ctx, code) - cost > 400.0 && (paid || outgrown || cost < 1500.0);
            return Some(good.then_some(6000.0 + worth(ctx, code) - cost));
        }
        // The payer is put down for the king who waits for him.
        if is_payer(code) {
            let waited_for = !payer_ready(ctx) && kings_in_hand(ctx).into_iter().any(|k| needs(ctx, k) == 2 && pays(ctx, code, k) == 2);
            if waited_for {
                let attack = ctx.attack_once_up(code);
                let open = ctx.monsters(ctx.opp).is_empty() && ctx.obs.turn > 1;
                let kind = if open || (threat > 0 && attack > threat) { ChoiceKind::NormalSummon } else { ChoiceKind::SetMonster };
                return Some((choice.kind == kind).then_some(5200.0));
            }
        }
        None
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = &t.ctx;
        let code = ctx.canonical(code);
        (is_king(ctx, code) && ctx.data(code).attack >= 2400).then_some(Position::FACE_UP_ATTACK)
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        if t.memory.last_activated.map(|c| t.ctx.canonical(c)) != Some(MAUSOLEUM_OF_THE_EMPEROR) {
            return None;
        }
        let price = u64::from(self.called.map_or(2, |k| t.ctx.data(k).tributes())) * 1000;
        t.choices().find(|(_, c)| c.description == price).map(|(i, _)| i)
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        t.memory.last_activated.map(|c| t.ctx.canonical(c)) == Some(RED_OGRE)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = &t.ctx;
        let code = ctx.canonical(member.code?);
        let hint = t.decision.hint;
        let by = t.memory.last_activated.map(|c| ctx.canonical(c));
        let ours = member.at.controller == ctx.me;
        if hint == Hint::Tribute {
            if !ours {
                return Some(20_000.0);
            }
            let card = ctx.card(member.at)?;
            let king = t.decision.subject.map(|c| ctx.canonical(c)).filter(|c| is_king(ctx, *c));
            let double = member.value >= 2 || king.map_or(false, |k| pays(ctx, code, k) == 2);
            let cost = body(ctx, card, king.unwrap_or(code));
            return Some(if double && t.decision.minimum >= 2 { 5000.0 } else { -cost });
        }
        if !ours {
            return None;
        }
        if by == Some(MAUSOLEUM_OF_THE_EMPEROR) && matches!(hint, Hint::Summon | Hint::None) {
            return Some(if self.called == Some(code) { 9000.0 } else { worth(ctx, code) });
        }
        if member.at.location == Location::Hand && matches!(hint, Hint::Discard | Hint::ToGraveyard) {
            let score = junk(t, code);
            if by == Some(RED_OGRE) {
                // One card of theirs for each: no more than they have.
                let theirs = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
                if t.decision.selected.len() >= theirs {
                    return Some(-9000.0);
                }
            }
            return Some(score);
        }
        if hint == Hint::SpecialSummon {
            let dark = kings_in_hand(ctx).into_iter().any(|k| needs(ctx, k) == 2 && pays(ctx, code, k) == 2);
            let at_once = ctx.my_turn() && !ctx.obs.summon_used;
            return match (by, code) {
                (Some(ZOMBIE_MASTER), DOUBLE_COSTON) if dark && !payer_ready(ctx) => Some(5000.0),
                // Their turn is met with a body, ours with a payer.
                (Some(PYRAMID_TURTLE), DOUBLE_COSTON) => Some(if dark && at_once { 5000.0 } else { 1700.0 }),
                (Some(PYRAMID_TURTLE), RED_EYES_ZOMBIE_DRAGON | RYU_KOKKI) => Some(2400.0),
                (Some(PYRAMID_TURTLE), ZOMBIE_MASTER) => Some(1800.0),
                (Some(MOTHER_GRIZZLY), UNSHAVEN_ANGLER) => Some(if dark { 5000.0 } else { 2000.0 }),
                _ => None,
            };
        }
        None
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = &t.ctx;
        let code = ctx.canonical(t.choice(index).code()?);
        let his_end = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
        Some(match code {
            FIRES_OF_DOOMSDAY => {
                let king = kings_in_hand(ctx).into_iter().any(|k| needs(ctx, k) == 2 && ctx.data(k).attribute & attributes::DARK != 0);
                let open = ctx.incoming_attack().map_or(false, |(a, target)| target.is_none() && (a.attack >= 1500 || ctx.opp_attack_potential() >= ctx.my_lp()));
                if his_end && king && ctx.free_monster_zones(ctx.me) >= 2 && !payer_ready(ctx) {
                    Response::new(90.0)
                } else if open && ctx.monsters(ctx.me).is_empty() {
                    Response::new(58.0)
                } else {
                    Response::no()
                }
            }
            RED_OGRE => {
                let theirs = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).map(|c| ctx.threat(c)).max().unwrap_or(0);
                let least = ctx.hand().iter().filter_map(|c| c.code).map(|c| junk(t, c)).fold(-9000.0, f64::max);
                if theirs >= 1000 && (least > 0.0 || f64::from(theirs) > -least + 300.0) { Response::new(120.0) } else { Response::no() }
            }
            BIRTHRIGHT => {
                let giant = sleeper(ctx).filter(|c| ctx.view_data(c).attack >= 1800)?;
                let blocks = ctx.incoming_attack().map_or(false, |(a, target)| target.is_none() && ctx.view_data(giant).attack >= a.attack);
                if his_end || blocks { Response::targeting(70.0, vec![giant.at]) } else { Response::no() }
            }
            _ => return None,
        })
    }
}
