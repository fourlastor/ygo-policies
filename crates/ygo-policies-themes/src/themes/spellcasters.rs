//! The `spellcasters` theme: 1900 ATK Spellcasters whose Spells remove what
//! stands before them.
//!
//! What the deck wants: a Spellcaster face-up at all times, for each of its
//! cards asks for one. Magical Dimension turns the smallest, or the one that
//! is lost anyway, into the biggest of the hand and destroys a monster;
//! Magician's Circle answers our own attack with a second attacker; the
//! recruits of Apprentice Magician hold the first turns.
//!
//! dark-magician and dark-paladin: who counts Spells comes down before the
//! Spells are played, and three of them are a Dark Magician or a Buster
//! Blader out of the Deck; Dark Magic Attack goes before the attack, Dark
//! Paladin negates while a card is there to pay with, and De-Fusion splits
//! him after his attack.
//! citadel: Magical Citadel of Endymion before every other Spell; a Tuner and
//! the Fusion Monster of Instant Fusion are Arcanite Magician, whose counters
//! are two cards of theirs, and Miracle Synchro Fusion uses him once more.
//! charmers: a Charmer waits Set for a monster of her Attribute, or is turned
//! by Book of Taiyou the same turn; what she takes attacks and then pays.
use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{staples, tactics};

const RANSHIN: u32 = 58324930;
const ANCIENT: u32 = 10667321;
const ANTI_SPELL: u32 = 53112492;
const APPRENTICE: u32 = 9156135;
const ARCANE: u32 = 40048324;
const ARCANITE: u32 = 31924889;
const ASSAULT: u32 = 14553285;
const ASSAULT_MODE: u32 = 80280737;
const AUSSA: u32 = 37970940;
const BIRTHRIGHT: u32 = 35539880;
const PRINCESS: u32 = 28348537;
const TAIYOU: u32 = 38699854;
const BREAKER: u32 = 71413901;
const BUSTER: u32 = 78193831;
const COMMAND: u32 = 72630549;
const COSMO: u32 = 38999506;
const CRUSADER: u32 = 73853830;
const SEER: u32 = 82099401;
const TRANSPLANT: u32 = 56769674;
const DARK_ELF: u32 = 21417692;
const MAGIC_ATTACK: u32 = 2314238;
const CURTAIN: u32 = 99789342;
const MAGICIAN: u32 = 46986414;
const GIRL: u32 = 38033121;
const PALADIN: u32 = 98502113;
const DE_FUSION: u32 = 95286165;
const DHARC: u32 = 19327348;
const PRISMA: u32 = 89312388;
const EMBLEM: u32 = 6390406;
const ENDYMION: u32 = 40732515;
const EXPLOSIVE: u32 = 33413279;
const FAMILIAR: [u32; 4] = [31887905, 68881649, 4376658, 31764353];
const FREQUENCY: u32 = 62154416;
const FUTURE: u32 = 77565204;
const GEMINI: u32 = 69140098;
const INSTANT: u32 = 1845204;
const KAMION: u32 = 41544074;
const KING: u32 = 79109599;
const KYCOO: u32 = 88240808;
const LYNA: u32 = 73318863;
const CITADEL: u32 = 39910367;
const DIMENSION: u32 = 28553439;
const EXEMPLAR: u32 = 6061630;
const CIRCLE: u32 = 50755;
const VALKYRIA: u32 = 80304126;
const MAGIDOG: u32 = 47929865;
const MIRACLE: u32 = 36484016;
const MUSICIAN: u32 = 56907389;
const NIGHTS_END: u32 = 36107810;
const VINDICTIVE: u32 = 45141844;
const POLY: u32 = 24094653;
const COMMANDER: u32 = 21454943;
const RIVALRY: u32 = 90846359;
const VILLAGE: u32 = 68462976;
const SKILLED_DARK: u32 = 73752131;
const SKILLED_WHITE: u32 = 46363422;
const SORCIERE: u32 = 36405256;
const GRASP: u32 = 75014062;
const MONK: u32 = 423585;
const ART: u32 = 79816536;
const SUPREME: u32 = 21113684;
const TEMPEST: u32 = 63101919;
const TERRAFORMING: u32 = 73628505;
const KNIVES: u32 = 63391643;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |code| ctx.canonical(code))
}

fn extra_value(code: u32) -> Option<i32> {
    Some(match code {
        44508094 => 2800, // Stardust Dragon
        50321796 => 2700, // Brionac
        26593852 => 2500, // Catastor
        43385557 => 2400, // Magical Android
        73580471 => 2000, // Black Rose Dragon
        _ => return None,
    })
}

/// The field changed under our attack: not into what it does not beat.
fn declined(ctx: &Ctx, m: &Member) -> Option<f64> {
    let (attacker, target) = (ctx.battle_attacker()?, ctx.card(m.at)?);
    let beaten = matches!(tactics::default_outcome(ctx, attacker, target, 0), Outcome::Win { .. });
    (attacker.at.controller == ctx.me && !beaten).then_some(-1000.0)
}

fn caster(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).race & races::SPELLCASTER != 0
}

/// Monsters these decks play: any other on our side is borrowed.
fn ours(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).race & races::SPELLCASTER != 0 || matches!(code, BUSTER | KING | PRISMA | COMMANDER) || extra_value(code).is_some()
}

fn charm(code: u32) -> Option<u32> {
    Some(match code {
        AUSSA => attributes::EARTH,
        DHARC => attributes::DARK,
        LYNA => attributes::LIGHT,
        _ => return None,
    })
}

/// What this Charmer would take.
fn charmed<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    let attribute = charm(code)?;
    let all = ctx.face_up_on_field(ctx.me, TRANSPLANT);
    ctx.monsters(ctx.opp)
        .into_iter()
        .filter(|c| c.position.face_up && (all || ctx.view_data(c).attribute & attribute != 0) && ctx.reaches(c, code, true, false))
        .max_by_key(|c| ctx.threat(c))
        .filter(|c| ctx.threat(c) >= 1200)
}

fn counters(ctx: &Ctx, code: u32) -> u32 {
    ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me)).filter(|c| c.position.face_up && ctx.is(c, code)).map(|c| c.counters).sum()
}

/// Counters that are not the strength of one of our monsters.
fn spare_counters(ctx: &Ctx) -> u32 {
    [CITADEL, EXEMPLAR, FREQUENCY, SKILLED_WHITE, TEMPEST].iter().map(|c| counters(ctx, *c)).sum()
}

fn spells(ctx: &Ctx) -> usize {
    ctx.hand().iter().filter(|c| ctx.view_data(c).is_spell()).count()
}

/// ATK of the biggest Spellcaster of the hand that wants a Tribute.
fn biggest(ctx: &Ctx) -> i32 {
    ctx.hand().iter().filter(|c| caster(ctx, c) && ctx.view_data(c).level >= 5).map(|c| ctx.view_data(c).attack).max().unwrap_or(0)
}

/// Their card most worth destroying.
fn aim(ctx: &Ctx, by: u32) -> Option<(i32, CardRef)> {
    let monsters = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, by, true, true)).map(|c| (ctx.threat(c), c.at));
    let others = ctx.spell_traps(ctx.opp).into_iter().filter(|c| ctx.reaches(c, by, true, true)).map(|c| (if c.position.face_up { ctx.threat(c) } else { 1600 }, c.at));
    monsters.chain(others).max_by_key(|(worth, _)| *worth)
}

fn tuner(code: u32) -> bool {
    matches!(code, ARCANE | FREQUENCY | NIGHTS_END | COMMANDER)
}

impl Pilot {
    /// Our monster that pays for Magical Dimension or a Tribute Summon: the
    /// borrowed one, then the one that is worth least where it stands.
    fn payer<'a>(&self, ctx: &Ctx<'a>) -> Option<(i32, &'a CardView)> {
        ctx.monsters(ctx.me)
            .into_iter()
            .filter(|c| !ctx.is(c, MONK))
            .map(|c| (self.price(ctx, c), c))
            .min_by_key(|(price, _)| *price)
    }

    fn price(&self, ctx: &Ctx, card: &CardView) -> i32 {
        let code = code_of(ctx, card);
        if !ours(ctx, code) || matches!(code, MUSICIAN | KAMION) {
            return 0;
        }
        match code {
            SEER | VINDICTIVE | APPRENTICE if card.position.face_up => 300,
            ARCANITE if card.counters == 0 => 500,
            SUPREME if card.counters == 0 => 900,
            _ if charm(code).is_some() && !ctx.monsters(ctx.me).iter().any(|c| !ours(ctx, code_of(ctx, c))) => 600,
            _ => value(self, ctx, None, Some(card)),
        }
    }

    /// Level that Magical Exemplar raises.
    fn raised(ctx: &Ctx) -> Option<u32> {
        let held = counters(ctx, EXEMPLAR);
        let lies: Vec<u32> = ctx.hand().into_iter().chain(ctx.graveyard(ctx.me)).filter(|c| caster(ctx, c) && !ctx.view_data(c).is_extra()).map(|c| code_of(ctx, c)).filter(|c| (1..=held).contains(&ctx.data(*c).level)).collect();
        if lies.iter().any(|c| tuner(*c) && ctx.data(*c).level == 2) && !ctx.monsters(ctx.me).iter().any(|c| tuner(code_of(ctx, c))) {
            return Some(2);
        }
        lies.iter().filter(|c| ctx.data(**c).attack >= 1500).max_by_key(|c| ctx.data(**c).attack).map(|c| ctx.data(*c).level)
    }

    /// A counter we place ourselves: a card of theirs under Arcanite
    /// Magician, else where it is kept.
    fn counted(ctx: &Ctx) -> Option<CardRef> {
        let rank = |card: &CardView| match code_of(ctx, card) {
            ARCANITE | SUPREME => 100,
            BREAKER if card.counters == 0 && !ctx.spell_traps(ctx.opp).is_empty() => 95,
            CITADEL => 90,
            SKILLED_DARK | SKILLED_WHITE if card.counters < 3 => 85,
            EXEMPLAR => 80,
            TEMPEST => 50,
            _ => 0,
        };
        ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me)).filter(|c| c.position.face_up).map(|c| (rank(c), c.at)).filter(|(r, _)| *r > 0).max_by_key(|(r, _)| *r).map(|(_, at)| at)
    }

    /// Is this all a Tuner of this Level needs for a Synchro Monster here?
    fn tunes(ctx: &Ctx, code: u32) -> bool {
        let level = ctx.data(code).level;
        let partner = |l: u32| ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && caster(ctx, c) && !ctx.view_data(c).is_tuner() && ctx.view_data(c).level == l && !matches!(code_of(ctx, c), SKILLED_DARK | SKILLED_WHITE if c.counters >= 2));
        partner(7 - level) || (level == 2 && partner(4)) || ctx.in_hand(INSTANT) && ctx.my_lp() > 1000
    }

    fn thrown(&self, ctx: &Ctx, code: u32) -> f64 {
        let twin = ctx.count_in(ctx.me, Location::Hand, code) > 1;
        let up = ctx.face_up_on_field(ctx.me, code);
        match code {
            CITADEL | VILLAGE | TERRAFORMING if up || twin || ctx.face_up_on_field(ctx.me, CITADEL) || ctx.face_up_on_field(ctx.me, VILLAGE) => 3000.0,
            MAGICIAN | BUSTER => 600.0,
            ART | EMBLEM => 500.0,
            _ if twin => 400.0,
            _ => -f64::from(value(self, ctx, Some(code), None)),
        }
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            PALADIN => 3700,
            SUPREME => 3500,
            ARCANITE => 3300,
            ASSAULT => 3400,
            ENDYMION => 3000,
            COSMO => 2900,
            MAGICIAN => 2700,
            PRINCESS => 2800,
            SORCIERE => 2600,
            BUSTER => 2600,
            EXPLOSIVE => 2600,
            TEMPEST => 2300,
            COMMAND => 2400,
            GIRL => 2100,
            MUSICIAN | KAMION => 150,
            EXEMPLAR | CRUSADER | BREAKER => 2000,
            SKILLED_DARK => 2000,
            SKILLED_WHITE | VALKYRIA | GEMINI | DARK_ELF | KYCOO => 1900,
            RANSHIN => 1800,
            PRISMA => 1700,
            MONK | COMMANDER => 1600,
            VINDICTIVE => 1500,
            ARCANE | NIGHTS_END => 1400,
            AUSSA | DHARC | LYNA => 1300,
            APPRENTICE | SEER | FREQUENCY => 1200,
            KING => 1300,
            CITADEL => 2400,
            VILLAGE => 2300,
            DIMENSION => if biggest(ctx) > 0 { 2300 } else { 1300 },
            CIRCLE => 1700,
            INSTANT => 1700,
            _ => return extra_value(code),
        })
    }

    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = c.code().map(|code| ctx.canonical(code)) else { return false };
        let Some(at) = c.at() else { return false };
        if at.controller != ctx.me {
            return false;
        }
        let hand = at.location == Location::Hand;
        let idle = t.planning();
        let (field, act) = (ctx.face_up_on_field(ctx.me, CITADEL) || ctx.face_up_on_field(ctx.me, VILLAGE), c.kind == ChoiceKind::Activate);
        match code {
            CITADEL | VILLAGE if hand && c.kind != ChoiceKind::NormalSummon => field,
            TERRAFORMING => field || ctx.in_hand(CITADEL) || ctx.in_hand(VILLAGE),
            INSTANT if act => !ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && matches!(ctx.view_data(c).level, 2 | 3) && tuner(code_of(&ctx, c))),
            // While his counters are cards of theirs he is worth more as he is.
            MIRACLE if act => ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, ARCANITE) && c.counters > 0),
            CURTAIN if act => {
                let wins = ctx.monsters(ctx.opp).is_empty() && ctx.opp_lp() <= 2500 + ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum::<i32>();
                !(wins || ctx.my_lp() >= 6000 && ctx.opp_best_attack() < 2500 && ctx.monsters(ctx.me).len() < 2)
            }
            MONK if act && idle => spells(&ctx) < 2,
            TAIYOU if act => !ctx.monsters(ctx.me).iter().any(|c| !c.position.face_up && match code_of(&ctx, c) {
                VINDICTIVE => !ctx.monsters(ctx.opp).is_empty(),
                SEER => true,
                own => charmed(&ctx, own).is_some(),
            }),
            // What the Charmer took attacks first.
            _ if FAMILIAR.contains(&code) && c.kind == ChoiceKind::SpecialSummon => {
                t.has(ChoiceKind::EnterBattle) || !ctx.monsters(ctx.me).iter().any(|c| !ours(&ctx, code_of(&ctx, c)))
            }
            DARK_ELF if c.kind == ChoiceKind::Attack => ctx.my_lp() <= 1500,
            DIMENSION if act && idle => true,
            TRANSPLANT if act && idle => true,
            KING if act => {
                let has = |code: u32| ctx.in_hand(code) || ctx.face_up_on_field(ctx.me, code);
                let kings = ctx.count_in(ctx.me, Location::Hand, KING);
                ctx.in_hand(POLY) || !((has(MAGICIAN) && has(BUSTER)) || (kings > 1 && (has(MAGICIAN) || has(BUSTER))) || (has(PRISMA) && (has(MAGICIAN) || has(BUSTER))))
            }
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Whoever has something to do face-up.
        let flip = t.find_where(|c| {
            c.kind == ChoiceKind::ChangePosition
                && c.at().and_then(|at| ctx.card(at)).map_or(false, |v| !v.position.face_up && match code_of(&ctx, v) {
                    SEER => true,
                    VINDICTIVE => ctx.monsters(ctx.opp).iter().any(|c| ctx.threat(c) >= 1200),
                    code => charmed(&ctx, code).is_some(),
                })
        });
        if let Some(i) = flip {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(CITADEL, Location::Hand) {
            return t.pick(i);
        }
        if ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && caster(&ctx, c)) {
            if let Some(i) = t.activate_from(VILLAGE, Location::Hand) {
                return t.pick(i);
            }
        }
        // Who counts the Spells comes before them.
        if spells(&ctx) >= 2 || (spells(&ctx) == 1 && ctx.opp_best_attack() < 1900) {
            for code in [SKILLED_DARK, EXEMPLAR, SKILLED_WHITE] {
                if ctx.face_up_on_field(ctx.me, code) || (code != EXEMPLAR && ctx.count_in(ctx.me, Location::Deck, code) == 99) {
                    continue;
                }
                if let Some(i) = t.find(ChoiceKind::NormalSummon, Some(code), Some(Location::Hand)) {
                    return t.pick(i);
                }
            }
        }
        for code in [SKILLED_DARK, SKILLED_WHITE] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        for code in [KING, POLY, FUTURE, TERRAFORMING, ART, EMBLEM, ANCIENT, CURTAIN, MIRACLE, INSTANT] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(PRISMA, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(GRASP) {
            if let Some(at) = Self::counted(&ctx) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if !ctx.spell_traps(ctx.opp).is_empty() {
            if let Some(i) = t.activate(MAGIC_ATTACK) {
                return t.pick(i);
            }
        }
        // Sets a Charmer free in the turn she was Set.
        if let Some(i) = t.activate(TAIYOU) {
            let who = ctx.monsters(ctx.me).into_iter().filter(|c| !c.position.face_up).max_by_key(|c| match code_of(&ctx, c) {
                VINDICTIVE => 2000,
                SEER => 100,
                code => charmed(&ctx, code).map_or(0, |v| 500 + ctx.threat(v)),
            });
            if let Some(who) = who {
                return t.pick_targeting(i, vec![who.at]);
            }
        }
        if let Some(i) = t.activate_from(ASSAULT, Location::MonsterZone) {
            if ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len() >= 2 {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(EXPLOSIVE, Location::MonsterZone) {
            let target = ctx.spell_traps(ctx.opp).into_iter().max_by_key(|c| if c.position.face_up { ctx.threat(c) } else { 1600 });
            if let Some(target) = target {
                return t.pick_targeting(i, vec![target.at]);
            }
        }
        if let Some(i) = t.activate_from(ARCANITE, Location::MonsterZone) {
            if let Some((worth, at)) = aim(&ctx, ARCANITE) {
                if worth >= 1000 {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        if let Some(i) = t.activate_from(SUPREME, Location::MonsterZone) {
            let worth = aim(&ctx, SUPREME).map_or(0, |(worth, _)| worth);
            if spare_counters(&ctx) > 0 || worth >= 2300 {
                return t.pick(i);
            }
        }
        if let Some((worth, at)) = aim(&ctx, ENDYMION) {
            if worth >= 1500 {
                if let Some(i) = t.activate_from(ENDYMION, Location::MonsterZone) {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        if let Some(i) = t.activate_from(TEMPEST, Location::MonsterZone) {
            let all = ctx.monsters(ctx.me).iter().chain(ctx.spell_traps(ctx.me).iter()).map(|c| c.counters as i32).sum::<i32>();
            if (all + ctx.hand_size(ctx.me) as i32) * 500 >= ctx.opp_lp() {
                return t.pick(i);
            }
        }
        if Self::raised(&ctx).is_some() && ctx.free_monster_zones(ctx.me) > 0 {
            if let Some(i) = t.activate_from(EXEMPLAR, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(MONK, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(KNIVES) {
            let best = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, KNIVES, true, true)).max_by_key(|c| ctx.threat(c));
            if let Some(best) = best {
                let alone = ctx.monsters(ctx.opp).len() == 1 && t.has(ChoiceKind::EnterBattle);
                if ctx.threat(best) >= 1800 || alone {
                    return t.pick_targeting(i, vec![best.at]);
                }
            }
        }
        // The smallest for the biggest, and one of theirs with it.
        let dimension = t.find_where(|c| c.kind == ChoiceKind::Activate && c.code() == Some(DIMENSION));
        if dimension.is_none() {
            return None;
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = t.activate(BIRTHRIGHT) {
            let best = ctx.graveyard(ctx.me).into_iter().filter(|c| matches!(code_of(&ctx, c), MAGICIAN | COSMO | GEMINI | CRUSADER)).max_by_key(|c| ctx.view_data(c).attack);
            if let Some(best) = best {
                if ctx.view_data(best).attack >= 1900 {
                    return t.pick_targeting(i, vec![best.at]);
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        let battle = t.has(ChoiceKind::EnterBattle);
        let threat = ctx.opp_best_attack();
        let food = self.payer(&ctx).map_or(9999, |(price, _)| price);
        let theirs = !ctx.monsters(ctx.opp).is_empty();
        Some(match (c.kind, code) {
            (ChoiceKind::NormalSummon, PRINCESS) => (food <= 2100).then_some(3600.0),
            (ChoiceKind::NormalSummon, COMMAND) => (food <= 1500 || threat >= 1900 && food < 2100).then_some(3000.0),
            (ChoiceKind::NormalSummon, GIRL) => (food <= 1300 && threat < 2000).then_some(2500.0),
            (ChoiceKind::NormalSummon, _) if tuner(code) && Self::tunes(&ctx, code) => Some(3800.0),
            (ChoiceKind::NormalSummon, ARCANE | FREQUENCY | NIGHTS_END) if theirs || !battle => None,
            (ChoiceKind::NormalSummon, SKILLED_DARK) => Some(2100.0 + 200.0 * spells(&ctx) as f64),
            (ChoiceKind::NormalSummon, SKILLED_WHITE | EXEMPLAR) if threat < 1900 => Some(1900.0 + 200.0 * spells(&ctx) as f64),
            (ChoiceKind::NormalSummon, PRISMA) if ctx.in_hand(POLY) || ctx.in_hand(KNIVES) || ctx.in_hand(MAGIC_ATTACK) => Some(2900.0),
            // Two of them and nobody attacks.
            (ChoiceKind::NormalSummon, VALKYRIA) if ctx.face_up_on_field(ctx.me, VALKYRIA) => Some(3300.0),
            (ChoiceKind::NormalSummon, MONK) => (spells(&ctx) >= 2).then_some(2800.0),
            (ChoiceKind::SetMonster, AUSSA | DHARC | LYNA) if charmed(&ctx, code).is_some() => Some(if ctx.in_hand(TAIYOU) { 3700.0 } else { 2400.0 }),
            (ChoiceKind::SetMonster, AUSSA | DHARC | LYNA) => Some(700.0),
            (ChoiceKind::SetMonster, VINDICTIVE) if theirs => Some(if ctx.in_hand(TAIYOU) && threat >= 1500 { 3500.0 } else if threat >= 1900 { 2500.0 } else { 1700.0 }),
            (ChoiceKind::SetMonster, APPRENTICE) => Some(if threat >= 1900 || !battle { 2350.0 } else { 1650.0 }),
            (ChoiceKind::SetMonster, SEER) => Some(1600.0),
            (ChoiceKind::NormalSummon, AUSSA | DHARC | LYNA | VINDICTIVE | APPRENTICE | SEER | KING) => None,
            _ => return None,
        })
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(i);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        Some(match code {
            APPRENTICE if at.location != Location::Graveyard => match Self::counted(&ctx) {
                Some(target) => Response::targeting(130.0, vec![target]),
                None => Response::no(),
            },
            APPRENTICE | ENDYMION | SORCIERE | AUSSA | DHARC | LYNA | VINDICTIVE | SEER | KYCOO | NIGHTS_END | ARCANE | MAGIDOG | ASSAULT | RANSHIN => Response::new(130.0),
            DIMENSION => {
                if biggest(&ctx) == 0 {
                    return Some(Response::no());
                }
                // Out from under what destroys it, or in place of the one attacked.
                let lost = ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.is(c, MONK)).find(|c| t.hostile_top().matches(|link| staples::doomed(&ctx, link, c.at)));
                if let Some(lost) = lost {
                    return Some(Response::targeting(110.0, vec![lost.at]));
                }
                if let Some((attacker, Some(target))) = ctx.incoming_attack() {
                    if ctx.attack_hurts(attacker, Some(target)) && !ctx.is(target, MONK) {
                        return Some(Response::targeting(95.0, vec![target.at]));
                    }
                }
                // In our own Main Phase: a body for a bigger one.
                let (price, payer) = self.payer(&ctx)?;
                let gain = biggest(&ctx) - price + ctx.monsters(ctx.opp).iter().map(|c| ctx.threat(c)).max().unwrap_or(0);
                if ctx.my_turn() && !t.hostile_top().matches(|_| true) && !ctx.monsters(ctx.opp).is_empty() && gain >= 1500 && ctx.main1() {
                    Response::targeting(60.0, vec![payer.at])
                } else {
                    Response::no()
                }
            }
            CIRCLE => {
                // Theirs come too: not against a Deck of Spellcasters.
                let known = ctx.monsters(ctx.opp).into_iter().chain(ctx.graveyard(ctx.opp)).any(|c| caster(&ctx, c));
                if ctx.my_turn() && !known && ctx.free_monster_zones(ctx.me) > 0 { Response::new(70.0) } else { Response::no() }
            }
            BIRTHRIGHT => {
                let best = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).is(types::NORMAL) || ctx.is(c, CRUSADER)).max_by_key(|c| ctx.view_data(c).attack);
                let late = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
                let open = ctx.monsters(ctx.me).is_empty() && matches!(ctx.incoming_attack(), Some((_, None)));
                match best {
                    Some(best) if ctx.view_data(best).attack >= 1900 && (late || open || ctx.my_turn()) => Response::targeting(75.0, vec![best.at]),
                    _ => Response::no(),
                }
            }
            PALADIN => {
                let spell = t.hostile_top().matches(|link| ctx.data(link.code).is_spell());
                if spell && ctx.hand_size(ctx.me) > 0 { Response::new(105.0) } else { Response::no() }
            }
            DE_FUSION => {
                let paladin = ctx.monsters(ctx.me).into_iter().find(|c| ctx.is(c, PALADIN));
                let Some(paladin) = paladin else { return Some(Response::no()) };
                let whole = ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, MAGICIAN)) && ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, BUSTER));
                let lost = t.hostile_top().matches(|link| staples::doomed(&ctx, link, paladin.at));
                let hit = ctx.my_turn() && ctx.phase() != Some(Phase::Main1) && paladin.battles > 0 && ctx.monsters(ctx.opp).is_empty();
                if whole && (lost || hit) { Response::targeting(110.0, vec![paladin.at]) } else { Response::no() }
            }
            ASSAULT_MODE => {
                let spent = ctx.monsters(ctx.me).into_iter().find(|c| ctx.is(c, ARCANITE));
                let Some(spent) = spent else { return Some(Response::no()) };
                let lost = t.hostile_top().matches(|link| staples::doomed(&ctx, link, spent.at)) || matches!(ctx.incoming_attack(), Some((a, Some(b))) if b.at == spent.at && ctx.attack_hurts(a, Some(b)));
                let cards = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
                if lost { Response::new(112.0) } else if cards >= 2 && spent.counters == 0 { Response::new(80.0) } else { Response::no() }
            }
            RIVALRY => {
                let kinds: std::collections::BTreeSet<u32> = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).map(|c| ctx.view_data(c).race).collect();
                let whole = ctx.monsters(ctx.me).iter().all(|c| caster(&ctx, c));
                if whole && !kinds.is_empty() && !kinds.contains(&races::SPELLCASTER) { Response::new(if kinds.len() > 1 { 95.0 } else { 50.0 }) } else { Response::no() }
            }
            ANTI_SPELL => {
                let harm = t.hostile_top().matches(|link| ctx.data(link.code).is_spell() && ctx.monsters(ctx.me).iter().any(|c| staples::doomed(&ctx, link, c.at)));
                if harm { Response::new(104.0) } else { return None }
            }
            TRANSPLANT => {
                // Everything becomes what the Charmer takes.
                let waits = ctx.monsters(ctx.me).into_iter().any(|c| !c.position.face_up && charm(code_of(&ctx, c)).is_some() && charmed(&ctx, code_of(&ctx, c)).is_none());
                let worth = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.threat(c) >= 1600);
                if waits && worth && !ctx.my_turn() && ctx.phase() == Some(Phase::End) { Response::new(60.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(m.code?);
        let by = t.memory.last_activated.map(|c| ctx.canonical(c)).unwrap_or(0);
        let mine = m.at.controller == ctx.me;
        let hint = t.decision.hint;
        let data = ctx.data(code);
        let has = |code: u32| ctx.in_hand(code) || ctx.face_up_on_field(ctx.me, code);
        if hint == Hint::AttackTarget && !mine {
            return declined(&ctx, m);
        }
        if !mine {
            return None;
        }
        let strong = ctx.monsters(ctx.opp).iter().any(|c| ctx.threat(c) >= 1500);
        match (hint, m.at.location) {
            (Hint::SpecialSummon, Location::Deck) if by == APPRENTICE => Some(match code {
                VINDICTIVE if strong => 3000.0,
                APPRENTICE => 2500.0,
                VINDICTIVE => 2400.0,
                SEER => 2300.0,
                _ => 1000.0,
            }),
            (Hint::SpecialSummon, Location::Deck) if by == CIRCLE => Some(match code {
                VALKYRIA if ctx.face_up_on_field(ctx.me, VALKYRIA) && !ctx.monsters(ctx.opp).is_empty() => 2600.0,
                GIRL => 2500.0,
                DARK_ELF if ctx.my_lp() <= 2000 => 500.0,
                SKILLED_DARK => 2000.0,
                _ => f64::from(data.attack),
            }),
            (Hint::SpecialSummon, Location::Deck) if by == MONK => Some(match code {
                PRISMA if ctx.in_hand(POLY) => 3000.0,
                SKILLED_DARK => 2200.0,
                _ => f64::from(data.attack),
            }),
            (Hint::SpecialSummon, Location::Extra) if by == INSTANT => {
                let level = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && ctx.view_data(c).is_tuner()).map(|c| ctx.view_data(c).level).max().unwrap_or(2);
                Some(if data.level + level == 7 { 3000.0 } else { 1000.0 })
            }
            (Hint::SpecialSummon, Location::Hand | Location::Graveyard) if by == EXEMPLAR => Some(if tuner(code) { 3000.0 } else { f64::from(data.attack) }),
            (Hint::SpecialSummon, Location::Hand) => Some(f64::from(data.attack) + if data.level >= 5 { 1000.0 } else { 0.0 }),
            (Hint::AddToHand, _) => Some(match code {
                MAGICIAN if by == ART => if ctx.in_hand(KNIVES) || ctx.in_hand(MAGIC_ATTACK) || ctx.in_hand(POLY) { 3000.0 } else { 2000.0 },
                COSMO if by == ART => if ctx.in_hand(COSMO) { 1000.0 } else { 2500.0 },
                VILLAGE | CITADEL => if has(code) { 100.0 } else { 3200.0 },
                DIMENSION if biggest(&ctx) > 0 => 3000.0,
                INSTANT => 2900.0,
                PRINCESS | SORCIERE if ctx.in_hand(DIMENSION) => 2900.0,
                _ => f64::from(value(self, &ctx, Some(code), None)) - if ctx.in_hand(code) { 500.0 } else { 0.0 },
            }),
            (Hint::Release | Hint::Tribute, Location::MonsterZone) => {
                let card = ctx.card(m.at)?;
                Some(-f64::from(self.price(&ctx, card)))
            }
            (Hint::Discard, Location::Hand) => Some(self.thrown(&ctx, code)),
            (Hint::ToGraveyard, Location::Deck) if by == PRISMA => {
                // The half that is missing; Dark Magician's name serves two Spells.
                Some(match code {
                    MAGICIAN if ctx.in_hand(KNIVES) || ctx.in_hand(MAGIC_ATTACK) || has(BUSTER) => 3000.0,
                    BUSTER if has(MAGICIAN) => 2900.0,
                    MAGICIAN => 2000.0,
                    _ => 1000.0,
                })
            }
            (Hint::FusionMaterial | Hint::Banish, place) => Some(match place {
                Location::Graveyard => 3000.0 - f64::from(data.attack) / 10.0 - if matches!(code, MAGICIAN | ENDYMION) { 800.0 } else { 0.0 },
                Location::Hand => 2000.0 + match code { MAGICIAN | BUSTER => 500.0, _ => 0.0 },
                _ => match ctx.card(m.at) {
                    Some(card) => 1500.0 - f64::from(self.price(&ctx, card)),
                    None => 0.0,
                },
            }),
            (Hint::SynchroMaterial, _) => Some(-f64::from(data.attack.max(data.defense)) - if data.is(types::SYNCHRO) { 2000.0 } else { 0.0 } + if matches!(code, MUSICIAN | KAMION) { 5000.0 } else { 0.0 }),
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        match t.decision.subject.map(|c| t.ctx.canonical(c))? {
            CITADEL | GRASP | KYCOO => Some(true),
            DIMENSION => Some(!t.ctx.monsters(t.ctx.opp).is_empty()),
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        if t.memory.last_activated.map(|c| ctx.canonical(c)) != Some(SUPREME) {
            return None;
        }
        // The first destroys, the second draws.
        let destroy = aim(&ctx, SUPREME).map_or(false, |(worth, _)| worth >= 1500);
        let mut options = t.choices().filter(|(_, c)| c.kind == ChoiceKind::Option).map(|(i, _)| i);
        if destroy { options.next() } else { options.last() }
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        match t.memory.last_activated.map(|c| ctx.canonical(c))? {
            EXEMPLAR => {
                let level = Self::raised(&ctx)?;
                t.find_where(|c| c.description == u64::from(level))
            }
            TRANSPLANT => {
                let who = ctx.monsters(ctx.me).into_iter().find_map(|c| charm(code_of(&ctx, c)))?;
                t.find_where(|c| c.description == u64::from(who))
            }
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        matches!(t.ctx.canonical(code), MONK | MUSICIAN | KAMION).then_some(Position::FACE_UP_DEFENSE)
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        (ctx.canonical(c.code()?) == 73580471).then(|| ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 1800)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        match t.ctx.canonical(code) {
            DIMENSION => Some(biggest(&t.ctx) > 0),
            DE_FUSION => Some(false),
            _ => None,
        }
    }
}
