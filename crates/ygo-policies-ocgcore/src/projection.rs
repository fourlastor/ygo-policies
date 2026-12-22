//! The seat's own board state, rebuilt from the engine's event stream.
//!
//! [`Projection::apply`] consumes messages that already went through
//! [`crate::redact`], so it can only ever learn what the seat could see: a
//! code is remembered once it was public (a monster that was face-up and got
//! bounced to the hand is still known), and forgotten when the engine hides
//! it again (a shuffled hand).  What a player keeps there all the same, the
//! cards it knew in a hand now shuffled ([`Side::kept`]) and which cards were
//! shuffled among face-down ones ([`Card::lost`]), is kept apart, for the one
//! view that shows it ([`Projection::observation_kept`]).
//!
//! Cards are addressed like OCGCore addresses them: controller, location,
//! sequence.  Piles (hand, Graveyard, banished, Extra Deck) close ranks when a
//! card leaves, zones keep their slots.

use ygo_policies::cards::CardDatabase;
use ygo_policies::model::{CardRef, CardView, ChainLink, Coin, CoinEffect, CoinToss, Location, Observation, Phase, Position};

use crate::message::Message;
use crate::query::Query;
use crate::wire::{location, position, Loc};

#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Card {
    pub code: Option<u32>,
    pub position: u32,
    /// Current stats, when the front end forwards card queries.
    pub attack: Option<i32>,
    pub defense: Option<i32>,
    pub level: Option<u32>,
    pub counters: u32,
    /// Its effects are negated, by the engine's status of the card, when the
    /// front end forwards card queries.
    pub negated: bool,
    /// Declared an attack this turn.
    pub attacked: bool,
    /// Damage calculations it has been through this turn.
    pub battles: u32,
    pub materials: Vec<Card>,
    pub coin_effect: Option<CoinEffect>,
    /// Shuffled among face-down cards since its identity was last told: the
    /// engine's message says where each card went, a player is shown only
    /// that they were shuffled.  [`Projection::observation_kept`] shows no
    /// identity of it until one is told again; the other views are as they
    /// were.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub lost: bool,
    /// Which card of the projection's it is, whether or not its identity is
    /// known: kept as the card moves from place to place and is turned, so
    /// that what was said of a card is found again where it lies now.  A
    /// card that comes from a Deck is a new one, and so is each card of a
    /// hand, an Extra Deck or a group of Set cards once shuffled, which no
    /// player tells from the others by what they saw.  The numbers follow
    /// from the messages alone: two projections fed one duel's messages,
    /// redacted for one seat or not at all, give them alike.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub id: u32,
    /// What it is now, where an effect made it something else than is
    /// printed on it, when the front end forwards them
    /// ([`crate::wire::query::CURRENT`]).
    #[cfg_attr(feature = "serde", serde(skip))]
    pub kind: Option<u32>,
    #[cfg_attr(feature = "serde", serde(skip))]
    pub attribute: Option<u32>,
    #[cfg_attr(feature = "serde", serde(skip))]
    pub race: Option<u64>,
}

impl Card {
    fn known(code: u32, position: u32) -> Card {
        Card { code: (code != 0).then_some(code), position, ..Card::default() }
    }

    /// Its identity as a player keeps it: known, and not lost in a shuffle.
    pub fn told(&self) -> Option<u32> {
        self.code.filter(|_| !self.lost)
    }

    fn tell(&mut self, code: u32) {
        self.code = Some(code);
        self.lost = false;
    }

    pub fn face_up(&self) -> bool {
        self.position & position::FACEUP != 0
    }

    fn refresh(&mut self, query: &Query) {
        if let Some(code) = query.code.filter(|c| *c != 0) {
            self.tell(code);
        }
        if let Some(position) = query.position {
            self.position = position;
            if !self.face_up() { self.coin_effect = None; }
        }
        if query.attack.is_some() {
            self.attack = query.attack;
        }
        if query.defense.is_some() {
            self.defense = query.defense;
        }
        match (query.level, query.rank) {
            (_, Some(rank)) if rank > 0 => self.level = Some(rank),
            (Some(level), _) => self.level = Some(level),
            _ => {}
        }
        if let Some(counters) = query.counters {
            self.counters = counters;
        }
        if let Some(disabled) = query.disabled {
            self.negated = disabled;
        }
        if query.kind.is_some() {
            self.kind = query.kind;
        }
        if query.attribute.is_some() {
            self.attribute = query.attribute;
        }
        if query.race.is_some() {
            self.race = query.race;
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Side {
    pub deck: u32,
    pub hand: Vec<Card>,
    pub monsters: [Option<Card>; 7],
    pub spells: [Option<Card>; 8],
    pub grave: Vec<Card>,
    pub banished: Vec<Card>,
    pub extra: Vec<Card>,
    /// The codes of cards known to be in the hand whose places in it are
    /// not: those known there when the hand was shuffled, less any seen to
    /// leave it or told again in it, and all of them dropped once a card of
    /// an unknown place leaves it unseen, which may have been any of them.
    #[cfg_attr(feature = "serde", serde(skip))]
    pub kept: Vec<u32>,
}

impl Side {
    /// The hand's cards whose identities are not known at their places.
    fn unknown(&self) -> usize {
        self.hand.iter().filter(|card| card.told().is_none()).count()
    }

    /// Drops [`Side::kept`] where it holds more cards than the hand has
    /// unknown ones: the hand was not followed.
    fn settle(&mut self) {
        if self.kept.len() > self.unknown() {
            self.kept.clear();
        }
    }

    fn keep_off(&mut self, code: u32) {
        if let Some(index) = self.kept.iter().position(|kept| *kept == code) {
            self.kept.swap_remove(index);
        }
    }

    /// The places of the hand whose identities are unknown, the first 64.
    fn unknown_places(&self) -> u64 {
        self.hand.iter().take(64).enumerate().filter(|(_, card)| card.told().is_none()).fold(0, |mask, (at, _)| mask | 1 << at)
    }
}

impl Side {
    fn pile(&mut self, loc: u8) -> Option<&mut Vec<Card>> {
        match loc {
            location::HAND => Some(&mut self.hand),
            location::GRAVE => Some(&mut self.grave),
            location::REMOVED => Some(&mut self.banished),
            location::EXTRA => Some(&mut self.extra),
            _ => None,
        }
    }

    fn zone(&mut self, loc: u8, sequence: u32) -> Option<&mut Option<Card>> {
        match loc {
            location::MZONE => self.monsters.get_mut(sequence as usize),
            location::SZONE => self.spells.get_mut(sequence as usize),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Link {
    pub code: u32,
    pub controller: u8,
    pub source: Loc,
    pub targets: Vec<Loc>,
    /// Still being activated (costs and targets not yet final).
    pub building: bool,
    /// Public identities at targeting time, even after a target is banished.
    pub target_codes: Vec<Option<u32>>,
    pub negated: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Projection {
    /// The seat this projection belongs to, once known.
    pub seat: Option<u8>,
    pub turn: u32,
    pub turn_player: Option<u8>,
    pub phase: u16,
    pub life_points: [i32; 2],
    pub sides: [Side; 2],
    pub chain: Vec<Link>,
    pub attacker: Option<Loc>,
    pub attack_target: Option<Loc>,
    /// The card(s) being Summoned: what a "when a monster is Summoned" response answers.
    pub summoning: Vec<(Loc, u32)>,
    summoning_open: bool,
    /// The turn player has Normal Summoned or Set a monster this turn.
    pub summon_used: bool,
    /// Monsters the pending Battle Phase prompt lets attack.
    pub attackable: Option<Vec<Loc>>,
    pub coin_toss: Option<CoinToss>,
    resolving: Option<usize>,
    /// The cards numbered so far ([`Card::id`]).
    #[cfg_attr(feature = "serde", serde(skip))]
    numbered: u32,
}

impl Projection {
    pub fn new(seat: Option<u8>) -> Self {
        Projection { seat, life_points: [8000, 8000], ..Projection::default() }
    }

    /// The card at a place of the table: in a hand, a pile or a zone.
    pub fn card(&self, controller: u8, at: Location, sequence: u32) -> Option<&Card> {
        let (side, sequence) = (self.sides.get(controller as usize)?, sequence as usize);
        match at {
            Location::Hand => side.hand.get(sequence),
            Location::Graveyard => side.grave.get(sequence),
            Location::Banished => side.banished.get(sequence),
            Location::Extra => side.extra.get(sequence),
            Location::MonsterZone => side.monsters.get(sequence)?.as_ref(),
            Location::SpellTrapZone => side.spells.get(sequence)?.as_ref(),
            _ => None,
        }
    }

    /// The last number given to a card ([`Card::id`]): they count from 1.
    pub fn numbered(&self) -> u32 {
        self.numbered
    }

    /// Numbers `card` where it is new ([`Card::id`]).
    fn number(&mut self, card: &mut Card) {
        if card.id == 0 {
            self.numbered += 1;
            card.id = self.numbered;
        }
    }

    /// The monster the card at `at`, under one, lies under, where the
    /// monster lies: a monster takes the cards under it while it is still in
    /// the Extra Deck, and has left the field when they leave after it.
    fn host(&mut self, at: Loc) -> Option<&mut Card> {
        self.card_mut(at.controller, at.location & !location::OVERLAY, at.sequence)
    }

    fn take(&mut self, at: Loc) -> Card {
        if at.location & location::OVERLAY != 0 {
            return match self.host(at) {
                Some(host) if (at.position as usize) < host.materials.len() => host.materials.remove(at.position as usize),
                _ => Card::default(),
            };
        }
        let Some(side) = self.sides.get_mut(at.controller as usize) else { return Card::default() };
        match at.location {
            location::DECK => {
                side.deck = side.deck.saturating_sub(1);
                Card::default()
            }
            l => {
                if let Some(pile) = side.pile(l) {
                    let index = at.sequence as usize;
                    if index < pile.len() {
                        pile.remove(index)
                    } else {
                        pile.pop().unwrap_or_default()
                    }
                } else if let Some(slot) = side.zone(l, at.sequence) {
                    slot.take().unwrap_or_default()
                } else {
                    Card::default()
                }
            }
        }
    }

    fn put(&mut self, at: Loc, card: Card) {
        if at.location & location::OVERLAY != 0 {
            if let Some(host) = self.host(at) {
                let index = (at.position as usize).min(host.materials.len());
                host.materials.insert(index, card);
            }
            return;
        }
        let Some(side) = self.sides.get_mut(at.controller as usize) else { return };
        match at.location {
            location::DECK => side.deck += 1,
            l => {
                if let Some(pile) = side.pile(l) {
                    let index = (at.sequence as usize).min(pile.len());
                    pile.insert(index, card);
                } else if let Some(slot) = side.zone(l, at.sequence) {
                    *slot = Some(card);
                }
            }
        }
    }

    pub fn card_mut(&mut self, controller: u8, loc: u8, sequence: u32) -> Option<&mut Card> {
        let side = self.sides.get_mut(controller as usize)?;
        if matches!(loc, location::HAND | location::GRAVE | location::REMOVED | location::EXTRA) {
            return side.pile(loc)?.get_mut(sequence as usize);
        }
        side.zone(loc, sequence)?.as_mut()
    }

    fn reveal(&mut self, at: Loc, code: u32) {
        if code == 0 {
            return;
        }
        if let Some(card) = self.card_mut(at.controller, at.location, at.sequence) {
            card.tell(code);
        }
    }

    /// What a card leaving a hand from `at` tells of the cards kept there
    /// ([`Side::kept`]): one of an unknown place shown as it leaves takes its
    /// own identity off them, one that leaves unseen drops them.
    fn left_hand(&mut self, at: Loc, code: u32) {
        let Some(side) = self.sides.get_mut(at.controller as usize) else { return };
        if side.kept.is_empty() || side.hand.get(at.sequence as usize).and_then(Card::told).is_some() {
            return;
        }
        if code == 0 {
            side.kept.clear();
        } else {
            side.keep_off(code);
        }
    }

    fn refresh_location(&mut self, player: u8, loc: u8, records: &[Option<Query>]) {
        let mut numbered = self.numbered;
        let mut number = |card: &mut Card| {
            if card.id == 0 {
                numbered += 1;
                card.id = numbered;
            }
        };
        let Some(side) = self.sides.get_mut(player as usize) else { return };
        if let Some(pile) = side.pile(loc) {
            // The query lists the whole pile: trust its length.
            pile.resize_with(records.len(), Card::default);
            for (card, record) in pile.iter_mut().zip(records) {
                number(card);
                if let Some(record) = record {
                    card.refresh(record);
                }
            }
            self.numbered = numbered;
            return;
        }
        let zones: &mut [Option<Card>] = match loc {
            location::MZONE => &mut side.monsters,
            location::SZONE => &mut side.spells,
            _ => return,
        };
        for (slot, record) in zones.iter_mut().zip(records) {
            match record {
                None => *slot = None,
                Some(record) => {
                    let card = slot.get_or_insert_with(Card::default);
                    number(card);
                    card.refresh(record);
                }
            }
        }
        self.numbered = numbered;
    }

    /// `cards`, each numbered as a new one.
    fn dealt(&mut self, cards: impl Iterator<Item = Card>) -> Vec<Card> {
        cards
            .map(|mut card| {
                self.number(&mut card);
                card
            })
            .collect()
    }

    fn end_battle(&mut self) {
        self.attacker = None;
        self.attack_target = None;
    }

    pub fn apply(&mut self, message: &Message) {
        // A message that may tell a hand's card where it lies, the hand
        // otherwise the same: a kept card told again at a place is no longer
        // kept apart (`Side::kept`).
        let told = matches!(message, Message::ConfirmCards { .. } | Message::Chaining { .. } | Message::UpdateData { .. } | Message::UpdateCard { .. });
        let before = told.then(|| self.sides.each_ref().map(|side| (!side.kept.is_empty()).then(|| (side.hand.len(), side.unknown_places()))));
        self.absorb(message);
        for (side, before) in self.sides.iter_mut().zip(before.into_iter().flatten()) {
            let Some((size, unknown)) = before else { continue };
            if side.hand.len() != size {
                side.kept.clear();
                continue;
            }
            let now = side.unknown_places();
            for at in (0..size.min(64)).filter(|at| unknown & !now & (1 << at) != 0) {
                if let Some(code) = side.hand[at].told() {
                    side.keep_off(code);
                }
            }
            side.settle();
        }
    }

    fn absorb(&mut self, message: &Message) {
        use Message::*;
        match message {
            Start { seat, observer, life_points, deck, extra } => {
                self.coin_toss = None;
                self.resolving = None;
                if !observer {
                    self.seat = Some(*seat);
                }
                self.life_points = [life_points[0] as i32, life_points[1] as i32];
                for p in 0..2 {
                    self.sides[p] = Side { deck: deck[p] as u32, ..Side::default() };
                    self.sides[p].extra = self.dealt((0..extra[p]).map(|_| Card::default()));
                }
            }
            NewTurn { player } => {
                self.coin_toss = None;
                self.turn += 1;
                self.turn_player = Some(*player);
                self.summon_used = false;
                self.end_battle();
                self.summoning.clear();
                for side in &mut self.sides {
                    for card in side.monsters.iter_mut().flatten() {
                        card.attacked = false;
                        card.battles = 0;
                    }
                }
            }
            NewPhase { phase } => {
                self.coin_toss = None;
                self.phase = *phase;
                self.end_battle();
                self.summoning.clear();
            }
            Draw { player, cards } => {
                let drawn = self.dealt(cards.iter().map(|(code, pos)| Card::known(*code, *pos)));
                if let Some(side) = self.sides.get_mut(*player as usize) {
                    side.deck = side.deck.saturating_sub(cards.len() as u32);
                    side.hand.extend(drawn);
                }
            }
            Move { code, from, to, .. } => {
                if from.location == location::HAND {
                    self.left_hand(*from, *code);
                }
                let mut card = if from.is_none() { Card::default() } else { self.take(*from) };
                self.number(&mut card);
                if *code != 0 {
                    card.tell(*code);
                }
                // A control change preserves the registered coin; leaving the
                // monster zone or being turned face-down resets it.
                if from.location != location::MZONE || to.location != location::MZONE || to.position & position::FACEUP == 0 {
                    card.coin_effect = None;
                }
                let leaves_field = from.location & (location::MZONE | location::SZONE) != 0
                    && (to.location != from.location || to.controller != from.controller);
                if leaves_field || to.location & (location::MZONE | location::SZONE) == 0 {
                    card.attack = None;
                    card.defense = None;
                    card.level = None;
                    (card.kind, card.attribute, card.race) = (None, None, None);
                    card.counters = 0;
                    card.negated = false;
                    card.attacked = false;
                    card.battles = 0;
                }
                // The cards under a monster stay with it when its control
                // changes.  Where it leaves the field they leave from under it
                // after it does, each moved by a message of its own; and it
                // takes those it is Summoned with while still in the Extra
                // Deck.  From anywhere else it comes with none.
                if from.location & (location::MZONE | location::EXTRA) == 0 {
                    card.materials.clear();
                }
                card.position = to.position;
                if self.attacker == Some(*from) || self.attack_target == Some(*from) {
                    self.end_battle();
                }
                if !to.is_none() {
                    self.put(*to, card);
                }
            }
            PosChange { code, controller, location, sequence, current, .. } => {
                if let Some(card) = self.card_mut(*controller, *location, *sequence as u32) {
                    card.position = *current as u32;
                    if !card.face_up() { card.coin_effect = None; }
                    if *code != 0 {
                        card.tell(*code);
                    }
                }
            }
            Set { loc, .. } => {
                if let Some(card) = self.card_mut(loc.controller, loc.location, loc.sequence) {
                    card.position = loc.position;
                }
                if loc.location == location::MZONE && Some(loc.controller) == self.turn_player {
                    self.summon_used = true;
                }
            }
            Swap { first, second } => {
                let mut a = self.take(first.1);
                let mut b = self.take(second.1);
                // Each card ends up where the other one was.
                if first.0 != 0 {
                    a.tell(first.0);
                }
                if second.0 != 0 {
                    b.tell(second.0);
                }
                a.position = second.1.position;
                b.position = first.1.position;
                self.put(second.1, a);
                self.put(first.1, b);
            }
            Summoning { code, loc } | FlipSummoning { code, loc } => {
                if matches!(message, Summoning { .. }) && Some(loc.controller) == self.turn_player {
                    self.summon_used = true;
                }
                self.reveal(*loc, *code);
                if let Some(card) = self.card_mut(loc.controller, loc.location, loc.sequence) {
                    card.position = loc.position;
                }
                self.summoning = vec![(*loc, *code)];
                self.summoning_open = false;
            }
            SpecialSummoning { code, loc } => {
                self.reveal(*loc, *code);
                if !self.summoning_open {
                    self.summoning.clear();
                    self.summoning_open = true;
                }
                self.summoning.push((*loc, *code));
            }
            Summoned => self.summoning_open = false,
            Chaining { code, loc, controller, .. } => {
                self.reveal(*loc, *code);
                if let Some(card) = self.card_mut(loc.controller, loc.location, loc.sequence) {
                    if loc.location & (location::MZONE | location::SZONE) != 0 {
                        card.position = loc.position;
                    }
                }
                self.chain.push(Link { code: *code, controller: *controller, source: *loc, targets: Vec::new(), building: true,
                    target_codes: Vec::new(), negated: false });
            }
            BecomeTarget { cards } => {
                let codes: Vec<_> = cards.iter().map(|at| self.card_mut(at.controller, at.location, at.sequence).and_then(|c| c.code)).collect();
                if let Some(link) = self.chain.last_mut().filter(|l| l.building) {
                    link.targets.extend(cards.iter().copied());
                    link.target_codes.extend(codes);
                }
            }
            Chained { .. } => {
                if let Some(link) = self.chain.last_mut() {
                    link.building = false;
                }
            }
            ChainSolving { link } => {
                self.resolving = (*link as usize).checked_sub(1);
                self.coin_toss = None;
            }
            ChainNegated { link } => {
                if let Some(link) = self.chain.get_mut((*link as usize).wrapping_sub(1)) { link.negated = true; }
            }
            ChainSolved { link } => {
                let index = (*link as usize).saturating_sub(1);
                // Reversal changes a Lua flag label without updating its client
                // hint. The stream does not prove whether immunity prevented it:
                // discard the stale hint rather than claim a known flipped coin.
                if let Some(link) = self.chain.get(index).filter(|l| l.code == 36690018 && !l.negated).cloned() {
                    for at in link.targets {
                        if let Some(card) = self.card_mut(at.controller, at.location, at.sequence) { card.coin_effect = None; }
                    }
                }
                self.chain.truncate(index);
                self.resolving = None;
                self.coin_toss = None;
            }
            ChainEnd => {
                self.coin_toss = None;
                self.resolving = None;
                self.chain.clear();
                self.summoning.clear();
            }
            TossCoin { player, results } => {
                self.coin_toss = Some(CoinToss { player: *player, results: results.clone(),
                    source: self.resolving.and_then(|i| self.chain.get(i)).map(|l| ChainLink {
                        code: l.code, controller: l.controller, source: card_ref(l.source),
                        targets: l.targets.iter().copied().map(card_ref).collect(),
                    }) });
            }
            CardHint { loc, kind, description } if matches!(description, 62 | 63) => {
                // Arcana.RegisterCoinResult publishes the effective coin. Arcana
                // Call registers the donor's effect; its end-phase restoration
                // publishes another hint outside that resolving chain link.
                let copied = self.resolving.and_then(|i| self.chain.get(i))
                    .filter(|l| l.code == 99189322 && !l.negated)
                    .and_then(|l| l.target_codes.get(1).copied().flatten());
                if let Some(card) = self.card_mut(loc.controller, loc.location, loc.sequence) {
                    match kind {
                        6 if loc.location == location::MZONE && card.face_up() => {
                            card.coin_effect = copied.or(card.code).map(|code| CoinEffect {
                                code, result: if *description == 62 { Coin::Heads } else { Coin::Tails },
                            });
                        }
                        7 => card.coin_effect = None,
                        _ => {}
                    }
                }
            }
            Damage { player, amount } | PayLpCost { player, amount } => {
                if let Some(lp) = self.life_points.get_mut(*player as usize) {
                    *lp = (*lp - *amount as i32).max(0);
                }
            }
            Recover { player, amount } => {
                if let Some(lp) = self.life_points.get_mut(*player as usize) {
                    *lp += *amount as i32;
                }
            }
            LpUpdate { player, life_points } => {
                if let Some(lp) = self.life_points.get_mut(*player as usize) {
                    *lp = *life_points as i32;
                }
            }
            Counter { controller, location, sequence, count, add, .. } => {
                if let Some(card) = self.card_mut(*controller, *location, *sequence as u32) {
                    card.counters = if *add { card.counters + *count as u32 } else { card.counters.saturating_sub(*count as u32) };
                }
            }
            Attack { attacker, target } => {
                self.attacker = Some(*attacker);
                self.attack_target = *target;
                if let Some(card) = self.card_mut(attacker.controller, attacker.location, attacker.sequence) {
                    card.attacked = true;
                }
            }
            BattleResult { attacker, attack, defense, target, target_attack, target_defense } => {
                if let Some(card) = self.card_mut(attacker.controller, attacker.location, attacker.sequence) {
                    card.attack = Some(*attack as i32);
                    card.defense = Some(*defense as i32);
                    card.battles += 1;
                }
                if let Some(target) = target {
                    if let Some(card) = self.card_mut(target.controller, target.location, target.sequence) {
                        card.attack = Some(*target_attack as i32);
                        card.defense = Some(*target_defense as i32);
                        card.battles += 1;
                    }
                }
            }
            AttackDisabled | DamageStepEnd => self.end_battle(),
            UpdateData { player, location, cards } => self.refresh_location(*player, *location, cards),
            UpdateCard { player, location, sequence, card } => match card {
                Some(query) => {
                    if let Some(existing) = self.card_mut(*player, *location, *sequence as u32) {
                        existing.refresh(query);
                    }
                }
                None => {
                    if let Some(side) = self.sides.get_mut(*player as usize) {
                        if let Some(slot) = side.zone(*location, *sequence as u32) {
                            *slot = None;
                        }
                    }
                }
            },
            ConfirmCards { cards, .. } => {
                for (code, at) in cards {
                    self.reveal(*at, *code);
                }
            }
            ShuffleHand { player, codes } | ShuffleExtra { player, codes } => {
                let hand = matches!(message, ShuffleHand { .. });
                let shuffled = self.dealt(codes.iter().map(|c| Card::known(*c, 0)));
                if let Some(side) = self.sides.get_mut(*player as usize) {
                    if hand {
                        // The cards known in the hand are still in it, their places not.
                        side.kept.extend(side.hand.iter().filter_map(Card::told));
                    }
                    let pile = if hand { &mut side.hand } else { &mut side.extra };
                    *pile = shuffled;
                    if hand {
                        // Those the message tells again are known at their places.
                        for code in codes.iter().filter(|code| **code != 0) {
                            side.keep_off(*code);
                        }
                        side.settle();
                    }
                }
            }
            ShuffleSetCard { from, to, .. } => {
                let cards: Vec<Card> = from.iter().map(|at| self.take(*at)).collect();
                for (mut card, at) in cards.into_iter().zip(to) {
                    card.lost = true;
                    card.id = 0;
                    self.number(&mut card);
                    self.put(*at, card);
                }
            }
            SelectIdle(_) => {
                self.attackable = None;
                self.summoning.clear();
            }
            SelectBattle(battle) => {
                self.attackable = Some(battle.attack.iter().map(|c| c.loc).collect());
                self.summoning.clear();
            }
            _ => {}
        }
    }

    /// The cards under the monsters of the field, which both players may look
    /// at: each at [`Location::Overlay`] with the zone of its monster, as a
    /// card of a pile is shown, the first player's then the second's.  No
    /// observation lists them, and no pilot reads them.
    pub fn materials(&self, db: &dyn CardDatabase) -> Vec<CardView> {
        let mut found = Vec::new();
        for (controller, side) in self.sides.iter().enumerate() {
            for (sequence, monster) in side.monsters.iter().enumerate() {
                let at = CardRef { controller: controller as u8, location: Location::Overlay, sequence: sequence as u32 };
                found.extend(monster.iter().flat_map(|monster| &monster.materials).map(|card| self.view(0, db, at, card, Shown::Whole)));
            }
        }
        found
    }

    /// What `me` sees, in the policies' vocabulary.
    pub fn observation(&self, me: u8, db: &dyn CardDatabase) -> Observation {
        self.observed(me, db, Shown::Seat)
    }

    /// The same as [`Projection::observation`], with the other player's
    /// cards `me` was shown and can still tell apart: a face-down card whose
    /// identity it saw and has followed since, not shuffled among face-down
    /// cards since ([`Card::lost`]), shown with its printed stats; and the
    /// cards it knew in a hand that has been shuffled, shown on that hand's
    /// cards of unknown identity in no order of theirs ([`Side::kept`]).  A
    /// card it saw and cannot tell apart, shuffled into its Deck or among
    /// face-down cards or gone from a hand where a card left unseen, is not
    /// shown.  Built from the messages the seat is given alone, as
    /// [`Projection::observation`] is: what a person at the seat keeps,
    /// which a network trained on it reads, and no pilot.
    pub fn observation_kept(&self, me: u8, db: &dyn CardDatabase) -> Observation {
        self.observed(me, db, Shown::Kept)
    }

    /// The same as [`Projection::observation`], with every card this
    /// projection knows shown with its identity: the other player's
    /// face-down cards and Extra Deck as well.  Of a projection fed the
    /// engine's messages unredacted, which then knows every card a message
    /// names, that is the duel with nothing hidden but the Decks' order,
    /// from `me`'s seat: what a critic that sees the hidden cards in training
    /// reads, and never a seat that plays.
    pub fn observation_whole(&self, me: u8, db: &dyn CardDatabase) -> Observation {
        self.observed(me, db, Shown::Whole)
    }

    fn observed(&self, me: u8, db: &dyn CardDatabase, shown: Shown) -> Observation {
        let mut cards = Vec::new();
        let mut pile_sizes = Vec::new();
        for (p, side) in self.sides.iter().enumerate() {
            let p = p as u8;
            let piles: [(Location, &[Card]); 4] = [
                (Location::Hand, &side.hand),
                (Location::Graveyard, &side.grave),
                (Location::Banished, &side.banished),
                (Location::Extra, &side.extra),
            ];
            for (loc, pile) in piles {
                pile_sizes.push((p, loc, pile.len() as u32));
                if loc == Location::Extra && p != me && shown != Shown::Whole {
                    continue;
                }
                // The cards kept of a shuffled hand, each shown on one of its
                // cards of unknown identity.
                let mut kept = side.kept.iter().filter(|_| loc == Location::Hand && p != me && shown == Shown::Kept);
                for (sequence, card) in pile.iter().enumerate() {
                    let at = CardRef { controller: p, location: loc, sequence: sequence as u32 };
                    match if card.told().is_none() { kept.next() } else { None } {
                        Some(code) => cards.push(self.view(me, db, at, &Card { code: Some(*code), lost: false, ..card.clone() }, shown)),
                        None => cards.push(self.view(me, db, at, card, shown)),
                    }
                }
            }
            pile_sizes.push((p, Location::Deck, side.deck));
            for (loc, zone) in [(Location::MonsterZone, &side.monsters[..]), (Location::SpellTrapZone, &side.spells[..])] {
                for (sequence, card) in zone.iter().enumerate() {
                    if let Some(card) = card {
                        cards.push(self.view(me, db, CardRef { controller: p, location: loc, sequence: sequence as u32 }, card, shown));
                    }
                }
            }
        }
        Observation {
            me,
            turn: self.turn,
            turn_player: self.turn_player,
            phase: phase(self.phase),
            life_points: self.life_points,
            cards,
            pile_sizes,
            chain: self
                .chain
                .iter()
                .map(|l| ChainLink {
                    code: l.code,
                    controller: l.controller,
                    source: card_ref(l.source),
                    targets: l.targets.iter().map(|t| card_ref(*t)).collect(),
                })
                .collect(),
            battle_attacker: self.attacker.map(card_ref),
            battle_target: self.attack_target.map(card_ref),
            event_cards: self.summoning.iter().map(|(at, code)| (card_ref(*at), (*code != 0).then_some(*code))).collect(),
            summon_used: self.summon_used,
            chain_known: true,
            can_attack_known: true,
            coin_toss: self.coin_toss.clone(),
        }
    }

    fn view(&self, me: u8, db: &dyn CardDatabase, at: CardRef, card: &Card, shown: Shown) -> CardView {
        let on_field = matches!(at.location, Location::MonsterZone | Location::SpellTrapZone);
        let code = match shown {
            Shown::Whole => card.code,
            _ if at.controller == me => card.code,
            Shown::Seat => card.code.filter(|_| card.face_up() || !on_field),
            Shown::Kept => card.told(),
        };
        // The other player's face-down card kept by its identity: its
        // printed stats, which are all its identity tells.
        let live = shown != Shown::Kept || at.controller == me || card.face_up() || !on_field;
        let current = |value: Option<i32>| value.filter(|_| live);
        let printed = code.and_then(|c| db.card(c));
        let stat = |value: Option<i32>, base: fn(&ygo_policies::cards::CardData) -> i32| {
            code.and(current(value)).or_else(|| printed.map(base)).unwrap_or(0)
        };
        CardView {
            at,
            code,
            position: Position {
                face_up: card.position & position::FACEUP != 0,
                attack: card.position & (position::FACEUP_ATTACK | position::FACEDOWN_ATTACK) != 0,
            },
            attack: stat(card.attack, |d| d.attack),
            defense: stat(card.defense, |d| d.defense),
            level: code.and(card.level.filter(|_| live)).or_else(|| printed.map(|d| d.level)).unwrap_or(0),
            can_attack: self.can_attack(at, card),
            battles: if at.location == Location::MonsterZone { card.battles } else { 0 },
            counters: card.counters,
            coin_effect: card.coin_effect.filter(|_| at.location == Location::MonsterZone && card.face_up() && code.is_some()),
            negated: card.negated
                && card.face_up()
                && matches!(at.location, Location::MonsterZone | Location::SpellTrapZone),
        }
    }

    fn can_attack(&self, at: CardRef, card: &Card) -> bool {
        if at.location != Location::MonsterZone {
            return false;
        }
        if let Some(attackable) = &self.attackable {
            return attackable.iter().any(|l| card_ref(*l) == at);
        }
        let phase = phase(self.phase);
        self.turn_player == Some(at.controller)
            && self.turn > 1
            && phase.map_or(false, |p| matches!(p, Phase::Main1 | Phase::BattleStart | Phase::BattleStep))
            && card.position == position::FACEUP_ATTACK
            && !card.attacked
    }
}

/// Which of a projection's views a card is shown in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
    /// What the seat is shown ([`Projection::observation`]).
    Seat,
    /// What the seat keeps ([`Projection::observation_kept`]).
    Kept,
    /// Every card the projection knows ([`Projection::observation_whole`]).
    Whole,
}

pub fn location_of(bits: u8) -> Location {
    match bits {
        location::DECK => Location::Deck,
        location::HAND => Location::Hand,
        location::MZONE => Location::MonsterZone,
        location::SZONE => Location::SpellTrapZone,
        location::GRAVE => Location::Graveyard,
        location::REMOVED => Location::Banished,
        location::EXTRA => Location::Extra,
        l if l & location::OVERLAY != 0 => Location::Overlay,
        _ => Location::Other,
    }
}

pub fn card_ref(loc: Loc) -> CardRef {
    CardRef { controller: loc.controller, location: location_of(loc.location), sequence: loc.sequence }
}

pub fn phase(bits: u16) -> Option<Phase> {
    Some(match bits {
        0x01 => Phase::Draw,
        0x02 => Phase::Standby,
        0x04 => Phase::Main1,
        0x08 => Phase::BattleStart,
        0x10 => Phase::BattleStep,
        0x20 => Phase::Damage,
        0x40 => Phase::DamageCalculation,
        0x80 => Phase::Battle,
        0x100 => Phase::Main2,
        0x200 => Phase::End,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The turn player's Normal Summon or Set is used up for the turn; a
    /// Special or Flip Summon leaves it.
    #[test]
    fn the_normal_summon_is_used_once_a_turn() {
        let at = |controller, location, position| Loc { controller, location, sequence: 0, position };
        let monster = |controller| at(controller, location::MZONE, position::FACEUP_ATTACK);
        let mut projection = Projection::new(Some(0));
        projection.apply(&Message::NewTurn { player: 1 });
        projection.apply(&Message::SpecialSummoning { code: 1, loc: monster(1) });
        projection.apply(&Message::FlipSummoning { code: 1, loc: monster(1) });
        assert!(!projection.summon_used);
        projection.apply(&Message::Summoning { code: 1, loc: monster(1) });
        assert!(projection.summon_used);
        projection.apply(&Message::NewTurn { player: 0 });
        assert!(!projection.summon_used);
        // A Set monster uses it as well; a Set Spell or Trap does not.
        projection.apply(&Message::Set { code: 0, loc: at(0, location::SZONE, position::FACEDOWN) });
        assert!(!projection.summon_used);
        projection.apply(&Message::Set { code: 0, loc: at(0, location::MZONE, position::FACEDOWN_DEFENSE) });
        assert!(projection.summon_used);
    }

    /// Fed the engine's messages as they are, a projection knows the other
    /// player's cards.  Its observation still names nothing face-down on the
    /// other player's field, nor that player's Extra Deck; the whole
    /// observation names every card the projection knows.
    #[test]
    fn the_whole_observation_names_every_card_the_projection_knows() {
        const TRAP: u32 = 44095762;
        const FUSION: u32 = 23995346;
        let db = ygo_policies::cards::MemoryCards::default();
        let mut projection = Projection::new(Some(0));
        projection.apply(&Message::Start { seat: 0, observer: false, life_points: [8000; 2], deck: [40; 2], extra: [0, 1] });
        projection.apply(&Message::Draw { player: 1, cards: vec![(TRAP, position::FACEDOWN)] });
        let hand = Loc { controller: 1, location: location::HAND, sequence: 0, position: position::FACEDOWN };
        let set = Loc { controller: 1, location: location::SZONE, sequence: 2, position: position::FACEDOWN };
        projection.apply(&Message::Move { code: TRAP, from: hand, to: set, reason: 0 });
        projection.card_mut(1, location::EXTRA, 0).expect("the other player's Extra Deck").code = Some(FUSION);
        let named = |observation: &Observation, location: Location| {
            observation.cards.iter().filter(|card| card.at.controller == 1 && card.at.location == location).map(|card| card.code).collect::<Vec<_>>()
        };
        let seen = projection.observation(0, &db);
        assert_eq!(named(&seen, Location::SpellTrapZone), [None]);
        assert!(named(&seen, Location::Extra).is_empty());
        let whole = projection.observation_whole(0, &db);
        assert_eq!(named(&whole, Location::SpellTrapZone), [Some(TRAP)]);
        assert_eq!(named(&whole, Location::Extra), [Some(FUSION)]);
        assert_eq!(whole.pile_sizes, seen.pile_sizes);
    }

    /// The engine's status of a card tells that its effects are negated: so
    /// is a face-up card on the field shown, and not once it leaves.
    #[test]
    fn a_face_up_card_whose_effects_are_negated_is_shown_so() {
        const MONSTER: u32 = 46986414;
        let db = ygo_policies::cards::MemoryCards::default();
        let mut projection = Projection::new(Some(0));
        projection.apply(&Message::Start { seat: 0, observer: false, life_points: [8000; 2], deck: [40; 2], extra: [0, 0] });
        let zone = Loc { controller: 1, location: location::MZONE, sequence: 0, position: position::FACEUP_ATTACK };
        let deck = Loc { controller: 1, location: location::DECK, sequence: 0, position: position::FACEDOWN };
        projection.apply(&Message::Move { code: MONSTER, from: deck, to: zone, reason: 0 });
        let negated = |projection: &Projection| {
            let observation = projection.observation(0, &db);
            observation.cards.iter().find(|card| card.at.location == Location::MonsterZone).map(|card| card.negated)
        };
        let refresh = |disabled, position| Message::UpdateData {
            player: 1,
            location: location::MZONE,
            cards: vec![Some(Query { code: Some(MONSTER), position: Some(position), disabled: Some(disabled), ..Query::default() })],
        };
        assert_eq!(negated(&projection), Some(false));
        projection.apply(&refresh(true, position::FACEUP_ATTACK));
        assert_eq!(negated(&projection), Some(true));
        projection.apply(&refresh(false, position::FACEUP_ATTACK));
        assert_eq!(negated(&projection), Some(false));
        // Face-down, nothing of it is shown.
        projection.apply(&refresh(true, position::FACEDOWN_DEFENSE));
        assert_eq!(negated(&projection), Some(false));
        projection.apply(&refresh(true, position::FACEUP_ATTACK));
        assert_eq!(negated(&projection), Some(true));
        let grave = Loc { controller: 1, location: location::GRAVE, sequence: 0, position: position::FACEUP };
        let zone = Loc { position: position::FACEUP_ATTACK, ..zone };
        projection.apply(&Message::Move { code: MONSTER, from: zone, to: grave, reason: 0 });
        let left = projection.card_mut(1, location::GRAVE, 0).expect("in the Graveyard");
        assert!(!left.negated);
    }

    /// A card keeps its number as it moves and is turned, whoever's side it
    /// comes to lie on; one that comes back from the Deck, and each card of a
    /// hand once shuffled, is another.  Redacted or not, the messages number
    /// the cards alike.
    #[test]
    fn a_card_is_numbered_as_it_moves_until_it_cannot_be_told_from_others() {
        let mut shown = started();
        let mut whole = started();
        let mut apply = |hidden: Message, told: Message| {
            shown.apply(&hidden);
            whole.apply(&told);
        };
        let card = |sequence| Loc { controller: 0, location: location::MZONE, sequence, position: position::FACEUP_ATTACK };
        let taken = |sequence| Loc { controller: 1, ..card(sequence) };
        let deck = Loc { controller: 1, location: location::DECK, sequence: 0, position: position::FACEDOWN };
        let facedown = |code| Message::Draw { player: 1, cards: vec![(code, position::FACEDOWN), (0, position::FACEDOWN)] };
        apply(facedown(0), facedown(SEEN));
        let summoned = Message::Move { code: SEEN, from: hand(0), to: taken(2), reason: 0 };
        apply(summoned.clone(), summoned);
        let stolen = Message::Move { code: SEEN, from: taken(2), to: card(0), reason: 0 };
        apply(stolen.clone(), stolen);
        let back = Message::Move { code: SEEN, from: card(0), to: deck, reason: 0 };
        apply(back.clone(), back);
        let again = |code| Message::Move { code, from: deck, to: hand(1), reason: 0 };
        apply(again(0), again(SEEN));
        apply(Message::ShuffleHand { player: 1, codes: vec![0; 2] }, Message::ShuffleHand { player: 1, codes: vec![SEEN, OTHER] });
        let ids = |projection: &Projection| projection.sides[1].hand.iter().map(|card| card.id).collect::<Vec<_>>();
        assert_eq!(ids(&shown), ids(&whole));

        let id = |projection: &Projection, at: Location, controller, sequence| projection.card(controller, at, sequence).map(|card| card.id);
        let mut projection = started();
        projection.apply(&facedown(SEEN));
        let first = id(&projection, Location::Hand, 1, 0);
        assert!(first.is_some_and(|first| first > 0));
        assert_ne!(first, id(&projection, Location::Hand, 1, 1));
        projection.apply(&Message::Move { code: SEEN, from: hand(0), to: taken(2), reason: 0 });
        projection.apply(&Message::Move { code: SEEN, from: taken(2), to: card(0), reason: 0 });
        assert_eq!(id(&projection, Location::MonsterZone, 0, 0), first);
        let (previous, current) = (position::FACEUP_ATTACK as u8, position::FACEDOWN_DEFENSE as u8);
        projection.apply(&Message::PosChange { code: SEEN, controller: 0, location: location::MZONE, sequence: 0, previous, current });
        assert_eq!(id(&projection, Location::MonsterZone, 0, 0), first);
        projection.apply(&Message::Move { code: SEEN, from: card(0), to: deck, reason: 0 });
        projection.apply(&Message::Move { code: SEEN, from: deck, to: hand(1), reason: 0 });
        let returned = id(&projection, Location::Hand, 1, 1);
        assert!(returned.is_some() && returned != first);
        projection.apply(&Message::ShuffleHand { player: 1, codes: vec![0; 2] });
        assert!(!ids(&projection).contains(&returned.unwrap()));
        // A card the stream did not tell of, found by the field's refresh, is numbered there.
        projection.apply(&Message::UpdateData { player: 0, location: location::SZONE, cards: vec![Some(Query::default()), None] });
        assert!(id(&projection, Location::SpellTrapZone, 0, 0).is_some_and(|id| id > returned.unwrap()));
        assert_eq!(id(&projection, Location::SpellTrapZone, 0, 1), None);
    }

    /// An Xyz monster takes its materials while it is still in the Extra
    /// Deck and brings them to the field; and those of one that left are
    /// taken from no monster that stays.
    #[test]
    fn materials_lie_under_their_own_monster() {
        const XYZ: u32 = 84013237;
        let mut projection = Projection::new(Some(0));
        projection.apply(&Message::Start { seat: 0, observer: false, life_points: [8000; 2], deck: [40; 2], extra: [2, 0] });
        let zone = |sequence| Loc { controller: 0, location: location::MZONE, sequence, position: position::FACEUP_ATTACK };
        let deck = Loc { controller: 0, location: location::DECK, sequence: 0, position: position::FACEDOWN };
        let extra = |sequence| Loc { controller: 0, location: location::EXTRA, sequence, position: position::FACEDOWN };
        let under = |host: Loc, index| Loc { location: host.location | location::OVERLAY, position: index, ..host };
        let mut moved = |code, from, to| projection.apply(&Message::Move { code, from, to, reason: 0 });
        for (sequence, code) in [(0, SEEN), (1, OTHER), (2, SEEN), (3, OTHER)] {
            moved(code, deck, zone(sequence));
        }
        // The second of the Extra Deck takes two monsters, the first the others.
        moved(SEEN, zone(0), under(extra(1), 0));
        moved(OTHER, zone(1), under(extra(1), 1));
        moved(XYZ, extra(1), zone(0));
        moved(SEEN, zone(2), under(extra(0), 0));
        moved(OTHER, zone(3), under(extra(0), 1));
        moved(XYZ, extra(0), zone(1));
        let names = |projection: &Projection, sequence: usize| {
            projection.sides[0].monsters[sequence].as_ref().map(|card| card.materials.iter().filter_map(|card| card.code).collect::<Vec<_>>())
        };
        assert_eq!(names(&projection, 0), Some(vec![SEEN, OTHER]));
        assert_eq!(names(&projection, 1), Some(vec![SEEN, OTHER]));
        // Both players may look at them; an observation names none.
        let db = ygo_policies::cards::MemoryCards::default();
        let told: Vec<_> = projection.materials(&db).iter().map(|card| (card.at.controller, card.at.sequence, card.code)).collect();
        assert_eq!(told, [(0, 0, Some(SEEN)), (0, 0, Some(OTHER)), (0, 1, Some(SEEN)), (0, 1, Some(OTHER))]);
        assert!(projection.materials(&db).iter().all(|card| card.at.location == Location::Overlay && !card.can_attack));
        assert!(projection.observation_whole(0, &db).cards.iter().all(|card| card.at.location != Location::Overlay));
        let mut moved = |code, from, to| projection.apply(&Message::Move { code, from, to, reason: 0 });
        let grave = |sequence| Loc { controller: 0, location: location::GRAVE, sequence, position: position::FACEUP };
        // One is detached; then the monster leaves, and its other after it.
        moved(SEEN, under(zone(0), 0), grave(0));
        assert_eq!(names(&projection, 0), Some(vec![OTHER]));
        // Taken by the other player, a monster keeps what lies under it.
        let taken = Loc { controller: 1, ..zone(4) };
        projection.apply(&Message::Move { code: XYZ, from: zone(1), to: taken, reason: 0 });
        assert_eq!(names(&projection, 1), None);
        let numbers = |cards: &[Card]| cards.iter().map(|card| card.id).collect::<Vec<_>>();
        let held = projection.sides[1].monsters[4].as_ref().map(|card| numbers(&card.materials)).unwrap();
        assert_eq!(held.len(), 2);
        // It leaves, and they after it: the cards that lay under it.
        let mut moved = |code, from, to| projection.apply(&Message::Move { code, from, to, reason: 0 });
        moved(XYZ, taken, grave(1));
        moved(SEEN, under(grave(1), 0), grave(2));
        moved(OTHER, under(grave(1), 0), grave(3));
        let grave = &projection.sides[0].grave;
        assert_eq!(numbers(&grave[2..]), held);
        assert!(grave.iter().all(|card| card.materials.is_empty()));
        assert_eq!(projection.sides[0].grave.len(), 4);
    }

    const SEEN: u32 = 46986414;
    const SPELL: u32 = 83764718;
    const OTHER: u32 = 5318639;

    fn started() -> Projection {
        let mut projection = Projection::new(Some(0));
        projection.apply(&Message::Start { seat: 0, observer: false, life_points: [8000; 2], deck: [40; 2], extra: [0, 0] });
        projection
    }

    fn hand(sequence: u32) -> Loc {
        Loc { controller: 1, location: location::HAND, sequence, position: position::FACEDOWN }
    }

    /// The other player's codes at `location` in `observation`, in order of their codes.
    fn codes(observation: &Observation, location: Location) -> Vec<Option<u32>> {
        let mut codes: Vec<_> =
            observation.cards.iter().filter(|card| card.at.controller == 1 && card.at.location == location).map(|card| card.code).collect();
        codes.sort();
        codes
    }

    /// The other player's monster seen face-up and turned face-down is shown
    /// by the kept view alone, with its printed stats; so is a card of that
    /// player's hand the seat was shown, once the hand is shuffled, on one of
    /// its cards.  Told again where it lies, it is shown once; leaving shown,
    /// it is taken off, and another card leaving shown leaves it kept.
    #[test]
    fn the_kept_view_shows_what_the_seat_saw_and_can_tell_apart() {
        let printed = ygo_policies::cards::CardData { code: SEEN, attack: 1800, defense: 1000, level: 4, ..Default::default() };
        let db = ygo_policies::cards::MemoryCards([(SEEN, printed)].into_iter().collect());
        let mut projection = started();
        let deck = Loc { controller: 1, location: location::DECK, sequence: 0, position: position::FACEDOWN };
        let zone = Loc { controller: 1, location: location::MZONE, sequence: 0, position: position::FACEUP_ATTACK };
        projection.apply(&Message::Move { code: SEEN, from: deck, to: zone, reason: 0 });
        projection.apply(&Message::UpdateCard {
            player: 1,
            location: location::MZONE,
            sequence: 0,
            card: Some(Query { code: Some(SEEN), position: Some(position::FACEUP_ATTACK), attack: Some(2300), ..Query::default() }),
        });
        let down = position::FACEDOWN_DEFENSE as u8;
        projection.apply(&Message::PosChange { code: 0, controller: 1, location: location::MZONE, sequence: 0, previous: position::FACEUP_ATTACK as u8, current: down });
        assert_eq!(codes(&projection.observation(0, &db), Location::MonsterZone), [None]);
        assert_eq!(codes(&projection.observation_whole(0, &db), Location::MonsterZone), [Some(SEEN)]);
        let kept = projection.observation_kept(0, &db);
        assert_eq!(codes(&kept, Location::MonsterZone), [Some(SEEN)]);
        let monster = kept.cards.iter().find(|card| card.at.location == Location::MonsterZone).unwrap();
        assert_eq!((monster.attack, monster.defense, monster.level), (1800, 1000, 4));

        projection.apply(&Message::Draw { player: 1, cards: vec![(0, position::FACEDOWN); 3] });
        projection.apply(&Message::ConfirmCards { player: 1, cards: vec![(SPELL, hand(1))] });
        assert_eq!(codes(&projection.observation(0, &db), Location::Hand), [None, None, Some(SPELL)]);
        assert_eq!(codes(&projection.observation_kept(0, &db), Location::Hand), [None, None, Some(SPELL)]);
        projection.apply(&Message::ShuffleHand { player: 1, codes: vec![0; 3] });
        assert_eq!(codes(&projection.observation(0, &db), Location::Hand), [None, None, None]);
        assert_eq!(codes(&projection.observation_kept(0, &db), Location::Hand), [None, None, Some(SPELL)]);
        projection.apply(&Message::ConfirmCards { player: 1, cards: vec![(SPELL, hand(2))] });
        assert_eq!(codes(&projection.observation_kept(0, &db), Location::Hand), [None, None, Some(SPELL)]);
        projection.apply(&Message::ShuffleHand { player: 1, codes: vec![0; 3] });

        let grave = Loc { controller: 1, location: location::GRAVE, sequence: 0, position: position::FACEUP };
        projection.apply(&Message::Move { code: OTHER, from: hand(0), to: grave, reason: 0 });
        assert_eq!(codes(&projection.observation_kept(0, &db), Location::Hand), [None, Some(SPELL)]);
        projection.apply(&Message::Move { code: SPELL, from: hand(1), to: grave, reason: 0 });
        assert_eq!(codes(&projection.observation_kept(0, &db), Location::Hand), [None]);
        // The seat's own view is as it was all along.
        assert_eq!(projection.observation(0, &db).cards.len(), projection.observation_kept(0, &db).cards.len());
    }

    /// A card of the hand's that leaves it unseen, from a place the seat
    /// does not know, may be the one kept there: the kept cards are dropped.
    /// From a place it knows, its identity goes with it, face-down.
    #[test]
    fn a_card_leaving_the_hand_unseen_takes_what_is_kept_with_it() {
        let db = ygo_policies::cards::MemoryCards::default();
        let set = |sequence| Loc { controller: 1, location: location::SZONE, sequence, position: position::FACEDOWN };
        let mut projection = started();
        projection.apply(&Message::Draw { player: 1, cards: vec![(0, position::FACEDOWN); 3] });
        projection.apply(&Message::ConfirmCards { player: 1, cards: vec![(SPELL, hand(2)), (OTHER, hand(0))] });
        projection.apply(&Message::Move { code: 0, from: hand(2), to: set(0), reason: 0 });
        assert_eq!(codes(&projection.observation(0, &db), Location::SpellTrapZone), [None]);
        assert_eq!(codes(&projection.observation_kept(0, &db), Location::SpellTrapZone), [Some(SPELL)]);
        projection.apply(&Message::ShuffleHand { player: 1, codes: vec![0; 2] });
        assert_eq!(codes(&projection.observation_kept(0, &db), Location::Hand), [None, Some(OTHER)]);
        projection.apply(&Message::Move { code: 0, from: hand(1), to: set(1), reason: 0 });
        assert_eq!(codes(&projection.observation_kept(0, &db), Location::Hand), [None]);
        assert_eq!(codes(&projection.observation_kept(0, &db), Location::SpellTrapZone), [None, Some(SPELL)]);
    }

    /// Face-down cards shuffled among their zones are told only to have been
    /// shuffled: the kept view shows none of them until one is told again,
    /// and the whole view names them all.
    #[test]
    fn cards_shuffled_face_down_are_lost_to_the_kept_view() {
        let db = ygo_policies::cards::MemoryCards::default();
        let zone = |sequence, position| Loc { controller: 1, location: location::MZONE, sequence, position };
        let deck = Loc { controller: 1, location: location::DECK, sequence: 0, position: position::FACEDOWN };
        let mut projection = started();
        for (sequence, code) in [(0, SEEN), (1, OTHER)] {
            projection.apply(&Message::Move { code, from: deck, to: zone(sequence, position::FACEUP_ATTACK), reason: 0 });
            let (previous, current) = (position::FACEUP_ATTACK as u8, position::FACEDOWN_DEFENSE as u8);
            projection.apply(&Message::PosChange { code: 0, controller: 1, location: location::MZONE, sequence: sequence as u8, previous, current });
        }
        assert_eq!(codes(&projection.observation_kept(0, &db), Location::MonsterZone), [Some(OTHER), Some(SEEN)]);
        let down = position::FACEDOWN_DEFENSE;
        projection.apply(&Message::ShuffleSetCard {
            location: location::MZONE,
            from: vec![zone(0, down), zone(1, down)],
            to: vec![zone(1, down), zone(0, down)],
        });
        assert_eq!(codes(&projection.observation_kept(0, &db), Location::MonsterZone), [None, None]);
        assert_eq!(codes(&projection.observation_whole(0, &db), Location::MonsterZone), [Some(OTHER), Some(SEEN)]);
        let (previous, current) = (down as u8, position::FACEUP_ATTACK as u8);
        projection.apply(&Message::PosChange { code: SEEN, controller: 1, location: location::MZONE, sequence: 1, previous, current });
        projection.apply(&Message::PosChange { code: 0, controller: 1, location: location::MZONE, sequence: 1, previous: current, current: previous });
        assert_eq!(codes(&projection.observation_kept(0, &db), Location::MonsterZone), [None, Some(SEEN)]);
    }
}
