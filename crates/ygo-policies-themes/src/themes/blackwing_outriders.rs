//! The `blackwing-outriders` theme: the usual birds, and the ones no list plays.
//!
//! What the deck wants: several bodies in one turn for one Normal Summon, and
//! the battle of that turn. Before each of its larger moves the pilot counts
//! what the attacks bring as things stand (`battles`) and what they would
//! bring after it: a Synchro Summon comes before the battle only where it
//! wins more than its materials do, else after it, out of birds that have
//! attacked; Sirocco lends his ATK where one large attack does more than
//! several, to Fane, who attacks past the monsters, or to the end of a duel.
//!
//! Gust comes first to an empty field, Elphin beside any bird without a
//! Tribute, and turns the monster that Black-Winged Strafe then sends away.
//! Raptor Wing Strike shuffles a bird that has done its work and fetches the
//! one that comes at once, Gale or Breeze. Costs are paid with the birds that
//! work from the Graveyard: Vayu, Boreas, Zephyros. A bird fetched or raised
//! alone sets off Black Return. Below this file stands the pilot of the
//! pool's own Blackwing deck: Icarus Attack and Kalut are played as it does.
use std::cell::Cell;

use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Position};
use ygo_policies::{staples, tactics};
use crate::common::battle::before_battle;
use crate::common::choices::{asker, card_of};
use crate::common::copies::seen;
use crate::common::field::faces;

const SHURA: u32 = 58820853;
const BORA: u32 = 49003716;
const SIROCCO: u32 = 75498415;
const BLIZZARD: u32 = 22835145;
const VAYU: u32 = 72714392;
const ZEPHYROS: u32 = 14785765;
const GALE: u32 = 2009101;
const KALUT: u32 = 85215458;
const GHIBLI: u32 = 26775203;
const JETSTREAM: u32 = 87390067;
const BOREAS: u32 = 16516630;
const ETESIAN: u32 = 78564023;
const MISTRAL: u32 = 46710683;
const GUST: u32 = 52869807;
const ELPHIN: u32 = 11613567;
const KOCHI: u32 = 41902352;
const BREEZE: u32 = 89258906;
const CALIMA: u32 = 88305978;
const AURORA: u32 = 4068622;
const ABROLHOS: u32 = 31053337;
const FANE: u32 = 9109991;
const BLACK_WHIRLWIND: u32 = 91351370;
const CARDS_FOR_BLACK_FEATHERS: u32 = 4168871;
const AGAINST_THE_WIND: u32 = 64952266;
const RAPTOR_WING_STRIKE: u32 = 94681654;
const DARK_ERUPTION: u32 = 674561;
const BLACK_WINGED_STRAFE: u32 = 67779172;
const ALLURE_OF_DARKNESS: u32 = 1475311;
const SYNCH_BLAST_WAVE: u32 = 35537860;
const GIANT_TRUNADE: u32 = 42703248;
const BACKLASH: u32 = 89040386;
const BLACK_RETURN: u32 = 72278479;
const BLACKBACK: u32 = 44028461;
const FAKE_FEATHER: u32 = 22628574;
const DELTA_CROW: u32 = 59839761;
const BLACK_THUNDER: u32 = 52833089;
const BOMBARDMENT: u32 = 25435080;
const URGENT_TUNING: u32 = 94634433;
const ICARUS_ATTACK: u32 = 53567095;
const ARMOR_MASTER: u32 = 69031175;
const ARMED_WING: u32 = 76913983;
const SILVERWIND: u32 = 33236860;
const BLACK_ROSE_DRAGON: u32 = 73580471;
const STARDUST_DRAGON: u32 = 44508094;
const SCRAP_DRAGON: u32 = 76774528;
const BRIONAC: u32 = 50321796;
const CATASTOR: u32 = 26593852;
const THOUGHT_RULER: u32 = 70780151;

const BLACKWING: u16 = 0x33;
/// What winning the duel this turn is worth beside anything else.
const WINS: i32 = 50_000;

#[derive(Clone, Default)]
pub struct Pilot {
    /// The Synchro Monster being Summoned.
    making: Option<u32>,
    /// The turn Boreas was used, and the bird he lets destroy what it battles.
    guided: Option<(u32, CardRef)>,
    /// A search has shown that the Deck holds no Breeze.
    no_breeze: Cell<bool>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<ygo_policies::decks::blackwing::Blackwing>::default()]))
}

/// The best move before the battle, or after it.
enum Blow {
    Tune(usize, u32),
    Boost(usize, CardRef),
}

/// Our face-up Blackwings.
fn birds<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    faces(ctx, ctx.me).into_iter().filter(|c| ctx.view_data(c).in_set(BLACKWING)).collect()
}

/// This turn's Normal Summon is still to be made.
fn summon_open(t: &Turn) -> bool {
    !t.ctx.obs.summon_used
}

fn used_now(t: &Turn, code: u32) -> bool {
    t.memory.activated.iter().any(|c| t.ctx.canonical(*c) == code)
}

fn in_grave<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    ctx.graveyard(ctx.me).into_iter().find(|c| ctx.is(c, code))
}

/// One of their monsters as an attack meets it.
#[derive(Clone)]
struct Wall {
    stat: i32,
    /// It is in Attack Position: what an attack has over it is damage.
    open: bool,
    worth: i32,
    falls: bool,
}

fn walls(ctx: &Ctx) -> Vec<Wall> {
    ctx.monsters(ctx.opp)
        .into_iter()
        .map(|c| {
            let met = ctx.attack_meets(None, c);
            let shown = c.position.face_up || c.known();
            Wall { stat: if shown { met.stat } else { 1300 }, open: shown && !met.defending, worth: ctx.threat(c).min(3500), falls: !met.survives }
        })
        .collect()
}

/// The ATK of those of ours that can attack, some of them left out.
fn blades(ctx: &Ctx, without: &[CardRef]) -> Vec<i32> {
    ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c) && !without.contains(&c.at)).map(|c| c.attack.max(0)).collect()
}

/// What these attacks bring this turn: the largest of theirs first, each to
/// the smallest of ours that is enough, and straight at the player once
/// nothing stands there.
fn battles(ctx: &Ctx, ours: &[i32], theirs: &[Wall]) -> i32 {
    if !ctx.attack_locks().is_empty() {
        return 0;
    }
    let mut ours = ours.to_vec();
    ours.sort_unstable();
    let mut theirs = theirs.to_vec();
    theirs.sort_by_key(|w| -w.stat);
    let (mut worth, mut damage, mut open) = (0, 0, true);
    // Kalut in the hand is enough for one battle.
    let mut trick = ctx.in_hand(KALUT);
    for w in &theirs {
        let found = ours.iter().position(|a| *a > w.stat).filter(|_| w.falls);
        if let Some(k) = found {
            let a = ours.remove(k);
            worth += w.worth;
            damage += if w.open { a - w.stat } else { 0 };
        } else if trick && w.falls && ours.last().is_some_and(|a| a + 1400 > w.stat) {
            let a = ours.pop().unwrap_or(0);
            trick = false;
            worth += (w.worth - 700).max(0);
            damage += if w.open { a + 1400 - w.stat } else { 0 };
        } else {
            open = false;
        }
    }
    if open {
        damage += ours.iter().sum::<i32>();
    }
    if damage >= ctx.opp_lp() { WINS } else { worth + damage * 7 / 10 }
}

/// What a body of ours is worth as it stands when the turn ends.
fn stands(ctx: &Ctx, attack: i32) -> i32 {
    if attack > ctx.opp_best_attack().max(1800) { 700 + attack / 4 } else { 200 }
}

/// Levels that add up to `sum`, one at least.
fn adds_up(levels: &[u32], sum: u32) -> bool {
    sum > 0 && (0..levels.len()).any(|i| levels[i] == sum || (levels[i] < sum && adds_up(&levels[i + 1..], sum - levels[i])))
}

/// The cheapest of our face-up monsters that make this Synchro Monster.
fn materials<'a>(ctx: &Ctx<'a>, made: u32) -> Option<Vec<&'a CardView>> {
    let bird = ctx.data(made).in_set(BLACKWING);
    let least = if made == SILVERWIND { 3 } else { 2 };
    let field: Vec<&CardView> = faces(ctx, ctx.me).into_iter().filter(|c| c.level > 0 && !ctx.is(c, VAYU) && c.attack < 2300).collect();
    let price = |c: &CardView| {
        let data = ctx.view_data(c);
        if ctx.can_attack(c) { c.attack } else { c.attack / 2 + 200 + if data.tributes() > 0 { 300 } else { 0 } }
    };
    (1u32..1 << field.len())
        .filter_map(|mask| {
            let set: Vec<&CardView> = field.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1).map(|(_, c)| *c).collect();
            let mut tuners = set.iter().filter(|c| ctx.view_data(c).is_tuner());
            let tuner = tuners.next()?;
            let fits = if bird { ctx.view_data(tuner).in_set(BLACKWING) } else { !ctx.is(tuner, BREEZE) };
            let right = tuners.next().is_none() && fits && set.len() >= least && set.iter().map(|c| c.level).sum::<u32>() == ctx.data(made).level;
            right.then(|| (set.iter().map(|c| price(c)).sum::<i32>(), set))
        })
        .min_by_key(|x| x.0)
        .map(|x| x.1)
}

/// What a Synchro Monster does beside its attack.
fn does_more(ctx: &Ctx, made: u32, fight: bool) -> i32 {
    let mut theirs: Vec<i32> = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).map(|c| ctx.threat(c)).collect();
    theirs.sort_unstable_by(|a, b| b.cmp(a));
    let best = theirs.first().copied().unwrap_or(0);
    let junk = ctx.hand().iter().filter(|c| [VAYU, BOREAS, ZEPHYROS, ABROLHOS, JETSTREAM].iter().any(|k| ctx.is(c, *k))).count() as i32;
    match made {
        SILVERWIND if !fight => {
            let mut low: Vec<i32> = faces(ctx, ctx.opp).iter().filter(|c| c.defense < 2800).map(|c| ctx.threat(c)).collect();
            low.sort_unstable_by(|a, b| b.cmp(a));
            low.iter().take(2).sum()
        }
        SCRAP_DRAGON if best >= 1200 && ctx.spell_traps(ctx.me).len() + ctx.monsters(ctx.me).len() > 2 => best - 700,
        BRIONAC => junk.min(theirs.len() as i32) * 900,
        ARMOR_MASTER => if ctx.opp_best_attack() >= 2500 { 700 } else { 300 },
        CATASTOR => if faces(ctx, ctx.opp).iter().any(|c| ctx.view_data(c).attribute & 0x20 == 0 && c.attack >= 1900) { 900 } else { 0 },
        STARDUST_DRAGON | THOUGHT_RULER => 200,
        _ => 0,
    }
}

/// What Black Rose Dragon would take of theirs, less what she would take of ours.
fn rose(ctx: &Ctx, spent: &[CardRef]) -> i32 {
    let theirs: i32 = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).map(|c| ctx.threat(c)).sum();
    let ours: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| !spent.contains(&c.at)).map(|c| c.attack.max(1000)).sum::<i32>() + 1000 * ctx.spell_traps(ctx.me).len() as i32;
    theirs - ours
}

/// The best Synchro Monster this Tuner makes with our face-up monsters and
/// `more` Levels that join them: its ATK.
fn tuned(ctx: &Ctx, tuner: u32, more: &[u32]) -> Option<i32> {
    let mut levels: Vec<u32> = faces(ctx, ctx.me).iter().filter(|c| !ctx.view_data(c).is_tuner() && c.level > 0 && c.attack < 2300).map(|c| c.level).collect();
    levels.extend(more);
    let own = ctx.data(tuner).level;
    ctx.pile(ctx.me, Location::Extra)
        .into_iter()
        .filter_map(|c| c.code)
        .filter(|made| {
            let data = ctx.data(*made);
            data.is(types::SYNCHRO) && data.level > own && *made != SILVERWIND && (tuner != BREEZE || data.in_set(BLACKWING)) && adds_up(&levels, data.level - own)
        })
        .map(|made| ctx.data(made).attack)
        .max()
}

/// Sirocco stands there and has not lent his ATK this turn.
fn lender(t: &Turn) -> bool {
    birds(&t.ctx).iter().any(|c| t.ctx.is(c, SIROCCO) && !c.negated) && !used_now(t, SIROCCO)
}

/// What one bird's attack brings with the ATK of all of them, and which bird.
fn boosted(ctx: &Ctx, more: i32) -> Option<(i32, CardRef)> {
    let total: i32 = birds(ctx).iter().map(|c| c.attack.max(0)).sum::<i32>() + more;
    let theirs = walls(ctx);
    birds(ctx)
        .into_iter()
        .filter(|c| ctx.can_attack(c))
        .map(|c| {
            let straight = theirs.is_empty() || ctx.is(c, FANE) && !c.negated;
            let gain = if straight {
                if total >= ctx.opp_lp() { WINS } else { total * 7 / 10 }
            } else {
                theirs
                    .iter()
                    .filter(|w| total > w.stat && w.falls)
                    .map(|w| {
                        let damage = if w.open { total - w.stat } else { 0 };
                        if damage >= ctx.opp_lp() { WINS } else { w.worth + damage * 7 / 10 }
                    })
                    .max()
                    .unwrap_or(0)
            };
            // The strongest carries it best: he stands there afterwards.
            (gain * 10 + c.attack / 100, c.at)
        })
        .max_by_key(|x| x.0)
        .map(|(gain, at)| (gain / 10, at))
}

/// A Trap of theirs that Fake Feather would copy now, and what it is worth.
fn copied(t: &Turn, code: u32) -> f64 {
    let ctx = t.ctx;
    const PHOENIX_WING: u32 = 63356631;
    let attacked = ctx.incoming_attack().map(|(a, target)| ctx.attack_hurts(a, target));
    let theirs = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
    match code {
        staples::MIRROR_FORCE if attacked == Some(true) => 80.0,
        staples::DIMENSIONAL_PRISON | staples::SAKURETSU_ARMOR | staples::MAGIC_CYLINDER if attacked == Some(true) => 70.0,
        staples::BOTTOMLESS_TRAP_HOLE | staples::TRAP_HOLE => 66.0,
        staples::TORRENTIAL_TRIBUTE if ctx.monsters(ctx.opp).len() >= ctx.monsters(ctx.me).len() + 2 => 66.0,
        ICARUS_ATTACK if theirs >= 2 => 68.0,
        staples::RAIGEKI_BREAK | staples::COMPULSORY_EVACUATION_DEVICE | PHOENIX_WING if theirs >= 1 && ctx.opp_best_attack() >= 1800 => 62.0,
        staples::DUST_TORNADO if !ctx.set_backrow(ctx.opp).is_empty() => 45.0,
        staples::WABOKU | staples::THREATENING_ROAR | staples::DRAINING_SHIELD if attacked == Some(true) && ctx.monsters(ctx.me).is_empty() => 55.0,
        _ => 0.0,
    }
}

/// A Blackwing in the hand that costs nothing to send to the Graveyard.
fn junk<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    [VAYU, BOREAS, ZEPHYROS, CALIMA, ABROLHOS, JETSTREAM, AURORA].iter().find_map(|k| ctx.hand().into_iter().find(|c| ctx.is(c, *k)))
}

impl Pilot {
    /// Before the battle: what brings more than the attacks as they stand.
    /// After it: the Synchro Monster that stands better than its materials.
    fn blow(&self, t: &Turn) -> Option<Blow> {
        let ctx = t.ctx;
        let fight = before_battle(t);
        let theirs = walls(&ctx);
        let now = if fight { battles(&ctx, &blades(&ctx, &[]), &theirs) } else { 0 };
        // Sirocco has lent it: nothing else before that attack.
        if fight && used_now(t, SIROCCO) || now >= WINS {
            return None;
        }
        let mut best: Option<(i32, Blow)> = None;
        for (i, c) in t.choices() {
            if c.kind != ChoiceKind::SpecialSummon || c.at().map(|a| a.location) != Some(Location::Extra) || !t.fresh(i) {
                continue;
            }
            let Some(made) = card_of(t, c) else { continue };
            let Some(set) = materials(&ctx, made) else { continue };
            let spent: Vec<CardRef> = set.iter().map(|c| c.at).collect();
            let attack = ctx.data(made).attack;
            let more = does_more(&ctx, made, fight);
            let gain = if made == BLACK_ROSE_DRAGON && rose(&ctx, &spent) >= 1500 {
                rose(&ctx, &spent) - now
            } else if fight {
                let mut with = blades(&ctx, &spent);
                with.push(if made == ARMED_WING && theirs.iter().all(|w| !w.open) { attack + 500 } else { attack });
                battles(&ctx, &with, &theirs) - now + more / 2 - 250
            } else {
                stands(&ctx, if made == ARMOR_MASTER { 9000 } else { attack }) .min(1400) + more - set.iter().map(|c| stands(&ctx, c.attack)).sum::<i32>()
            };
            if gain > 0 && best.as_ref().map_or(true, |b| gain > b.0) {
                best = Some((gain, Blow::Tune(i, made)));
            }
        }
        if fight && lender(t) {
            if let (Some(i), Some((gain, at))) = (t.activate_from(SIROCCO, Location::MonsterZone), boosted(&ctx, 0)) {
                let gain = gain - now - 150;
                if gain > 0 && best.as_ref().map_or(true, |b| gain > b.0) {
                    best = Some((gain, Blow::Boost(i, at)));
                }
            }
        }
        best.map(|b| b.1)
    }

    /// The bird to fetch now, by what it does this turn or the next.
    fn fetch(&self, t: &Turn, code: u32) -> f64 {
        let ctx = t.ctx;
        let up = birds(&ctx);
        let fight = before_battle(t) || ctx.phase().is_some_and(|p| p.is_battle()) && ctx.my_turn();
        let held = ctx.count_in(ctx.me, Location::Hand, code) as f64;
        let bodies = ctx.hand().iter().filter(|c| c.code.is_some_and(|k| matches!(ctx.canonical(k), SHURA | BORA | SIROCCO | ZEPHYROS | ELPHIN))).count();
        let four = up.iter().any(|c| c.level == 4 && !ctx.view_data(c).is_tuner());
        let close = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.battle_stat(c) >= ctx.my_best_attack() && ctx.battle_stat(c) < ctx.my_best_attack() + 1400);
        let open = summon_open(t);
        let base = match code {
            GALE if !up.is_empty() || bodies > 0 => 2700.0,
            GALE => 1950.0,
            BREEZE if four || (fight && ctx.monsters(ctx.opp).is_empty()) => 2600.0,
            BREEZE => 1500.0,
            BORA if !up.is_empty() && held == 0.0 => if fight { 2550.0 } else { 2300.0 },
            KALUT if close && !up.is_empty() => 2560.0,
            KALUT => 2000.0,
            ELPHIN if open && !up.is_empty() && fight => 2400.0,
            SIROCCO if open && ctx.monsters(ctx.me).is_empty() && !ctx.monsters(ctx.opp).is_empty() => 2450.0,
            SHURA if open || bodies == 0 => 2350.0,
            FANE if lender(t) || ctx.in_hand(SIROCCO) => 2150.0,
            SIROCCO if ctx.in_hand(FANE) || ctx.face_up_on_field(ctx.me, FANE) => 2320.0,
            SHURA | SIROCCO => 2100.0,
            BORA => 2050.0,
            ELPHIN => 1700.0,
            ETESIAN => 1500.0,
            VAYU if in_grave(&ctx, SIROCCO).is_some() || in_grave(&ctx, ELPHIN).is_some() => 1550.0,
            KOCHI if ctx.in_hand(BORA) => 2200.0,
            BLIZZARD => 1600.0,
            GUST => 1200.0,
            _ => 900.0,
        };
        base - 700.0 * held
    }

    /// Raptor Wing Strike: a bird that has done its work for one that comes at
    /// once, or for a better one while the Normal Summon is still to be made.
    fn wing_strike(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        let fight = before_battle(t);
        let small: Vec<&CardView> = birds(&ctx).into_iter().filter(|c| !ctx.view_data(c).is_extra()).collect();
        let done = |c: &CardView| if fight { c.attack <= 1400 } else { c.attack <= 1900 };
        let weakest = small.iter().copied().filter(|c| done(c) && !(ctx.is(c, GALE) && !used_now(t, GALE) && !ctx.monsters(ctx.opp).is_empty())).min_by_key(|c| (c.attack, c.level))?;
        let others: Vec<&&CardView> = small.iter().filter(|c| c.at != weakest.at).collect();
        let gale = seen(&ctx, GALE) == 0;
        let breeze = !self.no_breeze.get() && seen(&ctx, BREEZE) < 2;
        let four = others.iter().any(|c| c.level == 4 && !ctx.view_data(c).is_tuner());
        if four && (gale || breeze) && ctx.free_monster_zones(ctx.me) > 0 {
            return Some(weakest.at);
        }
        if fight && gale && !others.is_empty() && ctx.opp_best_attack() >= 1700 {
            return Some(weakest.at);
        }
        let ready = ctx.hand().iter().any(|c| c.code.is_some_and(|k| matches!(ctx.canonical(k), SHURA | BORA | SIROCCO | ZEPHYROS | ELPHIN)));
        (summon_open(t) && !ready && ctx.main1()).then_some(weakest.at)
    }

    /// Vayu's target: the bird in the Graveyard that makes the most with him.
    fn emblem(&self, ctx: &Ctx) -> Option<CardRef> {
        let extra: Vec<u32> = ctx.pile(ctx.me, Location::Extra).into_iter().filter_map(|c| c.code).filter(|k| ctx.data(*k).in_set(BLACKWING)).map(|k| ctx.data(k).level).collect();
        ctx.graveyard(ctx.me)
            .into_iter()
            .filter(|c| {
                let d = ctx.view_data(c);
                d.in_set(BLACKWING) && d.is_monster() && !d.is_tuner() && !d.is_extra() && extra.contains(&(d.level + 1))
            })
            .max_by_key(|c| (ctx.view_data(c).level, ctx.is(c, BOREAS)))
            .map(|c| c.at)
    }

    /// What Zephyros takes back to the hand: a card that is played again for
    /// nothing, best Gale after she has halved one.
    fn elite(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        let spell = || ctx.spell_traps(ctx.me).into_iter().find(|c| c.position.face_up && ctx.view_data(c).is_spell() && c.code.is_some_and(|k| ctx.canonical(k) == BLACK_WHIRLWIND || ctx.data(k).is(types::FIELD)));
        let gale = || birds(&ctx).into_iter().find(|c| ctx.is(c, GALE) && used_now(t, GALE));
        let bora = || birds(&ctx).into_iter().find(|c| ctx.is(c, BORA) && !ctx.can_attack(c));
        let blizzard = || birds(&ctx).into_iter().find(|c| ctx.is(c, BLIZZARD));
        gale().or_else(spell).or_else(bora).or_else(blizzard).map(|c| c.at)
    }

    /// The bird Blackback raises: Fane for a Sirocco that stands there, else the strongest.
    fn raised(&self, t: &Turn) -> Option<&'static u32> {
        let ctx = t.ctx;
        const ORDER: [u32; 7] = [SIROCCO, SHURA, BORA, ZEPHYROS, KALUT, GALE, FANE];
        if lender(t) && in_grave(&ctx, FANE).is_some() && !ctx.monsters(ctx.opp).is_empty() {
            return Some(&ORDER[6]);
        }
        ORDER.iter().find(|k| in_grave(&ctx, **k).is_some())
    }

    /// The bird Boreas helps, where one of theirs stands above all of ours.
    fn sharp(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        let best = ctx.my_best_attack();
        let tall = ctx.monsters(ctx.opp).into_iter().any(|c| c.position.face_up && ctx.battle_stat(c) >= best && ctx.threat(c) >= 1800);
        tall.then(|| birds(&ctx).into_iter().filter(|c| ctx.can_attack(c)).min_by_key(|c| c.attack)).flatten().map(|c| c.at)
    }

    /// How a Normal Summon of this bird would do, in units near its ATK;
    /// `None` where it waits.
    fn body(&self, t: &Turn, code: u32) -> Option<f64> {
        let ctx = t.ctx;
        let fight = before_battle(t);
        let up = birds(&ctx);
        let theirs = walls(&ctx);
        let data = ctx.data(code);
        let blades = blades(&ctx, &[]);
        let now = battles(&ctx, &blades, &theirs);
        // Those that follow for nothing once a bird stands there.
        let mut follow: Vec<i32> = Vec::new();
        let mut levels: Vec<u32> = Vec::new();
        if code != BORA && ctx.in_hand(BORA) {
            levels.push(4);
            if up.is_empty() {
                follow.push(1700);
            }
        }
        if code != GALE && ctx.in_hand(GALE) && up.is_empty() {
            follow.push(1300);
        }
        let with = |attack: i32| {
            let mut all = blades.clone();
            all.push(attack);
            all.extend(&follow);
            if fight { battles(&ctx, &all, &theirs) - now } else { 0 }
        };
        let score = |attack: i32, more: f64| 500.0 + with(attack).min(6000) as f64 / 2.0 + attack as f64 / 2.0 + more;
        let revived = ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).in_set(BLACKWING) && ctx.view_data(c).is_monster() && !ctx.view_data(c).is_extra() && ctx.view_data(c).level <= 4 && !ctx.view_data(c).is_tuner()).map(|c| ctx.view_data(c).level).max();
        // As a Tuner, or beside one, it is worth the Synchro Monster.
        let made = if data.is_tuner() {
            if code == BLIZZARD && !ctx.valley() {
                levels.extend(revived);
            }
            tuned(&ctx, code, &levels)
        } else {
            up.iter().filter(|c| ctx.view_data(c).is_tuner() && !ctx.is(c, VAYU)).filter_map(|c| tuned(&ctx, ctx.canonical(c.code?), &[data.level])).max()
        };
        // Face-up before a larger one it only costs Life Points.
        let threat = ctx.opp_best_attack();
        let small = made.is_none() && threat > data.attack && with(data.attack) <= 0 && follow.is_empty();
        if small && (data.attack < 1500 || ctx.my_lp() - (threat - data.attack) < 1500) && !matches!(code, SIROCCO | ELPHIN | FANE) {
            return None;
        }
        let own = match code {
            SIROCCO => {
                let free = ctx.monsters(ctx.me).is_empty() && !ctx.monsters(ctx.opp).is_empty();
                if free {
                    return Some(score(2000, 500.0));
                }
                // For a Tribute only where the attack he then lends wins it.
                let cheapest = ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.is(c, FANE)).min_by_key(|c| c.attack)?;
                let rest: i32 = up.iter().filter(|c| c.at != cheapest.at).map(|c| c.attack).sum();
                let fane = up.iter().any(|c| ctx.is(c, FANE) && ctx.can_attack(c));
                let total = 2000 + rest;
                let straight = fane || theirs.is_empty();
                let gain = if straight && total >= ctx.opp_lp() { WINS } else if straight { total * 7 / 10 } else { theirs.iter().filter(|w| total > w.stat && w.falls).map(|w| w.worth + if w.open { (total - w.stat) * 7 / 10 } else { 0 }).max().unwrap_or(0) };
                return (fight && cheapest.attack <= 1400 && gain > now + 1300).then_some(2600.0);
            }
            ELPHIN => {
                if up.is_empty() {
                    return None;
                }
                score(2200, if ctx.monsters(ctx.opp).is_empty() { 300.0 } else { 600.0 })
            }
            FANE => {
                if fight && lender(t) && !ctx.monsters(ctx.opp).is_empty() {
                    let total = 500 + up.iter().map(|c| c.attack).sum::<i32>() + follow.iter().sum::<i32>();
                    let gain = if total >= ctx.opp_lp() { WINS } else { total * 7 / 10 };
                    if gain > now {
                        return Some(2600.0 + (gain - now).min(6000) as f64 / 2.0);
                    }
                }
                return if fight && !ctx.monsters(ctx.opp).is_empty() && ctx.monsters(ctx.me).is_empty() { Some(400.0) } else { None };
            }
            ABROLHOS | BOREAS | AURORA => return None,
            JETSTREAM | GHIBLI | CALIMA | ETESIAN | MISTRAL | VAYU if made.is_none() => {
                return (fight && theirs.is_empty() && code == VAYU && ctx.monsters(ctx.me).is_empty()).then_some(700.0);
            }
            KALUT => score(1400, -900.0),
            BLIZZARD | KOCHI if made.is_none() && !(theirs.is_empty() && fight && up.is_empty()) => return None,
            BLIZZARD | KOCHI if made.is_none() => 600.0,
            SHURA => score(1800, if theirs.iter().any(|w| w.falls && w.stat < 1800) { 300.0 } else { 0.0 }),
            _ => score(data.attack, 0.0),
        };
        Some(made.map_or(own, |attack| own.max(score(attack, 100.0))))
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let from = c.at().map(|a| a.location);
        let Some(code) = card_of(t, c) else { return false };
        match c.kind {
            ChoiceKind::SpecialSummon if from == Some(Location::Extra) => !matches!(self.blow(t), Some(Blow::Tune(_, made)) if made == code),
            ChoiceKind::Activate if from == Some(Location::MonsterZone) && code == SIROCCO => !matches!(self.blow(t), Some(Blow::Boost(..))),
            ChoiceKind::Activate if from == Some(Location::MonsterZone) && code == GHIBLI => {
                // 1600 ATK for a turn, and none the next: for a blow that ends it.
                let own = c.at().map(|a| vec![a]).unwrap_or_default();
                let mut with = blades(&ctx, &own);
                with.push(1600);
                !(before_battle(t) && battles(&ctx, &with, &walls(&ctx)) >= WINS)
            }
            ChoiceKind::Activate if code == RAPTOR_WING_STRIKE => self.wing_strike(t).is_none(),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        let twice = ctx.count_in(ctx.me, Location::Hand, code) >= 2;
        Some(match code {
            GALE => 2300,
            SIROCCO => if twice { 1100 } else { 2000 },
            KALUT => 1900,
            SHURA => 1850,
            BORA => if twice { 1300 } else { 1750 },
            ELPHIN => if twice { 700 } else { 1450 },
            FANE => if twice { 600 } else { 1300 },
            BLIZZARD => if twice { 800 } else { 1350 },
            ETESIAN => 1000,
            KOCHI => 950,
            GHIBLI => 900,
            MISTRAL => 900,
            GUST => 850,
            BREEZE => 800,
            ZEPHYROS => 750,
            JETSTREAM => 600,
            CALIMA => 500,
            ABROLHOS => 450,
            BOREAS => 300,
            VAYU => 250,
            AURORA => 200,
            BLACK_RETURN | DELTA_CROW => 1300,
            RAPTOR_WING_STRIKE => 1500,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let fight = before_battle(t);
        let theirs = ctx.monsters(ctx.opp);
        // Cards before decisions.
        if ctx.hand().iter().filter(|c| ctx.view_data(c).in_set(BLACKWING)).count() >= 2 {
            if let Some(i) = t.activate(ALLURE_OF_DARKNESS) {
                return t.pick(i);
            }
        }
        // No Special Summon this turn afterwards: on a turn that needs none.
        let comes = [BORA, GALE, GUST].iter().any(|k| ctx.in_hand(*k)) || in_grave(&ctx, VAYU).is_some() && self.emblem(&ctx).is_some();
        if !fight || (!comes && !t.has(ChoiceKind::SpecialSummon)) {
            if let Some(i) = t.activate(CARDS_FOR_BLACK_FEATHERS) {
                return t.pick(i);
            }
        }
        if summon_open(t) && !ctx.face_up_on_field(ctx.me, BLACK_WHIRLWIND) {
            if let Some(i) = t.activate_from(BLACK_WHIRLWIND, Location::Hand) {
                return t.pick(i);
            }
        }
        // Gust, while nothing of ours stands there: with him Elphin and the free birds.
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(GUST), Some(Location::Hand)) {
            let after = [ELPHIN, BORA, GALE].iter().any(|k| ctx.in_hand(*k));
            let sirocco = ctx.in_hand(SIROCCO) && !theirs.is_empty() && !ctx.in_hand(ELPHIN);
            let alone = !ctx.hand().iter().any(|c| c.code.is_some_and(|k| matches!(ctx.canonical(k), SHURA | BORA | SIROCCO)));
            if (after || alone || !fight) && !sirocco {
                return t.pick(i);
            }
        }
        // Gale halves the strongest of theirs.
        if let Some(i) = t.activate_from(GALE, Location::MonsterZone) {
            let tall = faces(&ctx, ctx.opp).into_iter().filter(|c| c.attack.max(c.defense) >= 1000 && ctx.reaches(c, GALE, true, false)).max_by_key(|c| ctx.battle_stat(c).max(c.attack));
            if let Some(tall) = tall {
                return t.pick_targeting(i, vec![tall.at]);
            }
        }
        // Their Set cards before the attack.
        let set = ctx.set_backrow(ctx.opp).len();
        if set >= 1 && (fight && !blades(&ctx, &[]).is_empty() || set >= 3) {
            if let Some(i) = t.activate(DELTA_CROW) {
                return t.pick(i);
            }
        }
        if fight && ctx.spell_traps(ctx.opp).len() >= 2 && blades(&ctx, &[]).iter().sum::<i32>() >= 2500 {
            if let Some(i) = t.activate(GIANT_TRUNADE) {
                return t.pick(i);
            }
        }
        // Their monster in Defense Position goes for a bird that works from the Graveyard.
        if let Some(i) = t.activate(BLACK_WINGED_STRAFE) {
            let low = theirs.iter().filter(|c| !c.position.attack).map(|c| ctx.threat(c)).max().unwrap_or(0);
            let price = ctx.hand().iter().filter(|c| ctx.view_data(c).in_set(BLACKWING)).filter_map(|c| c.code).filter_map(|k| self.value(&ctx, ctx.canonical(k))).min().unwrap_or(9000);
            if low >= price + 700 {
                return t.pick(i);
            }
        }
        if faces(&ctx, ctx.opp).iter().any(|c| ctx.threat(c) >= 1500 && ctx.reaches(c, SYNCH_BLAST_WAVE, true, true)) {
            if let Some(i) = t.activate(SYNCH_BLAST_WAVE) {
                return t.pick(i);
            }
        }
        // A Synchro Monster out of the Graveyard, for two cards that lie there.
        let backlash = ctx.in_hand(BACKLASH) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, BACKLASH));
        let lying = ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).in_set(BLACKWING)).count();
        if fight || ctx.monsters(ctx.me).is_empty() || theirs.is_empty() {
            if let (Some(i), Some(at)) = (t.activate_from(VAYU, Location::Graveyard), self.emblem(&ctx)) {
                if !(backlash && (5..=6).contains(&lying) && !ctx.monsters(ctx.me).is_empty()) {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        // A fallen bird for its ATK in Life Points: Gale, Kalut, or a body when the hand has none.
        if let Some(i) = t.activate(AGAINST_THE_WIND) {
            let bodies = ctx.hand().iter().filter(|c| c.code.is_some_and(|k| ctx.data(k).attack >= 1600 && ctx.data(k).is_monster())).count();
            let wanted = [GALE, KALUT].into_iter().chain(if bodies == 0 { vec![SHURA, SIROCCO, BORA] } else { Vec::new() }).chain([ETESIAN]);
            let best = wanted.filter_map(|k| in_grave(&ctx, k)).find(|c| ctx.my_lp() - ctx.view_data(c).attack >= 2500);
            if let Some(best) = best {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        if let Some(at) = self.wing_strike(t) {
            if let Some(i) = t.activate(RAPTOR_WING_STRIKE) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        // Blackback instead of a Normal Summon, where the hand has none as good.
        if summon_open(t) && ctx.main1() {
            let best = t.choices().filter(|(_, c)| c.kind == ChoiceKind::NormalSummon).filter_map(|(_, c)| self.body(t, card_of(t, c)?)).fold(0.0, f64::max);
            if let (Some(i), Some(&code)) = (t.activate(BLACKBACK), self.raised(t)) {
                let up = birds(&ctx);
                let total: i32 = up.iter().map(|c| c.attack).sum::<i32>() + ctx.data(code).attack;
                let mut with = blades(&ctx, &[]);
                let now = battles(&ctx, &with, &walls(&ctx));
                with.push(ctx.data(code).attack);
                let gain = if code == FANE { if total >= ctx.opp_lp() { WINS } else { total * 7 / 10 } } else { battles(&ctx, &with, &walls(&ctx)) } - now;
                if fight && 500.0 + gain as f64 / 2.0 + ctx.data(code).attack as f64 / 2.0 > best + 200.0 && gain >= 900 {
                    let at = in_grave(&ctx, code)?.at;
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let fight = before_battle(t);
        if fight && !used_now(t, SIROCCO) {
            if let (Some(i), Some(at)) = (t.activate_from(BOREAS, Location::Graveyard), self.sharp(t)) {
                self.guided = Some((ctx.obs.turn, at));
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let (Some(i), Some(at)) = (t.activate_from(ZEPHYROS, Location::Graveyard), self.elite(t)) {
            let now = battles(&ctx, &blades(&ctx, &[]), &walls(&ctx));
            let mut with = blades(&ctx, &[at]);
            with.push(1600);
            let tuner = birds(&ctx).iter().any(|c| ctx.view_data(c).is_tuner() && c.at != at && !ctx.is(c, VAYU));
            let gale = ctx.card(at).is_some_and(|c| ctx.is(c, GALE));
            if fight && (battles(&ctx, &with, &walls(&ctx)) >= now + 700 || gale && !ctx.monsters(ctx.opp).is_empty()) || tuner || ctx.monsters(ctx.me).is_empty() {
                return t.pick_targeting(i, vec![at]);
            }
        }
        match self.blow(t) {
            Some(Blow::Tune(i, made)) => {
                self.making = Some(made);
                return t.pick(i);
            }
            Some(Blow::Boost(i, at)) => return t.pick_targeting(i, vec![at]),
            None => {}
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        if !ctx.data(code).in_set(BLACKWING) {
            return None;
        }
        if c.kind == ChoiceKind::NormalSummon {
            return Some(self.body(t, code));
        }
        // A wall, where nothing of ours does better face-up. Ghibli comes by
        // himself when an empty field is attacked.
        let empty = ctx.monsters(ctx.me).is_empty();
        let danger = empty && ctx.my_lp() - ctx.opp_attack_potential() < 2500;
        Some(match code {
            MISTRAL => Some(1350.0),
            CALIMA => Some(1250.0),
            ETESIAN => Some(if empty { 1150.0 } else { 300.0 }),
            KOCHI => Some(1000.0),
            GUST if !empty || ctx.obs.turn == 1 => Some(850.0),
            // He stops an attack and lies where he works from.
            VAYU if empty && !ctx.monsters(ctx.opp).is_empty() => Some(if self.emblem(&ctx).is_some() { 1100.0 } else { 700.0 }),
            GHIBLI | VAYU | BOREAS | AURORA | ABROLHOS | ELPHIN | SIROCCO => None,
            _ if danger => Some(300.0 + ctx.data(code).defense.max(0) as f64 / 10.0),
            // Set, a small one still stops an attack.
            BREEZE | BLIZZARD | GUST if empty && ctx.opp_best_attack() > 0 => Some(250.0),
            _ => None,
        })
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        let code = card_of(t, c)?;
        let data = ctx.data(code);
        if c.at().map(|a| a.location) == Some(Location::Extra) {
            return Some(true);
        }
        let fight = before_battle(t);
        let theirs = walls(&ctx);
        let ours = blades(&ctx, &[]);
        let now = battles(&ctx, &ours, &theirs);
        let with = |attack: i32| {
            let mut all = ours.clone();
            all.push(attack);
            battles(&ctx, &all, &theirs)
        };
        let tunes = if data.is_tuner() { tuned(&ctx, code, &[]) } else { birds(&ctx).iter().filter(|b| ctx.view_data(b).is_tuner() && !ctx.is(b, VAYU)).filter_map(|b| tuned(&ctx, ctx.canonical(b.code?), &[data.level])).max() };
        let returns = ctx.set_backrow(ctx.me).iter().any(|b| ctx.is(b, BLACK_RETURN)) && ctx.opp_best_attack() >= 1700;
        Some(match code {
            GALE if fight && ctx.opp_best_attack() >= 1000 => true,
            BORA | GALE => {
                // On the first turn they wait for the blow of the next.
                if ctx.obs.turn == 1 { false } else if fight { with(data.attack) > now || tunes.is_some() || returns } else { tunes.is_some_and(|a| stands(&ctx, a) > 300) }
            }
            GUST => true,
            AURORA => {
                let mut two: Vec<&CardView> = birds(&ctx).into_iter().filter(|c| ctx.view_data(c).is_tuner()).collect();
                two.sort_by_key(|c| c.attack);
                let rest: Vec<CardRef> = two.first().map(|c| c.at).into_iter().chain(faces(&ctx, ctx.me).into_iter().filter(|c| !ctx.view_data(c).is_tuner()).min_by_key(|c| c.attack).map(|c| c.at)).collect();
                let mut all = blades(&ctx, &rest);
                all.push(2500);
                fight && now < WINS && battles(&ctx, &all, &theirs) >= WINS
            }
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        let data = ctx.data(code);
        if !data.in_set(BLACKWING) {
            return None;
        }
        let battle = ctx.phase().is_some_and(|p| p.is_battle());
        if !ctx.my_turn() {
            return (code == GHIBLI).then_some(Position::FACE_UP_DEFENSE);
        }
        let first = ctx.obs.turn == 1 || !(ctx.main1() || battle);
        Some(match code {
            GUST if first || !ctx.monsters(ctx.opp).is_empty() => Position::FACE_UP_DEFENSE,
            GHIBLI | MISTRAL | CALIMA => Position::FACE_UP_DEFENSE,
            _ if first && data.attack < 1500 && data.defense >= 1000 => Position::FACE_UP_DEFENSE,
            _ => Position::FACE_UP_ATTACK,
        })
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Fane goes past their monsters.
        if !ctx.monsters(ctx.opp).is_empty() {
            let straight = t.find_where(|c| c.kind == ChoiceKind::Attack && c.card.is_some_and(|m| m.value == 1) && card_of(t, c) == Some(FANE));
            if let Some(i) = straight {
                return t.pick_targeting(i, Vec::new());
            }
        }
        let more = tactics::plan_attack(self, t).is_some();
        if !more {
            // Two that have attacked become one that still can.
            if let Some(i) = t.activate(URGENT_TUNING) {
                let best = ctx.pile(ctx.me, Location::Extra).into_iter().filter_map(|c| c.code).filter(|k| ctx.data(*k).is(types::SYNCHRO)).filter_map(|k| Some((ctx.data(k).attack, k, materials(&ctx, k)?))).filter(|(_, _, set)| set.iter().all(|c| !ctx.can_attack(c))).max_by_key(|x| x.0);
                if let Some((attack, made, set)) = best {
                    let spent: Vec<CardRef> = set.iter().map(|c| c.at).collect();
                    let mut with = blades(&ctx, &spent);
                    with.push(attack);
                    if battles(&ctx, &with, &walls(&ctx)) > 0 {
                        self.making = Some(made);
                        return t.pick(i);
                    }
                }
            }
            // One more attacker, when no Normal Summon was made.
            if let (Some(i), Some(&code)) = (t.activate(BLACKBACK), self.raised(t)) {
                if battles(&ctx, &[ctx.data(code).attack], &walls(&ctx)) > 0 {
                    let at = in_grave(&ctx, code)?.at;
                    return t.pick_targeting(i, vec![at]);
                }
            }
            // Nothing happens to Armor Master: his attack leaves a counter on the one that is too large.
            let master = t.find_where(|c| c.kind == ChoiceKind::Attack && card_of(t, c) == Some(ARMOR_MASTER) && t.view(c).is_some_and(|v| !v.negated));
            let tall = faces(&ctx, ctx.opp).into_iter().filter(|c| c.counters == 0 && ctx.attack_meets(None, c).facts.attacker == ygo_policies::knowledge::Fate::Unharmed).max_by_key(|c| ctx.battle_stat(c));
            if let (Some(i), Some(tall)) = (master, tall) {
                return t.pick_targeting(i, vec![tall.at]);
            }
        }
        None
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, _target: &CardView) -> Option<Outcome> {
        (self.guided == Some((ctx.obs.turn, attacker.at))).then_some(Outcome::Win { trick: false })
    }

    fn attack_trick(&self, ctx: &Ctx, attacker: &CardView) -> i32 {
        if ctx.in_hand(KALUT) && ctx.view_data(attacker).in_set(BLACKWING) { 1400 } else { 0 }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = card_of(t, choice)?;
        let from = choice.at().map(|a| a.location);
        let attack = ctx.incoming_attack();
        Some(match code {
            BLACK_RETURN => {
                let fight = ctx.my_turn() && ctx.main1();
                let worth = |c: &&CardView| {
                    let d = ctx.view_data(c);
                    let again = if d.is_extra() || d.is(types::TOKEN) { 900 } else if d.tributes() > 0 { 400 } else { -300 };
                    c.attack + again + if attack.is_some_and(|(a, _)| a.at == c.at) { 700 } else { 0 } + if fight { 300 } else { 0 }
                };
                let best = faces(&ctx, ctx.opp).into_iter().filter(|c| c.attack > 0 && ctx.reaches(c, BLACK_RETURN, true, false)).max_by_key(worth)?;
                if worth(&best) >= 1700 { Response::targeting(74.0, vec![best.at]) } else { Response::no() }
            }
            BACKLASH => Response::new(80.0),
            GHIBLI if from == Some(Location::Hand) => {
                let backlash = ctx.set_backrow(ctx.me).iter().any(|c| ctx.is(c, BACKLASH)) && ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).in_set(BLACKWING)).count() >= 5;
                if backlash { Response::no() } else { Response::new(60.0) }
            }
            ETESIAN if from == Some(Location::Hand) => Response::new(55.0),
            JETSTREAM if from == Some(Location::Hand) => {
                let (Some(a), Some(b)) = (ctx.battle_attacker(), ctx.battle_target()) else { return Some(Response::no()) };
                let (ours, theirs) = if a.at.controller == ctx.me { (a, b) } else { (b, a) };
                let lost = theirs.attack >= ours.attack && ours.position.attack && theirs.position.attack || a.at.controller == ctx.opp && !ours.position.attack && a.attack > ours.defense;
                if lost && (ours.attack >= 1500 || ctx.in_hand(ETESIAN)) && !ctx.in_hand(KALUT) { Response::new(58.0) } else { Response::no() }
            }
            CALIMA if from == Some(Location::Graveyard) => Response::new(60.0),
            FAKE_FEATHER => {
                let best = ctx.graveyard(ctx.opp).into_iter().filter_map(|c| c.code).map(|k| copied(t, ctx.canonical(k))).fold(0.0, f64::max);
                let cheap = junk(&ctx).is_some() || ctx.hand().iter().filter(|c| ctx.view_data(c).in_set(BLACKWING)).count() >= 2;
                if best > 0.0 && (cheap || best >= 70.0) { Response::new(best) } else { Response::no() }
            }
            BLACK_THUNDER => {
                let burn = 400 * (ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len()) as i32 + 400 * ctx.hand_size(ctx.opp) as i32;
                if burn >= 1200 || burn >= ctx.opp_lp() { Response::new(50.0) } else { Response::no() }
            }
            BOMBARDMENT => {
                let (Some(a), target) = (ctx.battle_attacker(), ctx.battle_target()) else { return Some(Response::no()) };
                let ours = if a.at.controller == ctx.me { Some(a) } else { target };
                let other = if a.at.controller == ctx.me { target } else { Some(a) };
                let Some(ours) = ours.filter(|c| ctx.view_data(c).is(types::SYNCHRO)) else { return Some(Response::no()) };
                let gift = birds(&ctx).into_iter().filter(|c| c.at != ours.at && !ctx.can_attack(c)).max_by_key(|c| c.attack);
                let Some(gift) = gift else { return Some(Response::no()) };
                let stat = other.map_or(0, |c| ctx.battle_stat(c));
                let turns = other.is_some() && ours.attack <= stat && ours.attack + gift.attack > stat;
                let ends = ours.attack - stat < ctx.opp_lp() && ours.attack + gift.attack - stat >= ctx.opp_lp() && a.at.controller == ctx.me && other.map_or(true, |c| c.position.attack);
                if turns || ends { Response::targeting(64.0, vec![gift.at, ours.at]) } else { Response::no() }
            }
            URGENT_TUNING => {
                // Their attack finds neither of the two it was meant for.
                let Some((a, Some(b))) = attack else { return Some(Response::no()) };
                let falls = ctx.battle_stat(b) <= a.attack && ctx.view_data(b).in_set(BLACKWING);
                let made = ctx.pile(ctx.me, Location::Extra).into_iter().filter_map(|c| c.code).filter(|k| ctx.data(*k).is(types::SYNCHRO)).filter_map(|k| Some((ctx.data(k).attack, k, materials(&ctx, k)?))).filter(|(_, _, set)| set.iter().any(|c| c.at == b.at)).max_by_key(|x| x.0);
                match made {
                    Some((_, made, _)) if falls => {
                        self.making = Some(made);
                        Response::new(57.0)
                    }
                    _ => Response::no(),
                }
            }
            DELTA_CROW => {
                let set = ctx.set_backrow(ctx.opp).len();
                if set >= 2 && !ctx.my_turn() && ctx.phase() == Some(ygo_policies::model::Phase::End) { Response::new(48.0) } else { Response::no() }
            }
            BLACKBACK | AGAINST_THE_WIND => Response::no(),
            BREEZE if from == Some(Location::Hand) => Response::new(40.0),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let hint = t.decision.hint;
        let mine = m.at.controller == ctx.me;
        let view = ctx.card(m.at);
        let code = m.code.map(|c| ctx.canonical(c));
        if hint == Hint::SynchroMaterial && mine {
            let set = materials(&ctx, self.making?)?;
            return Some(if set.iter().any(|c| c.at == m.at) { 100.0 } else { -1000.0 });
        }
        if hint == Hint::AddToHand && m.at.location == Location::Deck && mine {
            if matches!(asker(t), Some(BLACK_WHIRLWIND | RAPTOR_WING_STRIKE)) {
                if asker(t) == Some(RAPTOR_WING_STRIKE) && !t.decision.choices.iter().any(|c| card_of(t, c) == Some(BREEZE)) {
                    self.no_breeze.set(true);
                }
                return Some(self.fetch(t, code?));
            }
            return None;
        }
        match asker(t) {
            Some(ELPHIN) if !mine => {
                let c = view?;
                let turned = if c.position.attack { c.defense } else { c.attack };
                let best = ctx.my_best_attack();
                let now = ctx.battle_stat(c);
                let strafe = ctx.in_hand(BLACK_WINGED_STRAFE) && c.position.attack;
                Some(ctx.threat(c) as f64 + if best > turned && best <= now || strafe { 2000.0 } else { 0.0 } - if c.position.attack { 0.0 } else { 800.0 })
            }
            Some(SHURA) if mine && hint == Hint::SpecialSummon => {
                // With Shura herself a Tuner is Armor Master after the battle.
                Some(match code? {
                    KALUT if ctx.monsters(ctx.opp).is_empty() && ctx.opp_lp() <= 1400 => 5000.0,
                    BREEZE => 3000.0,
                    GALE => 2900.0,
                    MISTRAL => 2500.0,
                    KALUT => 2300.0,
                    GUST | BOREAS => 1500.0,
                    k => ctx.data(k).attack as f64,
                })
            }
            Some(BLIZZARD) if mine && m.at.location == Location::Graveyard => Some(match code? {
                SHURA => 2200.0,
                CALIMA => 2150.0,
                ZEPHYROS => 2100.0,
                BORA => 2000.0,
                KALUT | ETESIAN | GHIBLI => 1300.0,
                FANE | GUST => 1100.0,
                _ => 300.0,
            }),
            Some(DARK_ERUPTION) if mine => Some(match code? {
                GALE => 2700.0,
                KALUT => 2500.0,
                BLIZZARD => 1700.0,
                ETESIAN => 1600.0,
                FANE => 1500.0,
                VAYU | BOREAS => 100.0,
                k => ctx.data(k).attack as f64,
            }),
            Some(ALLURE_OF_DARKNESS | CARDS_FOR_BLACK_FEATHERS) if mine && hint == Hint::Banish => {
                // Banished, those that work from the Graveyard are lost like any other.
                let worth = match code? {
                    VAYU => 900,
                    BOREAS => 700,
                    ZEPHYROS => 1300,
                    k => self.value(&ctx, k).unwrap_or(ctx.data(k).attack),
                };
                Some(-worth as f64)
            }
            Some(FAKE_FEATHER) if !mine => Some(copied(t, code?)),
            Some(RAPTOR_WING_STRIKE) if mine && hint == Hint::ToDeck => {
                let c = view?;
                Some(-(c.attack as f64) - if ctx.view_data(c).is_extra() { 5000.0 } else { 0.0 })
            }
            Some(BLACK_WINGED_STRAFE) if !mine => Some(ctx.threat(view?) as f64),
            Some(ICARUS_ATTACK) if mine && matches!(hint, Hint::Release | Hint::Tribute) => {
                let c = view?;
                let worth = self.value(&ctx, code?).unwrap_or(c.attack).max(c.attack);
                Some(-worth as f64 + if ctx.my_turn() && !ctx.can_attack(c) { 600.0 } else { 0.0 })
            }
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        match t.decision.subject.map(|c| ctx.canonical(c)) {
            // Once she stands there: what is left of ours against what they have.
            Some(BLACK_ROSE_DRAGON) => Some(rose(&ctx, &[]) >= -500),
            Some(SILVERWIND) => {
                let low: i32 = {
                    let mut v: Vec<i32> = faces(&ctx, ctx.opp).iter().filter(|c| c.defense < 2800).map(|c| ctx.threat(c)).collect();
                    v.sort_unstable_by(|a, b| b.cmp(a));
                    v.iter().take(2).sum()
                };
                Some(!ctx.main1() || low > battles(&ctx, &blades(&ctx, &[]), &walls(&ctx)))
            }
            Some(BREEZE) => Some(true),
            _ => None,
        }
    }

    /// Elphin asks whether he comes with or without a Tribute.
    fn option(&self, t: &Turn) -> Option<usize> {
        t.choices().find(|(_, c)| [ELPHIN, SIROCCO].iter().any(|k| c.description >> 20 == *k as u64)).map(|(i, _)| i)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let data = t.ctx.data(code);
        (data.is_trap() || code == staples::ENEMY_CONTROLLER).then_some(true)
    }
}
