//! Different dimension: everything is banished, and what lies there works for us.
//!
//! One law first (Dimensional Fissure, Macro Cosmos, a Banisher), the second only when the first has fallen. D.D. Survivor
//! and D.D. Scout Plane come back in the End Phase, so they pay every price: the Tribute, the discard, Allure of Darkness.
//! The rest is what is counted: the three Suns grow with the banished monsters of both sides and change into one another
//! once that is worth the card, Gren Maju Da Eiza and Golden Homunculus with ours (Gold Sarcophagus on Necroface puts six
//! there at once), D.D. Dynamite and Graverobber's Retribution with his. D.D. Borderline forbids every battle as long as
//! no Spell lies in our Graveyard: there a Spell is used up only beside Macro Cosmos or a Banisher, or for the win.
use ygo_policies::agent::{value, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::lethal;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use crate::common::battle::before_battle;
use crate::common::burners;

const ALLURE_OF_DARKNESS: u32 = 1475311;
const BANISHER_OF_THE_LIGHT: u32 = 61528025;
const BANISHER_OF_THE_RADIANCE: u32 = 94853057;
const BIG_BURN: u32 = 95472621;
const BREAKER: u32 = 71413901;
const CARD_DESTRUCTION: u32 = 72892473;
const CARD_EJECTOR: u32 = 26701483;
const CARD_OF_SANCTITY: u32 = 42664989;
const CHAOS_END: u32 = 61044390;
const CHAOS_GREED: u32 = 97439308;
const CREVICE_INTO_THE_DIFFERENT_DIMENSION: u32 = 49600724;
const DARK_HOLE: u32 = 53129443;
const DD_BORDERLINE: u32 = 60912752;
const DD_DYNAMITE: u32 = 8628798;
const DD_GROUND: u32 = 31849106;
const DD_SCOUT_PLANE: u32 = 3773196;
const DD_SURVIVOR: u32 = 48092532;
const DD_TRAP_HOLE: u32 = 5606466;
const DDM: u32 = 82112775;
const DDR: u32 = 9622164;
const DIFFERENT_DIMENSION_CAPSULE: u32 = 11961740;
const DIMENSION_JAR: u32 = 73414375;
const DIMENSIONAL_FISSURE: u32 = 81674782;
const DISAPPEAR: u32 = 24623598;
const DOOMSDAY_HORROR: u32 = 64379430;
const ECTOPLASMER: u32 = 97342942;
const GEM_FLASH_ENERGY: u32 = 57753602;
const GOLD_SARCOPHAGUS: u32 = 75500286;
const GOLDEN_HOMUNCULUS: u32 = 27408609;
const GRAND_CONVERGENCE: u32 = 38430673;
const GRAVEDIGGER_GHOUL: u32 = 82542267;
const GRAVEKEEPERS_GUARD: u32 = 37101832;
const GRAVEKEEPERS_SPY: u32 = 24317029;
const GRAVEROBBER: u32 = 61705417;
const GRAVEROBBERS_RETRIBUTION: u32 = 33737664;
const GREN_MAJU_DA_EIZA: u32 = 36584821;
const HELIOS: u32 = 54493213;
const HELIOS_DUO: u32 = 80887952;
const HELIOS_TRICE: u32 = 17286057;
const KARMA_CUT: u32 = 71587526;
const KYCOO: u32 = 88240808;
const MACRO_COSMOS: u32 = 30241314;
const MAGICAL_DIMENSION: u32 = 28553439;
const MAGICIANS_CIRCLE: u32 = 50755;
const MAGICIANS_VALKYRIA: u32 = 80304126;
const MOBIUS: u32 = 4929256;
const MONSTER_REBORN: u32 = 83764718;
const MORPHING_JAR: u32 = 33508719;
const MYSTICAL_SPACE_TYPHOON: u32 = 5318639;
const NECROFACE: u32 = 28297833;
const POWER_PICKAXE: u32 = 90246973;
const SCANNER: u32 = 75198893;
const SKILLED_DARK_MAGICIAN: u32 = 73752131;
const SOUL_ABSORPTION: u32 = 68073522;
const SOUL_RELEASE: u32 = 5758500;
const WAVE_MOTION_CANNON: u32 = 38992735;
const ZABORG: u32 = 51945556;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

/// Their field is empty and this body more ends the duel.
fn last_blow(t: &Turn, choice: &Choice, code: u32) -> bool {
    let ctx = &t.ctx;
    let ours: i32 = lethal::attackers(ctx).iter().map(|c| c.attack.max(0)).sum();
    choice.kind == ChoiceKind::NormalSummon && before_battle(t) && ctx.obs.turn > 1 && ctx.monsters(ctx.opp).is_empty() && ctx.data(code).tributes() == 0
        && ours < ctx.opp_lp() && ours + grown(ctx, code) >= ctx.opp_lp()
}

fn stands(ctx: &Ctx, code: u32) -> bool {
    ctx.face_up_on_field(ctx.me, code)
}

fn holds(ctx: &Ctx, code: u32) -> bool {
    ctx.in_hand(code) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, code))
}

/// A law of ours that banishes Spells and Traps as well.
fn all_banished(ctx: &Ctx) -> bool {
    [MACRO_COSMOS, BANISHER_OF_THE_RADIANCE, BANISHER_OF_THE_LIGHT].iter().any(|c| stands(ctx, *c))
}

/// Our banished cards.
fn pile(ctx: &Ctx) -> i32 {
    ctx.banished(ctx.me).len() as i32
}

/// The banished monsters of both sides.
fn suns(ctx: &Ctx) -> i32 {
    [ctx.me, ctx.opp].iter().map(|p| ctx.banished(*p).into_iter().filter(|c| c.known() && ctx.view_data(c).is_monster()).count()).sum::<usize>() as i32
}

fn darks(ctx: &Ctx) -> i32 {
    [ctx.me, ctx.opp].iter().map(|p| ctx.banished(*p).into_iter().filter(|c| c.known() && ctx.view_data(c).is_monster() && ctx.view_data(c).attribute & attributes::DARK != 0).count()).sum::<usize>() as i32
}

/// The ATK this card would have on the field now.
fn grown(ctx: &Ctx, code: u32) -> i32 {
    match code {
        GREN_MAJU_DA_EIZA => 400 * pile(ctx),
        GOLDEN_HOMUNCULUS => 1500 + 300 * pile(ctx),
        DOOMSDAY_HORROR => 300 * darks(ctx),
        HELIOS => 100 * suns(ctx),
        HELIOS_DUO => 200 * suns(ctx),
        HELIOS_TRICE => 300 * suns(ctx),
        _ => ctx.data(code).attack.max(0),
    }
}

/// Nobody has a Battle Phase.
fn border(ctx: &Ctx) -> bool {
    stands(ctx, DD_BORDERLINE) && !ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).is_spell())
}

fn calm(ctx: &Ctx) -> bool {
    border(ctx) || burners::locked(ctx)
}

/// He is back in the End Phase, whatever we do with him now.
fn returns(ctx: &Ctx, card: &CardView) -> bool {
    ctx.monsters_banished() && (ctx.is(card, DD_SCOUT_PLANE) || ctx.is(card, DD_SURVIVOR) && card.position.face_up)
}

/// The strongest of our banished monsters that can come back.
fn lost<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.banished(ctx.me).into_iter().filter(|c| c.known() && ctx.view_data(c).is_monster() && !matches!(c.code.map(|k| ctx.canonical(k)), Some(NECROFACE))).max_by_key(|c| c.code.map_or(0, |k| grown(ctx, ctx.canonical(k))))
}

/// The face Scanner would take: the strongest of his banished monsters.
fn face<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.banished(ctx.opp).into_iter().filter(|c| c.known() && ctx.view_data(c).is_monster()).max_by_key(|c| ctx.view_data(c).attack)
}

impl Pilot {
    /// The deck of the Suns: Macro Cosmos is wanted for the first of them, whatever law stands.
    fn solar(&self, ctx: &Ctx) -> bool {
        [HELIOS, HELIOS_DUO, HELIOS_TRICE].iter().any(|c| ctx.in_hand(*c) || stands(ctx, *c) || ctx.banished(ctx.me).iter().any(|b| ctx.is(b, *c)))
    }

    /// This law is worth its card now.
    fn wise(&self, ctx: &Ctx, code: u32) -> bool {
        match code {
            _ if stands(ctx, code) => false,
            MACRO_COSMOS => !ctx.monsters_banished() || self.solar(ctx) && !stands(ctx, HELIOS) || holds(ctx, DD_BORDERLINE) && !all_banished(ctx),
            _ => !ctx.monsters_banished(),
        }
    }

    /// Everything on the field falls, and that is for us.
    fn sweeps(&self, ctx: &Ctx) -> bool {
        let theirs: i32 = ctx.monsters(ctx.opp).into_iter().map(|c| ctx.threat(c)).sum();
        let ours: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| !returns(ctx, c)).map(|c| c.attack.max(c.defense).max(500)).sum();
        theirs >= ours + 1500 && (ctx.monsters(ctx.opp).len() >= 2 || ctx.opp_best_attack() > ctx.my_best_attack())
    }

    /// The next Sun is worth the change.
    fn rises(&self, ctx: &Ctx, code: u32) -> bool {
        let attack = grown(ctx, code);
        let next = code == HELIOS_DUO && ctx.in_hand(HELIOS_TRICE) && 300 * suns(ctx) >= 1500;
        attack >= 1400 || next || attack >= 800 && attack > ctx.opp_best_attack()
    }

    fn dynamite(&self, ctx: &Ctx) -> i32 {
        300 * ctx.banished(ctx.opp).len() as i32
    }

    /// A Spell that leaves the field opens our own border.
    fn opens(&self, ctx: &Ctx) -> bool {
        stands(ctx, DD_BORDERLINE) && !all_banished(ctx) && !ctx.monsters(ctx.opp).is_empty()
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let (Some(code), Some(at)) = (choice.code(), choice.at()) else { return false };
        let code = ctx.canonical(code);
        if choice.kind == ChoiceKind::SpecialSummon && at.location == Location::Hand {
            return matches!(code, HELIOS_DUO | HELIOS_TRICE) && !self.rises(&ctx, code);
        }
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        if at.location == Location::MonsterZone {
            // Nobody waits in the Deck for his three counters.
            return code == SKILLED_DARK_MAGICIAN;
        }
        let up = at.location == Location::SpellTrapZone && ctx.card(at).is_some_and(|c| c.position.face_up);
        match code {
            MACRO_COSMOS | DIMENSIONAL_FISSURE if !up => !self.wise(&ctx, code),
            DD_BORDERLINE => stands(&ctx, code) || ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).is_spell()),
            MYSTICAL_SPACE_TYPHOON => self.opens(&ctx),
            WAVE_MOTION_CANNON if up => self.opens(&ctx) && 1000 * ctx.card(at).map_or(0, |c| c.counters as i32) < ctx.opp_lp(),
            GRAND_CONVERGENCE => !self.sweeps(&ctx) && ctx.opp_lp() > 300,
            CHAOS_END => !self.sweeps(&ctx),
            CARD_OF_SANCTITY => {
                let given: i32 = ctx.hand().into_iter().chain(ctx.monsters(ctx.me)).chain(ctx.spell_traps(ctx.me)).filter(|c| !ctx.is(c, CARD_OF_SANCTITY)).map(|c| value(self, &ctx, None, Some(c))).sum();
                given > 1700
            }
            CARD_DESTRUCTION => {
                let sun = [HELIOS_DUO, HELIOS_TRICE].iter().any(|c| ctx.in_hand(*c));
                !(ctx.hand_size(ctx.opp) >= 3 && ctx.monsters_banished() && !sun || ctx.hand().len() <= 2 && ctx.hand_size(ctx.opp) >= 4 && ctx.monsters_banished())
            }
            GRAVEROBBER if !up => {
                let worth = ctx.graveyard(ctx.opp).iter().any(|c| ctx.is(c, DARK_HOLE) && self.sweeps(&ctx) || ctx.is(c, MONSTER_REBORN) && ctx.my_turn());
                !(worth && ctx.my_lp() > 3000 && ctx.my_turn())
            }
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            GREN_MAJU_DA_EIZA | DOOMSDAY_HORROR => grown(ctx, code).max(1100),
            GOLDEN_HOMUNCULUS => 1200.max(grown(ctx, code) - 600),
            HELIOS => 700,
            HELIOS_DUO | HELIOS_TRICE => if self.solar(ctx) { 1900 } else { 1500 },
            NECROFACE => 900,
            CHAOS_GREED => if pile(ctx) >= 2 { 2300 } else { 1300 },
            CARD_OF_SANCTITY => 600,
            DD_BORDERLINE => if stands(ctx, code) { 2600 } else { 2700 },
            DD_DYNAMITE => (900 + self.dynamite(ctx) / 2).min(2600),
            DDM => 1800,
            CARD_EJECTOR => 800,
            SOUL_ABSORPTION => 600,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Two cards while our Graveyard is empty: before any other Spell gets there.
        if let Some(i) = t.activate(CHAOS_GREED) {
            return t.pick(i);
        }
        for code in [DD_BORDERLINE, DIMENSIONAL_FISSURE, MACRO_COSMOS] {
            if let Some(i) = t.activate(code).filter(|_| self.wise(&ctx, code)) {
                return t.pick(i);
            }
        }
        for code in [GOLD_SARCOPHAGUS, DIFFERENT_DIMENSION_CAPSULE, WAVE_MOTION_CANNON] {
            if let Some(i) = t.activate_from(code, Location::Hand).filter(|_| code != GOLD_SARCOPHAGUS || !self.opens(&ctx)) {
                return t.pick(i);
            }
        }
        if let Some(i) = burners::play(t, calm(&ctx)) {
            return Some(i);
        }
        // The first Sun gives way to the second, the second to the third.
        for code in [HELIOS_DUO, HELIOS_TRICE] {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(code), Some(Location::Hand)).filter(|_| self.rises(&ctx, code)) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(GRAVEDIGGER_GHOUL) {
            let dead: Vec<i32> = ctx.graveyard(ctx.opp).into_iter().filter(|c| ctx.view_data(c).is_monster()).map(|c| ctx.view_data(c).attack).collect();
            let scans = stands(&ctx, SCANNER) || ctx.in_hand(SCANNER) && !ctx.obs.summon_used;
            if dead.len() >= 2 || scans && dead.iter().any(|a| *a >= 1900) {
                return t.pick(i);
            }
        }
        if let (Some(i), Some(face)) = (t.activate_from(SCANNER, Location::MonsterZone), face(&ctx)) {
            if before_battle(t) && ctx.view_data(face).attack >= 1200 {
                return t.pick_targeting(i, vec![face.at]);
            }
        }
        if let Some(i) = t.activate(SOUL_RELEASE) {
            let theirs = ctx.graveyard(ctx.opp).into_iter().filter(|c| ctx.view_data(c).is_monster()).count();
            let counts = [GREN_MAJU_DA_EIZA, GOLDEN_HOMUNCULUS, CHAOS_GREED].iter().any(|c| holds(&ctx, *c) || stands(&ctx, *c));
            let ours = if counts { ctx.graveyard(ctx.me).len() } else { 0 };
            if theirs >= 3 || theirs + ours >= 4 {
                return t.pick(i);
            }
        }
        for code in [CARD_OF_SANCTITY, CARD_DESTRUCTION, CHAOS_END] {
            if let Some(i) = t.activate(code).filter(|_| code != CARD_OF_SANCTITY || ctx.obs.summon_used || !t.has(ChoiceKind::NormalSummon)) {
                return t.pick(i);
            }
        }
        // Spies call one another, the Guard sends somebody home, the Jars empty both Graveyards.
        if let Some(i) = burners::turn_up(t, GRAVEKEEPERS_SPY) {
            return t.pick(i);
        }
        if let Some(i) = burners::turn_up(t, GRAVEKEEPERS_GUARD).filter(|_| ctx.opp_best_attack() >= 1700) {
            return t.pick(i);
        }
        if let Some(i) = burners::turn_up(t, MORPHING_JAR) {
            let spells = ctx.hand().into_iter().any(|c| ctx.view_data(c).is_spell());
            let feeds = ctx.monsters_banished() && ctx.hand_size(ctx.opp) >= 3 && !ctx.in_hand(HELIOS_TRICE);
            if (feeds || ctx.hand().len() <= 1) && !(self.opens(&ctx) && spells) {
                return t.pick(i);
            }
        }
        if let Some(i) = burners::turn_up(t, DIMENSION_JAR).filter(|_| ctx.graveyard(ctx.opp).len() >= 3 || stands(&ctx, DD_BORDERLINE) && !border(&ctx)) {
            return t.pick(i);
        }
        // One card of his Graveyard a turn, and the Pickaxe before the attack.
        for code in [CARD_EJECTOR, KYCOO] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(POWER_PICKAXE, Location::SpellTrapZone).filter(|_| before_battle(t)) {
            return t.pick(i);
        }
        if let (Some(i), Some(bearer)) = (t.activate_from(POWER_PICKAXE, Location::Hand), lethal::attackers(&ctx).into_iter().max_by_key(|c| c.attack)) {
            return t.pick_targeting(i, vec![bearer.at]);
        }
        // Back from the other side: the Master for any Spell, the Reincarnation for any card.
        if let Some(best) = lost(&ctx) {
            let attack = best.code.map_or(0, |c| grown(&ctx, ctx.canonical(c)));
            if let Some(i) = t.activate_from(DDM, Location::MonsterZone).filter(|_| attack >= 1500) {
                return t.pick_targeting(i, vec![best.at]);
            }
            let wins = ctx.monsters(ctx.opp).iter().all(|c| ctx.battle_stat(c) < attack);
            if let Some(i) = t.activate_from(DDR, Location::Hand).filter(|_| before_battle(t) && attack >= 1700 && wins) {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        if let Some(i) = t.activate_from(ECTOPLASMER, Location::Hand).filter(|_| ctx.monsters(ctx.me).into_iter().any(|c| returns(&ctx, c))) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(MAGICAL_DIMENSION) {
            let casters = |c: &CardView| ctx.view_data(c).is_monster() && ctx.view_data(c).race & races::SPELLCASTER != 0;
            let next = ctx.hand().into_iter().filter(|c| casters(c)).map(|c| value(self, &ctx, None, Some(c))).max();
            let given = ctx.monsters(ctx.me).into_iter().min_by_key(|c| value(self, &ctx, None, Some(c)));
            let prey = ctx.monsters(ctx.opp).into_iter().map(|c| ctx.threat(c)).max().unwrap_or(0);
            if let (Some(_), Some(given)) = (next, given) {
                if prey >= 1700.max(value(self, &ctx, None, Some(given))) {
                    return t.pick_targeting(i, vec![given.at]);
                }
            }
        }
        // His banished cards, all at once.
        if let Some(i) = t.activate(DD_DYNAMITE).filter(|_| self.dynamite(&ctx) >= ctx.opp_lp()) {
            return t.pick(i);
        }
        None
    }

    fn brings(&self, ctx: &Ctx, code: u32) -> bool {
        match code {
            ZABORG => !ctx.monsters(ctx.opp).is_empty(),
            MOBIUS => !ctx.spell_traps(ctx.opp).is_empty(),
            _ => false,
        }
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        if last_blow(t, choice, code) {
            return Some(Some(9000.0 + ctx.data(code).attack as f64));
        }
        let up = choice.kind == ChoiceKind::NormalSummon;
        let threat = ctx.opp_best_attack();
        let attack = grown(&ctx, code);
        let fodder = ctx.monsters(ctx.me).into_iter().any(|c| returns(&ctx, c));
        if burners::is_burner(code) {
            return burners::score(t, code, up, calm(&ctx));
        }
        Some(match code {
            GREN_MAJU_DA_EIZA | DOOMSDAY_HORROR => up.then_some(attack as f64 + 400.0).filter(|_| attack >= 1500 && (attack > threat || attack >= 2000)),
            GOLDEN_HOMUNCULUS => up.then_some(3000.0).filter(|_| attack >= 2300 && (fodder || attack >= 3000)),
            HELIOS_DUO | HELIOS_TRICE => up.then_some(2800.0).filter(|_| attack >= 2400 && fodder),
            HELIOS => (!up).then_some(300.0),
            // Summoned he sends the whole pile back to the Deck.
            NECROFACE => (!up).then_some(900.0),
            ZABORG if up => (!ctx.monsters(ctx.opp).is_empty() && (fodder || threat >= 1900)).then_some(3150.0),
            MOBIUS if up => (!ctx.spell_traps(ctx.opp).is_empty() && fodder).then_some(3100.0),
            DDM if up => (fodder && lost(&ctx).is_some() && ctx.hand().into_iter().any(|c| ctx.view_data(c).is_spell())).then_some(2700.0),
            // A law with 2000 DEF; where nobody attacks he may stand up at once.
            BANISHER_OF_THE_LIGHT => if border(&ctx) { up.then_some(2700.0) } else { (!up).then_some(if ctx.monsters_banished() { 900.0 } else { 1900.0 }) },
            BANISHER_OF_THE_RADIANCE if up && stands(&ctx, DD_BORDERLINE) && !all_banished(&ctx) => Some(3800.0),
            GRAVEKEEPERS_SPY => (!up).then_some(3300.0),
            GRAVEKEEPERS_GUARD => (!up).then_some(if threat >= 1900 { 2500.0 } else { 1200.0 }),
            MORPHING_JAR => (!up).then_some(if ctx.hand().len() <= 3 { 2600.0 } else { 1000.0 }),
            DIMENSION_JAR => (!up).then_some(if ctx.graveyard(ctx.opp).len() >= 3 { 1500.0 } else { 300.0 }),
            // She takes a card a turn, behind somebody who keeps the attacks away.
            CARD_EJECTOR => {
                let shielded = stands(&ctx, MAGICIANS_VALKYRIA) || threat == 0 && !ctx.monsters(ctx.me).is_empty();
                if up { (shielded && ctx.graveyard(ctx.opp).len() >= 3).then_some(1700.0) } else { Some(200.0) }
            }
            BREAKER if up && !ctx.spell_traps(ctx.opp).is_empty() => Some(2150.0),
            // For the attack of this turn with another's ATK: tonight he has none again.
            SCANNER => {
                let attack = face(&ctx).map_or(0, |c| ctx.view_data(c).attack);
                let wins = before_battle(t) && ctx.monsters(ctx.opp).iter().all(|c| ctx.battle_stat(c) < attack);
                if up { (wins && attack >= 2000).then_some(attack as f64 + 200.0) } else { Some(150.0) }
            }
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let code = t.ctx.canonical(choice.code()?);
        matches!(code, HELIOS_DUO | HELIOS_TRICE).then(|| self.rises(&t.ctx, code))
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        let attack = grown(&ctx, code);
        match code {
            HELIOS if attack < 1200 => return Some(Position::FACE_UP_DEFENSE),
            HELIOS | HELIOS_DUO | HELIOS_TRICE | GREN_MAJU_DA_EIZA => return Some(if attack >= ctx.opp_best_attack() || attack >= 1600 { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE }),
            _ => {}
        }
        let prey = ctx.my_turn() && ctx.main1() && ctx.obs.turn > 1 && ctx.attack_locks().is_empty() && ctx.monsters(ctx.opp).iter().any(|c| ctx.battle_stat(c) < attack && !ctx.battle_proof(c));
        (prey && attack >= 1900).then_some(Position::FACE_UP_ATTACK)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let down = at.location == Location::SpellTrapZone && t.view(choice).is_some_and(|c| !c.position.face_up);
        let quiet = ctx.obs.chain.is_empty();
        let night = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
        Some(match code {
            MACRO_COSMOS if down => {
                // Before anything of ours falls: on his turn, at the first quiet moment.
                if self.wise(&ctx, code) && quiet { Response::new(62.0) } else { Response::no() }
            }
            DD_DYNAMITE => {
                let damage = self.dynamite(&ctx);
                // Struck at, it goes off as well.
                let hit = ctx.obs.chain.last().is_some_and(|l| l.controller == ctx.opp && l.targets.contains(&at));
                if damage >= ctx.opp_lp() { Response::new(120.0) } else if hit && damage >= 600 { Response::new(90.0) } else if night && quiet && damage >= 2100 { Response::new(50.0) } else { Response::no() }
            }
            GRAVEROBBERS_RETRIBUTION if down => {
                let taxed = ctx.banished(ctx.opp).into_iter().filter(|c| c.known() && ctx.view_data(c).is_monster()).count();
                if taxed >= 3 && quiet && !stands(&ctx, code) { Response::new(44.0) } else { Response::no() }
            }
            GEM_FLASH_ENERGY if down => {
                let fields = [ctx.me, ctx.opp].iter().map(|p| ctx.spell_traps(*p).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).is_spell() && ctx.view_data(c).is(types::CONTINUOUS)).count()).sum::<usize>();
                if fields >= 1 && quiet { Response::new(43.0) } else { Response::no() }
            }
            BIG_BURN => Response::new(93.0),
            DISAPPEAR | CREVICE_INTO_THE_DIFFERENT_DIMENSION => {
                let dead = ctx.graveyard(ctx.opp).into_iter().filter(|c| ctx.view_data(c).is_monster()).count();
                if quiet && night && dead >= if code == DISAPPEAR { 1 } else { 2 } { Response::new(39.0) } else { Response::no() }
            }
            // His Set monster for one of ours that is back tonight.
            DD_TRAP_HOLE if ctx.monsters(ctx.me).into_iter().any(|c| ctx.is(c, DD_SCOUT_PLANE) || ctx.is(c, DD_SURVIVOR) && c.position.face_up) => Response::new(84.0),
            // Each side one Spellcaster from the Deck, and the other side has none.
            MAGICIANS_CIRCLE => Response::new(if ctx.my_turn() { 80.0 } else { 58.0 }),
            GRAND_CONVERGENCE => {
                if self.sweeps(&ctx) && (ctx.my_turn() || ctx.phase().is_some_and(|p| p.is_battle()) || night) { Response::new(68.0) } else { Response::no() }
            }
            DD_GROUND => {
                let falls = ctx.incoming_attack().is_some_and(|(a, target)| target.is_some_and(|c| ctx.is(c, DD_SURVIVOR) && c.position.face_up && a.attack >= ctx.battle_stat(c)));
                if falls && !ctx.monsters_banished() { Response::new(57.0) } else { Response::no() }
            }
            HELIOS_DUO | HELIOS_TRICE | DD_SCOUT_PLANE | DD_SURVIVOR | NECROFACE => Response::new(120.0),
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        matches!(t.decision.subject.map(|c| t.ctx.canonical(c))?, MACRO_COSMOS | HELIOS_DUO | HELIOS_TRICE | DD_SCOUT_PLANE | DD_SURVIVOR | KYCOO | MAGICAL_DIMENSION).then_some(true)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let ours = member.at.controller == ctx.me;
        let card = ctx.card(member.at);
        let hint = t.decision.hint;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let code = member.code.map(|c| ctx.canonical(c));
        if member.at.location == Location::Graveyard && matches!(source, Some(SOUL_RELEASE | CARD_EJECTOR | KYCOO | DIMENSION_JAR | POWER_PICKAXE | GRAVEDIGGER_GHOUL | DISAPPEAR | CREVICE_INTO_THE_DIFFERENT_DIMENSION)) {
            let data = ctx.data(code?);
            if ours {
                // For what counts our cards; a Spell of ours there shuts the door of the Greed and opens the border.
                let counted = [GREN_MAJU_DA_EIZA, GOLDEN_HOMUNCULUS, CHAOS_GREED].iter().any(|c| holds(&ctx, *c) || stands(&ctx, *c)) || stands(&ctx, DD_BORDERLINE) && data.is_spell();
                return Some(if counted && source == Some(SOUL_RELEASE) { 1500.0 } else { -100.0 });
            }
            return Some(if data.is_monster() { 2000.0 + data.attack as f64 } else { 700.0 });
        }
        if !ours {
            return None;
        }
        let code = code?;
        if member.at.location == Location::MonsterZone {
            let card = card?;
            return match hint {
                Hint::Release | Hint::Tribute | Hint::Destroy if hint != Hint::Destroy || source == Some(DD_TRAP_HOLE) => {
                    // Those the Hole banishes come back without any law.
                    let back = returns(&ctx, card) || source == Some(DD_TRAP_HOLE) && (ctx.is(card, DD_SCOUT_PLANE) || ctx.is(card, DD_SURVIVOR) && card.position.face_up);
                    let sun = ctx.is(card, HELIOS) || ctx.is(card, HELIOS_DUO);
                    Some(if back { if ctx.is(card, DD_SCOUT_PLANE) { -1.0 } else { -2.0 } } else if sun && t.decision.choices.len() == 1 { 0.0 } else { -(value(self, &ctx, None, Some(card)) as f64) })
                }
                _ => None,
            };
        }
        if member.at.location == Location::Hand && matches!(hint, Hint::Discard | Hint::Banish | Hint::ToGraveyard) {
            let back = code == DD_SCOUT_PLANE && (ctx.monsters_banished() || hint == Hint::Banish);
            return Some(match code {
                _ if back => if source == Some(ALLURE_OF_DARKNESS) { 5000.0 } else { -1.0 },
                NECROFACE if hint == Hint::Banish || ctx.monsters_banished() => if source == Some(ALLURE_OF_DARKNESS) { 6000.0 } else { -1.0 },
                _ => -(value(self, &ctx, Some(code), None) as f64),
            });
        }
        if member.at.location != Location::Deck {
            return None;
        }
        let law = ctx.monsters_banished() || holds(&ctx, MACRO_COSMOS) || holds(&ctx, DIMENSIONAL_FISSURE);
        Some(match (source?, code) {
            (GOLD_SARCOPHAGUS, NECROFACE) => 6500.0,
            (GOLD_SARCOPHAGUS | DIFFERENT_DIMENSION_CAPSULE, MACRO_COSMOS) if !law => 6000.0,
            (GOLD_SARCOPHAGUS, DD_SCOUT_PLANE) => 5000.0,
            (GOLD_SARCOPHAGUS | DIFFERENT_DIMENSION_CAPSULE, HELIOS_DUO) => if ctx.in_hand(HELIOS_DUO) { 1000.0 } else { 4500.0 },
            (GOLD_SARCOPHAGUS | DIFFERENT_DIMENSION_CAPSULE, HELIOS_TRICE) => if ctx.in_hand(HELIOS_TRICE) { 900.0 } else { 4000.0 },
            (MACRO_COSMOS, HELIOS) => 5000.0,
            (GRAVEKEEPERS_SPY, GRAVEKEEPERS_SPY) => 4000.0,
            (GRAVEKEEPERS_SPY, GRAVEKEEPERS_GUARD) => 3000.0,
            (MAGICIANS_CIRCLE, SKILLED_DARK_MAGICIAN) => 4000.0,
            (MAGICIANS_CIRCLE, KYCOO) => if ctx.graveyard(ctx.opp).iter().filter(|c| ctx.view_data(c).is_monster()).count() >= 2 { 4200.0 } else { 3800.0 },
            _ => return None,
        })
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        t.memory.last_activated.map(|c| t.ctx.canonical(c)) == Some(SOUL_RELEASE)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        let lies = |code: u32| ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, code));
        Some(match ctx.canonical(code) {
            // One lies ready behind the law that stands; no third.
            MACRO_COSMOS => !ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, MACRO_COSMOS) && !c.position.face_up),
            code @ (GRAVEROBBERS_RETRIBUTION | GEM_FLASH_ENERGY) => !lies(code),
            CARD_OF_SANCTITY | CHAOS_GREED | CHAOS_END | DDR | SOUL_RELEASE | POWER_PICKAXE => false,
            KARMA_CUT => !lies(KARMA_CUT),
            _ => return None,
        })
    }
}
