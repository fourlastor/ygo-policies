//! Every theme's list is a Deck that can be played.

use std::collections::HashSet;

use ygo_policies_themes::{Entry, THEMES};

/// The passcodes of one part of a list, one for each card.
fn part(entry: &Entry, name: &str) -> Vec<u32> {
    let lines = entry.list.lines().skip_while(|line| *line != name).skip(1).take_while(|line| !line.starts_with(['#', '!']));
    lines.map(|line| line.trim().parse().unwrap_or_else(|_| panic!("{}: no passcode in {line:?}", entry.id))).collect()
}

#[test]
fn every_deck_is_of_the_pool_and_of_a_legal_size() {
    let pool = include_str!("../../../data/wc2011.lflist.conf").lines();
    let pool: HashSet<u32> = pool.filter_map(|line| line.split_whitespace().next()?.parse().ok()).collect();
    for entry in THEMES.iter().copied().flatten() {
        let (main, extra) = (part(entry, "#main"), part(entry, "#extra"));
        assert!((40..=60).contains(&main.len()), "{}: {} cards in the Main Deck", entry.id, main.len());
        assert!(extra.len() <= 15, "{}: {} cards in the Extra Deck", entry.id, extra.len());
        let unknown = main.iter().chain(&extra).find(|code| !pool.contains(code));
        assert!(unknown.is_none(), "{}: {unknown:?} is not in the pool", entry.id);
    }
}
