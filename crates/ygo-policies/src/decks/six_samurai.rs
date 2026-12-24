//! "Legendary Six Samurai": the 2011 swarm deck.
//!
//! The Samurai Special Summon each other for free: Kageki's Normal Summon
//! brings a Level 4 or lower one from the hand, Kizan and Grandmaster come
//! out beside any other Samurai, Shinai and Mizuho beside each other, Great
//! Shogun Shien beside two.  Gateway of the Six gets 2 Bushido Counters per
//! summon and spends 4 to search a Samurai, Six Samurai United draws.  The
//! board then turns into removal: Mizuho and Hand of the Six Samurai Tribute
//! a spare Samurai to destroy a card (Shinai returns one when Tributed),
//! Enishi, Shien's Chancellor destroys a face-up monster, Legendary Enishi
//! bounces one.  Kagemusha or Shien's Squire (Tuners) with a Level 3 make
//! Legendary Six Samurai - Shi En, which negates a Spell/Trap each turn;
//! Great Shogun Shien limits the opponent to one Spell/Trap per turn and
//! Musakani Magatama counters their destruction.

use crate::agent::{value, Response, Strategy, Turn};
use crate::ctx::Ctx;
use crate::model::{CardView, Choice, ChoiceKind, Hint, Location, Member};

pub const DECK: &str = "Legendary Six Samurai";

const KAGEKI: u32 = 2511717;
const KAGEMUSHA: u32 = 1498130;
const KIZAN: u32 = 49721904;
const ENISHI: u32 = 75116619;
const SHINAI: u32 = 48505422;
const MIZUHO: u32 = 74094021;
const GRANDMASTER: u32 = 83039729;
const GREAT_SHOGUN_SHIEN: u32 = 63176202;
const SHIENS_SQUIRE: u32 = 33883834;
const HAND_OF_THE_SIX: u32 = 78792195;
const ENISHI_CHANCELLOR: u32 = 38280762;
const SPIRIT_OF_THE_SIX: u32 = 65685470;
const SMOKE_SIGNAL: u32 = 54031490;
const UNITED: u32 = 72345736;
const GATEWAY: u32 = 27970830;
const ASCETICISM: u32 = 27821104;
const CUNNING: u32 = 27178262;
const DOUBLE_EDGED_SWORD: u32 = 21007444;
const MUSAKANI_MAGATAMA: u32 = 41458579;
const RETURN_OF_THE_SIX: u32 = 46874015;
const SHI_EN: u32 = 29981921;
const BLACK_ROSE_DRAGON: u32 = 73580471;
const RED_DRAGON_ARCHFIEND: u32 = 70902743;
const GAIA_KNIGHT: u32 = 97204936;
const TRISHULA: u32 = 52687916;
const SET_SIX_SAMURAI: u16 = 0x3d;
/// Union: "equip this card" (the other option Special Summons it back).
const UNION_EQUIP: u64 = 1068;

#[derive(Clone, Default)]
pub struct SixSamurai;

impl SixSamurai {
    fn is_samurai(ctx: &Ctx, card: &CardView) -> bool {
        let d = ctx.view_data(card);
        d.is_monster() && d.in_set(SET_SIX_SAMURAI)
    }

    fn samurai_up(ctx: &Ctx) -> usize {
        ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && Self::is_samurai(ctx, c)).count()
    }

    fn gateway_counters(ctx: &Ctx) -> u32 {
        ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, GATEWAY)).map(|c| c.counters).sum()
    }

    /// Their card most worth a spare Samurai.
    fn removal_target<'a>(ctx: &Ctx<'a>, monsters_only: bool) -> Option<&'a CardView> {
        let backrow = if monsters_only { Vec::new() } else { ctx.spell_traps(ctx.opp) };
        ctx.monsters(ctx.opp)
            .into_iter()
            .chain(backrow)
            .max_by_key(|c| ctx.threat(c))
            .filter(|c| ctx.threat(c) >= 1500)
    }

    /// A spare Samurai to Tribute: Shinai (it returns another), else the cheapest.
    fn spare(&self, ctx: &Ctx, except: u32) -> Option<i32> {
        ctx.monsters(ctx.me)
            .into_iter()
            .filter(|c| c.position.face_up && Self::is_samurai(ctx, c) && !ctx.is(c, except))
            .map(|c| if ctx.is(c, SHINAI) { 0 } else { value(self, ctx, None, Some(c)) })
            .min()
    }

    /// Does a Samurai Summoned now put a counter that is worth something?
    fn gains(ctx: &Ctx) -> bool {
        ctx.face_up_on_field(ctx.me, GATEWAY)
            || ctx.spell_traps(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, UNITED) && c.counters < 2)
    }

    /// Gateway or United stands: every Samurai that comes is a counter.
    fn counting(ctx: &Ctx) -> bool {
        ctx.face_up_on_field(ctx.me, GATEWAY) || ctx.face_up_on_field(ctx.me, UNITED)
    }

    /// Two of ours attack an open field with Set cards behind it: one more is
    /// one more for Torrential Tribute or Mirror Force.
    fn crowd(ctx: &Ctx, attack: i32) -> bool {
        let ours: Vec<i32> = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && c.position.attack).map(|c| c.attack.max(0)).collect();
        let now: i32 = ours.iter().sum();
        ctx.monsters(ctx.opp).is_empty() && !ctx.set_backrow(ctx.opp).is_empty() && ours.len() >= 2 && now >= 3000 && now + attack < ctx.opp_lp()
    }

    fn small_samurai_in_hand(ctx: &Ctx) -> bool {
        ctx.hand().iter().any(|c| Self::is_samurai(ctx, c) && ctx.view_data(c).level <= 4 && !ctx.is(c, KAGEKI))
    }
}

impl Strategy for SixSamurai {
    fn value(&self, _ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            SHI_EN => 3000,
            GREAT_SHOGUN_SHIEN | GATEWAY => 2500,
            ENISHI_CHANCELLOR => 2200,
            GRANDMASTER => 2100,
            KAGEKI | ENISHI | MUSAKANI_MAGATAMA => 1900,
            KIZAN | UNITED => 1800,
            MIZUHO | HAND_OF_THE_SIX | SMOKE_SIGNAL => 1700,
            KAGEMUSHA => 1600,
            SHINAI | CUNNING => 1500,
            SHIENS_SQUIRE | RETURN_OF_THE_SIX => 1300,
            SPIRIT_OF_THE_SIX | ASCETICISM => 1200,
            DOUBLE_EDGED_SWORD => 1100,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Counter collectors before the first summon, and in the turn of one:
        // until then they are safe in the hand, and on the field a target.
        let ready = !ctx.obs.summon_used;
        let coming = ctx.hand().iter().any(|c| {
            Self::is_samurai(&ctx, c) && (ready && ctx.view_data(c).tributes() == 0 || Self::samurai_up(&ctx) > 0 && (ctx.is(c, KIZAN) || ctx.is(c, GRANDMASTER)))
        }) || ready && ctx.in_hand(SMOKE_SIGNAL);
        for code in [GATEWAY, UNITED] {
            if crate::trial::on("united-waits") && !coming {
                continue;
            }
            if code == UNITED || !ctx.face_up_on_field(ctx.me, code) {
                if let Some(i) = t.activate_from(code, Location::Hand) {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = t.activate(SMOKE_SIGNAL) {
            return t.pick(i);
        }
        // Gateway: 6 counters revive a Shien, 4 search a Samurai.
        let counters = Self::gateway_counters(&ctx);
        let gateway = |t: &Turn, index: u64| {
            t.find_where(|c| c.kind == ChoiceKind::Activate && c.code().map(|k| ctx.canonical(k)) == Some(GATEWAY) && c.description & 0xf == index)
        };
        if counters >= 6 && ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, GREAT_SHOGUN_SHIEN)) {
            if let Some(i) = gateway(t, 2) {
                return t.pick(i);
            }
        }
        if counters >= 4 {
            if let Some(i) = gateway(t, 1) {
                return t.pick(i);
            }
        }
        let united = ctx.spell_traps(ctx.me).iter().find(|c| ctx.is(c, UNITED)).map_or(0, |c| c.counters);
        if united >= 2 {
            if let Some(i) = t.activate_from(UNITED, Location::SpellTrapZone) {
                return t.pick(i);
            }
        }
        // Shi En before anything else that Summons or spends: from then on he
        // negates what they answer with, and Spirit rides him.
        let shi_en_up = ctx.face_up_on_field(ctx.me, SHI_EN);
        if !shi_en_up {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(SHI_EN), Some(Location::Extra)) {
                return t.pick(i);
            }
        }
        // Three Samurai are Trishula: a card of the hand, of the field and of
        // the Graveyard.
        if crate::trial::on("samurai-nine") && ctx.hand_size(ctx.opp) > 0
            && (!ctx.monsters(ctx.opp).is_empty() || !ctx.spell_traps(ctx.opp).is_empty()) {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(TRISHULA), Some(Location::Extra)) {
                return t.pick(i);
            }
        }
        // Call of the Haunted or Monster Reborn for the half of Shi En that
        // is missing.
        if crate::trial::on("haunted-half") && ctx.main1() && !shi_en_up && !ctx.valley() && ctx.free_monster_zones(ctx.me) > 0
            && ctx.obs.pile(ctx.me, Location::Extra).any(|c| ctx.is(c, SHI_EN)) {
            let up = |tuner: bool| {
                ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && Self::is_samurai(&ctx, c) && if tuner { ctx.is(c, KAGEMUSHA) } else { c.level == 3 && !ctx.is(c, KAGEMUSHA) })
            };
            // The Normal Summon may bring it without them.
            let summon = t.has(ChoiceKind::NormalSummon);
            let in_hand = |tuner: bool| {
                summon && ctx.hand().into_iter().any(|c| Self::is_samurai(&ctx, c) && if tuner { ctx.is(c, KAGEMUSHA) } else { ctx.view_data(c).level == 3 && !ctx.is(c, KAGEMUSHA) })
            };
            let missing = match (up(true), up(false)) {
                (true, false) if !in_hand(false) => Some(false),
                (false, true) if !in_hand(true) => Some(true),
                _ => None,
            };
            if let Some(tuner) = missing {
                let half = ctx
                    .graveyard(ctx.me)
                    .into_iter()
                    .filter(|c| Self::is_samurai(&ctx, c) && if tuner { ctx.is(c, KAGEMUSHA) } else { ctx.view_data(c).level == 3 && !ctx.is(c, KAGEMUSHA) })
                    .max_by_key(|c| value(self, &ctx, None, Some(c)));
                if let Some(half) = half {
                    for code in [crate::staples::CALL_OF_THE_HAUNTED, crate::staples::MONSTER_REBORN] {
                        if let Some(i) = t.activate(code) {
                            return t.pick_targeting(i, vec![half.at]);
                        }
                    }
                }
            }
        }
        // The engine offers Asceticism only with a matching Samurai in
        // the Deck; use it to extend the board before spending removal.
        if ctx.main1() {
            if let Some(i) = t.activate(ASCETICISM) { return t.pick(i); }
        }
        // Bring back the missing Tuner, or a complete Shi En pair. These
        // bodies are temporary, so require a visible Synchro route.
        if ctx.main1() && !ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner()) {
            let tuner = ctx.graveyard(ctx.me).into_iter().find(|c| ctx.is(c, KAGEMUSHA));
            if let Some(tuner) = tuner {
                if crate::tactics::synchro_with_tuner(self, &ctx, 2).is_some() {
                    if let Some(i) = t.activate(RETURN_OF_THE_SIX) { return t.pick_targeting(i, vec![tuner.at]); }
                }
                let partner = ctx.graveyard(ctx.me).into_iter().filter(|c| Self::is_samurai(&ctx, c) && ctx.view_data(c).level == 3)
                    .max_by_key(|c| value(self, &ctx, None, Some(c)));
                if ctx.my_lp() > 4000 && ctx.free_monster_zones(ctx.me) >= 2
                    && ctx.obs.pile(ctx.me, Location::Extra).any(|c| ctx.is(c, SHI_EN)) {
                    if let Some(partner) = partner {
                        if let Some(i) = t.activate(DOUBLE_EDGED_SWORD) { return t.pick_targeting(i, vec![tuner.at, partner.at]); }
                    }
                }
            }
        }
        // Before the battle a Samurai's effect is for the monster none of ours
        // beats: he would give up an attack, or a comrade, for what falls to
        // an attack as well.
        let ahead = ctx.main1() && t.has(ChoiceKind::EnterBattle);
        let stands = |target: &&CardView| !ahead || target.at.location == Location::MonsterZone && !crate::staples::battle_takes(t, target);
        // After it one who has fought pays, beside two others or for Shinai's
        // sake, who brings another back.
        let few = !ahead && Self::samurai_up(&ctx) < 3 && !ctx.face_up_on_field(ctx.me, SHINAI);
        // Removal paid with a spare Samurai.
        if let Some(target) = Self::removal_target(&ctx, false).filter(stands).filter(|c| !few || c.attack > ctx.my_best_attack()) {
            if self.spare(&ctx, MIZUHO).map_or(false, |v| v < ctx.threat(target) + 300) {
                if let Some(i) = t.activate_from(MIZUHO, Location::MonsterZone) {
                    return t.pick_targeting(i, vec![target.at]);
                }
            }
        }
        if let Some(target) = Self::removal_target(&ctx, true).filter(stands) {
            if !(few && target.attack <= ctx.my_best_attack()) && self.spare(&ctx, HAND_OF_THE_SIX).map_or(false, |v| v < ctx.threat(target) + 300) {
                if let Some(i) = t.activate_from(HAND_OF_THE_SIX, Location::MonsterZone) {
                    return t.pick_targeting(i, vec![target.at]);
                }
            }
            // The Chancellor's destruction costs it this turn's attack.
            if target.position.face_up {
                if let Some(i) = t.activate_from(ENISHI_CHANCELLOR, Location::MonsterZone) {
                    return t.pick_targeting(i, vec![target.at]);
                }
            }
            if target.position.face_up && ctx.main1() {
                if let Some(i) = t.activate_from(ENISHI, Location::MonsterZone) {
                    return t.pick_targeting(i, vec![target.at]);
                }
            }
        }
        // Return of the Six Samurai is an attack more, when it meets an open
        // field or a monster it beats: he is gone in the End Phase, but so is
        // what he took, and as a wall he would stand one turn as well.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) && !ctx.valley()
            && ctx.attack_locks().is_empty() && ctx.free_monster_zones(ctx.me) > 0 {
            let fighter = ctx.graveyard(ctx.me).into_iter().filter(|c| Self::is_samurai(&ctx, c)).max_by_key(|c| ctx.view_data(c).attack);
            let theirs = ctx.monsters(ctx.opp);
            let prey = |attack: i32| theirs.is_empty() || theirs.iter().any(|c| c.known() && ctx.battle_stat(c) < attack && !crate::staples::battle_takes(t, c));
            if let Some(fighter) = fighter.filter(|c| ctx.view_data(c).attack >= 1500 && prey(ctx.view_data(c).attack)) {
                if let Some(i) = t.activate(RETURN_OF_THE_SIX) { return t.pick_targeting(i, vec![fighter.at]); }
            }
        }
        // Cunning: a spent Samurai for a better one in either Graveyard.
        let prize = ctx
            .graveyard(ctx.me)
            .into_iter()
            .chain(ctx.graveyard(ctx.opp))
            .filter(|c| Self::is_samurai(&ctx, c))
            .max_by_key(|c| value(self, &ctx, None, Some(c)));
        if let (Some(prize), Some(spare)) = (prize, self.spare(&ctx, 0)) {
            if value(self, &ctx, None, Some(prize)) >= spare + 800 {
                if let Some(i) = t.activate(CUNNING) {
                    return t.pick_targeting(i, vec![prize.at]);
                }
            }
        }
        // Spirit of the Six Samurai rides the strongest attacker.
        if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::Activate && c.code().map(|k| ctx.canonical(k)) == Some(SPIRIT_OF_THE_SIX) && c.description == UNION_EQUIP) {
            let holder = ctx
                .monsters(ctx.me)
                .into_iter()
                .filter(|c| c.position.face_up && Self::is_samurai(&ctx, c) && !ctx.is(c, SPIRIT_OF_THE_SIX))
                .max_by_key(|c| c.attack);
            if let Some(holder) = holder {
                return t.pick_targeting(i, vec![holder.at]);
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        // United with its one counter and no Samurai to give it another: a
        // card now, before their removal takes it.
        let ctx = t.ctx;
        if crate::trial::on("united-one") && !(ctx.main1() && t.has(ChoiceKind::EnterBattle)) {
            let counters = ctx.spell_traps(ctx.me).iter().find(|c| ctx.is(c, UNITED)).map_or(0, |c| c.counters);
            let more = ctx.hand().into_iter().any(|c| Self::is_samurai(&ctx, c) || ctx.is(c, SMOKE_SIGNAL));
            if counters == 1 && !more {
                if let Some(i) = t.activate_from(UNITED, Location::SpellTrapZone) {
                    return t.pick(i);
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let samurai_up = Self::samurai_up(&ctx);
        // Spirit of the Six Samurai is 500 ATK for another to carry, and a card
        // for each monster it destroys: never a body of its own.
        if crate::trial::on("spirit-rides") && code == SPIRIT_OF_THE_SIX {
            let rider = ctx.main1() && t.has(ChoiceKind::EnterBattle) && samurai_up >= 1;
            if choice.kind == ChoiceKind::SetMonster && !ctx.monsters(ctx.me).is_empty() {
                return Some(None);
            }
            if choice.kind == ChoiceKind::NormalSummon && !rider && !(ctx.monsters(ctx.opp).is_empty() && t.has(ChoiceKind::EnterBattle)) {
                return Some(None);
            }
        }
        // On the first turn nothing attacks: without a counter to collect or
        // Shi En to make, one Samurai is enough and Kageki waits with his
        // friend for the turn of the attack.
        if crate::trial::on("samurai-wait") && ctx.obs.turn == 1 && choice.kind == ChoiceKind::NormalSummon && code == KAGEKI && !Self::counting(&ctx) && !ctx.in_hand(KAGEMUSHA) {
            return Some(None);
        }
        let level3_up = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && Self::is_samurai(&ctx, c) && c.level == 3);
        // Kageki alone is 200 ATK: he waits for one to bring.
        if crate::trial::on("kageki-alone") && code == KAGEKI && samurai_up == 0 && !Self::counting(&ctx)
            && !Self::small_samurai_in_hand(&ctx) && !ctx.in_hand(GRANDMASTER) {
            let pressed = choice.kind == ChoiceKind::SetMonster && ctx.monsters(ctx.me).is_empty() && ctx.my_lp() <= 4000 && ctx.opp_best_attack() > 0;
            return Some(pressed.then_some(1500.0));
        }
        // Kizan and Grandmaster come by themselves once another Samurai
        // stands: the Normal Summon goes to one that does not.
        if choice.kind == ChoiceKind::NormalSummon && samurai_up == 0 {
            let free = [KIZAN, GRANDMASTER].into_iter().any(|c| ctx.in_hand(c) && c != code);
            let other = ctx.hand().iter().any(|c| Self::is_samurai(&ctx, c) && ctx.view_data(c).tributes() == 0 && !ctx.is(c, KIZAN) && !ctx.is(c, GRANDMASTER) && !ctx.is(c, SHIENS_SQUIRE) && !ctx.is(c, ENISHI_CHANCELLOR));
            let d = ctx.data(code);
            if free && !matches!(code, KIZAN | GRANDMASTER | SHIENS_SQUIRE | KAGEKI) && d.is_monster() && d.in_set(SET_SIX_SAMURAI) && d.tributes() == 0 {
                return Some(Some(2250.0 + d.attack as f64 / 10.0));
            }
            if matches!(code, KIZAN | GRANDMASTER) && other {
                return Some(Some(1500.0));
            }
        }
        // A Level 3 Samurai first, with Kagemusha in the hand: she comes
        // beside it next turn, and they are Shi En.
        if choice.kind == ChoiceKind::NormalSummon && !level3_up && ctx.in_hand(KAGEMUSHA)
            && matches!(code, SHINAI | MIZUHO | HAND_OF_THE_SIX) && ctx.data(code).level == 3
            && ctx.obs.pile(ctx.me, Location::Extra).any(|c| ctx.is(c, SHI_EN)) {
            return Some(Some(2450.0 + ctx.data(code).attack as f64 / 100.0));
        }
        // Face-up a Samurai puts counters on Gateway and United, half a search
        // or a card; Set he puts none.  Kageki has 1,700 ATK beside another.
        let small = matches!(code, KAGEKI | KAGEMUSHA | SHINAI | MIZUHO | HAND_OF_THE_SIX | SPIRIT_OF_THE_SIX | ENISHI);
        let attack = ctx.data(code).attack + if code == KAGEKI && samurai_up >= 1 { 1500 } else { 0 };
        let hurts = (ctx.opp_best_attack() - attack).max(0);
        let counted = small && Self::gains(&ctx) && ctx.my_lp() - hurts >= 1500;
        let stands = code == KAGEKI && samurai_up >= 1 && ctx.my_lp() - hurts >= 1500;
        if choice.kind == ChoiceKind::SetMonster && (counted || stands) {
            return Some(None);
        }
        Some(match (choice.kind, code) {
            // Kageki's summon brings another Samurai from the hand.
            (ChoiceKind::NormalSummon, KAGEKI) if Self::small_samurai_in_hand(&ctx) => Some(2600.0),
            // Kageki opens the field for Grandmaster, and gains 1,500 ATK from him.
            (ChoiceKind::NormalSummon, KAGEKI) if samurai_up == 0 && ctx.in_hand(GRANDMASTER) => Some(2350.0),
            // Kagemusha with a Level 3 Samurai is Shi En.
            (ChoiceKind::NormalSummon, KAGEMUSHA) if level3_up => Some(2400.0),
            (ChoiceKind::NormalSummon, ENISHI) if samurai_up >= 1 => Some(2200.0),
            (ChoiceKind::NormalSummon, HAND_OF_THE_SIX | MIZUHO) if samurai_up >= 1 => Some(1900.0),
            (ChoiceKind::NormalSummon, KAGEKI) if stands => Some(1950.0),
            // Kizan and Grandmaster summon themselves beside another Samurai:
            // the Normal Summon goes to one that cannot.
            (ChoiceKind::NormalSummon, KIZAN | GRANDMASTER) if samurai_up >= 1 => None,
            (ChoiceKind::NormalSummon, KAGEMUSHA | SHIENS_SQUIRE)
                if crate::tactics::synchro_with_tuner(self, &ctx, ctx.data(code).level).is_some() => Some(2500.0),
            (ChoiceKind::NormalSummon, SHIENS_SQUIRE) => None,
            (ChoiceKind::NormalSummon, _) if counted => Some(1700.0 + attack as f64 / 10.0),
            _ => return None,
        })
    }

    fn flips_for_synchro(&self) -> bool {
        true
    }

    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        // The Samurai stand by each other: every one makes the next free,
        // stronger or a Synchro.
        ctx.data(code).in_set(SET_SIX_SAMURAI) && !(crate::trial::on("samurai-wait") && ctx.obs.turn == 1 && !Self::counting(ctx))
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        Some(match ctx.canonical(choice.code().unwrap_or(0)) {
            // Two Samurai for one body that does nothing: only for a monster
            // that none of ours beats.
            GAIA_KNIGHT if crate::trial::on("gaia-waits") => {
                let theirs = ctx.monsters(ctx.opp).iter().filter(|c| c.known()).map(|c| ctx.battle_stat(c)).max().unwrap_or(0);
                ctx.main1() && t.has(ChoiceKind::EnterBattle) && theirs >= ctx.my_best_attack() && theirs < 2600
            }
            GREAT_SHOGUN_SHIEN if crate::trial::on("shogun-waits") && Self::crowd(&ctx, 2500) => false,
            GRANDMASTER if crate::trial::on("shogun-waits") && Self::crowd(&ctx, 2100) => false,
            // Both destroy our own side too.
            BLACK_ROSE_DRAGON => ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 2500,
            RED_DRAGON_ARCHFIEND => ctx.monsters(ctx.me).len() <= 2,
            _ => return None,
        })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let hostile = t.hostile_top();
        let incoming = ctx.incoming_attack();
        Some(match code {
            // Once per turn: their Spell/Trap is negated and destroyed.
            SHI_EN if hostile.matches(|link| !ctx.data(link.code).is_monster()) => Response::new(90.0),
            SHI_EN => Response::no(),
            // Offered only against their destruction.
            MUSAKANI_MAGATAMA if hostile.matches(|_| true) => Response::new(88.0),
            MUSAKANI_MAGATAMA => Response::no(),
            // Kagemusha takes the hit for a more valuable Samurai.
            KAGEMUSHA => match hostile {
                crate::agent::Hostile::Link(link) => {
                    let saved = link.targets.iter().filter_map(|at| ctx.card(*at)).map(|c| value(self, &ctx, None, Some(c))).max().unwrap_or(0);
                    if saved > 1600 { Response::new(70.0) } else { Response::no() }
                }
                _ => Response::no(),
            },
            // Legendary Enishi: bounce their attacker.
            ENISHI => match incoming {
                Some((attacker, target)) if attacker.position.face_up && ctx.attack_hurts(attacker, target) => {
                    Response::targeting(60.0, vec![attacker.at])
                }
                // In each of their turns he may send one home: a monster of
                // the Extra Deck is gone for good, another has cost them the
                // Normal Summon.
                _ if !ctx.my_turn() => {
                    let extra = |c: &CardView| ctx.view_data(c).is(crate::cards::types::SYNCHRO) || ctx.view_data(c).is(crate::cards::types::FUSION);
                    let last = ctx.phase() == Some(crate::model::Phase::End);
                    let sent = ctx
                        .monsters(ctx.opp)
                        .into_iter()
                        .filter(|c| c.position.face_up && c.known() && (last || extra(c)) && ctx.reaches(c, ENISHI, true, false))
                        .max_by_key(|c| (extra(c), ctx.threat(c)));
                    match sent {
                        Some(c) => Response::targeting(58.0, vec![c.at]),
                        None => Response::no(),
                    }
                }
                _ => Response::no(),
            },
            // From the hand: our battling Samurai survives.
            SHIENS_SQUIRE if choice.at().map_or(false, |a| a.location == Location::Hand) => {
                let (Some(attacker), Some(target)) = (ctx.battle_attacker(), ctx.battle_target()) else { return Some(Response::no()) };
                let (ours, theirs) = if attacker.at.controller == ctx.me { (attacker, target) } else { (target, attacker) };
                let loses = if ours.position.attack { ours.attack <= ctx.battle_stat(theirs) } else { false };
                if Self::is_samurai(&ctx, ours) && loses && value(self, &ctx, None, Some(ours)) >= 1800 { Response::new(50.0) } else { Response::no() }
            }
            // On the chain: a Samurai about to be lost pays for a better one,
            // or as good, from either Graveyard.
            CUNNING => {
                let in_battle = incoming.filter(|(attacker, target)| ctx.attack_hurts(attacker, *target)).and_then(|(_, target)| target);
                let lost = match hostile {
                    crate::agent::Hostile::Link(link) => ctx.monsters(ctx.me).into_iter().filter(|c| crate::staples::doomed(&ctx, link, c.at)).max_by_key(|c| value(self, &ctx, None, Some(c))),
                    _ => in_battle,
                };
                let prize = ctx
                    .graveyard(ctx.me)
                    .into_iter()
                    .chain(ctx.graveyard(ctx.opp))
                    .filter(|c| Self::is_samurai(&ctx, c))
                    .max_by_key(|c| value(self, &ctx, None, Some(c)));
                match (lost.filter(|c| c.position.face_up && Self::is_samurai(&ctx, c)), prize) {
                    (Some(lost), Some(prize)) if value(self, &ctx, None, Some(prize)) >= 1600 => Response::targeting(65.0, vec![lost.at, prize.at]),
                    _ => Response::no(),
                }
            }
            // Free bodies (they die in the End Phase): a blocker, or Synchro material.
            RETURN_OF_THE_SIX | DOUBLE_EDGED_SWORD => {
                let blocker = incoming.is_some() && ctx.monsters(ctx.me).is_empty();
                let tuner_up = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner());
                let material = ctx.my_turn() && ctx.main1() && tuner_up;
                if code == RETURN_OF_THE_SIX && (blocker || material) {
                    Response::new(if blocker { 45.0 } else { 20.0 })
                } else if code == DOUBLE_EDGED_SWORD && material && ctx.my_lp() > 4000 {
                    Response::new(15.0)
                } else {
                    Response::no()
                }
            }
            // A same-ATK Samurai from the Deck, for Synchro material.
            ASCETICISM => {
                let tuner_up = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner());
                if ctx.my_turn() && ctx.main1() && tuner_up { Response::new(20.0) } else { Response::no() }
            }
            // Equipped, the union's other effect would unequip it.
            SPIRIT_OF_THE_SIX if choice.at().map_or(false, |a| a.location == Location::SpellTrapZone) => Response::no(),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = member.code.map(|c| ctx.canonical(c))?;
        let worth = value(self, &ctx, Some(code), None) as f64;
        // Kageki brings the missing Tuner instead of another attacker.
        if t.decision.hint == Hint::SpecialSummon && member.at.location == Location::Hand
            && code == KAGEMUSHA && ctx.face_up_on_field(ctx.me, KAGEKI)
            && !ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner()) {
            return Some(4000.0);
        }
        // Kizan comes by himself beside Kageki: Kageki brings another, and
        // three stand.
        if crate::trial::on("kageki-brings") && t.decision.hint == Hint::SpecialSummon && member.at.location == Location::Hand && code == KIZAN {
            return Some(worth - 1500.0);
        }
        match t.decision.hint {
            // Complete Kageki's Tuner pair before the Normal Summon; after
            // it, prefer a Samurai that can Special Summon itself.
            Hint::AddToHand if member.at.location == Location::Deck || member.at.location == Location::Graveyard => {
                let normal = !ctx.my_turn() || !ctx.obs.summon_used;
                let tuner = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner());
                let level3 = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.level == 3 && Self::is_samurai(&ctx, c));
                // A Level 3 in the hand and Kagemusha are Shi En, this turn
                // or the next.
                let half = crate::trial::on("signal-half") && ctx.obs.pile(ctx.me, Location::Extra).any(|c| ctx.is(c, SHI_EN))
                    && ctx.hand().iter().any(|c| matches!(ctx.canonical(c.code.unwrap_or(0)), SHINAI | MIZUHO | HAND_OF_THE_SIX));
                let bonus = match code {
                    KAGEMUSHA if half && !tuner && !ctx.in_hand(KAGEMUSHA) => 2200.0,
                    KAGEMUSHA if normal && !tuner && !ctx.in_hand(KAGEMUSHA) && (level3 || ctx.in_hand(KAGEKI)) => 2200.0,
                    KAGEKI if normal && !ctx.in_hand(KAGEKI) => 1500.0,
                    KIZAN if Self::samurai_up(&ctx) > 0 => 2500.0,
                    GRANDMASTER if Self::samurai_up(&ctx) > 0 && !ctx.face_up_on_field(ctx.me, GRANDMASTER) && !ctx.in_hand(GRANDMASTER) => 2500.0,
                    MIZUHO if ctx.in_hand(SHINAI) || ctx.face_up_on_field(ctx.me, SHINAI) => 1800.0,
                    SHINAI if ctx.in_hand(MIZUHO) || ctx.face_up_on_field(ctx.me, MIZUHO) => 1800.0,
                    _ => 0.0,
                };
                Some(worth + bonus)
            }
            // Tributes for Mizuho / Hand: Shinai returns a Samurai when Tributed.
            Hint::Release | Hint::Tribute if member.at.location == Location::MonsterZone => {
                Some(if code == SHINAI { 500.0 } else { -worth })
            }
            _ => None,
        }
    }
}
