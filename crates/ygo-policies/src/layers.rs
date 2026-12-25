//! Strategies one over another. A pilot that knows a few cards better than
//! the one that takes any deck writes only those, and stands on the rest.

use crate::agent::{Outcome, Response, Strategy, Turn};
use crate::ctx::Ctx;
use crate::model::{CardView, Choice, Member, Position};

/// A strategy that can stand among others.
pub trait Layer: Strategy {
    fn copy(&self) -> Box<dyn Layer>;
}

impl<S: Strategy + Clone + 'static> Layer for S {
    fn copy(&self) -> Box<dyn Layer> {
        Box::new(self.clone())
    }
}

/// Every hook is asked of the strategies in their order. The first that has
/// an answer gives it; one that forbids something forbids it for all; and
/// what one of them says of the deck (that it is patient) holds for the pilot.
pub struct Layers(pub Vec<Box<dyn Layer>>);

impl Clone for Layers {
    fn clone(&self) -> Self {
        Layers(self.0.iter().map(|layer| (**layer).copy()).collect())
    }
}

impl Strategy for Layers {
    /// The first to hide the play or to claim it decides.
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let decides = self.0.iter().find(|s| s.leaves(t, choice) || s.times(t, choice));
        decides.map_or(false, |s| s.leaves(t, choice))
    }
    fn times(&self, t: &Turn, choice: &Choice) -> bool {
        self.0.iter().any(|s| s.times(t, choice))
    }
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        self.0.iter().find_map(|s| s.value(ctx, code))
    }
    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        self.0.iter_mut().find_map(|s| s.main_phase(t))
    }
    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        self.0.iter_mut().find_map(|s| s.main_phase_late(t))
    }
    fn allow_staple(&self, t: &Turn, code: u32) -> bool {
        self.0.iter().all(|s| s.allow_staple(t, code))
    }
    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        self.0.iter().find_map(|s| s.summon_score(t, choice))
    }
    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        self.0.iter().find_map(|s| s.special_summon(t, choice))
    }
    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        self.0.iter().any(|s| s.brings(ctx, code))
    }
    fn patient(&self) -> bool {
        self.0.iter().any(|s| s.patient())
    }
    fn holds_back(&self) -> bool {
        self.0.iter().any(|s| s.holds_back())
    }
    fn flips_for_synchro(&self) -> bool {
        self.0.iter().any(|s| s.flips_for_synchro())
    }
    fn duality_by_need(&self) -> bool {
        self.0.iter().any(|s| s.duality_by_need())
    }
    fn saves_reborn(&self) -> bool {
        self.0.iter().any(|s| s.saves_reborn())
    }
    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        self.0.iter().find_map(|s| s.extra_summon_score(t, choice))
    }
    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        self.0.iter().all(|s| s.allow_reposition(t, card))
    }
    fn wants_battle(&self, t: &Turn) -> Option<bool> {
        self.0.iter().find_map(|s| s.wants_battle(t))
    }
    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        self.0.iter_mut().find_map(|s| s.battle(t))
    }
    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        self.0.iter().find_map(|s| s.attack_outcome(ctx, attacker, target))
    }
    fn attack_trick(&self, ctx: &Ctx, attacker: &CardView) -> i32 {
        self.0.iter().map(|s| s.attack_trick(ctx, attacker)).max().unwrap_or(0)
    }
    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        self.0.iter_mut().find_map(|s| s.chain(t, index))
    }
    fn allow_repeated_chain(&self, t: &Turn, index: usize) -> bool {
        self.0.iter().any(|s| s.allow_repeated_chain(t, index))
    }
    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        self.0.iter().find_map(|s| s.select(t, member))
    }
    fn continue_optional_selection(&self, t: &Turn) -> bool {
        self.0.iter().any(|s| s.continue_optional_selection(t))
    }
    fn yes_no(&self, t: &Turn) -> Option<bool> {
        self.0.iter().find_map(|s| s.yes_no(t))
    }
    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        self.0.iter().find_map(|s| s.position(t, code))
    }
    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        self.0.iter().find_map(|s| s.set_spell_trap(t, code))
    }
    fn option(&self, t: &Turn) -> Option<usize> {
        self.0.iter().find_map(|s| s.option(t))
    }
    fn announce(&self, t: &Turn) -> Option<usize> {
        self.0.iter().find_map(|s| s.announce(t))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::agent::{Agent, Policy};
    use crate::cards::MemoryCards;
    use crate::model::*;

    /// Knows one card: what it is worth, and to leave it alone.
    #[derive(Clone)]
    struct Knows(u32, i32);
    impl Strategy for Knows {
        fn leaves(&self, _: &Turn, choice: &Choice) -> bool {
            choice.code() == Some(self.0)
        }
        fn value(&self, _: &Ctx, code: u32) -> Option<i32> {
            (code == self.0).then_some(self.1)
        }
        fn allow_staple(&self, _: &Turn, code: u32) -> bool {
            code != self.0
        }
        fn attack_trick(&self, _: &Ctx, _: &CardView) -> i32 {
            self.1
        }
    }

    /// Plays one card at its own time.
    #[derive(Clone)]
    struct Times(u32);
    impl Strategy for Times {
        fn times(&self, _: &Turn, choice: &Choice) -> bool {
            choice.code() == Some(self.0)
        }
    }

    /// Activates the first card it is shown.
    #[derive(Clone)]
    struct Eager;
    impl Strategy for Eager {
        fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
            let first = t.choices().find(|(_, c)| c.kind == ChoiceKind::Activate).map(|(i, _)| i);
            first
        }
        fn value(&self, _: &Ctx, _: u32) -> Option<i32> {
            Some(1)
        }
        fn patient(&self) -> bool {
            true
        }
    }

    fn observation() -> Observation {
        Observation {
            me: 0,
            turn: 1,
            turn_player: Some(0),
            phase: Some(Phase::Main1),
            life_points: [8000, 8000],
            cards: Vec::new(),
            pile_sizes: Vec::new(),
            chain: Vec::new(),
            battle_attacker: None,
            battle_target: None,
            event_cards: Vec::new(),
            summon_used: false,
            chain_known: true,
            can_attack_known: true,
            coin_toss: None,
        }
    }

    fn choice(kind: ChoiceKind, code: Option<u32>) -> Choice {
        let at = CardRef { controller: 0, location: Location::Hand, sequence: code.unwrap_or(0) };
        Choice { kind, card: code.map(|code| Member { at, code: Some(code), value: 0, required: false }), members: Vec::new(), description: 0, place: None }
    }

    fn idle(choices: Vec<Choice>) -> Decision {
        Decision { kind: DecisionKind::Idle, hint: Hint::None, minimum: 0, maximum: 0, selected: Vec::new(), subject: None, choices }
    }

    fn turn_of<T>(decision: &Decision, ask: impl FnOnce(&Turn) -> T) -> T {
        let (obs, db, mut memory) = (observation(), MemoryCards::default(), Default::default());
        ask(&Turn { ctx: Ctx::new(&obs, &db), decision, memory: &mut memory })
    }

    #[test]
    fn the_first_with_an_answer_gives_it_and_a_veto_is_for_all() {
        let layers = Layers(vec![Box::new(Knows(7, 50)), Box::new(Knows(8, 60)), Box::new(Eager)]);
        turn_of(&idle(vec![choice(ChoiceKind::EndTurn, None)]), |t| {
            assert_eq!([7, 8, 9].map(|code| layers.value(&t.ctx, code)), [Some(50), Some(60), Some(1)]);
            assert_eq!([7, 8, 9].map(|code| layers.allow_staple(t, code)), [false, false, true]);
            assert!(layers.patient() && !layers.holds_back());
        });
        let copy = layers.clone();
        turn_of(&idle(vec![choice(ChoiceKind::EndTurn, None)]), |t| assert_eq!(copy.value(&t.ctx, 8), Some(60)));
    }

    #[test]
    fn what_is_left_alone_is_not_seen_and_the_answer_is_its_place_among_all() {
        let decision = idle(vec![
            choice(ChoiceKind::Activate, Some(7)),
            choice(ChoiceKind::SetSpellTrap, Some(7)),
            choice(ChoiceKind::Activate, Some(9)),
            choice(ChoiceKind::EndTurn, None),
        ]);
        let pilot = |layers: Vec<Box<dyn Layer>>| Agent::seeded(Layers(layers), Arc::new(MemoryCards::default()), 0);
        assert_eq!(pilot(vec![Box::new(Eager)]).choose(&observation(), &decision), 0);
        assert_eq!(pilot(vec![Box::new(Eager), Box::new(Knows(7, 0))]).choose(&observation(), &decision), 2);
        assert_eq!(pilot(vec![Box::new(Eager), Box::new(Knows(7, 0)), Box::new(Knows(9, 0))]).choose(&observation(), &decision), 3);
        // A strategy above that times the card itself keeps it in sight, and
        // one above that one hides it all the same.
        assert_eq!(pilot(vec![Box::new(Eager), Box::new(Times(7)), Box::new(Knows(7, 0))]).choose(&observation(), &decision), 0);
        assert_eq!(pilot(vec![Box::new(Eager), Box::new(Knows(7, 0)), Box::new(Times(7))]).choose(&observation(), &decision), 2);
        // Where nothing else is offered, nothing is left.
        let forced = idle(vec![choice(ChoiceKind::Activate, Some(7))]);
        assert_eq!(pilot(vec![Box::new(Eager), Box::new(Knows(7, 0))]).choose(&observation(), &forced), 0);
    }
}
