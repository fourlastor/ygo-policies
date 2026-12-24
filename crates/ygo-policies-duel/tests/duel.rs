//! Duels stepped through the public API, on the vendored engine, cards,
//! scripts and Decks, with two policies seated in process.
use std::{path::PathBuf, sync::Arc};

use ygo_policies::{cards::CardDatabase, registry};
use ygo_policies_duel::{Core, Deck, Duel, DuelOptions, Outcome, Recorded, Replayed, State};
use ygo_policies_ocgcore::{Message, Seat, SqliteCards};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn core() -> Core {
    let root = root();
    Core::open(None, &root.join("vendor/BabelCdb/cards.cdb"), &root.join("vendor/CardScripts")).unwrap()
}

fn decks() -> [Deck; 2] {
    let deck = |name: &str| Deck::load(&root().join("decks").join(name)).unwrap();
    [deck("Blackwing Assassin.ydk"), deck("Emperor, Arise!.ydk")]
}

/// Blackwing in seat 0 and Monarch in seat 1, each fed the start of `duel`.
fn seats(duel: &Duel, seed: u64) -> [Seat; 2] {
    let db: Arc<dyn CardDatabase> = Arc::new(SqliteCards::open(root().join("vendor/BabelCdb/cards.cdb")).unwrap());
    let mut seats = ["blackwing", "monarch"].map(|id| Seat::new(registry::create_seeded(id, db.clone(), seed).unwrap(), db.clone(), None));
    for (player, seat) in seats.iter_mut().enumerate() {
        seat.feed(&duel.start_message(player as u8)).unwrap();
    }
    seats
}

/// Step `duel` to its next selection, or its end: the answer and who gave it.
fn advance(duel: &mut Duel, seats: &mut [Seat; 2]) -> Result<(u8, Vec<u8>), Option<Outcome>> {
    loop {
        let step = duel.step().unwrap();
        let mut response = None;
        for sent in &step.messages {
            for (player, seat) in seats.iter_mut().enumerate() {
                if let Some(answer) = seat.feed(&sent.bytes).unwrap() {
                    response = Some((player as u8, answer));
                }
            }
        }
        match step.state {
            State::Over(outcome) => return Err(outcome),
            State::Awaiting => return Ok(response.expect("a seat answers every selection")),
            State::Running => {}
        }
    }
}

#[test]
fn a_stepped_duel_ends_and_its_record_plays_it_again() {
    let core = core();
    let decks = decks();
    let options = DuelOptions::seeded(7);
    let mut duel = core.deal(&options, &decks).unwrap();
    let mut seats = seats(&duel, 7);
    let mut record = Recorded::dealt(&options, &decks);
    let outcome = loop {
        match advance(&mut duel, &mut seats) {
            Ok((player, answer)) => {
                duel.respond(&answer);
                record.responses.push((player, answer));
                assert!(record.responses.len() < 4096, "the duel does not end");
            }
            Err(outcome) => break outcome.expect("the engine names a winner"),
        }
    };
    assert!(outcome.winner <= 2);
    assert!(!record.responses.is_empty());

    // The record, through its JSON form, plays the same duel again.
    let read = Recorded::from_json(&record.to_json()).unwrap();
    assert_eq!(read, record);
    let (mut won, mut answers) = (None, 0);
    let left = core
        .replay(&read, None, &mut |shown| match shown {
            Replayed::Message(Message::Win { player, .. }) => won = Some(*player),
            Replayed::Answer(..) => answers += 1,
            _ => {}
        })
        .unwrap();
    assert_eq!(left, 0);
    assert_eq!(answers, record.responses.len());
    assert_eq!(won, Some(outcome.winner));
}

/// A rule of seat 1: a Sheep Token in its Monster Zone at its first
/// Standby Phase, written as a game writes such a rule.
const SHEEP_RULE: &str = "local tp = ...
local e = Effect.GlobalEffect()
e:SetType(EFFECT_TYPE_FIELD + EFFECT_TYPE_CONTINUOUS)
e:SetCode(EVENT_PHASE + PHASE_STANDBY)
e:SetCountLimit(1)
e:SetCondition(function() return Duel.IsTurnPlayer(tp) end)
e:SetOperation(function(e)
	local token = Duel.CreateToken(tp, 73915052)
	Duel.SpecialSummon(token, 0, tp, tp, false, false, POS_FACEUP_DEFENSE)
	e:Reset()
end)
Duel.RegisterEffect(e, tp)";

#[test]
fn a_seats_rule_plays_in_its_duel_and_in_its_record_played_again() {
    const SHEEP_TOKEN: u32 = 73915052;
    let core = core();
    let decks = decks();
    let options = DuelOptions::seeded(7);
    let rules = [Vec::new(), vec![SHEEP_RULE.to_owned()]];
    let mut duel = core.deal_ruled(&options, &decks, &rules).unwrap();
    let mut seats = seats(&duel, 7);
    let mut record = Recorded { rules: rules.clone(), ..Recorded::dealt(&options, &decks) };
    let mut sheep = None;
    loop {
        match advance(&mut duel, &mut seats) {
            Ok((player, answer)) => {
                if sheep.is_none() && duel.monsters().iter().any(|m| m.code == SHEEP_TOKEN) {
                    sheep = Some(duel.monsters().into_iter().find(|m| m.code == SHEEP_TOKEN).unwrap());
                }
                duel.respond(&answer);
                record.responses.push((player, answer));
                assert!(record.responses.len() < 4096, "the duel does not end");
            }
            Err(outcome) => {
                assert!(outcome.is_some());
                break;
            }
        }
    }
    // Neither Deck has the token: the rule gave it, to seat 1.
    let sheep = sheep.expect("the rule summons its token");
    assert_eq!(sheep.controller, 1);

    // Its record, through its JSON form, plays the same duel again: the rule
    // runs again before the duel starts.
    let read = Recorded::from_json(&record.to_json()).unwrap();
    assert_eq!(read, record);
    assert_eq!(core.replay(&read, None, &mut |_| {}).unwrap(), 0);
    // A record of a duel with no rule has no `rules` to read.
    let plain = Recorded::dealt(&options, &decks);
    assert!(plain.to_json().get("rules").is_none());
    assert_eq!(Recorded::from_json(&plain.to_json()).unwrap(), plain);

    // A rule that fails deals no duel.
    let failing = [vec!["error('no such rule')".to_owned()], Vec::new()];
    let error = core.deal_ruled(&options, &decks, &failing).err().unwrap();
    assert!(error.contains("Seat 0's rule 0") && error.contains("no such rule"), "{error}");
}

#[test]
fn a_duel_made_without_an_arena_plays_as_one_made_with_and_takes_no_snapshot() {
    let (with, without) = (core(), core().without_arenas());
    assert!(with.has_snapshots() && !without.has_snapshots());
    let decks = decks();
    let options = DuelOptions::seeded(7);
    let mut duels = [with.deal(&options, &decks).unwrap(), without.deal(&options, &decks).unwrap()];
    assert!(duels[0].arena_used_bytes().unwrap() > 0);
    assert_eq!(duels[1].arena_used_bytes(), Some(0));
    assert!(duels[1].snapshot().is_err() && !duels[1].can_search());
    let mut seats = [seats(&duels[0], 7), seats(&duels[1], 7)];
    let mut answers = 0;
    loop {
        let steps = [advance(&mut duels[0], &mut seats[0]), advance(&mut duels[1], &mut seats[1])];
        assert_eq!(steps[0], steps[1]);
        match &steps[0] {
            Ok((_, answer)) => {
                duels[0].respond(answer);
                duels[1].respond(answer);
                answers += 1;
            }
            Err(outcome) => {
                assert!(outcome.is_some() && answers > 0);
                break;
            }
        }
    }
}

#[test]
fn a_snapshot_brings_the_duel_back_and_a_swap_changes_it() {
    let core = core();
    assert!(core.has_snapshots());
    let decks = decks();
    let mut duel = core.deal(&DuelOptions::seeded(11), &decks).unwrap();
    let mut seats = seats(&duel, 11);
    // A few decisions in, at a selection.
    let mut answer = Vec::new();
    for _ in 0..6 {
        if !answer.is_empty() {
            duel.respond(&answer);
        }
        answer = advance(&mut duel, &mut seats).expect("the duel is not over yet").1;
    }
    let snapshot = duel.snapshot().unwrap();
    let field = duel.field();
    duel.respond(&answer);
    let first = duel.step().unwrap();

    // Back at the selection: the same answer brings the same messages.
    duel.restore(&snapshot).unwrap();
    assert_eq!(duel.field(), field);
    duel.respond(&answer);
    let second = duel.step().unwrap();
    assert_eq!(first.messages, second.messages);
    assert_eq!(first.state, second.state);

    // Two cards of seat 1's Deck change places; the same slot twice is refused.
    duel.restore(&snapshot).unwrap();
    const DECK: u32 = 0x01;
    let size = duel.count(1, DECK).unwrap();
    assert!(size >= 2);
    let code = |duel: &Duel, sequence: u32| duel.card(0x1, 1, DECK, sequence).unwrap();
    let (top, below) = (code(&duel, size - 1), code(&duel, size - 2));
    assert!(!duel.swap(1, (DECK, size - 1), (DECK, size - 1)).unwrap());
    if top != below {
        assert!(duel.swap(1, (DECK, size - 1), (DECK, size - 2)).unwrap());
        assert_eq!(code(&duel, size - 1), below);
        assert_eq!(code(&duel, size - 2), top);
    }
    // And the snapshot still brings back the duel as it was.
    duel.restore(&snapshot).unwrap();
    assert_eq!(code(&duel, size - 1), top);
    assert_eq!(duel.field(), field);
}

#[test]
fn simulated_dice_are_reseeded_and_restoring_preserves_live_randomness() {
    use ygo_policies::model::ChoiceKind;
    use ygo_policies_duel::Placed;
    const DICE: u32 = 74137509;
    const MONSTER: u32 = 89631139;
    let core = core();
    assert!(core.has_reseed());
    let options = DuelOptions { hand: 0, per_turn: 0, ..DuelOptions::seeded(123) };
    let mut duel = core.duel(&options).unwrap();
    duel.add(Placed { controller: 0, code: MONSTER, location: 4, sequence: 0, position: 1 });
    duel.add(Placed { controller: 0, code: DICE, location: 2, sequence: 0, position: 8 });
    duel.start();
    let mut seats = seats(&duel, 123);
    let activation = loop {
        let (player, answer) = advance(&mut duel, &mut seats).unwrap();
        let last = seats[player as usize].last_answer().unwrap();
        if let Some(index) = last.decision.choices.iter().position(|choice| {
            choice.kind == ChoiceKind::Activate && choice.code() == Some(DICE)
        }) {
            break last.responses[index].clone();
        }
        duel.respond(&answer);
    };
    let snapshot = duel.snapshot().unwrap();
    let original_seats = [seats[0].fork().unwrap(), seats[1].fork().unwrap()];
    let sample = |duel: &mut Duel, seed: Option<u64>| {
        duel.restore(&snapshot).unwrap();
        if let Some(seed) = seed { duel.reseed(seed).unwrap(); }
        let mut players = [original_seats[0].fork().unwrap(), original_seats[1].fork().unwrap()];
        duel.respond(&activation);
        for _ in 0..32 {
            let step = duel.step().unwrap();
            let mut response = None;
            for sent in step.messages {
                if sent.bytes.first() == Some(&ygo_policies_ocgcore::wire::msg::TOSS_DICE) {
                    return sent.bytes;
                }
                for seat in &mut players {
                    if let Some(answer) = seat.feed(&sent.bytes).unwrap() { response = Some(answer); }
                }
            }
            if let Some(answer) = response { duel.respond(&answer); }
        }
        panic!("Graceful Dice never rolled");
    };
    let live = sample(&mut duel, None);
    let first = sample(&mut duel, Some(41));
    assert_eq!(first, sample(&mut duel, Some(41)));
    let outcomes: std::collections::BTreeSet<_> = (0..16).map(|seed| sample(&mut duel, Some(seed))).collect();
    assert!(outcomes.len() > 1, "simulation seed must affect the die");
    assert_eq!(live, sample(&mut duel, None), "search must leave live chance events untouched");
}

#[test]
fn exodia_stall_with_large_synchro_searches_finishes() {
    // Seed 1311823037 used to throw std::bad_alloc inside Tele-DAD's
    // Synchro-material checks when its duel arena reached 256 MiB. Keep
    // the exact dealt cards and responses so policy edits cannot hide it.
    let json = serde_json::from_str(include_str!("fixtures/exodia-tele-dad-arena.json")).unwrap();
    let record = Recorded::from_json(&json).unwrap();
    let mut won = None;
    let mut answers = 0;
    let left = core().replay(&record, None, &mut |shown| match shown {
        Replayed::Message(Message::Win { player, reason }) => won = Some((*player, *reason)),
        Replayed::Answer(..) => answers += 1,
        _ => {}
    }).unwrap();
    assert_eq!(left, 0);
    assert_eq!(answers, 932);
    assert_eq!(won, Some((0, 16)), "the duel ends with Exodia's victory");
}

#[test]
fn batteryman_fuel_cell_is_not_offered_where_its_cost_would_leave_it_no_target() {
    // Seed 47410671, a duel of a network against itself: with its 462nd
    // answer Batteryman Fuel Cell's effect is activated, Tributing Batteryman
    // Charger, which the opponent's Mark of the Rose is equipped to, and the
    // opponent has no card left for it to target. CardScripts' script failed
    // on that missing target as the chain resolved, after the 465th answer,
    // and the duel stopped there. As CardScripts mended it (`188c4b93`,
    // ProjectIgnis/CardScripts#1281) the effect is not offered where its
    // cost would leave it nothing to target, there and at the 456th and
    // 459th answers before it, and is offered where it would not, as it was.
    const FUEL_CELL: u32 = 74730899;
    let json = serde_json::from_str(include_str!("fixtures/batteryman-fuel-cell-without-a-target.json")).unwrap();
    let record = Recorded::from_json(&json).unwrap();
    let mut answers = 0;
    let (mut asked, mut offered) = (Vec::new(), Vec::new());
    // The record's answers play the same duel up to the 462nd, which does
    // not answer what is asked there any more.
    let _ = core().replay(&record, None, &mut |shown| match shown {
        Replayed::Answer(..) => answers += 1,
        Replayed::Message(Message::SelectIdle(idle)) if answers < 462 => {
            asked.push(answers + 1);
            if idle.activate.iter().any(|effect| effect.code == FUEL_CELL) {
                offered.push(answers + 1);
            }
        }
        _ => {}
    });
    assert!(asked.ends_with(&[456, 459, 462]), "the Main Phase asks before each of those answers");
    assert_eq!(offered, [286, 290, 327, 342, 414]);
}

#[test]
fn a_monster_that_destroys_itself_has_its_union_destroyed_instead_and_then_goes() {
    // Seed 104158858, random answers in both seats: Malefic Cyber End Dragon,
    // which destroys itself without a face-up Field Spell, with Machina
    // Gearframe equipped, which is destroyed in its place. The 564th answer
    // Sets Malefic World over the face-up Necrovalley, destroyed by rule.
    // The engine then destroyed Gearframe in the Dragon's place, and before
    // Gearframe was gone asked the Dragon to destroy itself again, Gearframe
    // to be destroyed instead again, and so on until the duel's arena was
    // full. Gearframe goes, then the Dragon.
    const GEARFRAME: u32 = 42940404;
    const DRAGON: u32 = 1710476;
    let json = serde_json::from_str(include_str!("fixtures/malefic-cyber-end-dragon-with-gearframe.json")).unwrap();
    let record = Recorded::from_json(&json).unwrap();
    let mut answers = 0;
    let mut gone = Vec::new();
    let played = core().replay(&record, None, &mut |shown| match shown {
        Replayed::Answer(..) => answers += 1,
        Replayed::Message(Message::Move { code, to, .. }) if answers == 564 && to.location == 0x10 => gone.push(*code),
        _ => {}
    });
    assert_eq!(answers, 564);
    assert_eq!(gone, [47355498, GEARFRAME, DRAGON], "Necrovalley, Gearframe in the Dragon's place, then the Dragon");
    assert_eq!(played, Err("The record ends before the duel does".to_owned()));
}
