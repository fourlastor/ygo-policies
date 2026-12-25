//! Strategies that stand under a theme's pilot in some of its lists only.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::ctx::Ctx;
use ygo_policies::model::{CardView, Choice, Member, Position};
use super::copies::plays;

/// A layer for some decks of a theme only: it is silent in the others.
#[derive(Clone)]
pub struct When<S>(pub S, pub fn(&Ctx) -> bool);

impl<S: Strategy + Clone + Send + 'static> Strategy for When<S> {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        self.1(&t.ctx) && self.0.leaves(t, choice)
    }
    fn times(&self, t: &Turn, choice: &Choice) -> bool {
        self.1(&t.ctx) && self.0.times(t, choice)
    }
    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        if self.1(&t.ctx) { self.0.main_phase(t) } else { None }
    }
    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        if self.1(&t.ctx) { self.0.summon_score(t, choice) } else { None }
    }
    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        if self.1(&t.ctx) { self.0.chain(t, index) } else { None }
    }
    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        if self.1(&t.ctx) { self.0.select(t, member) } else { None }
    }
    fn continue_optional_selection(&self, t: &Turn) -> bool {
        self.1(&t.ctx) && self.0.continue_optional_selection(t)
    }
    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        if self.1(&t.ctx) { self.0.position(t, code) } else { None }
    }
}

/// The hand-made pilot of an archetype, in the lists that play one of these cards.
#[derive(Clone)]
pub struct Under<S>(pub &'static [u32], pub S);

impl<S: Strategy> Under<S> {
    /// Our list plays one of the cards.
    fn here(&self, ctx: &Ctx) -> bool {
        self.0.iter().any(|c| plays(ctx, *c))
    }
}

impl<S: Strategy> Strategy for Under<S> {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        self.here(&t.ctx) && self.1.leaves(t, choice)
    }
    fn times(&self, t: &Turn, choice: &Choice) -> bool {
        self.here(&t.ctx) && self.1.times(t, choice)
    }
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        if self.here(ctx) { self.1.value(ctx, code) } else { None }
    }
    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        if self.here(&t.ctx) { self.1.main_phase(t) } else { None }
    }
    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        if self.here(&t.ctx) { self.1.main_phase_late(t) } else { None }
    }
    fn allow_staple(&self, t: &Turn, code: u32) -> bool {
        !self.here(&t.ctx) || self.1.allow_staple(t, code)
    }
    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        if self.here(&t.ctx) { self.1.summon_score(t, choice) } else { None }
    }
    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        if self.here(&t.ctx) { self.1.special_summon(t, choice) } else { None }
    }
    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        if self.here(&t.ctx) { self.1.extra_summon_score(t, choice) } else { None }
    }
    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        !self.here(&t.ctx) || self.1.allow_reposition(t, card)
    }
    fn wants_battle(&self, t: &Turn) -> Option<bool> {
        if self.here(&t.ctx) { self.1.wants_battle(t) } else { None }
    }
    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        if self.here(&t.ctx) { self.1.battle(t) } else { None }
    }
    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        if self.here(ctx) { self.1.attack_outcome(ctx, attacker, target) } else { None }
    }
    fn attack_trick(&self, ctx: &Ctx, attacker: &CardView) -> i32 {
        if self.here(ctx) { self.1.attack_trick(ctx, attacker) } else { 0 }
    }
    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        if self.here(&t.ctx) { self.1.chain(t, index) } else { None }
    }
    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        if self.here(&t.ctx) { self.1.select(t, member) } else { None }
    }
    fn continue_optional_selection(&self, t: &Turn) -> bool {
        self.here(&t.ctx) && self.1.continue_optional_selection(t)
    }
    fn yes_no(&self, t: &Turn) -> Option<bool> {
        if self.here(&t.ctx) { self.1.yes_no(t) } else { None }
    }
    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        if self.here(&t.ctx) { self.1.position(t, code) } else { None }
    }
    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        if self.here(&t.ctx) { self.1.set_spell_trap(t, code) } else { None }
    }
    fn option(&self, t: &Turn) -> Option<usize> {
        if self.here(&t.ctx) { self.1.option(t) } else { None }
    }
    fn announce(&self, t: &Turn) -> Option<usize> {
        if self.here(&t.ctx) { self.1.announce(t) } else { None }
    }
}
