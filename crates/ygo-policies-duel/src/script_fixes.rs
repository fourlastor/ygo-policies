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
    // Beast Rising: what it is to resolve on may be none, and is read as a card (a target
    // the engine found none to give, a card gone before it resolves).
    ("c84962466.lua", include_str!("../scripts/c84962466.lua")),
    // Mind Control: what it is to resolve on may be none, and is read as a card (a target
    // the engine found none to give, a card gone before it resolves).
    ("c37520316.lua", include_str!("../scripts/c37520316.lua")),
    // Neo Flamvell Shaman: what it is to resolve on may be none, and is read as a card (a target
    // the engine found none to give, a card gone before it resolves).
    ("c39761138.lua", include_str!("../scripts/c39761138.lua")),
    // Pyro Clock of Destiny: what it is to resolve on may be none, and is read as a card (a target
    // the engine found none to give, a card gone before it resolves).
    ("c1082946.lua", include_str!("../scripts/c1082946.lua")),
    // Dark Diviner: what it is to resolve on may be none, and is read as a card (a target
    // the engine found none to give, a card gone before it resolves).
    ("c31919988.lua", include_str!("../scripts/c31919988.lua")),
    // Orbital Bombardment: what it is to resolve on may be none, and is read as a card (a target
    // the engine found none to give, a card gone before it resolves).
    ("c96875080.lua", include_str!("../scripts/c96875080.lua")),
    // Lord British Space Fighter: what it is to resolve on may be none, and is read as a card (a target
    // the engine found none to give, a card gone before it resolves).
    ("c35514096.lua", include_str!("../scripts/c35514096.lua")),
    // Infestation Wave: what it is to resolve on may be none, and is read as a card (a target
    // the engine found none to give, a card gone before it resolves).
    ("c18816758.lua", include_str!("../scripts/c18816758.lua")),
    // Mei-Kou, Master of Barriers: what it is to resolve on may be none, and is read as a card (a target
    // the engine found none to give, a card gone before it resolves).
    ("c47731128.lua", include_str!("../scripts/c47731128.lua")),
    // Ally of Justice Unlimiter: what it is to resolve on may be none, and is read as a card (a target
    // the engine found none to give, a card gone before it resolves).
    ("c82377606.lua", include_str!("../scripts/c82377606.lua")),
    // Gift of the Martyr: what it is to resolve on may be none, and is read as a card (a target
    // the engine found none to give, a card gone before it resolves).
    ("c98792570.lua", include_str!("../scripts/c98792570.lua")),
    // Enemy Controller: what it is to resolve on may be none, and is read as a card (a target
    // the engine found none to give, a card gone before it resolves).
    ("c98045062.lua", include_str!("../scripts/c98045062.lua")),
    // Ultimate Obedient Fiend: what it is to resolve on may be none, and is read as a card (a target
    // the engine found none to give, a card gone before it resolves).
    ("c32240937.lua", include_str!("../scripts/c32240937.lua")),
    // Fake Feather keeps the Normal Trap's effect it copies as its own effect's
    // label object, then plays that Trap's target on its own effect, and a Trap
    // that keeps something there in turn leaves it no effect to resolve; it
    // reads the first card of a selection that may hold none; and it checks a
    // new target with `true` in the card's place. The copied effect is kept by
    // its chain link, as Junk Collector keeps it; a selection of none copies
    // nothing; a target is checked with the card.
    ("c22628574.lua", include_str!("../scripts/c22628574.lua")),
    // Gauntlet Warrior: at the end of the Damage Step it resets the ATK and DEF it gave,
    // and the ATK's can be gone before: one gone is passed by.
    ("c79337169.lua", include_str!("../scripts/c79337169.lua")),
    // Human-Wave Tactics: a player's count of its Normal monsters destroyed by battle
    // can be none yet when one is counted, and was added to as a number: none counts as 0.
    ("c30353551.lua", include_str!("../scripts/c30353551.lua")),
];

#[cfg(test)]
mod tests {
    use std::path::Path;

    /// The lines each fix mends, a run of them at a time: the number of the
    /// run's first line, CardScripts' lines and the lines played in their
    /// place.
    const MENDED: &[(&str, &[(usize, &[&str], &[&str])])] = &[
    (
        "c39163598.lua",
        &[(
            19,
            &["\t\t\t\tif Duel.GetTurnPlayer()~=te:GetOwnerPlayer() then"],
            &["\t\t\t\tif not te:IsDeleted() and Duel.GetTurnPlayer()~=te:GetOwnerPlayer() then"],
        )],
    ),
        (
            "c84962466.lua",
            &[(
                45,
                &["\tif tc:IsRelateToEffect(e) and tc:IsFaceup() and tc:IsControler(tp)"],
                &["\tif tc and tc:IsRelateToEffect(e) and tc:IsFaceup() and tc:IsControler(tp)"],
            )],
        ),
        (
            "c37520316.lua",
            &[(
                25,
                &["\tif tc:IsRelateToEffect(e) and Duel.GetControl(tc,tp,PHASE_END,1)~=0 then"],
                &["\tif tc and tc:IsRelateToEffect(e) and Duel.GetControl(tc,tp,PHASE_END,1)~=0 then"],
            )],
        ),
        (
            "c39761138.lua",
            &[(
                41,
                &["\tif tc:IsRelateToEffect(e) then"],
                &["\tif tc and tc:IsRelateToEffect(e) then"],
            )],
        ),
        (
            "c1082946.lua",
            &[(
                20,
                &["\tlocal eff={tc:GetCardEffect(id)}"],
                &["\tif not tc then return end", "\tlocal eff={tc:GetCardEffect(id)}"],
            )],
        ),
        (
            "c31919988.lua",
            &[(
                46,
                &["\tif not c:IsRelateToEffect(e) or c:IsFacedown() or tc:IsFacedown() or not tc:IsRelateToEffect(e)"],
                &["\tif not c:IsRelateToEffect(e) or c:IsFacedown() or not tc or tc:IsFacedown() or not tc:IsRelateToEffect(e)"],
            )],
        ),
        (
            "c96875080.lua",
            &[(
                39,
                &["\tif tc:IsRelateToEffect(e) then"],
                &["\tif tc and tc:IsRelateToEffect(e) then"],
            )],
        ),
        (
            "c35514096.lua",
            &[(
                61,
                &["\t\tif tc:IsRelateToEffect(e) and tc:IsFacedown() then"],
                &["\t\tif tc and tc:IsRelateToEffect(e) and tc:IsFacedown() then"],
            )],
        ),
        (
            "c18816758.lua",
            &[(
                36,
                &["\tif tc:IsRelateToEffect(e) then"],
                &["\tif tc and tc:IsRelateToEffect(e) then"],
            )],
        ),
        (
            "c47731128.lua",
            &[(
                29,
                &["\tif tc:IsRelateToEffect(e) then"],
                &["\tif tc and tc:IsRelateToEffect(e) then"],
            )],
        ),
        (
            "c82377606.lua",
            &[(
                26,
                &["\tif tc:IsRelateToEffect(e) and tc:IsFaceup() then"],
                &["\tif tc and tc:IsRelateToEffect(e) and tc:IsFaceup() then"],
            )],
        ),
        (
            "c98792570.lua",
            &[(
                40,
                &["\tif tc:IsFaceup() and tc:IsRelateToEffect(e) then"],
                &["\tif tc and tc:IsFaceup() and tc:IsRelateToEffect(e) then"],
            )],
        ),
        (
            "c98045062.lua",
            &[(
                67,
                &["\tif not (tc:IsRelateToEffect(e) and tc:IsFaceup() and tc:IsControler(1-tp)) then return end"],
                &["\tif not (tc and tc:IsRelateToEffect(e) and tc:IsFaceup() and tc:IsControler(1-tp)) then return end"],
            )],
        ),
        (
            "c32240937.lua",
            &[(
                25,
                &["\tif bc:IsType(TYPE_EFFECT) and bc:IsStatus(STATUS_BATTLE_DESTROYED) then"],
                &["\tif bc and bc:IsType(TYPE_EFFECT) and bc:IsStatus(STATUS_BATTLE_DESTROYED) then"],
            )],
        ),
        (
            "c22628574.lua",
            &[
                (
                    31,
                    &["\t\tlocal te=e:GetLabelObject()", "\t\tlocal tg=te:GetTarget()", "\t\treturn tg and tg(e,tp,eg,ep,ev,re,r,rp,1,true)"],
                    &["\t\tlocal te=s[Duel.GetCurrentChain()]", "\t\tlocal tg=te and te:GetTarget()", "\t\treturn tg and tg(e,tp,eg,ep,ev,re,r,rp,1,chkc)"],
                ),
                (
                    39,
                    &["\tif not g then return false end", "\tlocal te,eg,ep,ev,re,r,rp=g:GetFirst():CheckActivateEffect(false,true,true)", "\te:SetLabelObject(te)"],
                    &["\ts[Duel.GetCurrentChain()]=nil", "\tlocal tc=g and g:GetFirst()", "\tif not tc then return end", "\tlocal te,eg,ep,ev,re,r,rp=tc:CheckActivateEffect(false,true,true)", "\ts[Duel.GetCurrentChain()]=te"],
                ),
                (
                    49,
                    &["\tlocal te=e:GetLabelObject()"],
                    &["\tlocal te=s[Duel.GetCurrentChain()]"],
                ),
            ],
        ),
        (
            "c79337169.lua",
            &[
                (
                    50,
                    &["\te2:Reset()"],
                    &["\tif not e2:IsDeleted() then e2:Reset() end"],
                ),
            ],
        ),
        (
            "c30353551.lua",
            &[
                (
                    40,
                    &["\t\ts[a:GetControler()]=s[a:GetControler()]+1"],
                    &["\t\ts[a:GetControler()]=(s[a:GetControler()] or 0)+1"],
                ),
                (
                    43,
                    &["\t\ts[d:GetControler()]=s[d:GetControler()]+1"],
                    &["\t\ts[d:GetControler()]=(s[d:GetControler()] or 0)+1"],
                ),
            ],
        ),
    ];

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
