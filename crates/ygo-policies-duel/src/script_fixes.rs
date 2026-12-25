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
    // Gauntlet Warrior: at the end of the Damage Step it resets the DEF and ATK it gave,
    // the ATK's kept by the DEF's, and either can be gone by then (an ATK or DEF set
    // final takes with it what was added to it before: Shrink, Blackwing - Gale the
    // Whirlwind): one gone is passed by.
    ("c79337169.lua", include_str!("../scripts/c79337169.lua")),
    // Human-Wave Tactics: a player's count of its Normal monsters destroyed by battle
    // can be none yet when one is counted, and was added to as a number: none counts as 0.
    ("c30353551.lua", include_str!("../scripts/c30353551.lua")),
    // Star Blast pays its cost in multiples of 500 as it is activated, and the costs
    // of activating it can leave less than 500 to pay (two Chain Energies, each
    // checked alone when the activation is): it asked for one of no numbers. It then
    // pays nothing and resolves on nothing.
    ("c67196946.lua", include_str!("../scripts/c67196946.lua")),
    // Batteryman Fuel Cell, Exiled Force, Domino Effect, Second Booster and Shock
    // Troops of the Ice Barrier: the monster their cost takes can take with it the
    // only card they could target (Widespread Dud, held to both, is destroyed as one
    // leaves and destroys the other as it goes), and what they then resolve on is
    // none, read as a card.
    ("c74730899.lua", include_str!("../scripts/c74730899.lua")),
    ("c74131780.lua", include_str!("../scripts/c74131780.lua")),
    ("c32663969.lua", include_str!("../scripts/c32663969.lua")),
    ("c88032368.lua", include_str!("../scripts/c88032368.lua")),
    ("c38528901.lua", include_str!("../scripts/c38528901.lua")),
    // Serial Spell plays the operation of the Normal Spell it is chained to, and one
    // can have none (Nightmare's Steelcage): none is played as nothing.
    ("c49398568.lua", include_str!("../scripts/c49398568.lua")),
    // Level Up! sends an LV monster as it is activated, one whose next LV it can
    // Special Summon from the hand or Deck, and the costs of activating it can take
    // that away (Chain Energy's 500 Life Points leaving none, after which its cost of
    // a Special Summon from the hand cannot be paid): the monster picked was none,
    // read as a card. It then sends nothing and resolves on nothing.
    ("c25290459.lua", include_str!("../scripts/c25290459.lua")),
    // The Lady in Wight asks which card an effect it may be unaffected by comes
    // from, and an effect no card holds has no handler (Riryoku's halving, which the
    // engine does not register on a monster it makes unaffected, asked about after):
    // the card that made it is asked, as CardScripts' filters of the kind ask.
    ("c40991587.lua", include_str!("../scripts/c40991587.lua")),
    // Lightforce Sword: the effect by which Pyro Clock of Destiny moves its count on
    // keeps the count's effect, which the engine deletes when the count ends or its
    // card leaves, and Pyro Clock was then handed a deleted effect. One deleted is
    // passed by, as none was.
    ("c49587034.lua", include_str!("../scripts/c49587034.lua")),
    // Raging Cloudian reads the Cloudians it may Special Summon from its effect's
    // label object, and a card that copies it is checked with the copier's effect in
    // its place (Fake Feather, looking at the Normal Traps in its opponent's
    // Graveyard), which holds no such group: then it cannot be activated, as none of
    // its Cloudians are the copier's to Special Summon.
    ("c23639291.lua", include_str!("../scripts/c23639291.lua")),
    // Diamond-Dust Cyclone targets a monster with 4 or more Fog Counters, and those a
    // Cloudian places on itself go when its effects are negated. Double Tool C&D
    // negates the monster its holder attacks, which the engine takes up after the
    // Cyclone is offered on the Counters still there and before its target is
    // selected: what it resolves on is then none, read as a card.
    ("c19980975.lua", include_str!("../scripts/c19980975.lua")),
    // Gravi-Crush Dragon: the Continuous Spell its cost sends can take with it the only
    // monster it could target (Future Fusion destroys the monster it Special Summoned
    // as it leaves, held by the opponent through Snatch Steal), and what it resolves on
    // is then none, read as a card.
    ("c9391354.lua", include_str!("../scripts/c9391354.lua")),
    // Spell Gear keeps the effects that stop its player's Summons for two of their
    // turns, and resets them itself when its own count of those turns' ends reaches
    // two. The engine deletes them at the second turn's End Phase, before the turn
    // ends, so the count then reset deleted effects. One deleted is passed by.
    ("c313513.lua", include_str!("../scripts/c313513.lua")),
    // Evil HERO Infernal Gainer banishes itself as its cost, and Widespread Dud,
    // destroyed as one of its monsters leaves, destroyed the other as it went: the
    // only monster Infernal Gainer could target, so what it resolves on was none,
    // read as a card.
    ("c95943058.lua", include_str!("../scripts/c95943058.lua")),
    // Fog Control Tributes a Cloudian as its cost, and Widespread Dud took the only
    // monster it could target with it, as with Infernal Gainer: what it resolves on
    // was none, read as a card.
    ("c63741331.lua", include_str!("../scripts/c63741331.lua")),
    // The union procedure gives a monster equipped by its effect the equip limit
    // of its union limit, and a monster that only copied a Union monster's effects
    // (Majestic Star Dragon, Machina Peacekeeper's) loses them as it is equipped,
    // and has none: it is then given no union state, and is an equip with no
    // limit, as the engine takes one.
    ("proc_union.lua", include_str!("../scripts/proc_union.lua")),
    // Skill Successor: Junk Collector banishes itself as its cost to use a Normal Trap's effect,
    // and can be the only monster that effect could target: what it resolves on is then none,
    // read as a card.
    ("c73729209.lua", include_str!("../scripts/c73729209.lua")),
    // Arcane Archer of the Forest: the Plant its cost Tributes can take with it the only Spell
    // or Trap Card it could target (Super Solar Nutrient goes as its Cherry Inmato leaves), and
    // what it resolves on is then none, read as a card.
    ("c55001420.lua", include_str!("../scripts/c55001420.lua")),
    // Nordic Relic Gungnir returns the monster its cost banished at the second of its player's
    // End Phases, and a card that uses its effect without its cost has banished none (Fake
    // Feather): none is then returned.
    ("c15286412.lua", include_str!("../scripts/c15286412.lua")),
    // The Equip Cards' shared procedure: the card itself, once on the field, can leave no target to
    // be found (Falling Down takes a monster, and under Spatial Collapse, which allows a player five
    // cards, there is no room for one beside it), and what it resolves on is then none, read as a
    // card.
    ("proc_equip.lua", include_str!("../scripts/proc_equip.lua")),
    // Magna-Slash Dragon: the Continuous Spell its cost sends can take with it the only Spell or Trap
    // Card it could target (Five-Headed Dragon goes as the Future Fusion that brought it leaves, and the
    // other player's Equip Card with it), and what it resolves on is then none, read as a card.
    ("c72903645.lua", include_str!("../scripts/c72903645.lua")),
    // Blackwing - Bombardment: the monster its cost Tributes can take with it the only Synchro Monster
    // it could target (Widespread Dud destroys the one of its two monsters as the other leaves), and
    // what it resolves on is then none, read as a card.
    ("c25435080.lua", include_str!("../scripts/c25435080.lua")),
    // Safe Zone stays on the field when its monster becomes an Xyz Material, which has not left the
    // field, and holds none from then on: whose monster it holds is asked of a card that is not there.
    ("c38296564.lua", include_str!("../scripts/c38296564.lua")),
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
                    47,
                    &["\tlocal e1=e:GetLabelObject()", "\tlocal e2=e1:GetLabelObject()", "\te1:Reset()", "\te2:Reset()"],
                    &["\tlocal e1=e:GetLabelObject()", "\tif not e1:IsDeleted() then", "\t\tlocal e2=e1:GetLabelObject()", "\t\te1:Reset()", "\t\tif not e2:IsDeleted() then e2:Reset() end", "\tend"],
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
        (
            "c67196946.lua",
            &[
                (
                    45,
                    &["\tDuel.Hint(HINT_SELECTMSG,tp,aux.Stringid(id,0))"],
                    &["\tif #t==0 then return end", "\tDuel.Hint(HINT_SELECTMSG,tp,aux.Stringid(id,0))"],
                ),
                (
                    51,
                    &["\tlocal ct=Duel.GetChainInfo(0,CHAININFO_TARGET_PARAM)"],
                    &["\tlocal ct=Duel.GetChainInfo(0,CHAININFO_TARGET_PARAM)", "\tif ct==0 then return end"],
                ),
            ],
        ),
        (
            "c74730899.lua",
            &[
                (
                    53,
                    &["\tif tc:IsRelateToEffect(e) then"],
                    &["\tif tc and tc:IsRelateToEffect(e) then"],
                ),
            ],
        ),
        (
            "c74131780.lua",
            &[
                (
                    26,
                    &["\tif tc:IsRelateToEffect(e) then"],
                    &["\tif tc and tc:IsRelateToEffect(e) then"],
                ),
            ],
        ),
        (
            "c32663969.lua",
            &[
                (
                    46,
                    &["\tif tc:IsRelateToEffect(e) then"],
                    &["\tif tc and tc:IsRelateToEffect(e) then"],
                ),
            ],
        ),
        (
            "c88032368.lua",
            &[
                (
                    25,
                    &["\tif tc:IsRelateToEffect(e) and tc:IsPosition(POS_FACEUP_ATTACK) then"],
                    &["\tif tc and tc:IsRelateToEffect(e) and tc:IsPosition(POS_FACEUP_ATTACK) then"],
                ),
            ],
        ),
        (
            "c38528901.lua",
            &[
                (
                    32,
                    &["\tif not (tc:IsRelateToEffect(e) and tc:IsFaceup() and tc:IsAttribute(ATTRIBUTE_WATER) and Duel.Destroy(tc,REASON_EFFECT)>0) then return end"],
                    &["\tif not (tc and tc:IsRelateToEffect(e) and tc:IsFaceup() and tc:IsAttribute(ATTRIBUTE_WATER) and Duel.Destroy(tc,REASON_EFFECT)>0) then return end"],
                ),
            ],
        ),
        (
            "c49398568.lua",
            &[
                (
                    40,
                    &["\tfop(e,tp,eg,ep,ev,re,r,rp)"],
                    &["\tif fop then fop(e,tp,eg,ep,ev,re,r,rp) end"],
                ),
            ],
        ),
        (
            "c25290459.lua",
            &[
                (
                    35,
                    &["\tlocal g=Duel.SelectMatchingCard(tp,s.costfilter,tp,LOCATION_MZONE,0,1,1,nil,e,tp)"],
                    &["\tlocal g=Duel.SelectMatchingCard(tp,s.costfilter,tp,LOCATION_MZONE,0,1,1,nil,e,tp)", "\tif #g==0 then return end"],
                ),
            ],
        ),
        (
            "c40991587.lua",
            &[
                (
                    37,
                    &["\treturn te:IsSpellTrapEffect() and not te:GetHandler():IsCode(4064256)"],
                    &["\treturn te:IsSpellTrapEffect() and not te:GetOwner():IsCode(4064256)"],
                ),
            ],
        ),
        (
            "c49587034.lua",
            &[
                (
                    51,
                    &["\tif not e:GetLabelObject() then e:Reset() return end"],
                    &["\tif not e:GetLabelObject() or e:GetLabelObject():IsDeleted() then e:Reset() return end"],
                ),
            ],
        ),
        (
            "c23639291.lua",
            &[
                (
                    53,
                    &["\tlocal g=e:GetLabelObject():Filter(s.cfilter,nil,e,tp)"],
                    &["\tlocal lg=e:GetLabelObject()", "\tif type(lg)~=\"Group\" then return false end", "\tlocal g=lg:Filter(s.cfilter,nil,e,tp)"],
                ),
            ],
        ),
        (
            "c19980975.lua",
            &[
                (
                    29,
                    &["\tif tc:IsRelateToEffect(e) then"],
                    &["\tif tc and tc:IsRelateToEffect(e) then"],
                ),
            ],
        ),
        (
            "c9391354.lua",
            &[
                (
                    35,
                    &["\tif tc:IsRelateToEffect(e) then"],
                    &["\tif tc and tc:IsRelateToEffect(e) then"],
                ),
            ],
        ),
        (
            "c313513.lua",
            &[
                (
                    82,
                    &["\t\tif e1 then e1:Reset() end", "\t\tif e2 then e2:Reset() end"],
                    &["\t\tif e1 and not e1:IsDeleted() then e1:Reset() end", "\t\tif e2 and not e2:IsDeleted() then e2:Reset() end"],
                ),
            ],
        ),
        (
            "c95943058.lua",
            &[(33, &["\tif tc:IsRelateToEffect(e) then"], &["\tif tc and tc:IsRelateToEffect(e) then"])],
        ),
        (
            "c63741331.lua",
            &[(
                37,
                &["\tif tc:IsFaceup() and tc:IsRelateToEffect(e) then"],
                &["\tif tc and tc:IsFaceup() and tc:IsRelateToEffect(e) then"],
            )],
        ),
        (
            "proc_union.lua",
            &[(
                138,
                &["\tlocal eset={c:GetCardEffect(EFFECT_UNION_LIMIT)}"],
                &["\tlocal eset={c:GetCardEffect(EFFECT_UNION_LIMIT)}", "\tif #eset==0 then return end"],
            )],
        ),
        (
            "c73729209.lua",
            &[
                (
                    41,
                    &["\tif tc:IsRelateToEffect(e) and tc:IsFaceup() then"],
                    &["\tif tc and tc:IsRelateToEffect(e) and tc:IsFaceup() then"],
                ),
            ],
        ),
        (
            "c55001420.lua",
            &[
                (
                    50,
                    &["\tif tc:IsRelateToEffect(e) then"],
                    &["\tif tc and tc:IsRelateToEffect(e) then"],
                ),
            ],
        ),
        (
            "c15286412.lua",
            &[
                (
                    62,
                    &["\tif ct==0 then Duel.ReturnToField(e:GetLabelObject(),POS_FACEUP_ATTACK) end"],
                    &["\tlocal tc=e:GetLabelObject()", "\tif ct==0 and type(tc)==\"Card\" then Duel.ReturnToField(tc,POS_FACEUP_ATTACK) end"],
                ),
            ],
        ),
        (
            "proc_equip.lua",
            &[
                (
                    63,
                    &["\t\t\t\tif tc:IsRelateToEffect(e) and tc:IsFaceup() then"],
                    &["\t\t\t\tif tc and tc:IsRelateToEffect(e) and tc:IsFaceup() then"],
                ),
            ],
        ),
        (
            "c72903645.lua",
            &[
                (
                    38,
                    &["\tif tc:IsRelateToEffect(e) then"],
                    &["\tif tc and tc:IsRelateToEffect(e) then"],
                ),
            ],
        ),
        (
            "c25435080.lua",
            &[
                (
                    45,
                    &["\tif tc:IsFaceup() and tc:IsRelateToEffect(e) then"],
                    &["\tif tc and tc:IsFaceup() and tc:IsRelateToEffect(e) then"],
                ),
            ],
        ),
        (
            "c38296564.lua",
            &[
                (
                    61,
                    &["\treturn e:GetHandler():GetFlagEffect(id)>0 and e:GetHandler():GetFlagEffectLabel(id)==e:GetHandler():GetFirstCardTarget():GetControler()"],
                    &["\tlocal tc=e:GetHandler():GetFirstCardTarget()", "\treturn tc and e:GetHandler():GetFlagEffect(id)>0 and e:GetHandler():GetFlagEffectLabel(id)==tc:GetControler()"],
                ),
            ],
        ),
    ];

    #[test]
    fn a_fix_is_its_card_scripts_script_with_the_lines_it_mends() {
        // A card's script is in `official/`, a helper's at CardScripts' root.
        let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vendor/CardScripts");
        let official = scripts.join("official");
        assert_eq!(super::SCRIPT_FIXES.len(), MENDED.len(), "every fix says what it mends");
        for ((name, fixed), (mended_name, mended)) in super::SCRIPT_FIXES.iter().zip(MENDED) {
            assert_eq!(name, mended_name);
            let card = official.join(name);
            let upstream = std::fs::read_to_string(if card.exists() { card } else { scripts.join(name) }).unwrap();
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
