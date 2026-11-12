//! Card scripts played in place of those of `vendor/CardScripts`: each one is
//! that repository's script with a fault mended, kept under `scripts/` beside
//! this crate's sources.  CardScripts is ProjectIgnis's own repository, which
//! this one does not change; [`Core::open`](crate::Core::open) reads these
//! before it.
//!
//! The test below holds each to the script it mends, line for line but for
//! the lines it mends: a change of that script upstream fails it, and the
//! mend wants a look.

/// A script's file name, and the script played under it.
pub(crate) const SCRIPT_FIXES: &[(&str, &str)] = &[
    // Planet Pollutant Virus keeps the effect that counts its three turns in
    // a list it reads at the end of every turn, and the engine deletes that
    // effect at the third of the opponent's End Phases, before the turn ends:
    // the list then hands over a deleted effect. One it has deleted is
    // passed by; its three effects are reset with it.
    ("c39163598.lua", include_str!("../scripts/c39163598.lua")),
];

#[cfg(test)]
mod tests {
    use std::path::Path;

    /// The lines each fix mends, a run of them at a time: the number of the
    /// run's first line, CardScripts' lines and the lines played in their
    /// place.
    const MENDED: &[(&str, &[(usize, &[&str], &[&str])])] = &[(
        "c39163598.lua",
        &[(
            19,
            &["\t\t\t\tif Duel.GetTurnPlayer()~=te:GetOwnerPlayer() then"],
            &["\t\t\t\tif not te:IsDeleted() and Duel.GetTurnPlayer()~=te:GetOwnerPlayer() then"],
        )],
    )];

    #[test]
    fn a_fix_is_its_card_scripts_script_with_the_lines_it_mends() {
        let official = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vendor/CardScripts/official");
        assert_eq!(super::SCRIPT_FIXES.len(), MENDED.len(), "every fix says what it mends");
        for ((name, fixed), (mended_name, mended)) in super::SCRIPT_FIXES.iter().zip(MENDED) {
            assert_eq!(name, mended_name);
            let upstream = std::fs::read_to_string(official.join(name)).unwrap();
            let upstream: Vec<&str> = upstream.lines().collect();
            // CardScripts' script, each run of lines it mends played instead.
            let mut played = Vec::new();
            let mut next = 0;
            for (first, before, after) in mended.iter() {
                let start = first - 1;
                assert!(start >= next, "{name}: the runs are in order");
                played.extend_from_slice(&upstream[next..start]);
                assert_eq!(upstream.get(start..start + before.len()), Some(*before), "{name}, line {first}");
                played.extend_from_slice(after);
                next = start + before.len();
            }
            played.extend_from_slice(&upstream[next..]);
            assert_eq!(fixed.lines().collect::<Vec<_>>(), played, "{name}");
        }
    }
}
