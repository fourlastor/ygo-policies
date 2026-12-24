//! Rules on trial, each behind a name, so that one build measures several of
//! them apart: `YGO_PILOT_TRIAL=name,other` turns them on.  For measuring
//! only: a rule that is kept loses its name.

use std::sync::OnceLock;

/// Those that hold longer and cost nothing that can be told from chance, all
/// under one name: `YGO_PILOT_TRIAL=patient`.
pub const PATIENT: &[&str] = &[
    "one-answer", "comes-back", "fodder", "mirror-worth", "cheap-first", "hole-set", "reborn-worth", "call-worth",
    "holds-back", "samurai-wait", "roar-waits", "icarus-waits", "jin-held", "boss-waits", "valhalla-waits",
    "venus-balls", "balls-out", "venus-first", "balls-kept", "kristya-alone", "valhalla-tuner", "agent-cost",
    "attacks-along", "wall-first", "one-worth", "saber-patience", "slash-worth", "spell-room", "leaves-room",
    "thin-deck", "caius-target", "lady-waits", "heraklinos-worth",
];

/// Is the rule on in this run?
pub fn on(rule: &str) -> bool {
    static RULES: OnceLock<Vec<String>> = OnceLock::new();
    RULES
        .get_or_init(|| {
            let mut names: Vec<String> = std::env::var("YGO_PILOT_TRIAL").unwrap_or_default().split(',').map(|name| name.trim().to_owned()).collect();
            if names.iter().any(|name| name == "patient") {
                names.extend(PATIENT.iter().map(|name| name.to_string()));
            }
            names
        })
        .iter()
        .any(|name| name == rule)
}
