//! Neos: he, or a HERO under his name, and a Neo-Spacian go back to the Deck
//! and a Fusion comes out, without a card spent.
//!
//! The pilot plays the HEROes as [`heroes`] does (it stands under this one)
//! and adds the Contact Fusion: Prisma takes the name that is still missing
//! on the field, Neos when a Neo-Spacian is or can be there, the Neo-Spacian
//! when Neos is; with neither she sends Neos to the Graveyard, from where O -
//! Oversoul and Birthright put him down. The Normal Summon, Cross Porter and
//! Common Soul bring the Neo-Spacian when a Neos stands. A Fusion that goes
//! back in the End Phase is made for what it does this turn, one that stays
//! (Neo Space, Instant Neo Space, Marine Neos) for its body too. Contact Out
//! comes after the Fusion has attacked, Wrath of Neos when they lose two
//! cards more than we.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member};
use crate::common::battle;
use crate::common::heroes::{self, ALIUS, EMERGENCY_CALL, FUTURE_FUSION, HERO_SIGNAL, MIRACLE_FUSION, NEOS, OVERSOUL, PRISMA, REINFORCEMENT, STRATOS, WARRIOR_RETURNING};

const GRAND_MOLE: u32 = 80344569;
const AQUA_DOLPHIN: u32 = 17955766;
const GLOW_MOSS: u32 = 17732278;
const DARK_PANTHER: u32 = 43237273;
const HUMMINGBIRD: u32 = 54959865;
const FLARE_SCARAB: u32 = 89621922;
const MARINE_DOLPHIN: u32 = 78734254;
const TWINKLE_MOSS: u32 = 13857930;
const SPACIANS: [u32; 6] = [GRAND_MOLE, AQUA_DOLPHIN, GLOW_MOSS, DARK_PANTHER, HUMMINGBIRD, FLARE_SCARAB];
const GRAND_NEOS: u32 = 48996569;
const GLOW_NEOS: u32 = 85507811;
const DARK_NEOS: u32 = 28677304;
const AIR_NEOS: u32 = 11502550;
const FLARE_NEOS: u32 = 81566151;
const AQUA_NEOS: u32 = 55171412;
const MARINE_NEOS: u32 = 5128859;
const CHAOS_NEOS: u32 = 17032740;
const MAGMA_NEOS: u32 = 78512663;
const STORM_NEOS: u32 = 49352945;
const NEO_SPACE: u32 = 42015635;
const PATHFINDER: u32 = 19594506;
const INSTANT_NEO_SPACE: u32 = 11913700;
const NEX: u32 = 81913510;
const COMMON_SOUL: u32 = 14772491;
const CROSS_PORTER: u32 = 73146473;
const SUPERVISE: u32 = 95750695;
const CONTACT_OUT: u32 = 69270537;
const CONVERT_CONTACT: u32 = 82639107;
const WRATH_OF_NEOS: u32 = 52098461;
const REVERSE_OF_NEOS: u32 = 18302224;
const ANCIENT_RULES: u32 = 10667321;
const SUMMONERS_ART: u32 = 79816536;
const FOOLISH_BURIAL: u32 = 81439173;
const NECROSHADE: u32 = 89252153;
const BLADE_KNIGHT: u32 = 39507162;

/// The Neo-Spacians a Contact Fusion lists beside Neos.
fn partners(code: u32) -> &'static [u32] {
    match code {
        GRAND_NEOS => &[GRAND_MOLE],
        GLOW_NEOS => &[GLOW_MOSS],
        DARK_NEOS => &[DARK_PANTHER],
        AIR_NEOS => &[HUMMINGBIRD],
        FLARE_NEOS => &[FLARE_SCARAB],
        AQUA_NEOS => &[AQUA_DOLPHIN],
        MARINE_NEOS => &[MARINE_DOLPHIN],
        CHAOS_NEOS => &[DARK_PANTHER, GLOW_MOSS],
        MAGMA_NEOS => &[FLARE_SCARAB, GRAND_MOLE],
        STORM_NEOS => &[HUMMINGBIRD, AQUA_DOLPHIN],
        _ => &[],
    }
}

fn spacian(code: u32) -> bool {
    SPACIANS.contains(&code) || matches!(code, MARINE_DOLPHIN | TWINKLE_MOSS)
}

fn up<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).collect()
}

fn extra(ctx: &Ctx) -> Vec<u32> {
    let mut codes: Vec<u32> = ctx.pile(ctx.me, Location::Extra).iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).collect();
    codes.sort_unstable();
    codes.dedup();
    codes
}

#[derive(Clone, Default)]
pub struct Pilot {
    hero: heroes::Pilot,
    /// The name Prisma is to take, and the turn it was decided.
    name: Option<(u32, u32)>,
    /// Alius was Summoned again or wears Supervise: he is Neos.
    risen: bool,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

impl Pilot {
    /// Has Prisma taken this name this turn?
    fn prisma_is(&self, t: &Turn, code: u32) -> bool {
        self.name == Some((code, t.ctx.obs.turn)) && t.memory.activated.iter().any(|c| t.ctx.canonical(*c) == PRISMA) && t.ctx.face_up_on_field(t.ctx.me, PRISMA)
    }

    /// Prisma stands and can still take a name.
    fn prisma_free(t: &Turn) -> bool {
        t.ctx.face_up_on_field(t.ctx.me, PRISMA) && !t.memory.activated.iter().any(|c| t.ctx.canonical(*c) == PRISMA)
    }

    /// Alius bears the name of Neos.
    fn alius_is_neos(&self, ctx: &Ctx) -> bool {
        ctx.face_up_on_field(ctx.me, ALIUS) && (self.risen || ctx.face_up_on_field(ctx.me, SUPERVISE))
    }

    fn neos_stands(&self, t: &Turn) -> bool {
        t.ctx.face_up_on_field(t.ctx.me, NEOS) || self.prisma_is(t, NEOS) || self.alius_is_neos(&t.ctx)
    }

    /// Neos stands or can within this turn, without the Normal Summon.
    fn neos_near(&self, t: &Turn) -> bool {
        let ctx = &t.ctx;
        self.neos_stands(t)
            || Self::prisma_free(t)
            || (ctx.face_up_on_field(ctx.me, ALIUS) && ctx.in_hand(SUPERVISE))
            || (ctx.in_hand(OVERSOUL) && ctx.count_in(ctx.me, Location::Graveyard, NEOS) > 0)
            || (ctx.in_hand(ANCIENT_RULES) && ctx.in_hand(NEOS))
    }

    fn stays(ctx: &Ctx, code: u32) -> bool {
        code == MARINE_NEOS || ctx.face_up_on_field(ctx.me, NEO_SPACE) || ctx.face_up_on_field(ctx.opp, NEO_SPACE) || ctx.in_hand(NEO_SPACE) || ctx.in_hand(INSTANT_NEO_SPACE)
            || (ctx.in_hand(PATHFINDER) && !ctx.in_hand(NEO_SPACE))
    }

    /// What a Contact Fusion does this turn, and what stays of it, in ATK,
    /// before what its materials cost.
    fn contact_gain(ctx: &Ctx, code: u32) -> f64 {
        let theirs = ctx.monsters(ctx.opp);
        let best = theirs.iter().map(|c| ctx.threat(c)).max().unwrap_or(0) as f64;
        let wall = battle::wall(ctx) as f64;
        let backrow = (ctx.spell_traps(ctx.opp).len() + ctx.spell_traps(ctx.me).len()) as f64;
        let hand = ctx.hand_size(ctx.me) as f64;
        let space = if ctx.face_up_on_field(ctx.me, NEO_SPACE) || ctx.in_hand(NEO_SPACE) { 500.0 } else { 0.0 };
        let printed = ctx.data(code).attack as f64 + space;
        let (attack, effect) = match code {
            GRAND_NEOS => (printed, 0.8 * best),
            GLOW_NEOS if best > 0.0 => (printed, 0.9 * best - if theirs.len() == 1 { 0.6 * printed } else { 0.0 }),
            DARK_NEOS => (printed, if theirs.iter().any(|c| c.position.face_up && ctx.view_data(c).is(types::EFFECT)) { 300.0 } else { 0.0 }),
            AIR_NEOS => (printed + (ctx.opp_lp() - ctx.my_lp()).max(0) as f64, 0.0),
            FLARE_NEOS => (printed + 400.0 * backrow, 0.0),
            AQUA_NEOS => (printed, if ctx.hand_size(ctx.opp) > 0 && hand >= 2.0 { 400.0 } else { 0.0 }),
            MARINE_NEOS => (printed, if ctx.hand_size(ctx.opp) > 0 { 900.0 } else { 200.0 }),
            CHAOS_NEOS => (printed, 600.0 * theirs.len() as f64),
            MAGMA_NEOS => (printed + 400.0 * (backrow + (theirs.len() + ctx.monsters(ctx.me).len()) as f64 - 2.0), 300.0),
            STORM_NEOS => (printed, 700.0 * (ctx.spell_traps(ctx.opp).len() as f64 - ctx.spell_traps(ctx.me).len() as f64)),
            _ => (printed, 0.0),
        };
        let strikes = ctx.main1() && ctx.obs.turn > 1;
        // After Grand Neos has sent the biggest back, the next one stands.
        let mut stats: Vec<i32> = theirs.iter().map(|c| ctx.battle_stat(c)).collect();
        stats.sort_unstable();
        if matches!(code, GRAND_NEOS | GLOW_NEOS) {
            stats.pop();
        }
        let left = stats.last().copied().unwrap_or(0) as f64;
        let out = ctx.in_hand(CONTACT_OUT) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, CONTACT_OUT));
        let body = if Self::stays(ctx, code) {
            attack + 300.0
        } else if strikes {
            0.6 * attack + if out { 1300.0 } else { 0.0 }
        } else if out {
            600.0
        } else {
            -800.0
        };
        let wins = if attack > left && attack > wall.min(left + 1.0) { 300.0 } else { -500.0 };
        body + effect + wins
    }

    /// The Contact Fusion's worth with the bodies it takes off the field.
    fn contact_worth(&self, t: &Turn, code: u32) -> f64 {
        let ctx = &t.ctx;
        let share = if ctx.main1() && ctx.obs.turn > 1 { 0.7 } else { 0.6 };
        let bodies = up(ctx);
        let neos = bodies.iter().filter(|c| ctx.is(c, NEOS) || ctx.is(c, PRISMA) || ctx.is(c, ALIUS)).map(|c| c.attack).min().unwrap_or(2000) as f64;
        let others: f64 = partners(code).iter().map(|p| bodies.iter().find(|c| ctx.is(c, *p)).map_or(700, |c| c.attack.min(1700)) as f64).sum();
        // Supervise puts another Normal Monster down when Alius leaves.
        let supervised = if ctx.face_up_on_field(ctx.me, SUPERVISE) && ctx.graveyard(ctx.me).iter().any(|c| heroes::elemental(ctx, c.code.unwrap_or(0)) && ctx.data(c.code.unwrap_or(0)).level >= 4) { 1200.0 } else { 0.0 };
        Self::contact_gain(ctx, code) + supervised - share * (neos + others)
    }

    /// The Neo-Spacian that would make the best Fusion now.
    fn wanted_partner(&self, ctx: &Ctx, among: impl Fn(u32) -> bool) -> Option<(u32, f64)> {
        extra(ctx)
            .into_iter()
            .filter(|code| partners(code.to_owned()).len() == 1)
            .map(|code| (partners(code)[0], Self::contact_gain(ctx, code)))
            .filter(|(partner, _)| among(*partner))
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// What they would lose by Wrath of Neos over what we would.
    fn wrath_gain(ctx: &Ctx) -> f64 {
        let theirs = ctx.swept_strength(WRATH_OF_NEOS) as f64 + 800.0 * ctx.spell_traps(ctx.opp).len() as f64;
        let ours: f64 = ctx.monsters(ctx.me).iter().map(|c| c.attack.max(700) as f64).sum::<f64>() + 700.0 * ctx.spell_traps(ctx.me).len() as f64;
        theirs - ours
    }

    /// Which name Prisma should take now.
    fn prisma_name(&self, t: &Turn) -> u32 {
        let ctx = &t.ctx;
        let field: Vec<u32> = up(ctx).iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).collect();
        let stands = field.contains(&NEOS) || self.alius_is_neos(ctx);
        let partner = field.iter().any(|c| spacian(*c));
        if stands && !partner {
            let held = ctx.hand_codes();
            if let Some((code, _)) = self.wanted_partner(ctx, |p| !held.contains(&p) || held.len() > 3) {
                return code;
            }
        }
        NEOS
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        match (choice.kind, code) {
            (ChoiceKind::Activate, WRATH_OF_NEOS) => Self::wrath_gain(ctx) < 1500.0,
            (ChoiceKind::Activate, CONTACT_OUT | REVERSE_OF_NEOS) => ctx.my_turn() && ctx.main1(),
            // Neo Space for whoever it lifts or keeps.
            (ChoiceKind::Activate, PATHFINDER) => ctx.in_hand(NEO_SPACE) || ctx.face_up_on_field(ctx.me, NEO_SPACE) || !(self.neos_stands(t) || up(ctx).iter().any(|c| ctx.view_data(c).is_extra() && !partners(ctx.canonical(c.code.unwrap_or(0))).is_empty())),
            (ChoiceKind::Activate, NEX) => !self.neos_near(t),
            (ChoiceKind::Activate, COMMON_SOUL) => !self.neos_near(t),
            (ChoiceKind::Activate, SUPERVISE) => !(ctx.face_up_on_field(ctx.me, NEO_SPACE) || up(ctx).iter().any(|c| c.code.map_or(false, |k| spacian(ctx.canonical(k)))) || Self::prisma_free(t) || (ctx.in_hand(WRATH_OF_NEOS) && Self::wrath_gain(ctx) > 1500.0) || ctx.count_in(ctx.me, Location::Graveyard, NEOS) > 0),
            (ChoiceKind::Activate, CROSS_PORTER) if choice.at().map_or(false, |at| at.location == Location::MonsterZone) => !ctx.hand_codes().iter().any(|c| spacian(ctx.canonical(*c))),
            _ => self.hero.leaves(t, choice),
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            PRISMA => 2100,
            GRAND_NEOS | GLOW_NEOS | MARINE_NEOS => 3000,
            GRAND_MOLE => 1700,
            NEO_SPACE => 1500,
            CONTACT_OUT => 1400,
            SUPERVISE | COMMON_SOUL => 1100,
            NEX | INSTANT_NEO_SPACE | REVERSE_OF_NEOS => 900,
            WRATH_OF_NEOS | ANCIENT_RULES => 1700,
            OVERSOUL => 1600,
            PATHFINDER => 1500,
            _ => return self.hero.value(ctx, code),
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if !ctx.face_up_on_field(ctx.me, ALIUS) {
            self.risen = false;
        }
        for code in [CONVERT_CONTACT, SUMMONERS_ART, ANCIENT_RULES, FOOLISH_BURIAL] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        // Searches first, then the Summon that searches.
        for code in [FUTURE_FUSION, EMERGENCY_CALL, REINFORCEMENT] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        let wrath = t.activate(WRATH_OF_NEOS).is_some() || (ctx.in_hand(WRATH_OF_NEOS) && Self::wrath_gain(&ctx) >= 1500.0);
        // Everything goes, then the Normal Summon attacks alone.
        if wrath && self.neos_stands(t) {
            if let Some(i) = t.activate(WRATH_OF_NEOS) {
                return t.pick(i);
            }
        }
        if wrath && !self.neos_stands(t) {
            if let Some(i) = t.activate_from(PRISMA, Location::MonsterZone) {
                self.name = Some((NEOS, ctx.obs.turn));
                return t.pick(i);
            }
            if let Some(i) = t.activate_from(SUPERVISE, Location::Hand) {
                self.risen = true;
                return t.pick(i);
            }
        }
        if let Some(i) = t.find(ChoiceKind::NormalSummon, Some(STRATOS), Some(Location::Hand)) {
            return t.pick(i);
        }
        // Neos back from the Graveyard is the best attacker there is.
        if ctx.count_in(ctx.me, Location::Graveyard, NEOS) > 0 {
            if let Some(i) = t.activate_from(OVERSOUL, Location::Hand) {
                return t.pick(i);
            }
        }
        let field: Vec<u32> = up(&ctx).iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).collect();
        let partner = field.iter().any(|c| spacian(*c));
        let held = ctx.hand_codes().into_iter().map(|c| ctx.canonical(c)).any(spacian);
        // Neo Space before whatever it lifts and keeps.
        if self.neos_near(t) || field.iter().any(|c| !partners(*c).is_empty()) {
            for code in [NEO_SPACE, PATHFINDER] {
                if let Some(i) = t.activate_from(code, Location::Hand) {
                    return t.pick(i);
                }
            }
        }
        // Cross Porter trades himself for the one in the hand and fetches the
        // next, Neos or no Neos.
        if held {
            if let Some(i) = t.activate_from(CROSS_PORTER, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        // The Neo-Spacian comes down beside a Neos.
        if self.neos_near(t) && !partner {
            let worth = extra(&ctx)
                .into_iter()
                .filter(|code| partners(*code).iter().all(|p| ctx.in_hand(*p)) && !partners(*code).is_empty())
                .map(|code| self.contact_worth(t, code))
                .fold(f64::MIN, f64::max);
            if worth > 0.0 {
                if let Some(i) = t.activate_from(CROSS_PORTER, Location::MonsterZone) {
                    return t.pick(i);
                }
                if let Some(i) = t.activate_from(COMMON_SOUL, Location::Hand) {
                    let on = up(&ctx).into_iter().max_by_key(|c| c.attack).map(|c| c.at);
                    return t.pick_targeting(i, on.into_iter().collect());
                }
                if held && ctx.in_hand(CROSS_PORTER) {
                    if let Some(i) = t.find(ChoiceKind::NormalSummon, Some(CROSS_PORTER), Some(Location::Hand)) {
                        return t.pick(i);
                    }
                }
                let best = extra(&ctx)
                    .into_iter()
                    .filter(|code| partners(*code).len() == 1 && ctx.in_hand(partners(*code)[0]))
                    .max_by(|a, b| self.contact_worth(t, *a).total_cmp(&self.contact_worth(t, *b)));
                if let Some(i) = best.and_then(|code| t.find(ChoiceKind::NormalSummon, Some(partners(code)[0]), Some(Location::Hand))) {
                    return t.pick(i);
                }
            }
        }
        if partner && self.neos_near(t) && field.contains(&AQUA_DOLPHIN) {
            if let Some(i) = t.activate(NEX) {
                return t.pick(i);
            }
        }
        // Prisma takes the name that is missing, or sends Neos where he can
        // be fetched from; under Neo Space she is 500 stronger for it.
        if let Some(i) = t.activate_from(PRISMA, Location::MonsterZone) {
            self.name = Some((self.prisma_name(t), ctx.obs.turn));
            return t.pick(i);
        }
        if (partner || Self::prisma_free(t)) && ctx.face_up_on_field(ctx.me, ALIUS) && !self.neos_stands(t) {
            if let Some(i) = t.activate_from(SUPERVISE, Location::Hand) {
                self.risen = true;
                return t.pick(i);
            }
            if partner {
                if let Some(i) = t.find(ChoiceKind::NormalSummon, Some(ALIUS), Some(Location::MonsterZone)) {
                    self.risen = true;
                    return t.pick(i);
                }
            }
        }
        // The Fusion itself.
        let best = t
            .choices()
            .filter(|(i, c)| c.kind == ChoiceKind::SpecialSummon && c.at().map(|a| a.location) == Some(Location::Extra) && t.fresh(*i))
            .filter_map(|(i, c)| c.code().map(|code| (i, ctx.canonical(code))))
            .filter(|(_, code)| !partners(*code).is_empty())
            .map(|(i, code)| (i, self.contact_worth(t, code)))
            .filter(|(_, worth)| *worth > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((i, _)) = best {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(INSTANT_NEO_SPACE, Location::Hand) {
            return t.pick(i);
        }
        // Their effects, once a turn.
        for code in [GRAND_NEOS, GLOW_NEOS, DARK_NEOS] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                let target = ctx
                    .monsters(ctx.opp)
                    .into_iter()
                    .chain(ctx.spell_traps(ctx.opp).into_iter().filter(|_| code == GLOW_NEOS))
                    .filter(|c| (c.position.face_up || code == GRAND_NEOS) && ctx.reaches(c, code, true, code == GLOW_NEOS))
                    .max_by_key(|c| ctx.threat(c));
                if let Some(target) = target {
                    return t.pick_targeting(i, vec![target.at]);
                }
            }
        }
        for code in [MARINE_NEOS, STORM_NEOS] {
            if code == MARINE_NEOS || ctx.spell_traps(ctx.opp).len() > ctx.spell_traps(ctx.me).len() {
                if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                    return t.pick(i);
                }
            }
        }
        // Before the End Phase takes the Fusion back, its materials come out.
        if !ctx.main1() && !Self::stays(&ctx, 0) {
            if let Some(i) = t.activate(CONTACT_OUT) {
                return t.pick(i);
            }
        }
        let picked = self.hero.main_phase(t);
        if let Some(i) = picked {
            if t.choice(i).kind == ChoiceKind::NormalSummon && t.choice(i).at().map(|a| a.location) == Some(Location::MonsterZone) {
                self.risen = true;
            }
        }
        picked
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate(CONTACT_OUT) {
            // The Fusion has attacked: those it was made of attack too.
            let done = up(&ctx).iter().any(|c| c.code.map_or(false, |k| !partners(ctx.canonical(k)).is_empty()) && heroes::spent(&ctx, c));
            let rest = up(&ctx).iter().any(|c| ctx.can_attack(c));
            let strikes = ctx.monsters(ctx.opp).is_empty() || battle::wall(&ctx) < 2500;
            if done && !rest && strikes && ctx.free_monster_zones(ctx.me) >= 1 {
                return t.pick(i);
            }
        }
        self.hero.battle(t)
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let normal = choice.kind == ChoiceKind::NormalSummon;
        let wall = battle::wall(&ctx);
        Some(match code {
            PRISMA if normal => Some(if ctx.face_up_on_field(ctx.me, PRISMA) { 1700.0 } else { 2300.0 }),
            PRISMA if ctx.count_in(ctx.me, Location::Hand, ALIUS) > 0 => None,
            // Again on the field: only when nobody else is there to Summon.
            ALIUS if normal && choice.at().map(|a| a.location) == Some(Location::MonsterZone) => Some(if ctx.in_hand(WRATH_OF_NEOS) && Self::wrath_gain(&ctx) > 1500.0 { 5000.0 } else { 300.0 }),
            GRAND_MOLE if normal && (wall > ctx.my_best_attack() || ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.view_data(c).is_extra())) && !ctx.monsters(ctx.opp).is_empty() => Some(2500.0),
            GRAND_MOLE if normal && !ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0 && ctx.view_data(c).attack >= 1500) => Some(900.0),
            GRAND_MOLE => None,
            CROSS_PORTER if normal => {
                let mole = ctx.in_hand(GRAND_MOLE) && !ctx.monsters(ctx.opp).is_empty();
                let held = ctx.hand_codes().into_iter().any(|c| spacian(ctx.canonical(c)));
                held.then_some(if mole { 2050.0 } else { 1300.0 })
            }
            CROSS_PORTER => Some(500.0),
            BLADE_KNIGHT if normal && ctx.hand_size(ctx.me) <= 2 => Some(2000.0),
            _ => return self.hero.summon_score(t, choice),
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let code = t.ctx.canonical(choice.code()?);
        if !partners(code).is_empty() && choice.at().map(|a| a.location) == Some(Location::Extra) {
            return Some(self.contact_worth(t, code) > 0.0);
        }
        self.hero.special_summon(t, choice)
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        self.hero.attack_outcome(ctx, attacker, target)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        Some(match code {
            CROSS_PORTER | REVERSE_OF_NEOS | SUPERVISE | INSTANT_NEO_SPACE | GRAND_MOLE => Response::new(110.0),
            CONTACT_OUT => {
                // The Fusion they aim at, or that is about to fall, leaves.
                let fusion = |at: &CardRef| at.controller == ctx.me && ctx.card(*at).and_then(|c| c.code).map_or(false, |c| !partners(ctx.canonical(c)).is_empty());
                let aimed = ctx.obs.chain.last().map_or(false, |l| l.controller == ctx.opp && l.targets.iter().any(fusion));
                let struck = ctx.incoming_attack().map_or(false, |(a, b)| b.map_or(false, |b| fusion(&b.at) && a.attack >= ctx.battle_stat(b)));
                if aimed || struck { Response::new(90.0) } else { Response::no() }
            }
            _ => return self.hero.chain(t, index),
        })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let mine = member.at.controller == ctx.me;
        let code = ctx.canonical(member.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let name = self.name.filter(|n| n.1 == ctx.obs.turn).map_or(NEOS, |n| n.0);
        if mine && source == Some(PRISMA) {
            if member.at.location == Location::Extra {
                let lists = if name == NEOS { !partners(code).is_empty() } else { partners(code).contains(&name) };
                return Some(if lists { 9000.0 - partners(code).len() as f64 } else if ctx.data(code).in_set(0x9) { 100.0 } else { 0.0 });
            }
            if member.at.location == Location::Deck {
                return Some(if code == name { 9000.0 } else if code == NEOS { 5000.0 } else { ctx.data(code).attack as f64 });
            }
        }
        if !mine {
            return self.hero.select(t, member);
        }
        let hint = t.decision.hint;
        let held = ctx.hand_codes().iter().filter(|c| ctx.canonical(**c) == code).count() as f64;
        match (hint, source) {
            (Hint::AddToHand, Some(EMERGENCY_CALL | REINFORCEMENT | STRATOS)) | (Hint::AddToHand | Hint::Target, Some(WARRIOR_RETURNING)) => Some(match code {
                STRATOS => 6000.0,
                _ if ctx.data(code).is_extra() => -1000.0,
                NEOS if ctx.in_hand(ANCIENT_RULES) => 4500.0 - 2000.0 * held,
                PRISMA => 3300.0 - 1000.0 * held - if ctx.face_up_on_field(ctx.me, PRISMA) { 900.0 } else { 0.0 },
                CROSS_PORTER if self.neos_near(t) && ctx.hand_codes().iter().any(|c| spacian(ctx.canonical(*c))) => 3500.0,
                ALIUS => 2300.0 - 700.0 * held,
                _ => heroes::search_score(&ctx, code) - 400.0,
            }),
            (Hint::AddToHand, Some(CROSS_PORTER)) => Some(1000.0 - 1500.0 * held + match code {
                GRAND_MOLE => 2000.0,
                _ => self.wanted_partner(&ctx, |p| p == code).map_or(0.0, |w| w.1 / 3.0),
            }),
            // The Neo-Spacian from the hand that fuses best.
            (Hint::SpecialSummon, Some(CROSS_PORTER | COMMON_SOUL)) => Some(match code {
                _ if self.neos_near(t) => self.wanted_partner(&ctx, |p| p == code).map_or(0.0, |w| w.1 + 3000.0),
                // Without Neos the Mole, who sends back whatever he fights.
                GRAND_MOLE => 2500.0,
                _ => ctx.data(code).attack as f64,
            }),
            (Hint::ToGraveyard | Hint::Release, Some(CROSS_PORTER)) if member.at.location == Location::MonsterZone => Some(match code {
                CROSS_PORTER => 3000.0,
                PRISMA | NEOS => -4000.0,
                _ => -(ctx.card(member.at).map_or(0, |c| c.attack) as f64),
            }),
            (Hint::SpecialSummon, Some(HERO_SIGNAL)) => Some(match code {
                STRATOS => 6000.0,
                PRISMA => 2200.0,
                _ => ctx.data(code).attack as f64,
            }),
            (Hint::SpecialSummon | Hint::Target, Some(OVERSOUL | SUPERVISE)) => Some(ctx.data(code).attack as f64),
            (Hint::Discard, _) | (Hint::ToGraveyard, _) if member.at.location == Location::Hand => Some(match code {
                NEOS if !ctx.in_hand(ANCIENT_RULES) => 500.0,
                NECROSHADE => 300.0,
                _ if spacian(code) && code != GRAND_MOLE => -300.0,
                NEX | INSTANT_NEO_SPACE => -500.0,
                _ => return heroes::discard_score(&ctx, code),
            }),
            (Hint::ToGraveyard, Some(FOOLISH_BURIAL)) => Some(match code {
                NEOS if ctx.count_in(ctx.me, Location::Graveyard, NEOS) == 0 => 5000.0,
                NECROSHADE if ctx.in_hand(NEOS) => 6000.0,
                _ => 0.0,
            }),
            // Back into the Deck for the Fusion: the smallest body first.
            (Hint::ToDeck, _) if member.at.location == Location::MonsterZone => Some(-(ctx.card(member.at).map_or(0, |c| c.attack) as f64)),
            _ => self.hero.select(t, member),
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        self.hero.option(t)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        match t.ctx.canonical(code) {
            // In the hand it answers nothing, but it works in our Battle Phase.
            CONTACT_OUT => Some(!t.ctx.main1() && up(&t.ctx).iter().any(|c| c.code.map_or(false, |k| !partners(t.ctx.canonical(k)).is_empty()))),
            MIRACLE_FUSION => Some(false),
            _ => self.hero.set_spell_trap(t, code),
        }
    }
}
