//! The shared decision loop.  A deck policy is a [`Strategy`] (hooks with
//! defaults) wrapped in an [`Agent`], which implements [`Policy`].

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;

use crate::cards::CardDatabase;
use crate::ctx::Ctx;
use crate::model::{
    CardRef, CardView, ChainLink, Choice, ChoiceKind, Decision, DecisionKind, Hint, Location,
    Member, Observation, Phase, Position,
};
use crate::{staples, tactics};

/// Anything that answers engine decisions for one seat.
pub trait Policy: Send {
    /// Return an index into `decision.choices`.
    fn choose(&mut self, obs: &Observation, decision: &Decision) -> usize;

    /// Attach public, printed effect descriptors before play. These describe
    /// card definitions, never a hidden hand or live activation conditions.
    fn set_effect_profiles(&mut self, _profiles: crate::cards::EffectProfiles) -> bool {
        false
    }

    /// Commit an externally chosen legal action on the state from immediately
    /// before `choose`. Search must restore that state first: applying this to
    /// the already chosen policy would retain the discarded action's memory.
    /// Return false when this policy cannot support external choices.
    fn commit_choice(&mut self, _obs: &Observation, _decision: &Decision, _index: usize) -> bool {
        false
    }

    /// An independent copy, including memory and random state, when supported.
    fn fork(&self) -> Option<Box<dyn Policy>> {
        None
    }
}

/// Seeded tie-breaking.  Equally scored choices are taken at random rather
/// than in engine order, which follows zone order: an opponent could exploit
/// "the first face-down card is always the one destroyed", a guess cannot be.
/// The generator is part of the agent's state, so an agent rebuilt from the
/// same seed and message stream makes the same choices.
#[derive(Clone, Debug, Default)]
pub struct TieBreak(Cell<u64>);

impl TieBreak {
    pub fn new(seed: u64) -> Self {
        TieBreak(Cell::new(seed))
    }

    /// SplitMix64.
    fn next(&self) -> u64 {
        let state = self.0.get().wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0.set(state);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A uniform index below `n` (`n > 0`).
    pub fn index(&self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    /// The highest-scored item; equal scores are broken at random.  A draw is
    /// taken only when there is a tie.
    pub fn best<T: Copy>(&self, scored: impl IntoIterator<Item = (f64, T)>) -> Option<(f64, T)> {
        let mut top: Vec<(f64, T)> = Vec::new();
        for item in scored {
            match top.first() {
                Some(first) if item.0 < first.0 => {}
                Some(first) if item.0 == first.0 => top.push(item),
                _ => top = vec![item],
            }
        }
        match top.len() {
            0 => None,
            1 => Some(top[0]),
            n => Some(top[self.index(n)]),
        }
    }
}

/// The observed destination and actual picks in a Fusion material transaction.
#[derive(Clone, Debug)]
pub struct FusionSelection {
    /// The actual own Extra Deck Fusion card selected by a preceding prompt.
    pub destination: u32,
    /// Activation which led to that selection, if the policy observed it.
    pub source: Option<u32>,
    /// Selected identities may disappear from later SelectUnselect choices;
    /// remember only members which were present in an actual chosen answer.
    pub selected: Vec<Member>,
}

/// Per-agent memory that survives between prompts.
#[derive(Clone, Default, Debug)]
pub struct Memory {
    /// Cards the next target prompt should pick (set when we activate/attack),
    /// with the card each slot held then: once another card sits there, the
    /// slot is no longer the one we meant.
    pub intent: Vec<(CardRef, Option<u32>)>,
    /// Passcode of the last card effect we activated.
    pub last_activated: Option<u32>,
    /// Passcodes of the card effects we activated this turn, in order.
    pub activated: Vec<u32>,
    /// Passive transaction context. Ordinary policies need not consume it.
    pub fusion_selection: Option<FusionSelection>,
    picks: HashMap<(ChoiceKind, Option<u32>, Option<CardRef>), u32>,
    turn: u32,
    /// The turn in which our Summons are for the battle that ends the duel.
    pub winning: u32,
    /// Board signature when we last responded in a chain, for engines that do
    /// not expose the chain: an unchanged board means it is still building.
    chain_mark: Option<u64>,
    pub ties: TieBreak,
}

impl Memory {
    fn prepare_fusion_selection(&mut self, observation: &Observation, decision: &Decision) {
        let selection = matches!(decision.kind, DecisionKind::SelectCards | DecisionKind::SelectToggle | DecisionKind::SelectSum);
        if selection && decision.hint == Hint::FusionMaterial {
            if let Some(fusion) = &mut self.fusion_selection {
                // Native SelectUnselect reports the authoritative selected
                // references, including removals and any rejected prior pick.
                fusion.selected.retain(|member| decision.selected.contains(&member.at));
            }
        } else if !(selection && matches!(decision.hint, Hint::Confirm | Hint::SpecialSummon)
            || decision.kind == DecisionKind::Option)
        {
            self.fusion_selection = None;
        }
        if observation.turn != self.turn { self.fusion_selection = None; }
    }

    fn record_fusion_choice(&mut self, ctx: &Ctx, decision: &Decision, choice: &Choice) {
        if choice.kind == ChoiceKind::Cancel {
            self.fusion_selection = None;
            return;
        }
        if decision.hint == Hint::FusionMaterial {
            if choice.kind == ChoiceKind::Finish {
                self.fusion_selection = None;
            } else if let Some(fusion) = &mut self.fusion_selection {
                match choice.kind {
                    ChoiceKind::Toggle => if let Some(member) = choice.card {
                        if decision.selected.contains(&member.at) {
                            fusion.selected.retain(|selected| selected.at != member.at);
                        } else if !fusion.selected.iter().any(|selected| selected.at == member.at) {
                            fusion.selected.push(member);
                        }
                    },
                    ChoiceKind::Cards => fusion.selected = choice.members.clone(),
                    _ => {},
                }
            }
            return;
        }
        if !matches!(decision.kind, DecisionKind::SelectCards | DecisionKind::SelectToggle)
            || !matches!(decision.hint, Hint::Confirm | Hint::SpecialSummon)
        { return; }
        let mut chosen: Vec<Member> = choice.card.iter().chain(&choice.members).copied().collect();
        chosen.sort_by_key(|member| (member.at.controller, member.at.location as u8, member.at.sequence));
        chosen.dedup_by_key(|member| member.at);
        self.fusion_selection = if let [member] = chosen.as_slice() {
            member.code.filter(|&code| member.at.controller == ctx.me && member.at.location == Location::Extra
                && ctx.data(code).is(crate::cards::types::FUSION)).map(|destination| FusionSelection {
                    destination: ctx.canonical(destination), source: self.last_activated.map(|code| ctx.canonical(code)), selected: Vec::new(),
                })
        } else { None };
    }
}

/// A chain response: how much we want it, and what its targets should be.
#[derive(Clone, Debug, Default)]
pub struct Response {
    pub score: f64,
    pub intent: Vec<CardRef>,
}

impl Response {
    pub fn new(score: f64) -> Self {
        Response { score, intent: Vec::new() }
    }
    pub fn targeting(score: f64, intent: Vec<CardRef>) -> Self {
        Response { score, intent }
    }
    pub fn no() -> Self {
        Response::new(0.0)
    }
}

/// What a chain response would be answering.
#[derive(Clone, Copy, Debug)]
pub enum Hostile<'a> {
    /// The opponent's link on top of the chain.
    Link(&'a ChainLink),
    /// The engine does not expose the chain, and it is not our own response:
    /// an engine-gated card (Seven Tools, Sandman...) is being offered
    /// against something the opponent did.
    Unseen,
    /// Nothing of the opponent's to answer.
    No,
}

impl Hostile<'_> {
    /// Does the answered link satisfy `pred`?  Unseen links are given the
    /// benefit of the doubt: the engine only offers the card when it applies.
    pub fn matches(&self, pred: impl FnOnce(&ChainLink) -> bool) -> bool {
        match self {
            Hostile::Link(link) => pred(link),
            Hostile::Unseen => true,
            Hostile::No => false,
        }
    }
}

/// What changes when the opponent responds to our chain link, but not when
/// our own activation pays its cost: their Spell/Trap zone (a set card they
/// activate flips face-up).  Our tributes, discards, LP payments and our own
/// flipped backrow must not look like a new chain, or we would answer our own
/// link (Seven Tools of the Bandit negating our own Icarus Attack).
fn chain_signature(ctx: &Ctx) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    ctx.obs.turn.hash(&mut hasher);
    format!("{:?}", ctx.obs.phase).hash(&mut hasher);
    for card in ctx.obs.pile(ctx.opp, Location::SpellTrapZone) {
        (card.at, card.code, card.position).hash(&mut hasher);
    }
    hasher.finish()
}

/// Result of a battle between one of our attackers and a target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Target destroyed, attacker survives.  `trick` = needs a hand trick.
    Win { trick: bool },
    /// Both destroyed.
    Trade,
    /// Nothing destroyed (and maybe some damage to us).
    Bounce,
    /// Attacker destroyed.
    Lose,
}

/// One prompt being answered: context, decision and mutable memory.
pub struct Turn<'a> {
    pub ctx: Ctx<'a>,
    pub decision: &'a Decision,
    pub memory: &'a mut Memory,
}

impl<'a> Turn<'a> {
    pub fn choices(&self) -> impl Iterator<Item = (usize, &'a Choice)> + 'a {
        self.decision.choices.iter().enumerate()
    }

    fn pick_key(choice: &Choice) -> (ChoiceKind, Option<u32>, Option<CardRef>) {
        (choice.kind, choice.code(), choice.at())
    }

    /// Guard against re-choosing an action that keeps failing / looping.
    pub fn fresh(&self, index: usize) -> bool {
        let key = Self::pick_key(&self.decision.choices[index]);
        self.memory.picks.get(&key).copied().unwrap_or(0) < 3
    }

    pub fn find_where(&self, mut pred: impl FnMut(&Choice) -> bool) -> Option<usize> {
        self.choices().find(|(i, c)| pred(c) && self.fresh(*i)).map(|(i, _)| i)
    }

    pub fn find(&self, kind: ChoiceKind, code: Option<u32>, location: Option<Location>) -> Option<usize> {
        self.find_where(|c| {
            c.kind == kind
                && code.map_or(true, |code| c.code().map(|c| self.ctx.canonical(c)) == Some(code))
                && location.map_or(true, |loc| c.at().map(|a| a.location) == Some(loc))
        })
    }

    pub fn has(&self, kind: ChoiceKind) -> bool {
        self.decision.choices.iter().any(|c| c.kind == kind)
    }

    pub fn activate(&self, code: u32) -> Option<usize> {
        self.find(ChoiceKind::Activate, Some(code), None)
    }

    pub fn activate_from(&self, code: u32, location: Location) -> Option<usize> {
        self.find(ChoiceKind::Activate, Some(code), Some(location))
    }

    /// Commit to a choice.
    pub fn pick(&mut self, index: usize) -> Option<usize> {
        let choice = &self.decision.choices[index];
        *self.memory.picks.entry(Self::pick_key(choice)).or_insert(0) += 1;
        if choice.kind == ChoiceKind::Activate {
            self.memory.last_activated = choice.code();
            self.memory.activated.extend(choice.code());
            // Whatever the prompt, our activation is now the chain's top link.
            self.memory.chain_mark = Some(chain_signature(&self.ctx));
        }
        Some(index)
    }

    /// Commit to a choice whose follow-up target prompt should pick `intent`.
    pub fn pick_targeting(&mut self, index: usize, intent: Vec<CardRef>) -> Option<usize> {
        let ctx = self.ctx;
        self.memory.intent = intent.into_iter().map(|at| (at, ctx.card(at).and_then(|c| c.code))).collect();
        self.pick(index)
    }

    /// Is the top of the chain our own response?
    pub fn own_top(&self) -> bool {
        if self.ctx.obs.chain_known {
            self.ctx.obs.chain.last().map_or(false, |link| link.controller == self.ctx.me)
        } else {
            self.memory.chain_mark == Some(chain_signature(&self.ctx))
        }
    }

    /// The opponent's action a response in this chain window would answer.
    pub fn hostile_top(&self) -> Hostile<'a> {
        let ctx = self.ctx;
        if ctx.obs.chain_known {
            return ctx.obs.chain.last().filter(|l| l.controller == ctx.opp).map_or(Hostile::No, Hostile::Link);
        }
        if self.own_top() { Hostile::No } else { Hostile::Unseen }
    }

    pub fn choice(&self, index: usize) -> &'a Choice {
        &self.decision.choices[index]
    }

    pub fn view(&self, choice: &Choice) -> Option<&'a CardView> {
        choice.at().and_then(|at| self.ctx.card(at))
    }
}

/// Deck-specific knowledge.  Every hook has a sensible default, so a deck
/// only overrides what makes it different.
#[allow(unused_variables)]
pub trait Strategy: Send {
    /// Worth of keeping one of our own cards (costs, searches, trades).
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        None
    }
    /// Deck plan at the start of each Main Phase command (before staples).
    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        None
    }
    /// Deck plan after the generic summons (effects, extra deck, combos).
    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        None
    }
    /// Veto a shared staple (e.g. Pot of Duality while we still want to Special Summon).
    fn allow_staple(&self, t: &Turn, code: u32) -> bool {
        true
    }
    /// Score a Normal Summon / Set choice.  `Some(None)` vetoes it.
    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        None
    }
    /// Allow a Special Summon choice from the hand/graveyard/extra deck.
    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        None
    }
    /// Does this monster's Summon bring something besides the body: a search,
    /// a counter for one, a removal, a Synchro?
    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        false
    }
    /// How many monsters this card of ours brings back from a Graveyard, when
    /// `card` can be one of them.
    fn brings_back(&self, ctx: &Ctx, code: u32, card: &CardView) -> Option<usize> {
        None
    }
    /// Bodies wait in the hand: none for free on the first turn, no third
    /// beside two that win as fast ([`tactics::enough`]), and no Dark Hole
    /// over a field of ours that is nearly as good as theirs.
    fn holds_back(&self) -> bool {
        crate::trial::on("holds-back")
    }
    /// A Set monster is turned up for the Synchro Monster it makes.
    fn flips_for_synchro(&self) -> bool {
        crate::trial::on("flip-synchro")
    }
    /// Pot of Duality takes what the hand still lacks, not the dearest card.
    fn duality_by_need(&self) -> bool {
        crate::trial::on("duality-needs")
    }
    /// Monster Reborn waits for more than an ordinary body.
    fn saves_reborn(&self) -> bool {
        crate::trial::on("reborn-worth")
    }
    /// Contextual Extra Deck summon score in the same units as `value`.
    /// `None` preserves the shared timing and ranking; `Some(None)` declines
    /// this summon. An explicit score also owns the open-field attack trade,
    /// but cannot override `special_summon` returning `Some(false)`.
    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        None
    }
    /// Veto a position change whose triggered effect makes it undesirable.
    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        true
    }
    fn wants_battle(&self, t: &Turn) -> Option<bool> {
        None
    }
    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        None
    }
    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        None
    }
    /// ATK a trick in hand can add to this attacker in the Damage Step.
    fn attack_trick(&self, ctx: &Ctx, attacker: &CardView) -> i32 {
        0
    }
    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        None
    }
    /// An engine-gated effect whose legal repetitions exceed the loop guard.
    /// The policy must still reject activations that do not make progress.
    fn allow_repeated_chain(&self, t: &Turn, index: usize) -> bool {
        false
    }
    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        None
    }
    /// Opt into positive-value optional picks after a native cost selection's
    /// minimum is met. Existing policies retain the conservative minimum.
    fn continue_optional_selection(&self, t: &Turn) -> bool {
        false
    }
    fn yes_no(&self, t: &Turn) -> Option<bool> {
        None
    }
    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        None
    }
    /// Set this Spell/Trap from the hand now?
    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        None
    }
    fn option(&self, t: &Turn) -> Option<usize> {
        None
    }
    /// Choose a value from an engine-provided announcement prompt.
    fn announce(&self, t: &Turn) -> Option<usize> {
        None
    }
}

#[derive(Clone)]
pub struct Agent<S> {
    pub strategy: S,
    db: Arc<dyn CardDatabase>,
    memory: Memory,
}

impl<S: Strategy> Agent<S> {
    pub fn new(strategy: S, db: Arc<dyn CardDatabase>) -> Self {
        Self::seeded(strategy, db, 0)
    }

    /// An agent whose ties are broken by a generator seeded with `seed`.
    pub fn seeded(strategy: S, db: Arc<dyn CardDatabase>, seed: u64) -> Self {
        Agent { strategy, db, memory: Memory { ties: TieBreak::new(seed), ..Memory::default() } }
    }

    fn prepare_choice(&mut self, obs: &Observation, decision: &Decision) {
        self.memory.prepare_fusion_selection(obs, decision);
        if obs.turn != self.memory.turn {
            self.memory.turn = obs.turn;
            self.memory.picks.clear();
            self.memory.activated.clear();
        }
        if matches!(decision.kind, DecisionKind::Idle | DecisionKind::Battle) {
            self.memory.intent.clear();
            self.memory.chain_mark = None;
        }
        // A forced effect asks for its target without having been answered
        // for: what we meant for the card before it is not meant for this one.
        if matches!(decision.kind, DecisionKind::SelectCards | DecisionKind::SelectToggle | DecisionKind::SelectSum) {
            if let Some(link) = obs.chain.last().filter(|link| link.controller == obs.me) {
                let ctx = Ctx::new(obs, self.db.as_ref());
                let code = ctx.canonical(link.code);
                if self.memory.last_activated.map(|c| ctx.canonical(c)) != Some(code) {
                    self.memory.intent.clear();
                    self.memory.last_activated = Some(link.code);
                }
            }
        }
    }
}

impl<S: Strategy> Policy for Agent<S> {
    fn set_effect_profiles(&mut self, profiles: crate::cards::EffectProfiles) -> bool {
        self.db = Arc::new(crate::cards::ProfiledCards::new(self.db.clone(), profiles));
        true
    }

    fn choose(&mut self, obs: &Observation, decision: &Decision) -> usize {
        if decision.choices.is_empty() {
            return 0;
        }
        self.prepare_choice(obs, decision);
        let db = self.db.clone();
        let mut t = Turn { ctx: Ctx::new(obs, db.as_ref()), decision, memory: &mut self.memory };
        let s = &mut self.strategy;
        let answer = match decision.kind {
            DecisionKind::Idle => idle(s, &mut t),
            DecisionKind::Battle => battle(s, &mut t),
            DecisionKind::Chain { .. } => chain(s, &mut t),
            DecisionKind::YesNo => yes_no(s, &mut t),
            DecisionKind::Position => position(s, &t),
            DecisionKind::SelectCards | DecisionKind::SelectSum => select(s, &t),
            DecisionKind::SelectToggle => toggle(s, &t),
            DecisionKind::Option => s.option(&t),
            DecisionKind::Announce => s.announce(&t),
            // No card depends on zones: any zone, at random.
            DecisionKind::Place => Some(t.memory.ties.index(decision.choices.len())),
            _ => None,
        };
        let answer = answer.filter(|i| *i < decision.choices.len()).unwrap_or(0);
        t.memory.record_fusion_choice(&t.ctx, decision, &decision.choices[answer]);
        answer
    }

    fn commit_choice(&mut self, obs: &Observation, decision: &Decision, index: usize) -> bool {
        let Some(choice) = decision.choices.get(index) else { return false };
        self.prepare_choice(obs, decision);
        let mut t = Turn { ctx: Ctx::new(obs, self.db.as_ref()), decision, memory: &mut self.memory };
        // The previous action's targets cannot be reused for a different
        // activation or attack. Follow-up selections can score the new targets.
        if matches!(choice.kind, ChoiceKind::Activate | ChoiceKind::Attack) {
            t.memory.intent.clear();
        }
        if choice.kind == ChoiceKind::Yes && choice.card.is_some() {
            t.memory.intent.clear();
            if let Some(code) = decision.subject.or_else(|| choice.code()) {
                t.memory.last_activated = Some(code);
                t.memory.activated.push(code);
            }
        }
        if matches!(decision.kind, DecisionKind::Idle | DecisionKind::Battle | DecisionKind::Chain { .. }) {
            t.pick(index);
        }
        t.memory.record_fusion_choice(&t.ctx, decision, choice);
        true
    }
}

/// Worth of keeping one of our own cards.
pub fn value<S: Strategy + ?Sized>(s: &S, ctx: &Ctx, code: Option<u32>, view: Option<&CardView>) -> i32 {
    let code = view.and_then(|v| v.code).or(code);
    let Some(code) = code else { return 500 };
    let data = ctx.data(code);
    let code = ctx.canonical(code);
    let mut base = s
        .value(ctx, code)
        .or_else(|| staples::value(code))
        .unwrap_or_else(|| if data.is_monster() { data.attack.max(data.defense) } else { 1000 });
    if let Some(v) = view {
        if v.at.location == Location::MonsterZone && v.position.face_up {
            base = base.max(v.attack);
        }
    }
    base
}

// ---- Main Phase --------------------------------------------------------------

/// Shi En negates the first Spell or Trap we activate each turn: of two or
/// more the cheapest goes first, so that the others work.  With one alone
/// nothing is sent ([`lost_first`]).
fn bait<S: Strategy>(s: &S, t: &mut Turn) -> Option<usize> {
    if !crate::trial::on("bait") || !t.ctx.first_is_lost(&t.memory.activated) {
        return None;
    }
    let ctx = t.ctx;
    let mut spells: Vec<(i32, usize, u32)> = t
        .choices()
        .filter(|(i, c)| c.kind == ChoiceKind::Activate && t.fresh(*i))
        .filter_map(|(i, c)| c.code().map(|code| (i, ctx.canonical(code), c.at())))
        .filter(|(_, code, at)| {
            let data = ctx.data(*code);
            // A card already face-up is no activation of a card.
            let played = at.and_then(|at| ctx.card(at)).map_or(true, |v| v.at.location == Location::Hand || !v.position.face_up);
            played && (data.is_spell() || data.is_trap()) && s.allow_staple(t, *code)
        })
        .map(|(i, code, _)| (value(s, &ctx, Some(code), None), i, code))
        .collect();
    spells.sort_unstable();
    let ((least, i, code), (most, _, _)) = (*spells.first()?, *spells.last()?);
    if most < 1300 || least + 200 > most {
        return None;
    }
    let shi_en: Vec<CardRef> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).max_by_key(|c| ctx.threat(c)).map(|c| c.at).into_iter().collect();
    let targets = if code == staples::MYSTICAL_SPACE_TYPHOON { ctx.spell_traps(ctx.opp).into_iter().max_by_key(|c| ctx.threat(c)).map(|c| c.at).into_iter().collect() } else { shi_en };
    if code == staples::MYSTICAL_SPACE_TYPHOON && targets.is_empty() {
        return None;
    }
    t.pick_targeting(i, targets)
}

/// The one Spell or Trap we would send is negated by Shi En: it is kept,
/// unless it is worth little.
fn lost_first(t: &Turn, code: u32, worth: i32) -> bool {
    let data = t.ctx.data(code);
    crate::trial::on("bait") && (data.is_spell() || data.is_trap()) && worth >= 1300 && t.ctx.first_is_lost(&t.memory.activated)
}

fn idle<S: Strategy>(s: &mut S, t: &mut Turn) -> Option<usize> {
    // Nothing else comes before the battle that ends the duel.
    if let Some(i) = crate::lethal::idle(s, t) {
        return Some(i);
    }
    if let Some(i) = bait(s, t) {
        return Some(i);
    }
    if tactics::lethal_on_board(t) {
        // Clear their backrow and add a free attacker, then swing.
        if let Some(i) = staples::clear_backrow(s, t) {
            return Some(i);
        }
        // With damage to spare one more attacker is only one more to lose.
        let ours: Vec<i32> = t.ctx.monsters(t.ctx.me).iter().filter(|c| t.ctx.can_attack(c)).map(|c| c.attack.max(0)).collect();
        let spare = ours.len() >= 2 && ours.iter().sum::<i32>() - ours.iter().max().copied().unwrap_or(0) >= t.ctx.opp_lp();
        let attacker = tactics::normal_summon(s, t).filter(|_| !(spare && s.holds_back())).filter(|i| {
            let choice = t.choice(*i);
            choice.kind == ChoiceKind::NormalSummon && choice.code().map_or(false, |c| t.ctx.data(c).tributes() == 0)
        });
        if let Some(i) = attacker {
            return t.pick(i);
        }
        if let Some(i) = t.find(ChoiceKind::EnterBattle, None, None) {
            return t.pick(i);
        }
    }
    // Their Set cards go before we commit anything to them.
    if crate::trial::on("clear-first") {
        if let Some(i) = staples::clear_backrow(s, t) {
            return Some(i);
        }
    }
    let kept = |s: &S, t: &Turn, i: usize| {
        let c = t.choice(i);
        c.kind == ChoiceKind::Activate && c.code().map_or(false, |code| lost_first(t, t.ctx.canonical(code), value(s, &t.ctx, Some(code), None)))
    };
    if let Some(i) = s.main_phase(t).filter(|i| !wasted(t, *i)) {
        if !kept(s, t, i) {
            return Some(i);
        }
    }
    if let Some(i) = staples::main_phase(s, t) {
        if !kept(s, t, i) {
            return Some(i);
        }
    }
    if s.flips_for_synchro() {
        if let Some(i) = tactics::flip_for_synchro(s, t) {
            return t.pick(i);
        }
    }
    if let Some(i) = tactics::normal_summon(s, t) {
        return t.pick(i);
    }
    let special = t.find_where(|c| {
        c.kind == ChoiceKind::SpecialSummon
            && c.at().map(|a| a.location) != Some(Location::Extra)
            && !c.code().map_or(false, |code| tactics::body_waits(s, t, code))
    });
    if let Some(i) = special {
        let choice = t.choice(i);
        if s.special_summon(t, choice).unwrap_or(true) {
            return t.pick(i);
        }
    }
    if let Some(i) = s.main_phase_late(t).filter(|i| !wasted(t, *i)) {
        return Some(i);
    }
    if let Some(i) = tactics::extra_deck_summon(s, t) {
        return t.pick(i);
    }
    if let Some(i) = tactics::reposition(s, t) {
        return t.pick(i);
    }
    let ctx = t.ctx;
    let can_attack = ctx.monsters(ctx.me).iter().any(|c| ctx.can_attack(c));
    if ctx.main1() && can_attack && s.wants_battle(t).unwrap_or(true) {
        if let Some(i) = t.find(ChoiceKind::EnterBattle, None, None) {
            return t.pick(i);
        }
    }
    if let Some(i) = tactics::set_spell_trap(s, t) {
        return t.pick(i);
    }
    // A monster that must attack keeps us from ending Main Phase 1 any
    // other way than through the Battle Phase.
    t.find(ChoiceKind::EndTurn, None, None)
        .or_else(|| t.find(ChoiceKind::EnterMain2, None, None))
        .or_else(|| t.find(ChoiceKind::EnterBattle, None, None))
        .and_then(|i| t.pick(i))
}

/// The plan activates a card from the hand or a Set one, or a monster's
/// effect, that a monster of theirs negates for free, every time (Horus LV8
/// against Spells): keep it for later.
fn wasted(t: &Turn, index: usize) -> bool {
    let choice = t.choice(index);
    if choice.kind == ChoiceKind::Activate && t.ctx.valley() && staples::from_graveyard(t, choice) {
        return true;
    }
    let played = choice.at().map_or(false, |at| match at.location {
        Location::Hand | Location::MonsterZone => true,
        Location::SpellTrapZone => t.view(choice).map_or(false, |v| !v.position.face_up),
        _ => false,
    });
    choice.kind == ChoiceKind::Activate && played && choice.code().map_or(false, |code| t.ctx.wasted(t.ctx.canonical(code)))
}

// ---- Battle Phase ------------------------------------------------------------

fn battle<S: Strategy>(s: &mut S, t: &mut Turn) -> Option<usize> {
    if let Some(i) = crate::lethal::battle(t) {
        return Some(i);
    }
    if let Some(i) = s.battle(t) {
        return Some(i);
    }
    if let Some((i, target)) = tactics::plan_attack(s, t) {
        return t.pick_targeting(i, target.into_iter().collect());
    }
    if let Some(i) = t.find(ChoiceKind::EnterMain2, None, None).or_else(|| t.find(ChoiceKind::EndTurn, None, None)) {
        return t.pick(i);
    }
    // No way out of the Battle Phase: a monster must attack.
    let (i, target) = tactics::forced_attack(s, t)?;
    t.pick_targeting(i, target.into_iter().collect())
}

// ---- Chain windows -------------------------------------------------------------

/// A response must beat this to be chained on top of our own chain link:
/// stacking a second answer to the same threat usually wastes one of them.
const CHAIN_ON_OWN_LINK: f64 = 100.0;

/// Our own Main Phase with nothing on the chain, and not a trigger window.
/// After a summon or a resolved chain the engine gives the turn player
/// priority here and offers its monsters' Ignition effects besides Quick
/// ones (OCGCore's obsolete ignition ruling).  Anything used here could also
/// wait for the next Main Phase command.
fn open_window(t: &Turn) -> bool {
    let ctx = t.ctx;
    matches!(t.decision.kind, DecisionKind::Chain { triggers: false, .. })
        && ctx.my_turn()
        && matches!(ctx.phase(), Some(Phase::Main1 | Phase::Main2))
        && ctx.obs.chain_known
        && ctx.obs.chain.is_empty()
}

fn chain<S: Strategy>(s: &mut S, t: &mut Turn) -> Option<usize> {
    let open = open_window(t);
    if open {
        // Using an effect now is using it in the Main Phase: the plan decides.
        let planned = s.main_phase(t).or_else(|| staples::main_phase(s, t)).or_else(|| s.main_phase_late(t));
        if let Some(i) = planned.filter(|i| t.choice(*i).kind == ChoiceKind::Activate) {
            return Some(i);
        }
    }
    let own_top = t.own_top();
    let mut best: Option<(f64, usize, Vec<CardRef>)> = None;
    let mut wanted: Vec<(i32, u32, f64, usize, Vec<CardRef>)> = Vec::new();
    for (i, choice) in t.choices() {
        if choice.kind != ChoiceKind::Activate || (!t.fresh(i) && !s.allow_repeated_chain(t, i)) {
            continue;
        }
        // The plan passed on our monsters' Ignition effects; resolving them
        // anyway, with no aim, spends them on our own cards.
        let ignition = open && choice.at().map_or(false, |at| at.controller == t.ctx.me && at.location == Location::MonsterZone);
        let response = if wasted(t, i) {
            Response::no()
        } else {
            s.chain(t, i)
                .or_else(|| staples::chain(s, t, i))
                .unwrap_or_else(|| if ignition { Response::no() } else { default_trigger(t, choice) })
        };
        let threshold = if own_top { CHAIN_ON_OWN_LINK } else { 0.0 };
        if response.score > threshold {
            let code = choice.code().map(|c| t.ctx.canonical(c)).unwrap_or(0);
            wanted.push((value(s, &t.ctx, Some(code), None), code, response.score, i, response.intent.clone()));
        }
        if response.score > threshold && best.as_ref().map_or(true, |b| response.score > b.0) {
            best = Some((response.score, i, response.intent));
        }
    }
    // Shi En takes the first Spell or Trap of the turn: the cheapest answer
    // goes first, and one alone waits while the duel can.
    if crate::trial::on("bait") && t.ctx.first_is_lost(&t.memory.activated) {
        let spell = |code: u32| t.ctx.data(code).is_spell() || t.ctx.data(code).is_trap();
        let first_is_spell = best.as_ref().map_or(false, |(_, i, _)| t.choice(*i).code().map_or(false, spell));
        if first_is_spell {
            wanted.retain(|w| spell(w.1));
            wanted.sort_by_key(|w| w.0);
            let incoming = t.ctx.incoming_attack().map(|(a, _)| a);
            if wanted.len() >= 2 {
                let (_, _, score, i, intent) = wanted.swap_remove(0);
                best = Some((score, i, intent));
            } else if t.ctx.set_backrow(t.ctx.me).len() <= 1 && !staples::at_stake(&t.ctx, incoming) {
                best = None;
            }
        }
    }
    if let Some((_, i, intent)) = best {
        return t.pick_targeting(i, intent);
    }
    t.find(ChoiceKind::Pass, None, None).or(Some(0))
}

/// Our own optional triggers / effects of face-up cards are worth resolving.
fn default_trigger(t: &Turn, choice: &Choice) -> Response {
    let Some(at) = choice.at() else { return Response::no() };
    let own = at.controller == t.ctx.me;
    let face_up = t.view(choice).map_or(true, |v| v.position.face_up);
    if own && at.location != Location::Hand && face_up {
        Response::new(10.0)
    } else {
        Response::no()
    }
}

// ---- small prompts ---------------------------------------------------------------

fn yes_no<S: Strategy>(s: &S, t: &mut Turn) -> Option<usize> {
    let yes = s.yes_no(t).unwrap_or(true);
    // Yes to "use this card's effect?" starts a new activation: the targets
    // of the previous one (Test Tiger's Beast) are not this one's, and the
    // selections that follow are this card's.
    if yes && t.decision.choices.iter().any(|c| c.kind == ChoiceKind::Yes && c.card.is_some()) {
        t.memory.intent.clear();
        if let Some(code) = t.decision.subject {
            t.memory.last_activated = Some(code);
            t.memory.activated.push(code);
        }
    }
    let wanted = if yes { ChoiceKind::Yes } else { ChoiceKind::No };
    t.choices().find(|(_, c)| c.kind == wanted).map(|(i, _)| i)
}

fn position<S: Strategy>(s: &S, t: &Turn) -> Option<usize> {
    let code = t.decision.subject.unwrap_or(0);
    let ctx = t.ctx;
    // It comes for the attack that ends the duel.
    let winning = (t.memory.winning == ctx.obs.turn && ctx.my_turn() && ctx.main1()).then_some(Position::FACE_UP_ATTACK);
    let preferred = winning.or_else(|| s.position(t, code)).unwrap_or_else(|| {
        let data = ctx.data(code);
        // A small monster in Attack Position does little this turn, and lets
        // their attackers through next turn: it stands in Defense Position
        // unless its attack ends the duel.
        if crate::trial::on("weak-defends") && data.attack < 1000 && data.attack <= data.defense {
            let ours: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack.max(0)).sum();
            let ends = ctx.my_turn() && ctx.main1() && ctx.monsters(ctx.opp).is_empty() && ours + data.attack >= ctx.opp_lp();
            if !ends {
                return Position::FACE_UP_DEFENSE;
            }
        }
        // Each of theirs falls to one of ours this turn, and one is left: the
        // one that comes attacks with them.
        let along = || {
            let mut ours: Vec<i32> = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).collect();
            ours.push(data.attack);
            let mut theirs: Vec<i32> = ctx.monsters(ctx.opp).iter().map(|c| if c.known() { ctx.battle_stat(c) } else { 1500 }).collect();
            ours.sort_unstable_by(|a, b| b.cmp(a));
            theirs.sort_unstable_by(|a, b| b.cmp(a));
            ctx.my_turn() && ctx.main1() && ctx.obs.turn != 1 && data.attack >= 1000 && ours.len() > theirs.len() && ours.iter().zip(&theirs).all(|(a, b)| a > b)
        };
        if data.attack >= ctx.opp_best_attack() || ctx.monsters(ctx.opp).is_empty() || crate::trial::on("attacks-along") && along() {
            Position::FACE_UP_ATTACK
        } else if data.defense > data.attack {
            Position::FACE_UP_DEFENSE
        } else {
            Position::FACE_DOWN_DEFENSE
        }
    });
    let order = [
        preferred,
        Position::FACE_UP_DEFENSE,
        Position::FACE_DOWN_DEFENSE,
        Position::FACE_UP_ATTACK,
    ];
    order.iter().find_map(|p| t.choices().find(|(_, c)| c.kind == ChoiceKind::Position(*p)).map(|(i, _)| i))
}

// ---- card selection ------------------------------------------------------------------

/// How good it is for us that `member` is part of the answer.
pub fn member_score<S: Strategy + ?Sized>(s: &S, t: &Turn, member: &Member) -> f64 {
    let intended = |(at, code): &(CardRef, Option<u32>)| {
        *at == member.at && (code.is_none() || member.code.is_none() || *code == member.code)
    };
    if let Some(rank) = t.memory.intent.iter().position(intended) {
        return 10_000.0 - rank as f64;
    }
    let ctx = &t.ctx;
    let view = ctx.card(member.at);
    let mine = member.at.controller == ctx.me;
    let hint = t.decision.hint;
    // A card of theirs our effect would do nothing to is the last one to
    // pick, whatever the deck thinks of it.
    if !mine && !hint.is_gain() && !hint.is_cost() && hint != Hint::AttackTarget {
        if let (Some(v), Some(by)) = (view, t.memory.last_activated) {
            // Targets are chosen before our card is on the chain.
            let aimed = !ctx.obs.chain.iter().any(|l| l.controller == ctx.me && l.code == by);
            if !ctx.reaches(v, by, aimed, hint == Hint::Destroy) {
                return -1.0;
            }
        }
    }
    if s.duality_by_need()
        && hint == Hint::AddToHand
        && member.at.location == Location::Deck
        && t.memory.last_activated.map(|c| ctx.canonical(c)) == Some(staples::POT_OF_DUALITY)
    {
        if let Some(code) = member.code {
            return staples::needed(s, t, ctx.canonical(code));
        }
    }
    if let Some(score) = s.select(t, member) {
        return score;
    }
    let worth = if mine {
        value(s, ctx, member.code, view.filter(|v| v.known())) as f64
    } else {
        view.map_or(500, |v| ctx.threat(v)) as f64
    };
    if hint.is_gain() || (hint == Hint::Target && member.at.location == Location::Graveyard && t.memory.last_activated.map_or(false, |c| staples::is_revival(ctx.canonical(c)))) {
        return worth;
    }
    if hint.is_cost() {
        return if mine { -worth } else { worth };
    }
    // Hostile/targeting default: hit theirs, spare ours.
    if mine {
        -worth
    } else {
        worth
    }
}

fn select<S: Strategy>(s: &S, t: &Turn) -> Option<usize> {
    if t.choices().any(|(_, c)| c.kind == ChoiceKind::Toggle) {
        return select_step(s, t);
    }
    let best = t.memory.ties.best(t.choices().filter(|(_, c)| c.kind != ChoiceKind::Cancel).map(|(i, choice)| {
        let score: f64 = choice.members.iter().filter(|m| !m.required).map(|m| member_score(s, t, m)).sum();
        (score, i)
    }));
    let cancel = t.choices().find(|(_, c)| c.kind == ChoiceKind::Cancel).map(|(i, _)| i);
    match best {
        None => cancel,
        Some((score, _)) if t.decision.hint == Hint::AttackTarget && t.memory.intent.is_empty() && score < 0.0 && cancel.is_some() => cancel,
        Some((_, i)) => Some(i),
    }
}

/// One step of a sequential card/sum selection.  Scores are per card, so
/// taking the best card while it helps (or while the minimum is unmet) picks
/// the same set as maximising the summed score over whole subsets: the
/// smallest best set, without zero-score extras.
fn select_step<S: Strategy>(s: &S, t: &Turn) -> Option<usize> {
    let finish = t.choices().find(|(_, c)| c.kind == ChoiceKind::Finish).map(|(i, _)| i);
    let cancel = t.choices().find(|(_, c)| c.kind == ChoiceKind::Cancel).map(|(i, _)| i);
    let best = t.memory.ties.best(
        t.choices()
            .filter(|(_, c)| c.kind == ChoiceKind::Toggle)
            .filter_map(|(i, c)| c.card.map(|m| (member_score(s, t, &m), i))),
    );
    let first = t.decision.selected.is_empty();
    if let Some((score, _)) = best {
        if first && t.decision.hint == Hint::AttackTarget && t.memory.intent.is_empty() && score < 0.0 && cancel.is_some() {
            return cancel;
        }
    }
    let enough = t.decision.selected.len() as u32 >= t.decision.minimum;
    if enough && finish.is_some() && best.map_or(true, |b| b.0 <= 0.0) {
        return finish;
    }
    best.map(|b| b.1).or(finish).or(cancel)
}

fn toggle<S: Strategy>(s: &S, t: &Turn) -> Option<usize> {
    let finish = t.choices().find(|(_, c)| c.kind == ChoiceKind::Finish).map(|(i, _)| i);
    let scored: Vec<(f64, usize)> = t
        .choices()
        .filter(|(_, c)| c.kind == ChoiceKind::Toggle)
        .filter_map(|(i, c)| c.card.map(|m| (member_score(s, t, &m), i)))
        .collect();
    let enough = t.decision.selected.len() as u32 >= t.decision.minimum;
    let best = t.memory.ties.best(scored.iter().copied());
    if finish.is_some() && enough && ((t.decision.hint.is_cost() && !s.continue_optional_selection(t)) || best.map_or(true, |b| b.0 < 0.0)) {
        return finish;
    }
    best.map(|b| b.1)
        .or(finish)
        .or_else(|| t.choices().find(|(_, c)| c.kind == ChoiceKind::Cancel).map(|(i, _)| i))
}

#[cfg(test)]
mod commit_tests {
    use super::*;
    use crate::cards::MemoryCards;

    #[derive(Clone, Default)]
    struct Planner { calls: usize }

    impl Strategy for Planner {
        fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
            self.calls += 1;
            t.pick_targeting(0, vec![CardRef { controller: 1, location: Location::MonsterZone, sequence: 0 }])
        }
    }

    fn observation() -> Observation {
        Observation {
            me: 0, turn: 1, turn_player: Some(0), phase: Some(Phase::Main1),
            life_points: [8000, 8000], cards: Vec::new(), pile_sizes: Vec::new(),
            chain: Vec::new(), battle_attacker: None, battle_target: None,
            event_cards: Vec::new(), summon_used: false, chain_known: true,
            can_attack_known: true, coin_toss: None,
        }
    }

    fn choice(kind: ChoiceKind, code: u32) -> Choice {
        Choice {
            kind, card: Some(Member {
                at: CardRef { controller: 0, location: Location::Hand, sequence: code },
                code: Some(code), value: 0, required: false,
            }), members: Vec::new(), description: 0, place: None,
        }
    }

    fn decision(kind: DecisionKind, choices: Vec<Choice>) -> Decision {
        Decision { kind, hint: Hint::None, minimum: 0, maximum: 0,
            selected: Vec::new(), subject: None, choices }
    }

    #[test]
    fn alternate_activation_commits_its_own_memory_from_prior_state() {
        let obs = observation();
        let decision = decision(DecisionKind::Idle, vec![
            choice(ChoiceKind::Activate, 10), choice(ChoiceKind::Activate, 20),
        ]);
        let mut original = Agent::new(Planner::default(), Arc::new(MemoryCards::default()));
        let mut alternate = original.clone();
        assert_eq!(original.choose(&obs, &decision), 0);
        assert_eq!(original.strategy.calls, 1);
        assert_eq!(original.memory.last_activated, Some(10));
        assert_eq!(original.memory.intent.len(), 1);

        assert!(alternate.commit_choice(&obs, &decision, 1));
        assert_eq!(alternate.strategy.calls, 0);
        assert_eq!(alternate.memory.last_activated, Some(20));
        assert_eq!(alternate.memory.activated, vec![20]);
        assert!(alternate.memory.intent.is_empty());
        assert_eq!(alternate.memory.picks.get(&Turn::pick_key(&decision.choices[1])), Some(&1));
        assert!(!alternate.memory.picks.contains_key(&Turn::pick_key(&decision.choices[0])));
    }

    #[test]
    fn alternate_no_does_not_record_the_declined_activation() {
        let obs = observation();
        let mut decision = decision(DecisionKind::YesNo, vec![
            choice(ChoiceKind::Yes, 20), choice(ChoiceKind::No, 20),
        ]);
        decision.subject = Some(20);
        let mut original = Agent::new(Planner::default(), Arc::new(MemoryCards::default()));
        original.memory.turn = obs.turn;
        original.memory.last_activated = Some(10);
        original.memory.activated = vec![10];
        let mut alternate = original.clone();
        assert_eq!(original.choose(&obs, &decision), 0);
        assert!(alternate.commit_choice(&obs, &decision, 1));
        assert_eq!(alternate.memory.last_activated, Some(10));
        assert_eq!(alternate.memory.activated, vec![10]);
        assert!(alternate.commit_choice(&obs, &decision, 0));
        assert_eq!(alternate.memory.last_activated, Some(20));
        assert_eq!(alternate.memory.activated, vec![10, 20]);
    }

    fn fusion_target() -> Decision {
        let mut prompt=decision(DecisionKind::SelectCards,vec![choice(ChoiceKind::Toggle,100),choice(ChoiceKind::Toggle,200)]);
        prompt.hint=Hint::Confirm;
        prompt.minimum=1;
        prompt.maximum=1;
        for choice in &mut prompt.choices { choice.card.as_mut().unwrap().at.location=Location::Extra; }
        prompt
    }

    fn fusion_agent() -> Agent<Planner> {
        use crate::cards::{types,CardData};
        Agent::new(Planner::default(),Arc::new(MemoryCards([100,200].into_iter().map(|code| (code,CardData {
            code,kind:types::MONSTER|types::FUSION,attack:code as i32,..CardData::default()
        })).collect())))
    }

    #[test]
    fn fusion_destination_records_actual_normal_and_override_choices() {
        let obs=observation();
        let target=fusion_target();
        let mut normal=fusion_agent();
        normal.memory.last_activated=Some(77565204);
        let mut forced=normal.clone();
        let selected=normal.choose(&obs,&target);
        let other=1-selected;
        assert!(forced.commit_choice(&obs,&target,other));
        assert_eq!(normal.memory.fusion_selection.as_ref().unwrap().destination,target.choices[selected].code().unwrap());
        assert_eq!(forced.memory.fusion_selection.as_ref().unwrap().destination,target.choices[other].code().unwrap());
        assert_eq!(forced.memory.fusion_selection.as_ref().unwrap().source,Some(77565204));
        // Sequential target selection may finish with the selected destination
        // carried only in members, after its Toggle was already answered.
        let destination=target.choices[selected].card.unwrap();
        let mut finish=decision(DecisionKind::SelectCards,vec![choice(ChoiceKind::Finish,0)]);
        finish.hint=Hint::Confirm;
        finish.selected.push(destination.at);
        finish.choices[0].card=None;
        finish.choices[0].members.push(destination);
        assert_eq!(normal.choose(&obs,&finish),0);
        assert_eq!(normal.memory.fusion_selection.as_ref().unwrap().destination,destination.code.unwrap());
    }

    #[test]
    fn fusion_selected_codes_survive_native_toggles_and_clone_independently() {
        let obs=observation();
        let mut original=fusion_agent();
        assert!(original.commit_choice(&obs,&fusion_target(),0));
        let mut materials=decision(DecisionKind::SelectToggle,vec![choice(ChoiceKind::Toggle,300)]);
        materials.hint=Hint::FusionMaterial;
        materials.choices[0].card.as_mut().unwrap().at.location=Location::Deck;
        assert!(original.commit_choice(&obs,&materials,0));
        let first=materials.choices[0].card.unwrap();
        let mut branch=original.clone();
        materials.selected.push(first.at);
        materials.choices[0]=choice(ChoiceKind::Toggle,400);
        materials.choices[0].card.as_mut().unwrap().at.location=Location::Deck;
        // Neither selected deck card exists in observation; the next native
        // prompt offers only the remaining candidate, not the selected one.
        assert!(branch.commit_choice(&obs,&materials,0));
        assert_eq!(original.memory.fusion_selection.as_ref().unwrap().selected.iter().map(|m|m.code).collect::<Vec<_>>(),vec![Some(300)]);
        assert_eq!(branch.memory.fusion_selection.as_ref().unwrap().selected.iter().map(|m|m.code).collect::<Vec<_>>(),vec![Some(300),Some(400)]);
        materials.selected.clear();
        assert!(branch.commit_choice(&obs,&materials,0));
        assert_eq!(branch.memory.fusion_selection.as_ref().unwrap().selected.iter().map(|m|m.code).collect::<Vec<_>>(),vec![Some(400)]);
    }

    #[test]
    fn fusion_context_ends_at_unrelated_prompts_and_material_finish() {
        let obs=observation();
        for hint in [Hint::Destroy,Hint::FusionMaterial] {
            let mut agent=fusion_agent();
            assert!(agent.commit_choice(&obs,&fusion_target(),0));
            let mut end=decision(DecisionKind::SelectToggle,vec![choice(ChoiceKind::Finish,0)]);
            end.hint=hint;
            assert!(agent.commit_choice(&obs,&end,0));
            assert!(agent.memory.fusion_selection.is_none());
        }
        let mut agent=fusion_agent();
        assert!(agent.commit_choice(&obs,&fusion_target(),0));
        assert!(agent.commit_choice(&obs,&decision(DecisionKind::Idle,vec![choice(ChoiceKind::EndTurn,0)]),0));
        assert!(agent.memory.fusion_selection.is_none());
    }

    #[test]
    fn ordinary_strategy_still_finishes_cost_selection_at_legal_minimum() {
        struct Positive;
        impl Strategy for Positive {
            fn select(&self, _: &Turn, _: &Member) -> Option<f64> { Some(10000.0) }
        }
        let mut agent=Agent::new(Positive,Arc::new(MemoryCards::default()));
        let mut prompt=decision(DecisionKind::SelectToggle,vec![choice(ChoiceKind::Toggle,300),choice(ChoiceKind::Finish,0)]);
        prompt.hint=Hint::FusionMaterial;
        prompt.minimum=1;
        prompt.selected.push(CardRef { controller:0,location:Location::Deck,sequence:10 });
        assert_eq!(agent.choose(&observation(),&prompt),1);
    }
}
