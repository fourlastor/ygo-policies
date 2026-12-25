//! The `apprentices` theme: small Spellcasters who are paid in our Standby
//! Phase, and the locks that keep them alive until then.
//!
//! What the deck wants: a lock over his attackers (Gravity Bind, Level Limit -
//! Area B, Messenger of Peace), then a girl who burns or heals each turn. Before
//! the lock is there the recruiters hold the field, for they have to fall in
//! battle: Apprentice Magician, Mystic Tomato, who is Set unless an attack costs
//! little, and UFO Turtle, who attacks what is bigger. One lock is enough, the next waits until the first is gone.
//!
//! fevers: his own monsters burn him, so they stay; Ojama Trio adds three, and
//! Evil Blast goes on whatever he Special Summons, on Lava Golem too.
//! fire-and-mercy: each gain of Life Points is 500 damage beside Fire Princess;
//! what is Summoned under the lock is what adds most damage a turn.
//! princesses: under the lock only our Level 2 girls attack, with an Equip on
//! one of them; who destroys a Level 5 with the Trial on her grows up.
//! village: no Spell of his while we alone have a Spellcaster; two Valkyrias, or
//! one and Miracle Flipper, leave him nothing to attack.
use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::races;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples::{self, GRAVITY_BIND, LEVEL_LIMIT_AREA_B, MESSENGER_OF_PEACE, MONSTER_REBORN, SWORDS_OF_REVEALING_LIGHT};

const CURRAN: u32 = 46128076;
const PIKERU: u32 = 81383947;
const PRINCESS_CURRAN: u32 = 2316186;
const PRINCESS_PIKERU: u32 = 75917088;
const TRIAL: u32 = 72709014;
const APPRENTICE: u32 = 9156135;
const VINDICTIVE: u32 = 45141844;
const SEER: u32 = 82099401;
const UNHAPPY_GIRL: u32 = 27618634;
const UNHAPPY_MAIDEN: u32 = 51275027;
const WITCH: u32 = 80741828;
const VALKYRIA: u32 = 80304126;
const FLIPPER: u32 = 131182;
const VEILER: u32 = 32391566;
const MAGICAT: u32 = 25531465;
const NIGHTS_END: u32 = 36107810;
const MARIONETTE: u32 = 8034697;
const COMMAND: u32 = 72630549;
const KYCOO: u32 = 88240808;
const BREAKER: u32 = 71413901;
const GEMINI: u32 = 69140098;
const ARCANITE: u32 = 31924889;
const EXPLOSIVE: u32 = 33413279;
const TEMPEST: u32 = 63101919;

const TOMATO: u32 = 83011277;
const TURTLE: u32 = 60806437;
const MARSHMALLON: u32 = 31305911;
const REAPER: u32 = 23205979;
const JAR: u32 = 33508719;
const SANGAN: u32 = 26202165;
const LAVA_GOLEM: u32 = 102380;

const FIRE_PRINCESS: u32 = 64752646;
const SOLAR: u32 = 45985838;
const WAVE_GENERATOR: u32 = 31281980;
const MERMAID: u32 = 85802526;
const LADYBUG: u32 = 87102774;
const MARIE: u32 = 57579381;
const PUPPETEER: u32 = 54098121;

const DARK_ROOM: u32 = 85562745;
const PESTILENCE: u32 = 62472614;
const POTION: u32 = 50152549;
const CLEAR_WATER: u32 = 64801562;
const POISON: u32 = 8842266;
const VILLAGE: u32 = 68462976;
const TERRAFORMING: u32 = 73628505;
const DIMENSION: u32 = 28553439;
const UNITED: u32 = 56747793;
const AXE: u32 = 40619825;

const EVIL_BLAST: u32 = 15684835;
const OJAMA_TRIO: u32 = 29843091;
const WHEEL: u32 = 54704216;
const SPIRIT_BARRIER: u32 = 53239672;
const WISHES: u32 = 35346968;
const HEALER: u32 = 2130625;
const NUTRIENT: u32 = 29389368;
const CIRCLE: u32 = 50755;

const GIRLS: [u32; 2] = [CURRAN, PIKERU];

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

fn up(ctx: &Ctx, code: u32) -> usize {
    ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me)).filter(|c| c.position.face_up && ctx.is(c, code)).count()
}

/// Does this lock hold this monster of theirs?
fn holds(lock: u32, card: &CardView) -> bool {
    match lock {
        GRAVITY_BIND | LEVEL_LIMIT_AREA_B => card.level >= 4,
        MESSENGER_OF_PEACE => card.attack >= 1500,
        SWORDS_OF_REVEALING_LIGHT => true,
        _ => false,
    }
}

const LOCKS: [u32; 4] = [GRAVITY_BIND, LEVEL_LIMIT_AREA_B, MESSENGER_OF_PEACE, SWORDS_OF_REVEALING_LIGHT];

/// Something of ours already keeps it where it is.
fn held(ctx: &Ctx, card: &CardView) -> bool {
    LOCKS.iter().any(|lock| up(ctx, *lock) > 0 && holds(*lock, card))
}

/// Their monsters that may attack next turn, as far as we see.
fn loose<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.attack.max(ctx.view_data(c).attack) > 0 && !held(ctx, c)).collect()
}

fn pressure(ctx: &Ctx) -> i32 {
    loose(ctx).iter().map(|c| c.attack.max(0)).sum()
}

fn lock_stands(ctx: &Ctx) -> bool {
    LOCKS.iter().any(|lock| up(ctx, *lock) > 0)
}

/// A lock lies ready for his next Battle Phase, or stands already.
fn covered(ctx: &Ctx) -> bool {
    lock_stands(ctx) || ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up && ctx.is(c, GRAVITY_BIND)) || LOCKS.iter().any(|lock| ctx.in_hand(*lock))
}

/// Nobody can choose a monster of ours to attack.
fn untouchable(ctx: &Ctx) -> bool {
    up(ctx, VALKYRIA) + up(ctx, FLIPPER) >= 2
}

/// This deck wins by standing behind a lock: all but village, whose Extra Deck
/// begins with Arcanite Magician.
fn stalls(ctx: &Ctx) -> bool {
    !ctx.pile(ctx.me, Location::Extra).iter().any(|c| matches!(code_of(ctx, c), ARCANITE | EXPLOSIVE))
}

/// Copies of a card we have seen: the rest lies in the Deck, which is not
/// shown to us.
fn seen(ctx: &Ctx, code: u32) -> usize {
    let places = [Location::Hand, Location::MonsterZone, Location::SpellTrapZone, Location::Graveyard, Location::Banished];
    places.iter().map(|place| ctx.count_in(ctx.me, *place, code)).sum()
}

/// Gains of Life Points we have in a turn.
fn gains(ctx: &Ctx) -> i32 {
    let once = [WISHES, MERMAID, PIKERU].iter().map(|c| up(ctx, *c)).sum::<usize>();
    let wave = usize::from(up(ctx, WAVE_GENERATOR) > 0 && ctx.monsters(ctx.me).len() > 1);
    let hand = usize::from(ctx.in_hand(LADYBUG));
    let grave = ctx.count_in(ctx.me, Location::Graveyard, MARIE);
    (once + wave + hand + grave) as i32
}

/// What this monster adds to the damage of each turn, face-up.
fn burns(ctx: &Ctx, code: u32) -> i32 {
    let princesses = up(ctx, FIRE_PRINCESS) as i32;
    let each = 500 + 300 * up(ctx, DARK_ROOM) as i32;
    let more = each - 500;
    match code {
        FIRE_PRINCESS => each * gains(ctx) + 250,
        SOLAR => each,
        CURRAN => 300 * ctx.monsters(ctx.opp).len() as i32 + if ctx.monsters(ctx.opp).is_empty() { 0 } else { more },
        PRINCESS_CURRAN => 600 * ctx.monsters(ctx.opp).len() as i32,
        WAVE_GENERATOR => each * princesses + if ctx.monsters(ctx.me).is_empty() { 0 } else { 200 },
        MERMAID => each * princesses + 240,
        PIKERU => each * princesses + 120 * (ctx.monsters(ctx.me).len() as i32 + 1),
        PUPPETEER => each * princesses + 200,
        _ => 0,
    }
}

impl Pilot {
    /// Our monster that is worth least where it stands.
    fn payer<'a>(&self, ctx: &Ctx<'a>) -> Option<(i32, &'a CardView)> {
        ctx.monsters(ctx.me).into_iter().map(|c| (self.price(ctx, c), c)).min_by_key(|(price, _)| *price)
    }

    fn price(&self, ctx: &Ctx, card: &CardView) -> i32 {
        match code_of(ctx, card) {
            SEER | VINDICTIVE | APPRENTICE if card.position.face_up => 300,
            VEILER | FLIPPER | MAGICAT | UNHAPPY_MAIDEN | WITCH => 400,
            ARCANITE if card.counters == 0 => 500,
            _ => value(self, ctx, None, Some(card)),
        }
    }

    /// The girl who carries what we have: she who has an Equip already comes
    /// first.
    fn heroine<'a>(&self, ctx: &Ctx<'a>) -> Option<&'a CardView> {
        ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && GIRLS.contains(&code_of(ctx, c))).max_by_key(|c| (c.attack, ctx.can_attack(c), ctx.is(c, CURRAN)))
    }

    /// ATK of the biggest Spellcaster of the hand.
    fn biggest(ctx: &Ctx) -> i32 {
        ctx.hand().iter().filter(|c| caster(ctx, c)).map(|c| ctx.view_data(c).attack).filter(|attack| *attack >= 1600).max().unwrap_or(0)
    }

    /// What the recruiter brings.
    fn recruit(&self, ctx: &Ctx, code: u32) -> f64 {
        let safe = covered(ctx) || untouchable(ctx);
        let theirs = ctx.monsters(ctx.opp);
        let big = theirs.iter().any(|c| ctx.threat(c) >= 1500);
        // More of his attackers this turn: another recruiter takes the next.
        let more = !ctx.my_turn() && ctx.phase().is_some_and(|p| p.is_battle()) && loose(ctx).iter().filter(|c| ctx.can_attack(c)).count() > 0;
        match code {
            VINDICTIVE => if big { 2900.0 } else { 1500.0 },
            SEER => 2200.0,
            APPRENTICE => if more { 2600.0 } else { 1400.0 },
            CURRAN => if safe { 2800.0 } else { 1300.0 },
            PIKERU => if safe && up(ctx, FIRE_PRINCESS) > 0 { 2500.0 } else { 1000.0 },
            FLIPPER => if up(ctx, VALKYRIA) == 1 { 2850.0 } else { 100.0 },
            UNHAPPY_MAIDEN => if more { 2300.0 } else { 900.0 },
            FIRE_PRINCESS if safe || up(ctx, SOLAR) > 0 => 2000.0 + f64::from(burns(ctx, code)) - 400.0 * up(ctx, FIRE_PRINCESS) as f64,
            SOLAR => 2300.0 + 300.0 * up(ctx, SOLAR) as f64,
            TURTLE | TOMATO => if more { 2700.0 } else { 1500.0 },
            FIRE_PRINCESS => 1800.0,
            MAGICAT | VEILER | WITCH => 600.0,
            _ => 700.0,
        }
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            CURRAN => 1900,
            PIKERU => 1700,
            PRINCESS_CURRAN | PRINCESS_PIKERU => if ctx.in_hand(code) { 300 } else { 2600 },
            FIRE_PRINCESS => 2100,
            SOLAR => 1900,
            WAVE_GENERATOR | MERMAID => 1500,
            PUPPETEER => 1300,
            LADYBUG => 1400,
            MARIE => 100,
            VALKYRIA => 2000,
            GEMINI | KYCOO | BREAKER => 1900,
            MARIONETTE => 2100,
            COMMAND => 2400,
            NIGHTS_END => 1500,
            FLIPPER => if up(ctx, VALKYRIA) > 0 { 1600 } else { 500 },
            VEILER | MAGICAT => 700,
            VINDICTIVE => 1500,
            SEER | APPRENTICE => 1200,
            TURTLE | TOMATO => 1400,
            MARSHMALLON | REAPER => 1600,
            UNHAPPY_GIRL => if up(ctx, SPIRIT_BARRIER) > 0 { 1500 } else { 600 },
            UNHAPPY_MAIDEN | WITCH => 600,
            LAVA_GOLEM => 1800,
            ARCANITE => 3300,
            EXPLOSIVE => 2700,
            TEMPEST => 2300,
            GRAVITY_BIND | LEVEL_LIMIT_AREA_B | MESSENGER_OF_PEACE | SWORDS_OF_REVEALING_LIGHT => if lock_stands(ctx) { 900 } else { 2600 },
            DARK_ROOM => 1500,
            VILLAGE => if up(ctx, VILLAGE) > 0 || ctx.count_in(ctx.me, Location::Hand, VILLAGE) > 1 { 200 } else { 2300 },
            TERRAFORMING => if up(ctx, VILLAGE) > 0 { 100 } else { 1500 },
            TRIAL | AXE | UNITED => 1500,
            CIRCLE => 1700,
            DIMENSION => if Self::biggest(ctx) > 0 { 2300 } else { 1100 },
            WISHES => 1500,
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
        let hand = at.location == Location::Hand;
        match code {
            // One lock at a time, and not over a recruiter who waits to fall.
            LEVEL_LIMIT_AREA_B | MESSENGER_OF_PEACE | SWORDS_OF_REVEALING_LIGHT if act && hand => {
                let caught = loose(&ctx).iter().filter(|c| holds(code, c)).map(|c| c.attack).sum::<i32>();
                let unseen = ctx.monsters(ctx.opp).iter().any(|c| !c.position.face_up);
                let burned = up(&ctx, CURRAN) + up(&ctx, FIRE_PRINCESS) + up(&ctx, SOLAR) > 0 && unseen && !lock_stands(&ctx) && code != SWORDS_OF_REVEALING_LIGHT;
                let bait = ctx.monsters(ctx.me).iter().any(|c| matches!(code_of(&ctx, c), TURTLE | TOMATO | APPRENTICE)) && ctx.my_lp() >= 5000 && caught < 2500;
                !burned && (caught < 1000 || bait && code != SWORDS_OF_REVEALING_LIGHT)
            }
            VILLAGE if hand && act => up(&ctx, VILLAGE) > 0 || !ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && caster(&ctx, c)),
            VILLAGE | TERRAFORMING if hand => up(&ctx, VILLAGE) > 0 || code == TERRAFORMING && ctx.in_hand(VILLAGE),
            // On the girl who stands, and on nobody else.
            CLEAR_WATER if act => self.heroine(&ctx).is_none(),
            TRIAL if act && hand => self.heroine(&ctx).is_none(),
            DIMENSION if act && ctx.my_turn() && t.planning() => true,
            // They pay from where they are.
            MARIE | LADYBUG if choice.kind != ChoiceKind::Activate => true,
            // His own monsters are what burns him.
            staples::DARK_HOLE if act => up(&ctx, CURRAN) > 0 && lock_stands(&ctx),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let theirs = !ctx.monsters(ctx.opp).is_empty();
        // Whoever has something to do face-up.
        let flip = t.find_where(|c| {
            c.kind == ChoiceKind::ChangePosition
                && c.at().and_then(|at| ctx.card(at)).is_some_and(|v| {
                    !v.position.face_up
                        && match code_of(&ctx, v) {
                            SEER => true,
                            VINDICTIVE => ctx.monsters(ctx.opp).iter().any(|c| ctx.threat(c) >= 1200),
                            JAR => ctx.hand_size(ctx.me) <= 2,
                            CURRAN | PIKERU | FIRE_PRINCESS | SOLAR | MERMAID | WAVE_GENERATOR | PUPPETEER => covered(&ctx) || loose(&ctx).is_empty(),
                            FLIPPER | VALKYRIA => up(&ctx, VALKYRIA) > 0,
                            _ => false,
                        }
                })
        });
        if let Some(i) = flip {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(DARK_ROOM, Location::Hand) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(VILLAGE, Location::Hand).or_else(|| t.activate(TERRAFORMING)) {
            return t.pick(i);
        }
        // A girl who has destroyed a big one grows up after the battle.
        if !ctx.main1() || !t.has(ChoiceKind::EnterBattle) {
            if let Some(i) = t.activate_from(TRIAL, Location::SpellTrapZone) {
                return t.pick(i);
            }
        }
        // His two best for a Golem that a lock holds, or before they end it.
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(LAVA_GOLEM), Some(Location::Hand)) {
            let mut worth: Vec<i32> = ctx.monsters(ctx.opp).iter().map(|c| ctx.threat(c)).collect();
            worth.sort_unstable_by(|a, b| b.cmp(a));
            let taken: i32 = worth.iter().take(2).sum();
            let wheel = ctx.in_hand(WHEEL) || ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up && ctx.is(c, WHEEL)) || ctx.in_hand(POTION);
            let last = pressure(&ctx) >= ctx.my_lp();
            if last || (covered(&ctx) || wheel) && taken >= 2500 {
                return t.pick(i);
            }
        }
        for lock in [LEVEL_LIMIT_AREA_B, MESSENGER_OF_PEACE, SWORDS_OF_REVEALING_LIGHT] {
            if let Some(i) = t.activate_from(lock, Location::Hand) {
                return t.pick(i);
            }
        }
        // One girl carries everything.
        if let Some(girl) = self.heroine(&ctx) {
            if let Some(i) = t.activate_from(CLEAR_WATER, Location::Hand) {
                if girl.attack < 1300 {
                    return t.pick_targeting(i, vec![girl.at]);
                }
            }
            if ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.can_attack(girl) {
                let faces = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).count() as i32;
                let boost = [(TRIAL, 800), (AXE, 1000), (UNITED, 800 * faces)].into_iter().filter(|(c, _)| t.activate_from(*c, Location::Hand).is_some());
                let all: i32 = boost.clone().map(|(_, gain)| gain).sum();
                let wall = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up || c.known()).map(|c| ctx.battle_stat(c)).filter(|stat| *stat >= girl.attack && *stat < girl.attack + all).max();
                let tall = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.level >= 5 && ctx.battle_stat(c) < girl.attack + all);
                let open = !theirs && (lock_stands(&ctx) || ctx.opp_lp() <= girl.attack + all);
                if all > 0 && (wall.is_some() || tall || open) {
                    // The Trial first where somebody big falls, then the least that does it.
                    let wanted = wall.unwrap_or(0) - girl.attack + 1;
                    let mut boosts: Vec<(u32, i32)> = boost.collect();
                    boosts.sort_by_key(|(code, gain)| (!(tall && *code == TRIAL), (*gain < wanted), *gain));
                    if let Some(i) = boosts.first().and_then(|(code, _)| t.activate_from(*code, Location::Hand)) {
                        return t.pick_targeting(i, vec![girl.at]);
                    }
                }
            }
        }
        if let Some(i) = t.activate_from(WAVE_GENERATOR, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(POISON) {
            let gain = up(&ctx, FIRE_PRINCESS) as i32 * (500 + 300 * up(&ctx, DARK_ROOM) as i32);
            let burn = 800 + 300 * up(&ctx, DARK_ROOM) as i32;
            if gain > 0 || burn >= ctx.opp_lp() || ctx.hand_size(ctx.me) > 4 {
                return t.pick(i);
            }
        }
        // Under a lock what comes back is not an attacker.
        if let Some(i) = t.activate(MONSTER_REBORN).filter(|_| stalls(&ctx)) {
            let mine = ctx.graveyard(ctx.me).into_iter().filter(|c| matches!(code_of(&ctx, c), FIRE_PRINCESS | SOLAR | CURRAN)).max_by_key(|c| burns(&ctx, code_of(&ctx, c)));
            if let Some(best) = mine.filter(|c| lock_stands(&ctx) && burns(&ctx, code_of(&ctx, c)) >= 500) {
                return t.pick_targeting(i, vec![best.at]);
            }
            let strongest = ctx.graveyard(ctx.me).into_iter().chain(ctx.graveyard(ctx.opp)).filter(|c| ctx.view_data(c).is_monster()).max_by_key(|c| ctx.view_data(c).attack);
            let least = if ctx.monsters(ctx.me).is_empty() && theirs { 1800 } else { 2100 };
            if let Some(best) = strongest.filter(|c| !lock_stands(&ctx) && ctx.view_data(c).attack >= least.max(ctx.opp_best_attack())) {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        if let Some(i) = t.activate_from(MARIONETTE, Location::MonsterZone) {
            let best = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, MARIONETTE, true, true)).max_by_key(|c| ctx.threat(c));
            if let Some(best) = best.filter(|c| ctx.threat(c) >= 1200) {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        for code in [ARCANITE, EXPLOSIVE] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                let cards = ctx.monsters(ctx.opp).into_iter().filter(|_| code == ARCANITE).chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, code, true, true));
                let best = cards.max_by_key(|c| if c.at.location == Location::SpellTrapZone && !c.position.face_up { 1600 } else { ctx.threat(c) });
                if let Some(best) = best.filter(|c| ctx.threat(c) >= 1000) {
                    return t.pick_targeting(i, vec![best.at]);
                }
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        let summon = c.kind == ChoiceKind::NormalSummon;
        let stall = stalls(&ctx);
        let threat = loose(&ctx).iter().map(|c| c.attack).max().unwrap_or(0);
        let theirs = !ctx.monsters(ctx.opp).is_empty();
        // Whoever is Summoned now lives through his turn.
        let safe = covered(&ctx) || untouchable(&ctx) || up(&ctx, VALKYRIA) > 0 && ctx.my_best_attack() >= threat;
        let few = ctx.monsters(ctx.me).len() < 2;
        let food = self.payer(&ctx).map_or(9999, |(price, _)| price);
        let desperate = ctx.monsters(ctx.me).is_empty() && pressure(&ctx) >= ctx.my_lp();
        Some(match code {
            LADYBUG | MARIE => None,
            CURRAN | PIKERU | FIRE_PRINCESS | SOLAR | MERMAID | WAVE_GENERATOR | PUPPETEER if stall => {
                if summon && (safe || threat == 0) {
                    Some(2300.0 + f64::from(burns(&ctx, code)))
                } else if summon && code == SOLAR && threat <= 1500 {
                    Some(1900.0)
                } else if summon {
                    None
                } else if desperate || matches!(code, WAVE_GENERATOR | PUPPETEER | FIRE_PRINCESS) && few && threat > 0 {
                    Some(900.0 + f64::from(ctx.data(code).defense) / 10.0)
                } else {
                    None
                }
            }
            TURTLE | TOMATO => {
                if lock_stands(&ctx) {
                    if summon { Some(600.0) } else { Some(700.0) }
                } else if summon {
                    // Bigger things fetch what he is for. Tomato need not run
                    // into them: Set he costs nothing and falls in their turn.
                    let cheap = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && c.position.attack && (1400..=1800).contains(&c.attack));
                    (ctx.my_lp() > if code == TOMATO { 6000 } else { 3000 } && (code != TOMATO || cheap && ctx.main1() && ctx.obs.turn > 1)).then_some(2750.0)
                } else {
                    Some(if ctx.my_lp() > 3000 && code != TOMATO { 1500.0 } else { 2600.0 })
                }
            }
            APPRENTICE => if summon { None } else { Some(if lock_stands(&ctx) { 1500.0 } else { 2700.0 }) },
            SEER => if summon { None } else { Some(2400.0) },
            VINDICTIVE => if summon { None } else { Some(if theirs { 2650.0 } else { 1700.0 }) },
            JAR => if summon { None } else { Some(if ctx.hand_size(ctx.me) <= 4 { 2720.0 } else { 800.0 }) },
            MARSHMALLON => if summon { None } else { Some(if few && !lock_stands(&ctx) { 2680.0 } else { 1200.0 }) },
            REAPER => if summon { None } else { Some(if few && !lock_stands(&ctx) { 2600.0 } else { 1100.0 }) },
            SANGAN if stall => if summon { None } else { Some(if few { 2450.0 } else { 1000.0 }) },
            // Behind the Barrier she stops whatever she fights.
            // Without it she still holds, for one hit, the one attacker he has.
            UNHAPPY_GIRL => {
                let one = loose(&ctx).len() == 1 && threat <= 2000 && ctx.my_lp() >= 5000 && !covered(&ctx);
                if summon && theirs && up(&ctx, SPIRIT_BARRIER) > 0 { Some(2650.0) } else if summon { one.then_some(2350.0) } else { (few && threat > 0).then_some(1250.0) }
            }
            UNHAPPY_MAIDEN => if summon { None } else { Some(if few && threat > 0 { 2300.0 } else { 300.0 }) },
            WITCH => (summon && lock_stands(&ctx) && up(&ctx, VALKYRIA) == 0).then_some(if up(&ctx, CURRAN) > 0 { 2200.0 } else { 1300.0 }),
            VALKYRIA if summon => {
                if up(&ctx, VALKYRIA) + up(&ctx, FLIPPER) == 1 {
                    Some(3400.0)
                } else if lock_stands(&ctx) {
                    Some(1000.0)
                } else {
                    Some(if threat <= 1600 { 2650.0 } else { 1900.0 })
                }
            }
            VALKYRIA => (threat > 1600 && up(&ctx, VALKYRIA) == 0).then_some(1950.0),
            FLIPPER => (summon && up(&ctx, VALKYRIA) == 1).then_some(3350.0),
            MARIONETTE if summon => (food <= 900 || threat >= 1700 && food <= 1900).then_some(3000.0),
            COMMAND if summon => (food <= 1300 || threat >= 1900 && food < 2000).then_some(3050.0),
            VEILER | MAGICAT => (!summon && desperate).then_some(500.0),
            NIGHTS_END if summon => {
                let partner = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && caster(&ctx, c) && matches!(c.level, 4..=6) && (c.level > 4 || threat > c.attack));
                if partner { Some(3200.0) } else { (!theirs).then_some(1300.0) }
            }
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(c.code()?) {
            LAVA_GOLEM => Some(false),
            _ => None,
        }
    }

    fn allow_staple(&self, t: &Turn, code: u32) -> bool {
        code != MONSTER_REBORN || !stalls(&t.ctx)
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = t.ctx;
        // Level Limit turns it back at once.
        let turned = up(&ctx, LEVEL_LIMIT_AREA_B) > 0 && card.level >= 4 && !card.position.attack;
        // The girls have no DEF.
        let girl = GIRLS.contains(&code_of(&ctx, card)) && card.position.attack;
        !turned && !girl && !(ctx.is(card, UNHAPPY_GIRL) && card.position.face_up && card.position.attack)
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        if attacker.at.controller != ctx.me {
            return None;
        }
        let code = code_of(ctx, attacker);
        if !target.position.face_up {
            // Who works by standing there risks nothing for a Set monster.
            let works = matches!(code, CURRAN | PIKERU | FIRE_PRINCESS | SOLAR | MERMAID | WAVE_GENERATOR | PUPPETEER);
            return (works && attacker.attack < 2000 && stalls(ctx)).then_some(Outcome::Lose);
        }
        let loss = if target.position.attack { target.attack } else { target.defense } - attacker.attack;
        match code {
            // He falls, and the Pyro he brings does the work.
            TURTLE | TOMATO if loss >= 0 && !lock_stands(ctx) => {
                let wants = if code == TURTLE { [FIRE_PRINCESS, SOLAR, TURTLE] } else { [CURRAN, TOMATO, NIGHTS_END] };
                let left = wants.iter().map(|c| seen(ctx, *c)).sum::<usize>() < if code == TURTLE { 7 } else { 4 };
                (left && target.position.attack && loss <= 1500 && ctx.my_lp() - loss >= 4000 && !ctx.monsters_banished()).then_some(Outcome::Win { trick: false })
            }
            UNHAPPY_GIRL if up(ctx, SPIRIT_BARRIER) > 0 && target.battles == 0 && !held(ctx, target) => Some(Outcome::Win { trick: false }),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(i);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let theirs = ctx.monsters(ctx.opp);
        let opening = !ctx.my_turn() && ctx.phase() == Some(Phase::BattleStart);
        Some(match code {
            CURRAN | PIKERU | PRINCESS_CURRAN | PRINCESS_PIKERU | SOLAR | MERMAID | PUPPETEER | LADYBUG | MARIE | NIGHTS_END | VINDICTIVE | SEER | JAR => Response::new(130.0),
            APPRENTICE => {
                // The counter of his Summon: on whoever counts Spells.
                let counted = ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && (ctx.is(c, MARIONETTE) || ctx.is(c, BREAKER) && c.counters == 0));
                match counted {
                    Some(card) if at.location != Location::Graveyard => Response::targeting(130.0, vec![card.at]),
                    _ => Response::new(130.0),
                }
            }
            GRAVITY_BIND => {
                let caught: i32 = loose(&ctx).iter().filter(|c| holds(GRAVITY_BIND, c)).map(|c| c.attack).sum();
                let bait = ctx.monsters(ctx.me).iter().any(|c| matches!(code_of(&ctx, c), TURTLE | TOMATO | APPRENTICE)) && ctx.my_lp() >= 5000 && caught < 2500;
                let used = ctx.my_turn() && ctx.phase() == Some(Phase::Standby);
                if (opening && !bait || used && up(&ctx, CURRAN) + up(&ctx, FIRE_PRINCESS) > 0) && caught >= 1000 { Response::new(90.0) } else { Response::no() }
            }
            // On whatever he brings: he pays for it each turn.
            EVIL_BLAST => {
                let fresh = ctx.obs.event_cards.iter().filter(|(at, _)| at.controller == ctx.opp).filter_map(|(at, _)| ctx.card(*at)).filter(|c| c.position.face_up);
                let best = fresh.max_by_key(|c| (matches!(code_of(&ctx, c), LAVA_GOLEM), c.attack == 0, held(&ctx, c), -c.attack))?;
                let harmless = best.attack == 0 || held(&ctx, best) || covered(&ctx) || ctx.my_lp() > 4000;
                if harmless { Response::targeting(125.0, vec![best.at]) } else { Response::no() }
            }
            OJAMA_TRIO => {
                let paid = up(&ctx, CURRAN) > 0 && (lock_stands(&ctx) || untouchable(&ctx)) || ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up && ctx.is(c, EVIL_BLAST));
                let late = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
                // Before his Battle Phase they fill the field his Summons need.
                let short = !ctx.my_turn() && ctx.phase() == Some(Phase::Draw);
                let burn = 900 + 300 * up(&ctx, DARK_ROOM) as i32;
                if ctx.free_monster_zones(ctx.opp) >= 3 && (paid && (late || short) || late && burn >= ctx.opp_lp()) { Response::new(70.0) } else { Response::no() }
            }
            SPIRIT_BARRIER => {
                let hit = ctx.incoming_attack().is_some_and(|(a, b)| b.is_some() && a.attack > 0);
                let girl = ctx.my_turn() && ctx.main1() && (ctx.in_hand(UNHAPPY_GIRL) || up(&ctx, UNHAPPY_GIRL) > 0) && !theirs.is_empty();
                if (hit || girl) && !ctx.monsters(ctx.me).is_empty() { Response::new(72.0) } else { Response::no() }
            }
            HEALER => {
                if up(&ctx, FIRE_PRINCESS) > 0 || ctx.my_lp() <= 6500 { Response::new(75.0) } else { Response::no() }
            }
            NUTRIENT => Response::new(125.0),
            POISON => {
                let burn = 800 + 300 * up(&ctx, DARK_ROOM) as i32;
                let gain = up(&ctx, FIRE_PRINCESS) as i32 * (500 + 300 * up(&ctx, DARK_ROOM) as i32);
                let end = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
                if burn >= ctx.opp_lp() || gain >= ctx.opp_lp() || end && gain > 0 { Response::new(80.0) } else { Response::no() }
            }
            VEILER => {
                let use_of_it = ctx.monsters(ctx.me).len() < 3 && (ctx.monsters(ctx.me).len() < 2 || ctx.in_hand(MARIONETTE) || ctx.in_hand(COMMAND));
                if use_of_it { Response::new(60.0) } else { Response::no() }
            }
            CIRCLE => {
                // Theirs come too: not against a Deck of Spellcasters.
                let known = theirs.iter().chain(ctx.graveyard(ctx.opp).iter()).any(|c| caster(&ctx, c));
                if ctx.my_turn() && !known && ctx.free_monster_zones(ctx.me) > 0 { Response::new(70.0) } else { Response::no() }
            }
            DIMENSION => {
                if Self::biggest(&ctx) == 0 {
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
                let (price, payer) = self.payer(&ctx)?;
                let gain = Self::biggest(&ctx) - price + theirs.iter().map(|c| ctx.threat(c)).max().unwrap_or(0);
                let calm = ctx.obs.chain.is_empty();
                if calm && !theirs.is_empty() && gain >= 1800 && (ctx.my_turn() && ctx.main1() || opening) {
                    Response::targeting(60.0, vec![payer.at])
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
        if m.at.controller != ctx.me {
            return None;
        }
        match (hint, m.at.location) {
            (Hint::SpecialSummon, Location::Deck) if matches!(by, APPRENTICE | TURTLE | TOMATO) => Some(self.recruit(&ctx, code)),
            (Hint::SpecialSummon, Location::Deck) if by == CIRCLE => Some(match code {
                CURRAN if lock_stands(&ctx) => 3000.0,
                VALKYRIA if up(&ctx, VALKYRIA) == 1 => 2900.0,
                VALKYRIA if stalls(&ctx) => 2500.0,
                MARIONETTE => 2400.0,
                GEMINI => 2450.0,
                KYCOO => 1800.0,
                _ => f64::from(ctx.data(code).attack),
            }),
            (Hint::SpecialSummon, Location::Hand) if by == DIMENSION => Some(f64::from(ctx.data(code).attack)),
            (Hint::SpecialSummon, _) if matches!(code, PRINCESS_CURRAN | PRINCESS_PIKERU) => Some(if m.at.location == Location::Hand { 3000.0 } else { 2000.0 }),
            // The highest Level heals most.
            (Hint::Target | Hint::FaceUp | Hint::None | Hint::Other(_), Location::MonsterZone) if by == WAVE_GENERATOR => Some(f64::from(ctx.card(m.at)?.level)),
            (Hint::AddToHand, _) if by == SANGAN => Some(match code {
                FIRE_PRINCESS if up(&ctx, FIRE_PRINCESS) == 0 && !ctx.in_hand(FIRE_PRINCESS) => 3000.0,
                WAVE_GENERATOR => 2500.0,
                SOLAR => 2400.0,
                LADYBUG => 2300.0,
                _ => f64::from(value(self, &ctx, Some(code), None)),
            }),
            (Hint::AddToHand, _) if by == TERRAFORMING => Some(1000.0),
            (Hint::Discard, Location::Hand) => Some(match code {
                MARIE => 5000.0,
                PRINCESS_CURRAN | PRINCESS_PIKERU => 4000.0,
                VILLAGE | TERRAFORMING if up(&ctx, VILLAGE) > 0 || ctx.count_in(ctx.me, Location::Hand, VILLAGE) > 1 => 3500.0,
                GRAVITY_BIND | LEVEL_LIMIT_AREA_B | MESSENGER_OF_PEACE if lock_stands(&ctx) => 1500.0,
                _ => -f64::from(value(self, &ctx, Some(code), None)),
            }),
            (Hint::Release | Hint::Tribute, Location::MonsterZone) => Some(-f64::from(self.price(&ctx, ctx.card(m.at)?))),
            (Hint::Equip | Hint::Target, Location::MonsterZone) if matches!(by, CLEAR_WATER | TRIAL) => Some(if GIRLS.contains(&code) { f64::from(ctx.card(m.at)?.attack) } else { -3000.0 }),
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        if t.memory.last_activated.map(|c| ctx.canonical(c)) != Some(POISON) {
            return None;
        }
        // The first gains, the second burns.
        let burn = 800 + 300 * up(&ctx, DARK_ROOM) as i32;
        let heal = up(&ctx, FIRE_PRINCESS) > 0 && burn < ctx.opp_lp() || ctx.my_lp() <= 1500 && burn < ctx.opp_lp();
        let mut options = t.choices().filter(|(_, c)| c.kind == ChoiceKind::Option).map(|(i, _)| i);
        if heal { options.next() } else { options.last() }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        match t.decision.subject.map(|c| t.ctx.canonical(c))? {
            LADYBUG | KYCOO => Some(true),
            DIMENSION => Some(!t.ctx.monsters(t.ctx.opp).is_empty()),
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            CURRAN | PIKERU | FIRE_PRINCESS | SOLAR if covered(&ctx) || loose(&ctx).is_empty() => Some(Position::FACE_UP_ATTACK),
            VEILER => Some(Position::FACE_UP_DEFENSE),
            UNHAPPY_GIRL => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            POISON | CLEAR_WATER | PESTILENCE => Some(false),
            DIMENSION => Some(Self::biggest(&ctx) > 0),
            GRAVITY_BIND => Some(!ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, GRAVITY_BIND))),
            _ => None,
        }
    }
}

