//! Rules on trial, each behind a name, so that one build measures several of
//! them apart: `YGO_PILOT_TRIAL=name,other` turns them on.  For measuring
//! only: a rule that is kept loses its name.

use std::sync::OnceLock;

/// Is the rule on in this run?
pub fn on(rule: &str) -> bool {
    static RULES: OnceLock<Vec<String>> = OnceLock::new();
    RULES
        .get_or_init(|| std::env::var("YGO_PILOT_TRIAL").unwrap_or_default().split(',').map(|name| name.trim().to_owned()).collect())
        .iter()
        .any(|name| name == rule)
}
