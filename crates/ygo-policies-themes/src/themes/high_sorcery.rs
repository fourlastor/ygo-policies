//! The `high-sorcery` theme: Level 4 Spellcasters who hold the field until a
//! big one comes for nothing.
//!
//! What the deck wants: Skilled Dark Magician face-up before our Spells are
//! played, for three of them are Dark Magician, who attacks at once; Magician's
//! Circle when we attack; Magical Dimension, which Tributes who has done his
//! work, brings the biggest of the hand and destroys a monster. So who counts
//! the Spells is Summoned first, and Spells that only fetch the next one wait
//! for him.
//!
//! archmage: Chaos Sorcerer and Delg may not attack when they act: those two
//! are the Tributes for Sorcerer of Dark Magic.
//! eradicator: with Dark Magician on the field first what needs him (Dark Magic
//! Attack, Thousand Knives), then Dark Eradicator Warlock for him, then every
//! Normal Spell for 1000 damage.
//! ten-counters: the Citadel, then all the Spells; Armor Exe only with counters
//! to eat; Endymion for six, the cannon for ten.
//! tricky: The Tricky for a card that wants to be discarded, a Tuner beside him
//! for Arcanite Magician and his two shots.
use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{staples, tactics};

const SKILLED: u32 = 73752131;
const VALKYRIA: u32 = 80304126;
const APPRENTICE: u32 = 9156135;
const VINDICTIVE: u32 = 45141844;
const BREAKER: u32 = 71413901;
const DEFENDER: u32 = 2525268;
const GEMINI: u32 = 69140098;
const MAGICIAN: u32 = 46986414;
const GIRL: u32 = 38033121;
const CHAOS: u32 = 9596126;
const DELG: u32 = 85718645;
const COMMAND: u32 = 72630549;
const SORCERER: u32 = 88619463;
const RAPID: u32 = 6337436;
const WARLOCK: u32 = 29436665;
const CANNON_SOLDIER: u32 = 79875176;
const EXE: u32 = 7180418;
const EXEMPLAR: u32 = 6061630;
const ENDYMION: u32 = 40732515;
const ALCHEMIST: u32 = 78121572;
const TRICKY: u32 = 14778250;
const WITCH: u32 = 17720747;
const NIGHTS_END: u32 = 36107810;
const DANDYLION: u32 = 15341821;
const PLAGUE: u32 = 33420078;
const MONK: u32 = 423585;
const ARCANITE: u32 = 31924889;
const EXPLOSIVE: u32 = 33413279;
const TEMPEST: u32 = 63101919;

const TABLE: u32 = 89997728;
const ART: u32 = 79816536;
const ANCIENT: u32 = 10667321;
const STONE: u32 = 13604200;
const MAGIC_ATTACK: u32 = 2314238;
const KNIVES: u32 = 63391643;
const WAVE: u32 = 87880531;
const DIMENSION: u32 = 28553439;
const CITADEL: u32 = 39910367;
const TERRAFORMING: u32 = 73628505;
const GRASP: u32 = 75014062;
const GATHER: u32 = 7512044;
const CANNON: u32 = 32062913;
const ARCANE: u32 = 17896384;
const TRICKY_FOUR: u32 = 75622824;
const DOUBLE: u32 = 24096228;
const DARK_HOLE: u32 = 53129443;
const SMASHING: u32 = 97169186;
const REBORN: u32 = 83764718;
const TYPHOON: u32 = 5318639;
const STORM: u32 = 19613556;
const ALLURE: u32 = 1475311;
const DUALITY: u32 = 98645731;

const CIRCLE: u32 = 50755;
const RESTORING: u32 = 68334074;
const LEAGUE: u32 = 73872164;
const ENLIGHTENMENT: u32 = 57274196;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |code| ctx.canonical(code))
}

fn caster(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).race & races::SPELLCASTER != 0
}

fn mine<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me)).filter(|c| c.position.face_up && ctx.is(c, code)).max_by_key(|c| c.counters)
}

fn counters(ctx: &Ctx, code: u32) -> u32 {
    mine(ctx, code).map_or(0, |c| c.counters)
}

/// All the Spell Counters of our side.
fn stock(ctx: &Ctx) -> u32 {
    ctx.monsters(ctx.me).iter().chain(ctx.spell_traps(ctx.me).iter()).map(|c| c.counters).sum()
}

/// Damage a Normal Spell of ours does by being activated.
fn burn(ctx: &Ctx) -> i32 {
    let up = |code: u32| ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && !c.negated && ctx.is(c, code)).count() as i32;
    1000 * up(WARLOCK) + 400 * up(RAPID)
}

/// Somebody of ours gains by each Spell.
fn counting(ctx: &Ctx) -> bool {
    burn(ctx) > 0 || mine(ctx, SKILLED).is_some_and(|c| c.counters < 3) || mine(ctx, EXEMPLAR).is_some() || mine(ctx, CITADEL).is_some()
}

/// Copies of a card still in the Deck, which is not shown to us: what the
/// lists play less what we have seen.
fn left(ctx: &Ctx, code: u32) -> usize {
    let tricky = !ctx.pile(ctx.me, Location::Extra).is_empty();
    let copies = match code {
        GATHER if tricky => 2,
        MAGICIAN | TERRAFORMING => 2,
        _ => 3,
    };
    let places = [Location::Hand, Location::MonsterZone, Location::SpellTrapZone, Location::Graveyard, Location::Banished];
    let seen: usize = places.iter().map(|place| ctx.count_in(ctx.me, *place, code)).sum();
    copies.max(seen) - seen
}

/// Spells of the hand that can be played for their counter alone.
fn free_spells(ctx: &Ctx) -> usize {
    let copies = |code: u32| left(ctx, code);
    let table = if ctx.in_hand(TABLE) { 1 + copies(TABLE) + ctx.count_in(ctx.me, Location::Hand, TABLE) - 1 } else { 0 };
    let once = [(GRASP, 1), (GATHER, copies(GATHER)), (ART, copies(MAGICIAN)), (TERRAFORMING, copies(CITADEL)), (CITADEL, 1), (ANCIENT, 1), (SMASHING, 1), (REBORN, 1), (TYPHOON, 1), (ARCANE, 1)];
    table + once.iter().filter(|(code, live)| *live > 0 && ctx.in_hand(*code)).count()
}

/// The best Spellcaster Magical Dimension could bring.
fn biggest(ctx: &Ctx) -> i32 {
    ctx.hand()
        .iter()
        .filter(|c| caster(ctx, c))
        .map(|c| match code_of(ctx, c) {
            WARLOCK | SORCERER | CHAOS | WITCH => 0,
            // A Synchro Monster with who stays.
            NIGHTS_END if ctx.monsters(ctx.me).len() >= 2 && (partner(ctx, 4) || partner(ctx, 5)) => 2500,
            _ => ctx.view_data(c).attack,
        })
        .filter(|attack| *attack >= 1500)
        .max()
        .unwrap_or(0)
}

/// Their best card that this may aim at and destroy.
fn aim(ctx: &Ctx, by: u32) -> Option<(i32, CardRef)> {
    let rank = |c: &CardView| if c.at.location == Location::SpellTrapZone && !c.position.face_up { 1600 } else { ctx.threat(c) };
    ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, by, true, true)).map(|c| (rank(c), c.at)).max_by_key(|(worth, _)| *worth)
}

/// The field changed under our attack: not into what it does not beat.
fn declined(ctx: &Ctx, m: &Member) -> Option<f64> {
    let (attacker, target) = (ctx.battle_attacker()?, ctx.card(m.at)?);
    let beaten = matches!(tactics::default_outcome(ctx, attacker, target, 0), Outcome::Win { .. });
    (attacker.at.controller == ctx.me && !beaten).then_some(-1000.0)
}

/// A Tuner of ours that is on the field, or none.
fn tuner_up(ctx: &Ctx) -> bool {
    ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner())
}

/// Something that is no Tuner stands here at this Level.
fn partner(ctx: &Ctx, level: u32) -> bool {
    ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && c.level == level && !ctx.view_data(c).is_tuner() && !ctx.view_data(c).is_extra() && !(ctx.is(c, SKILLED) && c.counters >= 2))
}

impl Pilot {
    /// Who is Tributed for Magical Dimension, where it pays: the monster it
    /// destroys and what it brings against who goes.
    fn swapped(&self, ctx: &Ctx) -> Option<(i32, CardRef)> {
        let best = biggest(ctx);
        let threat = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, DIMENSION, false, true)).map(|c| ctx.threat(c)).max()?;
        let (price, payer) = self.payer(ctx)?;
        (best > 0).then_some((best - price + threat, payer.at)).filter(|(gain, _)| *gain >= 1500)
    }

    /// Our monster that is worth least where it stands.
    fn payer<'a>(&self, ctx: &Ctx<'a>) -> Option<(i32, &'a CardView)> {
        ctx.monsters(ctx.me).into_iter().map(|c| (self.price(ctx, c), c)).min_by_key(|(price, _)| *price)
    }

    fn price(&self, ctx: &Ctx, card: &CardView) -> i32 {
        let base = match code_of(ctx, card) {
            VINDICTIVE | APPRENTICE if card.position.face_up => 300,
            CANNON_SOLDIER | ALCHEMIST | DANDYLION => 600,
            ARCANITE if card.counters == 0 => 500,
            SKILLED => 1700 + 400 * card.counters as i32,
            MAGICIAN | GIRL | DELG | CHAOS | COMMAND | ENDYMION => 2300,
            _ if ctx.view_data(card).is(types::TOKEN) => 100,
            _ => value(self, ctx, None, Some(card)),
        };
        // Who cannot attack this turn costs less now.
        let spent = ctx.my_turn() && ctx.main1() && !ctx.can_attack(card) && card.position.face_up;
        base - if spent { 500 } else { 0 }
    }

    /// Where a Spell Counter we place does most.
    fn counted(ctx: &Ctx, more: u32) -> Option<CardRef> {
        let master = ctx.in_hand(ENDYMION) || ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, ENDYMION));
        let rank = |card: &CardView| match code_of(ctx, card) {
            ARCANITE => 100,
            CITADEL if master && card.counters >= 3 => 99,
            SKILLED if card.counters < 3 && card.counters + more >= 3 => 98,
            BREAKER if card.counters == 0 && !ctx.spell_traps(ctx.opp).is_empty() => 96,
            CITADEL => 90,
            EXEMPLAR => 88,
            SKILLED if card.counters < 3 => 85,
            BREAKER | DEFENDER if card.counters == 0 => 60,
            _ => 0,
        };
        ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me)).filter(|c| c.position.face_up).map(|c| (rank(c), c.at)).filter(|(r, _)| *r > 0).max_by_key(|(r, _)| *r).map(|(_, at)| at)
    }

    /// The Level Magical Exemplar raises: what stands best of what she can pay.
    fn raised(ctx: &Ctx) -> Option<u32> {
        let own = counters(ctx, EXEMPLAR);
        let held = own.max(counters(ctx, CITADEL));
        ctx.hand()
            .into_iter()
            .chain(ctx.graveyard(ctx.me))
            .filter(|c| caster(ctx, c) && !ctx.view_data(c).is_extra() && (1..=held).contains(&ctx.view_data(c).level))
            .filter(|c| ctx.view_data(c).attack >= 1600)
            .max_by_key(|c| ctx.view_data(c).attack)
            .map(|c| ctx.view_data(c).level)
    }

    /// The best Spell of his Graveyard for Double Spell.
    fn borrowed(ctx: &Ctx) -> Option<(i32, CardRef)> {
        let ours = ctx.monsters(ctx.me).len();
        let theirs = ctx.monsters(ctx.opp).len();
        let threat = ctx.monsters(ctx.opp).iter().map(|c| ctx.threat(c)).max().unwrap_or(0);
        let fallen = ctx.graveyard(ctx.me).into_iter().chain(ctx.graveyard(ctx.opp)).map(|c| if ctx.view_data(c).is_monster() { ctx.view_data(c).attack } else { 0 }).max().unwrap_or(0);
        ctx.graveyard(ctx.opp)
            .into_iter()
            .map(|c| {
                let worth = match code_of(ctx, c) {
                    REBORN if fallen >= 1900 => 3000,
                    DARK_HOLE if theirs >= ours + 2 || theirs > 0 && ours == 0 => 2800,
                    SMASHING if threat >= 1500 => 2600,
                    STORM if ctx.spell_traps(ctx.opp).len() >= ctx.spell_traps(ctx.me).len() + 1 => 2400,
                    ALLURE => 2300,
                    TYPHOON if !ctx.spell_traps(ctx.opp).is_empty() => 1700,
                    DUALITY => 1500,
                    _ => 0,
                };
                (worth, c.at)
            })
            .max_by_key(|(worth, _)| *worth)
            .filter(|(worth, _)| *worth >= 1700)
    }

    /// How gladly a card of the hand is discarded.
    fn thrown(&self, ctx: &Ctx, code: u32) -> f64 {
        let copies = ctx.count_in(ctx.me, Location::Hand, code);
        match code {
            DANDYLION if ctx.free_monster_zones(ctx.me) >= 2 => 5000.0,
            PLAGUE => 4600.0,
            GATHER if left(ctx, GATHER) == 0 => 4800.0,
            GRASP if left(ctx, GRASP) == 0 && copies > 1 => 4400.0,
            CITADEL | TERRAFORMING if mine(ctx, CITADEL).is_some() || copies > 1 => 4500.0,
            TABLE if left(ctx, TABLE) == 0 && !counting(ctx) => 3000.0,
            GATHER => 2500.0,
            MAGIC_ATTACK | KNIVES | STONE | WAVE if mine(ctx, MAGICIAN).is_none() => 1500.0,
            TRICKY if copies > 1 => 800.0,
            TRICKY_FOUR | ENLIGHTENMENT => 700.0,
            _ => -f64::from(value(self, ctx, Some(code), None)),
        }
    }

    /// Two who can be Tributed for Sorcerer of Dark Magic, and whether he is
    /// worth them.
    fn ascends(&self, ctx: &Ctx) -> bool {
        let mut high: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| caster(ctx, c) && c.level >= 6).collect();
        if high.len() < 2 {
            return false;
        }
        high.sort_by_key(|c| self.price(ctx, c));
        let ready: i32 = high.iter().take(2).filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
        let best = ctx.opp_best_attack();
        ready < 3200 || best >= ctx.my_best_attack() && best < 3200 || !ctx.main1()
    }

    /// Diffusion Wave-Motion: one of ours beats two or more of theirs.
    fn sweeps(ctx: &Ctx) -> Option<CardRef> {
        let theirs = ctx.monsters(ctx.opp);
        let who = ctx.monsters(ctx.me).into_iter().filter(|c| caster(ctx, c) && c.level >= 7 && ctx.can_attack(c)).max_by_key(|c| c.attack)?;
        let beaten = theirs.iter().all(|c| if c.position.face_up { ctx.battle_stat(c) < who.attack } else { ctx.view_data(c).defense.max(1500) < who.attack });
        (theirs.len() >= 2 && beaten && ctx.my_lp() > 1500).then_some(who.at)
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let magician = mine(ctx, MAGICIAN).is_some();
        Some(match code {
            SKILLED => 2100,
            VALKYRIA => 1900,
            GEMINI => 1900,
            BREAKER | EXEMPLAR | DEFENDER => 1950,
            RAPID => 1700,
            APPRENTICE => 1200,
            VINDICTIVE => 1500,
            MAGICIAN => 2600,
            GIRL => 2200,
            CHAOS => 2900,
            DELG => 2400,
            COMMAND => 2500,
            SORCERER => 3200,
            WARLOCK => if magician { 3000 } else { 1200 },
            ENDYMION => 2900,
            EXE => if stock(ctx) >= 2 { 2200 } else { 1000 },
            ALCHEMIST => 1200,
            CANNON_SOLDIER => 900,
            TRICKY => 2100,
            WITCH => 1700,
            NIGHTS_END => 1600,
            PLAGUE => 1400,
            DANDYLION => 900,
            MONK => 1400,
            ARCANITE => 3300,
            EXPLOSIVE => 2700,
            TEMPEST => 2200,
            TABLE => 900,
            ART => 1000,
            ANCIENT => if ctx.in_hand(MAGICIAN) || ctx.in_hand(ART) { 2400 } else { 900 },
            STONE => if mine(ctx, GIRL).is_some() { 2400 } else { 700 },
            MAGIC_ATTACK | KNIVES => if magician { 2300 } else { 800 },
            WAVE => 900,
            DIMENSION => if biggest(ctx) > 0 { 2400 } else { 1000 },
            CITADEL => if mine(ctx, CITADEL).is_some() { 200 } else { 2600 },
            TERRAFORMING => if mine(ctx, CITADEL).is_some() || ctx.in_hand(CITADEL) { 150 } else { 2500 },
            GRASP => 1100,
            GATHER => 900,
            CANNON => if stock(ctx) >= 7 { 2800 } else { 1100 },
            CIRCLE => 1700,
            RESTORING => 900,
            TRICKY_FOUR => 900,
            DOUBLE => 1200,
            ENLIGHTENMENT => 500,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        let Some(at) = choice.at() else { return false };
        if at.controller != ctx.me {
            return false;
        }
        let act = choice.kind == ChoiceKind::Activate;
        let idle = t.planning();
        let theirs = ctx.monsters(ctx.opp).len();
        match code {
            // For the chain, where it answers what they do.
            DIMENSION if act && idle => {
                let walled = ctx.opp_best_attack() >= ctx.my_best_attack() || biggest(&ctx) >= 2300;
                !self.swapped(&ctx).is_some_and(|(gain, _)| gain >= 2300 && walled)
            }
            // They wait for who counts them.
            TABLE if act => {
                let coming = ctx.in_hand(SKILLED) || ctx.in_hand(RAPID);
                let late = ctx.obs.turn >= 7 || ctx.monsters(ctx.me).is_empty() && !ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4);
                !counting(&ctx) && (coming || !late)
            }
            ART if act => !counting(&ctx) && !ctx.in_hand(ANCIENT) && !ctx.in_hand(DIMENSION) && ctx.obs.turn < 7,
            CITADEL if act && at.location == Location::Hand => mine(&ctx, CITADEL).is_some(),
            TERRAFORMING if act => (mine(&ctx, CITADEL).is_some() || ctx.in_hand(CITADEL)) && left(&ctx, CITADEL) == 0,
            CANNON if act => {
                let cards = theirs + ctx.spell_traps(ctx.opp).len();
                cards < 2 && ctx.opp_best_attack() < ctx.my_best_attack()
            }
            WAVE if act => Self::sweeps(&ctx).is_none() && burn(&ctx) < ctx.opp_lp(),
            // A body for 500 damage only when it ends the duel.
            CANNON_SOLDIER if act => 500 * ctx.monsters(ctx.me).len() as i32 + if ctx.main1() { -9000 } else { 0 } < ctx.opp_lp(),
            ARCANE if act && at.location == Location::SpellTrapZone => counters(&ctx, ARCANE) < 2 || self.payer(&ctx).map_or(true, |(price, _)| price > 700 && counters(&ctx, ARCANE) < 3),
            ENDYMION if act && at.location == Location::MonsterZone => aim(&ctx, ENDYMION).map_or(true, |(worth, _)| worth < 1000),
            EXEMPLAR if act => Self::raised(&ctx).is_none() || ctx.free_monster_zones(ctx.me) == 0,
            TRICKY_FOUR if act && idle => {
                let sum = ctx.in_hand(NIGHTS_END) || ctx.in_hand(DELG) || tuner_up(&ctx);
                theirs < 2 || !sum
            }
            DOUBLE if act => Self::borrowed(&ctx).is_none() || !ctx.hand().iter().any(|c| ctx.view_data(c).is_spell() && !ctx.is(c, DOUBLE) && self.thrown(&ctx, code_of(&ctx, c)) > -1400.0),
            // He comes for a discard, and never as a Tribute Summon.
            TRICKY if matches!(choice.kind, ChoiceKind::NormalSummon | ChoiceKind::SetMonster) => true,
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let theirs = ctx.monsters(ctx.opp);
        let threat = ctx.opp_best_attack();
        let flip = t.find_where(|c| {
            c.kind == ChoiceKind::ChangePosition
                && c.at().and_then(|at| ctx.card(at)).is_some_and(|v| {
                    !v.position.face_up
                        && match code_of(&ctx, v) {
                            VINDICTIVE => theirs.iter().any(|c| ctx.threat(c) >= 1200),
                            APPRENTICE => mine(&ctx, SKILLED).is_some_and(|c| c.counters == 2) || mine(&ctx, BREAKER).is_some_and(|c| c.counters == 0) && !ctx.spell_traps(ctx.opp).is_empty(),
                            SKILLED | EXEMPLAR | GEMINI | RAPID => true,
                            _ => false,
                        }
                })
        });
        if let Some(i) = flip {
            return t.pick(i);
        }
        // All of his for none of ours, before anybody is Summoned.
        if ctx.monsters(ctx.me).iter().all(|c| self.price(&ctx, c) <= 700) && (theirs.len() >= 2 || threat >= 2000) {
            if let Some(i) = t.activate(DARK_HOLE) {
                return t.pick(i);
            }
        }
        if mine(&ctx, CITADEL).is_none() {
            if let Some(i) = t.activate_from(CITADEL, Location::Hand).or_else(|| t.activate(TERRAFORMING)) {
                return t.pick(i);
            }
        }
        // Who counts the Spells comes before them.
        let spells = free_spells(&ctx);
        if spells > 0 {
            for code in [SKILLED, EXEMPLAR, RAPID] {
                let wanted = match code {
                    SKILLED => spells >= 2 || threat < 1900,
                    EXEMPLAR => spells >= 2 || threat < 1700,
                    _ => spells >= 2 && !ctx.in_hand(SKILLED) && mine(&ctx, SKILLED).is_none(),
                };
                if mine(&ctx, code).is_some_and(|c| code != SKILLED || c.counters < 3) || !wanted {
                    continue;
                }
                if let Some(i) = t.find(ChoiceKind::NormalSummon, Some(code), Some(Location::Hand)) {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = t.activate_from(SKILLED, Location::MonsterZone) {
            return t.pick(i);
        }
        for code in [ANCIENT, STONE] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        // What needs Dark Magician, then the Warlock in his place.
        if !ctx.spell_traps(ctx.opp).is_empty() {
            if let Some(i) = t.activate(MAGIC_ATTACK) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(KNIVES) {
            let best = theirs.iter().filter(|c| ctx.reaches(c, KNIVES, true, true)).max_by_key(|c| ctx.threat(c));
            if let Some(best) = best {
                let end = burn(&ctx) >= ctx.opp_lp();
                if ctx.threat(best) >= 1500 || theirs.len() == 1 || end {
                    return t.pick_targeting(i, vec![best.at]);
                }
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(WARLOCK), Some(Location::Hand)) {
            return t.pick(i);
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(SORCERER), Some(Location::Hand)) {
            if self.ascends(&ctx) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(CHAOS, Location::MonsterZone) {
            let best = theirs.iter().filter(|c| c.position.face_up && ctx.reaches(c, CHAOS, true, false)).max_by_key(|c| ctx.threat(c));
            let rises = ctx.in_hand(SORCERER) && ctx.monsters(ctx.me).iter().filter(|c| caster(&ctx, c) && c.level >= 6).count() >= 2;
            if let Some(best) = best.filter(|c| ctx.threat(c) >= 1700 || rises || !ctx.main1()) {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        if let Some(i) = t.activate(DIMENSION) {
            if let Some((_, payer)) = self.swapped(&ctx) {
                return t.pick_targeting(i, vec![payer]);
            }
        }
        for code in [TABLE, GATHER, ART, TERRAFORMING, ARCANE, CANNON] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(GRASP) {
            // The Spell itself gives one to those who count.
            if let Some(at) = Self::counted(&ctx, 2) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate_from(ARCANE, Location::SpellTrapZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(ALCHEMIST, Location::MonsterZone) {
            if let Some(at) = Self::counted(&ctx, 1) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        // Six counters, unless the cannon is near and has something to hit.
        let near = ctx.in_hand(CANNON) && stock(&ctx) >= 7 && theirs.len() + ctx.spell_traps(ctx.opp).len() >= 3;
        if !near {
            for place in [Location::Hand, Location::Graveyard] {
                if let Some(i) = t.activate_from(ENDYMION, place).or_else(|| t.find(ChoiceKind::SpecialSummon, Some(ENDYMION), Some(place))) {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = t.activate_from(EXEMPLAR, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(ENDYMION, Location::MonsterZone) {
            if let Some((_, at)) = aim(&ctx, ENDYMION) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        for code in [EXPLOSIVE, ARCANITE] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                let target = if code == ARCANITE { aim(&ctx, ARCANITE) } else { ctx.spell_traps(ctx.opp).into_iter().filter(|c| ctx.reaches(c, code, true, true)).map(|c| (1600.max(ctx.threat(c)), c.at)).max_by_key(|(worth, _)| *worth) };
                if let Some((_, at)) = target.filter(|(worth, _)| *worth >= 1000) {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        if let Some(i) = t.activate(DOUBLE) {
            if let Some((_, at)) = Self::borrowed(&ctx) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate(WAVE) {
            if let Some(at) = Self::sweeps(&ctx) {
                return t.pick_targeting(i, vec![at]);
            }
            return t.pick(i);
        }
        if let Some(i) = t.activate(TRICKY_FOUR) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(MONK, Location::MonsterZone) {
            return t.pick(i);
        }
        // She is not to be alone when she comes.
        if ctx.in_hand(WITCH) && ctx.monsters(ctx.me).is_empty() && ctx.spell_traps(ctx.me).is_empty() && t.find(ChoiceKind::NormalSummon, Some(WITCH), None).is_some() {
            let other = [GEMINI, VALKYRIA, BREAKER].iter().any(|c| ctx.in_hand(*c));
            if !other && !ctx.in_hand(TRICKY) {
                if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::SetSpellTrap) {
                    return t.pick(i);
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        let summon = c.kind == ChoiceKind::NormalSummon;
        let threat = ctx.opp_best_attack();
        let theirs = !ctx.monsters(ctx.opp).is_empty();
        let spells = free_spells(&ctx) as f64;
        let food = self.payer(&ctx).map_or(9999, |(price, _)| price);
        let others = ctx.monsters(ctx.me).len() + ctx.spell_traps(ctx.me).len();
        Some(match code {
            SKILLED if summon => Some(2100.0 + 200.0 * spells),
            EXEMPLAR if summon && threat < 1700 => Some(1900.0 + 200.0 * spells),
            RAPID if summon && (spells >= 2.0 || threat < 1600) => Some(1800.0 + 150.0 * spells),
            VALKYRIA if summon && mine(&ctx, VALKYRIA).is_some() => Some(3300.0),
            EXE if summon => {
                let held = mine(&ctx, EXE).is_some();
                let near = mine(&ctx, CITADEL).is_some() && spells >= 1.0;
                if stock(&ctx) >= if held { 6 } else { 2 } || near && !held { Some(2700.0) } else { None }
            }
            EXE => Some(500.0),
            DEFENDER if summon && !theirs => Some(2250.0),
            APPRENTICE if summon => {
                let skilled = mine(&ctx, SKILLED).is_some_and(|c| c.counters == 2);
                let breaker = mine(&ctx, BREAKER).is_some_and(|c| c.counters == 0) && !ctx.spell_traps(ctx.opp).is_empty();
                (skilled || breaker).then_some(2650.0)
            }
            APPRENTICE => Some(if threat >= 1900 { 2300.0 } else { 1500.0 }),
            VINDICTIVE => if summon { None } else { Some(if theirs { 2400.0 } else { 1600.0 }) },
            ALCHEMIST => if summon && Self::counted(&ctx, 1).is_some() && threat <= 1800 { Some(1600.0) } else { (!summon).then_some(1200.0) },
            CANNON_SOLDIER => if summon { None } else { Some(1000.0) },
            DANDYLION => if summon { None } else { Some(1100.0) },
            WITCH if summon => {
                if partner(&ctx, 4) && !tuner_up(&ctx) {
                    Some(3500.0)
                } else if others > 0 {
                    Some(1750.0)
                } else {
                    None
                }
            }
            NIGHTS_END | PLAGUE if summon => {
                if (partner(&ctx, 5) || partner(&ctx, 4) && threat >= 1900) && !tuner_up(&ctx) {
                    Some(3400.0)
                } else if theirs {
                    None
                } else {
                    Some(1200.0)
                }
            }
            MONK if summon => {
                let spare = ctx.hand().iter().any(|c| ctx.view_data(c).is_spell() && self.thrown(&ctx, code_of(&ctx, c)) > 0.0);
                Some(if spare { 2500.0 } else { 900.0 })
            }
            // One Tribute: for who has done his work, or against what no
            // Level 4 beats.
            DELG | COMMAND | GIRL if summon => {
                let worse = threat >= 1700 && threat < ctx.data(code).attack && food < 2200;
                (food <= 1000 || worse).then_some(2900.0 + f64::from(ctx.data(code).attack) / 20.0)
            }
            MAGICIAN | ENDYMION if summon => (threat >= 2300 && threat < 2700 && food <= 1200).then_some(2850.0),
            MAGICIAN | ENDYMION | DELG | COMMAND | GIRL | WARLOCK => None,
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        Some(match ctx.canonical(c.code()?) {
            SORCERER => self.ascends(&ctx),
            WARLOCK => true,
            TRICKY => {
                let best = ctx.hand().iter().filter(|c| !(ctx.is(c, TRICKY) && ctx.count_in(ctx.me, Location::Hand, TRICKY) == 1)).map(|c| self.thrown(&ctx, code_of(&ctx, c))).fold(f64::MIN, f64::max);
                let tuned = tuner_up(&ctx) || [NIGHTS_END, PLAGUE].iter().any(|c| ctx.in_hand(*c)) && !ctx.obs.summon_used;
                let needed = ctx.monsters(ctx.me).is_empty() || ctx.opp_best_attack() >= ctx.my_best_attack();
                best > 0.0 || best > -1500.0 && (tuned || needed) || best > -2000.0 && ctx.monsters(ctx.me).is_empty() && ctx.obs.summon_used
            }
            _ => return None,
        })
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(i);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let theirs = ctx.monsters(ctx.opp);
        let opening = !ctx.my_turn() && ctx.phase() == Some(Phase::BattleStart);
        Some(match code {
            SORCERER => {
                if t.hostile_top().matches(|_| true) { Response::new(200.0) } else { Response::no() }
            }
            DELG | NIGHTS_END | ENDYMION | WITCH => Response::new(130.0),
            ENLIGHTENMENT => Response::new(90.0),
            APPRENTICE => match Self::counted(&ctx, 1) {
                Some(who) if at.location != Location::Graveyard => Response::targeting(130.0, vec![who]),
                _ => Response::new(130.0),
            },
            RESTORING => {
                let hit = ctx.incoming_attack().is_some_and(|(a, b)| b.is_none() || ctx.attack_hurts(a, b));
                if ctx.my_turn() && ctx.main1() || hit || !ctx.my_turn() && ctx.phase() == Some(Phase::End) { Response::new(80.0) } else { Response::no() }
            }
            CIRCLE => {
                // Theirs come too: not against a Deck of Spellcasters.
                let known = theirs.iter().chain(ctx.graveyard(ctx.opp).iter()).any(|c| caster(&ctx, c));
                if ctx.my_turn() && !known && ctx.free_monster_zones(ctx.me) > 0 { Response::new(70.0) } else { Response::no() }
            }
            TRICKY_FOUR => {
                let tricky = ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, TRICKY))?;
                let lost = t.hostile_top().matches(|link| staples::doomed(&ctx, link, tricky.at));
                let beaten = ctx.incoming_attack().is_some_and(|(a, b)| b.is_some_and(|b| b.at == tricky.at) && ctx.attack_hurts(a, b));
                if theirs.len() >= 2 && (lost || beaten) { Response::new(90.0) } else { Response::no() }
            }
            DIMENSION => {
                if biggest(&ctx) == 0 {
                    return Some(Response::no());
                }
                let lost = ctx.monsters(ctx.me).into_iter().find(|c| t.hostile_top().matches(|link| staples::doomed(&ctx, link, c.at)));
                if let Some(lost) = lost {
                    return Some(Response::targeting(110.0, vec![lost.at]));
                }
                if let Some((attacker, Some(target))) = ctx.incoming_attack() {
                    if ctx.attack_hurts(attacker, Some(target)) {
                        return Some(Response::targeting(95.0, vec![target.at]));
                    }
                }
                let Some((gain, payer)) = self.swapped(&ctx) else { return Some(Response::no()) };
                let calm = ctx.obs.chain.is_empty();
                // A big one is met when it comes: his turn does not end there.
                let big = !ctx.my_turn() && theirs.iter().any(|c| ctx.threat(c) >= 2100) && gain >= 2000;
                if big || calm && (ctx.my_turn() && ctx.main1() && gain >= 2000 || opening) {
                    Response::targeting(60.0, vec![payer])
                } else {
                    Response::no()
                }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(m.code?);
        let by = t.memory.last_activated.map_or(0, |c| ctx.canonical(c));
        let hint = t.decision.hint;
        let data = ctx.data(code);
        let own = m.at.controller == ctx.me;
        if hint == Hint::AttackTarget && !own {
            return declined(&ctx, m);
        }
        if !own {
            return None;
        }
        let strong = ctx.monsters(ctx.opp).iter().any(|c| ctx.threat(c) >= 1500);
        match (hint, m.at.location) {
            // Dark Magician: the one that has no other way first.
            (Hint::SpecialSummon, place) if code == MAGICIAN => Some(match place {
                Location::Hand if by == SKILLED && (ctx.in_hand(ANCIENT) || ctx.in_hand(DIMENSION)) => 1000.0,
                Location::Hand => 3000.0,
                Location::Graveyard => 2500.0,
                _ => 2400.0,
            }),
            (Hint::SpecialSummon, Location::Deck) if by == APPRENTICE => Some(match code {
                VINDICTIVE if strong => 3000.0,
                APPRENTICE => 2500.0,
                VINDICTIVE => 2400.0,
                NIGHTS_END => 2300.0,
                _ => 1000.0,
            }),
            (Hint::SpecialSummon, Location::Deck) if by == CIRCLE => Some(match code {
                VALKYRIA if mine(&ctx, VALKYRIA).is_some() && !ctx.monsters(ctx.opp).is_empty() => 2600.0,
                GIRL => 2500.0,
                TRICKY => 2450.0,
                SKILLED => 2300.0,
                _ => f64::from(data.attack),
            }),
            (Hint::SpecialSummon, Location::Deck) if by == MONK => Some(f64::from(data.attack) + if code == VALKYRIA { 100.0 } else { 0.0 }),
            (Hint::SpecialSummon, Location::Hand | Location::Graveyard) => Some(f64::from(data.attack) + if m.at.location == Location::Hand && data.level >= 5 { 300.0 } else { 0.0 }),
            (Hint::AddToHand, _) => Some(match code {
                TABLE => 3000.0,
                CANNON_SOLDIER => 1000.0,
                CANNON if counters(&ctx, CITADEL) >= 6 => 3000.0,
                REBORN => 2800.0,
                SMASHING if strong => 2700.0,
                CITADEL => if mine(&ctx, CITADEL).is_some() { 100.0 } else { 3200.0 },
                _ => f64::from(value(self, &ctx, Some(code), None)) - if ctx.in_hand(code) { 500.0 } else { 0.0 },
            }),
            (Hint::Release | Hint::Tribute, Location::MonsterZone) => Some(-f64::from(self.price(&ctx, ctx.card(m.at)?))),
            (Hint::Discard, Location::Hand) => Some(self.thrown(&ctx, code)),
            (Hint::ToGraveyard, Location::Hand) if by == DOUBLE => Some(self.thrown(&ctx, code)),
            // For Chaos Sorcerer: who does nothing there.
            (Hint::Banish, Location::Graveyard) => Some(match code {
                MAGICIAN => -3000.0,
                CHAOS | DELG | COMMAND => -1000.0,
                PLAGUE => -1500.0,
                _ => -f64::from(data.attack) / 10.0,
            }),
            (Hint::SynchroMaterial, _) => Some(match code {
                _ if data.is(types::TOKEN) => 500.0,
                SKILLED => -2000.0 - 500.0 * f64::from(counters(&ctx, SKILLED)),
                _ => -f64::from(data.attack.max(data.defense)) - if data.is(types::SYNCHRO) { 2000.0 } else { 0.0 },
            }),
            _ => None,
        }
    }

    fn extra_summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        match ctx.canonical(c.code()?) {
            // Two shots, and what is left of his ATK.
            ARCANITE => {
                let mut worth: Vec<i32> = ctx.monsters(ctx.opp).iter().map(|c| ctx.threat(c)).chain(ctx.spell_traps(ctx.opp).iter().map(|c| if c.position.face_up { ctx.threat(c) } else { 1600 })).collect();
                worth.sort_unstable_by(|a, b| b.cmp(a));
                Some(Some(2000.0 + f64::from(worth.iter().take(2).sum::<i32>()) * 0.6))
            }
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        match t.decision.subject.map(|c| t.ctx.canonical(c))? {
            CITADEL | GRASP | DEFENDER | SORCERER | ENDYMION | ARCANE => Some(true),
            DIMENSION => Some(!t.ctx.monsters(t.ctx.opp).is_empty()),
            _ => None,
        }
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        match t.memory.last_activated.map(|c| ctx.canonical(c))? {
            EXEMPLAR => {
                let level = Self::raised(&ctx)?;
                t.find_where(|c| c.description == u64::from(level))
            }
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            // Who comes in our turn and may attack does.
            MAGICIAN | SORCERER | WARLOCK if ctx.my_turn() && ctx.main1() => Some(Position::FACE_UP_ATTACK),
            DANDYLION | MONK => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            DIMENSION => Some(biggest(&ctx) > 0 || ctx.hand_size(ctx.me) > 5),
            TRICKY_FOUR => Some(mine(&ctx, TRICKY).is_some()),
            RESTORING => Some(true),
            LEAGUE => Some(true),
            GRASP | GATHER | TABLE | ART => Some(false),
            _ => None,
        }
    }
}
