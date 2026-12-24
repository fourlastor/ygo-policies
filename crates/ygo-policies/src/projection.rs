//! The rest of a turn played forward on public numbers, with a card of ours
//! used and without it.  What the card is worth here is the difference
//! between the two boards: Life Points, what stands on each side after their
//! attacks, and what our own next attacks do with what is left.  A monster
//! ours beats anyway, one another card of ours already takes, an attack we
//! can afford and the hit that ends the duel all follow from it.

use crate::agent::{self, Outcome, Strategy, Turn};
use crate::ctx::Ctx;
use crate::knowledge::Fate;
use crate::model::{CardRef, CardView, ChoiceKind, Phase, Position};
use crate::tactics;

/// What a card of ours does to the board.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Use {
    /// Nothing: it stays where it is.
    Pass,
    /// This monster leaves the field.
    Takes(CardRef),
    /// This monster is turned to Defense Position, or away until the turn
    /// ends: out of this turn's battles, and still theirs.
    Holds(CardRef),
    /// This monster goes back to the hand.
    Returns(CardRef),
    /// Their Attack Position monsters leave the field.
    Attackers,
    /// Every monster leaves the field.
    Everything,
    /// No attack this turn.
    NoBattle,
}

/// The duel is lost, or won.
const END: i32 = 20_000;
/// A monster back in the hand is a Summon to make again.
const SUMMON_AGAIN: i32 = 600;

/// Life Points weigh more the fewer are left.
fn life(points: i32) -> i32 {
    if points <= 0 {
        return -END;
    }
    points.min(2000) + (points - 2000).clamp(0, 2000) / 2 + (points - 4000).max(0) / 4
}

struct Fighter {
    card: CardView,
    worth: i32,
    /// It can still attack in this turn's battle.
    ready: bool,
    /// Our next Normal Summon: it fights, and stays in the hand till then.
    in_hand: bool,
}

struct Board {
    ours: Vec<Fighter>,
    theirs: Vec<Fighter>,
    life: [i32; 2],
    /// What their hand gets back.
    returned: i32,
}

/// Does this attack of theirs destroy the monster of ours it meets, and is
/// their monster lost with it?
fn meets(ctx: &Ctx, attacker: &CardView, ours: &CardView) -> (bool, bool) {
    let hurts = ctx.attack_hurts(attacker, Some(ours));
    let met = ctx.attack_meets(Some(attacker), ours);
    let attack = met.facts.attacker_atk.apply(attacker.attack + ctx.facts(attacker).striking.bonus);
    let by_effect = met.facts.attacker != Fate::Unharmed && (hurts || !met.facts.when_destroyed);
    let by_battle = !met.defending && attack <= met.stat && attack >= 0;
    (hurts, by_effect || by_battle)
}

impl Board {
    fn now<S: Strategy + ?Sized>(s: &S, t: &Turn) -> Board {
        let ctx = t.ctx;
        let fighter = |card: &CardView, worth: i32| Fighter { ready: ctx.can_attack(card), card: card.clone(), worth, in_hand: false };
        let mut ours: Vec<Fighter> = ctx.monsters(ctx.me).into_iter().map(|c| fighter(c, agent::value(s, &ctx, None, Some(c)))).collect();
        let theirs = ctx.monsters(ctx.opp).into_iter().map(|c| fighter(c, ctx.threat(c))).collect();
        // One monster of our hand joins ours: the Normal Summon of our next turn, or of this one.
        let may = !ctx.my_turn() || t.choices().any(|(_, c)| c.kind == ChoiceKind::NormalSummon);
        let next = ctx.hand().into_iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0).max_by_key(|c| ctx.view_data(c).attack);
        if let Some(card) = next.filter(|_| may && ours.len() < 5) {
            let data = ctx.view_data(card);
            let card = CardView { position: Position::FACE_UP_ATTACK, attack: data.attack, defense: data.defense, ..card.clone() };
            ours.push(Fighter { card, worth: 0, ready: true, in_hand: true });
        }
        Board { ours, theirs, life: [ctx.my_lp(), ctx.opp_lp()], returned: 0 }
    }

    fn apply(&mut self, ctx: &Ctx, card: Use) {
        match card {
            Use::Pass => {}
            Use::Takes(at) => self.theirs.retain(|c| c.card.at != at),
            Use::Holds(at) => {
                for c in self.theirs.iter_mut().filter(|c| c.card.at == at) {
                    c.ready = false;
                    c.card.position = Position::FACE_UP_DEFENSE;
                }
            }
            Use::Returns(at) => {
                if let Some(i) = self.theirs.iter().position(|c| c.card.at == at) {
                    let gone = self.theirs.remove(i);
                    if !ctx.view_data(&gone.card).is_extra() {
                        self.returned += (gone.worth - SUMMON_AGAIN).max(0);
                    }
                }
            }
            Use::Attackers => self.theirs.retain(|c| !c.card.position.attack),
            Use::Everything => {
                self.theirs.clear();
                self.ours.retain(|c| c.in_hand);
            }
            Use::NoBattle => self.theirs.iter_mut().for_each(|c| c.ready = false),
        }
    }

    /// Their attacks of this turn: the one declared, then the others, the
    /// weakest first, each at the best of ours it beats, or at us.
    fn they_attack(&mut self, ctx: &Ctx, declared: Option<(CardRef, Option<CardRef>)>) {
        let mut order: Vec<(CardRef, i32)> =
            self.theirs.iter().filter(|c| c.ready && c.card.position.face_up && c.card.position.attack).map(|c| (c.card.at, c.card.attack)).collect();
        order.sort_by_key(|(at, attack)| (declared.map(|d| d.0) != Some(*at), *attack));
        for (at, _) in order {
            let Some(i) = self.theirs.iter().position(|c| c.card.at == at) else { continue };
            let attacker = self.theirs[i].card.clone();
            let aim = declared.filter(|d| d.0 == at).map(|d| d.1);
            let standing = || self.ours.iter().enumerate().filter(|(_, c)| !c.in_hand);
            let target = match aim {
                Some(Some(ours)) => standing().find(|(_, c)| c.card.at == ours).map(|(j, _)| j),
                Some(None) => None,
                None => {
                    let best = standing()
                        .filter(|(_, c)| {
                            let (hurts, lost) = meets(ctx, &attacker, &c.card);
                            hurts && !lost
                        })
                        .max_by_key(|(_, c)| c.worth)
                        .map(|(j, _)| j);
                    if best.is_none() && standing().next().is_some() {
                        continue;
                    }
                    best
                }
            };
            match target {
                None => self.life[0] -= attacker.attack.max(0),
                Some(j) => {
                    let ours = self.ours[j].card.clone();
                    let (hurts, lost) = meets(ctx, &attacker, &ours);
                    if ours.position.attack {
                        let margin = attacker.attack - ours.attack;
                        self.life[usize::from(margin < 0)] -= margin.abs();
                    }
                    if hurts {
                        self.ours.remove(j);
                    }
                    if lost {
                        self.theirs.remove(i);
                    }
                }
            }
        }
    }

    /// Our attacks: the weakest of ours that beats each of theirs, the most
    /// wanted first, and what is left over at them.
    fn we_attack<S: Strategy + ?Sized>(&mut self, s: &S, ctx: &Ctx, all: bool) {
        let mut ready: Vec<CardView> = self
            .ours
            .iter()
            .filter(|c| all || c.ready)
            .map(|c| CardView { position: Position::FACE_UP_ATTACK, ..c.card.clone() })
            .filter(|c| c.attack > 0)
            .collect();
        ready.sort_by_key(|c| c.attack);
        self.theirs.sort_by_key(|c| -c.worth);
        let mut left = Vec::new();
        for theirs in std::mem::take(&mut self.theirs) {
            let wins = |c: &CardView| {
                let outcome = s.attack_outcome(ctx, c, &theirs.card).unwrap_or_else(|| tactics::default_outcome(ctx, c, &theirs.card, 0));
                matches!(outcome, Outcome::Win { trick: false })
            };
            match ready.iter().position(wins) {
                Some(i) => {
                    let ours = ready.remove(i);
                    if theirs.card.position.attack {
                        self.life[1] -= (ours.attack - theirs.card.attack).max(0);
                    }
                }
                None => left.push(theirs),
            }
        }
        self.theirs = left;
        if self.theirs.is_empty() {
            self.life[1] -= ready.iter().map(|c| c.attack).sum::<i32>();
        }
    }

    fn worth(&self) -> i32 {
        life(self.life[0]) - life(self.life[1]) + self.ours.iter().map(|c| c.worth).sum::<i32>()
            - self.theirs.iter().map(|c| c.worth).sum::<i32>()
            - self.returned
    }
}

/// The attacks of this turn are still to come, or on.
fn battle_to_come(ctx: &Ctx) -> bool {
    ctx.obs.turn > 1 && ctx.phase().map_or(false, |p| !matches!(p, Phase::Main2 | Phase::End))
}

/// The board after the rest of this turn and the next attacks, with `card`
/// used on it now and `price` Life Points paid for it.
pub fn after<S: Strategy + ?Sized>(s: &S, t: &Turn, already: &[Use], card: Use, price: i32) -> i32 {
    let ctx = t.ctx;
    let mut board = Board::now(s, t);
    board.life[0] -= price;
    for one in already {
        board.apply(&ctx, *one);
    }
    board.apply(&ctx, card);
    if ctx.my_turn() {
        if battle_to_come(&ctx) {
            board.we_attack(s, &ctx, false);
        }
        // Their next attacks: everything that stands is ready again, and
        // what we Summoned stands before it.
        board.theirs.iter_mut().for_each(|c| c.ready = true);
        for c in board.ours.iter_mut().filter(|c| c.in_hand) {
            c.in_hand = false;
            c.worth = agent::value(s, &ctx, None, Some(&c.card));
        }
        if board.life[1] > 0 {
            board.they_attack(&ctx, None);
        }
    } else {
        if battle_to_come(&ctx) {
            let declared = ctx.incoming_attack().map(|(a, b)| (a.at, b.map(|b| b.at)));
            board.they_attack(&ctx, declared);
        }
        if board.life[0] > 0 {
            board.we_attack(s, &ctx, true);
        }
    }
    board.worth()
}

/// What using the card now adds to the board that a pass leaves.
pub fn gain<S: Strategy + ?Sized>(s: &S, t: &Turn, already: &[Use], card: Use, price: i32) -> i32 {
    after(s, t, already, card, price) - after(s, t, already, Use::Pass, 0)
}
