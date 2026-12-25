//! Several cards picked out of one pile.
use std::cell::Cell;
use ygo_policies::agent::Turn;
use ygo_policies::model::{CardRef, Member};

/// What a play picks out of a pile, settled whole at its first step, so that a second copy is weighed as a second copy.
/// `worth(code, copies already picked)`.
#[derive(Clone, Default)]
pub struct Draft(Cell<[Option<CardRef>; 8]>);

impl Draft {
    /// How much a card on offer is wanted: the settled ones first, in their order.
    pub fn score(&self, t: &Turn, member: &Member, worth: &dyn Fn(u32, usize) -> f64) -> f64 {
        let ctx = t.ctx;
        if t.decision.selected.is_empty() {
            let members = t.choices().flat_map(|(_, c)| c.card.iter().chain(c.members.iter()));
            let mut offered: Vec<(u32, CardRef)> = members.filter_map(|m| Some((ctx.canonical(m.code?), m.at))).collect();
            let mut picks: Vec<(u32, CardRef)> = Vec::new();
            while picks.len() < 8 && !offered.is_empty() {
                let now = |i: usize| worth(offered[i].0, picks.iter().filter(|(c, _)| *c == offered[i].0).count());
                let best = (0..offered.len()).max_by(|a, b| now(*a).total_cmp(&now(*b))).unwrap_or(0);
                picks.push(offered.remove(best));
            }
            let mut settled = [None; 8];
            for (place, (_, at)) in settled.iter_mut().zip(&picks) {
                *place = Some(*at);
            }
            self.0.set(settled);
        }
        match self.0.get().iter().position(|at| *at == Some(member.at)) {
            Some(rank) => 90_000.0 - 100.0 * rank as f64,
            None => member.code.map_or(0.0, |c| worth(ctx.canonical(c), 0) / 100.0),
        }
    }
}
