//! The `pyros` theme: FIRE monsters that burn, and that are worth something when they fall.
//!
//! UFO Turtle falls, or is run into something larger, and brings what the hand waits for: Flame Ruler for a monster of two
//! Tributes, Neo Flamvell Sabre to fight, Solar Flare Dragon beside another Pyro, Laval Miller for the Graveyard.
//! Laval Volcano Handmaiden is sent only when another Laval lies there already, so that each brings the next; Rekindling
//! waits until what it brings back can be tuned the same turn. Blaze Fenix comes as soon as a machine and a Pyro are at
//! hand, burns while the field is full and attacks when it is empty. Goka destroys what wants to be destroyed.
use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Position};
use ygo_policies::tactics;

const TURTLE: u32 = 60806437;
const SOLAR_FLARE: u32 = 45985838;
const RULER: u32 = 41089128;
const INPACHI: u32 = 5464695;
const GUARDS: u32 = 54040221;
const HIITA: u32 = 92518817;
const THESTALOS: u32 = 26205777;
const HINO: u32 = 75745607;
const INFERNAL: u32 = 19847532;
const TYRANT: u32 = 94568601;
const SOUL_EXCHANGE: u32 = 68005187;
const MOLTEN: u32 = 19384334;
const TERRAFORMING: u32 = 73628505;
const HANDMAIDEN: u32 = 2407147;
const SPRITE: u32 = 15169262;
const MILLER: u32 = 89893715;
const BURNER: u32 = 88958576;
const JUDGMENT_LORD: u32 = 14047624;
const CANNON: u32 = 38492752;
const WARRIOR: u32 = 52786469;
const LANCELORD: u32 = 123709;
const REKINDLING: u32 = 74845897;
const FOOLISH: u32 = 81439173;
const ONE_FOR_ONE: u32 = 2295440;
const DEALINGS: u32 = 74117290;
const SHAMAN: u32 = 39761138;
const SABRE: u32 = 91554542;
const HEDGEHOG: u32 = 2377034;
const ORIGIN: u32 = 66378485;
const GARUDA: u32 = 65156847;
const FIREDOG: u32 = 23297235;
const COMMANDO: u32 = 40189917;
const DRAGNOV: u32 = 68226653;
const ARCHER: u32 = 54326448;
const GUARD: u32 = 21615956;
const COUNTER: u32 = 60718396;
const ELECTRO: u32 = 43359262;
const SHELL: u32 = 33365932;
const CYBER_PHOENIX: u32 = 3370104;
const FLAME_SPRITE: u32 = 90810762;
const IGNIS: u32 = 79444933;
const DATATRON: u32 = 66331855;
const QUEEN: u32 = 63014935;
const POLYMERIZATION: u32 = 24094653;
const FUSION_SAGE: u32 = 26902560;
const INSTANT_FUSION: u32 = 1845204;
const KURENAI: u32 = 42945701;
const FENIX: u32 = 6602300;
const VOLCANNON: u32 = 10365322;
const SPARROW: u32 = 35752363;
const GOKA: u32 = 23116808;
const KID: u32 = 67934141;
const CHIMERA: u32 = 68658728;
const CRATER: u32 = 78243409;
const FOX_FIRE: u32 = 88753985;
const GAIA_SOUL: u32 = 51355346;
const STENNON: u32 = 20374351;
const GREATER: u32 = 12986807;
const DUAL_SLASHER: u32 = 31632536;
const LAVALVAL: u32 = 75991898;
const DEITY: u32 = 26304459;
const URUQUIZAS: u32 = 53714009;
const BLACK_ROSE: u32 = 73580471;
const ANDROID: u32 = 43385557;
const FIRE_WALL: u32 = 47658964;
const BIND: u32 = 85742772;

const LAVAL: u16 = 0x39;
const FLAMVELL: u16 = 0x2c;
/// The monsters of two Tributes that Flame Ruler pays for alone.
const LARGE: [u32; 3] = [HINO, INFERNAL, TYRANT];

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    // What this pilot does not answer is asked of the one who plays the pool's own deck of these cards.
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<ygo_policies::decks::flamvell::Flamvell>::default()]))
}

type Play = (f64, Vec<CardRef>);

fn ours<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).collect()
}

fn code(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn fire(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).attribute & attributes::FIRE != 0
}

fn pyro(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).race & races::PYRO != 0
}

fn holds<'a>(ctx: &Ctx<'a>, codes: &[u32]) -> Option<&'a CardView> {
    codes.iter().find_map(|k| ctx.hand().into_iter().find(|c| ctx.is(c, *k)))
}

/// Different names of Laval monsters in our Graveyard.
fn names(ctx: &Ctx) -> usize {
    let mut v: Vec<u32> = ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).in_set(LAVAL)).map(|c| code(ctx, c)).collect();
    v.sort_unstable();
    v.dedup();
    v.len()
}

/// Another Laval lies in the Graveyard, so a Handmaiden sent after it brings the next.
fn kindled(ctx: &Ctx) -> bool {
    ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).in_set(LAVAL) && ctx.view_data(c).is_monster() && code(ctx, c) != HANDMAIDEN)
}

/// What Rekindling would bring back.
fn embers<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.graveyard(ctx.me).into_iter().filter(|c| fire(ctx, c) && ctx.view_data(c).is_monster() && ctx.view_data(c).defense == 200 && code(ctx, c) != COMMANDO).collect()
}

fn cards_on_field(ctx: &Ctx) -> i32 {
    ctx.obs.cards.iter().filter(|c| c.at.location.is_field()).count() as i32
}

impl Pilot {
    /// The best Synchro Monster a Tuner of this Level makes with one of our face-up monsters.
    fn tuned(&self, ctx: &Ctx, tuner: u32) -> i32 {
        tactics::synchro_with_tuner(self, ctx, tuner).unwrap_or(0)
    }

    /// ATK the monster would have on our field now.
    fn strength(&self, ctx: &Ctx, k: u32) -> i32 {
        let data = ctx.data(k);
        let mut attack = data.attack;
        if data.attribute & attributes::FIRE != 0 {
            attack += 500 * ctx.obs.cards.iter().filter(|c| c.at.location == Location::SpellTrapZone && c.position.face_up && ctx.is(c, MOLTEN)).count() as i32;
            attack += 500 * ours(ctx).iter().filter(|c| code(ctx, c) == CHIMERA).count() as i32;
        }
        attack + match k {
            SABRE if ctx.graveyard(ctx.opp).len() <= 4 => 600,
            SABRE if ctx.graveyard(ctx.opp).len() >= 8 => -300,
            KID => 1000 * ctx.obs.cards.iter().filter(|c| c.at.location == Location::MonsterZone && c.position.face_up && fire(ctx, c)).count() as i32,
            _ => 0,
        }
    }

    /// Synchro Monsters Rekindling leaves us with, from what it brings and what stands already.
    fn rekindled(&self, ctx: &Ctx) -> usize {
        let zones = ctx.free_monster_zones(ctx.me);
        let mut tuners: Vec<u32> = Vec::new();
        let mut bodies: Vec<u32> = ours(ctx).iter().filter(|c| !ctx.view_data(c).is_tuner() && !ctx.view_data(c).is_extra()).map(|c| c.level).collect();
        for c in embers(ctx).into_iter().take(zones) {
            let d = ctx.view_data(c);
            if d.is_tuner() { tuners.push(d.level) } else { bodies.push(d.level) }
        }
        tuners.extend(ours(ctx).iter().filter(|c| ctx.view_data(c).is_tuner()).map(|c| c.level));
        let mut made = 0;
        for t in tuners {
            if let Some(i) = bodies.iter().position(|b| tactics::synchro_worth(self, ctx, b + t).is_some()) {
                bodies.remove(i);
                made += 1;
            }
        }
        made
    }

    /// What a card is worth keeping; costs are paid with the least.
    fn keep(&self, ctx: &Ctx, k: u32) -> i32 {
        match k {
            SHELL => 200,
            HANDMAIDEN if kindled(ctx) => 100,
            HANDMAIDEN => 700,
            SPRITE => 500,
            LANCELORD if ctx.in_hand(REKINDLING) => 400,
            LANCELORD => 1500,
            CRATER => 900,
            HEDGEHOG => 950,
            FOX_FIRE => 600,
            DRAGNOV => 700,
            GUARD => 1000,
            GUARDS => 1600,
            BURNER if names(ctx) >= 2 => 2100,
            BURNER => 1300,
            JUDGMENT_LORD => 600,
            MILLER => 1100,
            RULER if LARGE.iter().any(|l| ctx.in_hand(*l)) => 2600,
            HINO | INFERNAL | TYRANT if !ctx.in_hand(RULER) && !ctx.face_up_on_field(ctx.me, RULER) => 1400,
            QUEEN => 1200,
            GAIA_SOUL => 1200,
            MOLTEN if ctx.face_up_on_field(ctx.me, MOLTEN) || ctx.count_in(ctx.me, Location::Hand, MOLTEN) > 1 => 150,
            _ => 0,
        }
    }

    fn play(&self, t: &Turn, c: &Choice) -> Option<Option<Play>> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        let from = c.at().map(|a| a.location);
        let theirs = ctx.opp_best_attack();
        let field = from == Some(Location::MonsterZone);
        Some(match k {
            FENIX if field => {
                let burn = 300 * cards_on_field(&ctx) + if ctx.face_up_on_field(ctx.me, 85562745) { 300 } else { 0 };
                let me = t.view(c).map_or(2800, |v| v.attack);
                let monsters = ctx.monsters(ctx.opp);
                let free = t.view(c).is_some_and(|v| ctx.can_attack(v)) && ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.attack_locks().is_empty();
                let better = if !free { false } else if monsters.is_empty() { me > burn } else {
                    // A monster that would outgrow him next turn, or that he takes with much damage, is worth the attack.
                    burn < 2100 && monsters.iter().any(|m| ctx.battle_stat(m) < me && (m.position.attack || m.attack >= 1800))
                };
                (burn >= ctx.opp_lp() || !better).then(|| (92.0, vec![]))
            }
            SHELL if from == Some(Location::Graveyard) => (ctx.my_lp() > 2500 || ctx.in_hand(POLYMERIZATION) && ctx.my_lp() > 600).then(|| (91.0, vec![])),
            FUSION_SAGE => Some((94.0, vec![])),
            POLYMERIZATION => Some((86.0, vec![])),
            INSTANT_FUSION => {
                // A body for one turn: to be Tributed for Kurenai, to be Fenix's Pyro, or for the last points.
                let machine = holds(&ctx, &[TURTLE, ELECTRO, CYBER_PHOENIX]).is_some() || ours(&ctx).iter().any(|c| ctx.view_data(c).race & races::MACHINE != 0);
                let kurenai = ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, KURENAI));
                let other = holds(&ctx, &[SHELL, SOLAR_FLARE, FLAME_SPRITE, IGNIS]).is_some();
                (kurenai || ctx.in_hand(POLYMERIZATION) && machine && !other || ctx.monsters(ctx.opp).is_empty() && ctx.main1() && ctx.opp_lp() <= 1900 + ctx.my_best_attack()).then(|| (87.0, vec![]))
            }
            DATATRON if field => {
                let attack = t.view(c).is_some_and(|v| v.position.attack);
                (!attack || ctx.opp_lp() <= 600).then(|| (60.0, vec![]))
            }
            IGNIS if field => (100 * ctx.graveyard(ctx.me).iter().filter(|c| fire(&ctx, c)).count() as i32 >= ctx.opp_lp()).then(|| (95.0, vec![])),
            HIITA if field => ctx.hand().into_iter().find(|c| ctx.is(c, TYRANT)).and_then(|big| {
                let spent = ours(&ctx).into_iter().filter(|c| fire(&ctx, c) && code(&ctx, c) != HIITA).min_by_key(|c| c.attack)?;
                Some((85.0, vec![spent.at, big.at]))
            }),
            COMMANDO if field => {
                let shot = embers(&ctx).into_iter().max_by_key(|c| ctx.view_data(c).attack);
                shot.filter(|c| ctx.view_data(c).attack >= 1000 || ctx.view_data(c).attack >= ctx.opp_lp()).map(|c| (90.0, vec![c.at]))
            }
            JUDGMENT_LORD if field => {
                let lavals = ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).in_set(LAVAL)).count();
                let attacks = t.view(c).is_some_and(|v| ctx.can_attack(v)) && ctx.main1() && theirs < 2700;
                (ctx.opp_lp() <= 1000 || lavals > 0 && !attacks).then(|| (70.0, vec![]))
            }
            LAVALVAL if field => {
                let lavals = ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).in_set(LAVAL) && ctx.view_data(c).is_monster()).count();
                let target = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, LAVALVAL, true, false)).max_by_key(|c| ctx.threat(c));
                target.filter(|_| lavals >= 2).map(|c| (75.0, vec![c.at]))
            }
            REKINDLING => (self.rekindled(&ctx) > 0).then(|| (58.0, vec![])),
            FOOLISH => Some((93.0, vec![])),
            DEALINGS => holds(&ctx, &[HANDMAIDEN, SPRITE, LANCELORD, SHELL]).map(|_| (80.0, vec![])),
            ONE_FOR_ONE => {
                let made = self.tuned(&ctx, 1);
                let others = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster()).count();
                // Three cards for one body: when it is needed, or when the names in the Graveyard are.
                let wanted = theirs >= ctx.my_best_attack() && theirs < 2400 || ctx.in_hand(BURNER) || ctx.in_hand(REKINDLING);
                (made >= 2300 && others >= 1 && wanted).then(|| (57.0, vec![]))
            }
            TERRAFORMING => (!ctx.in_hand(MOLTEN) && !ctx.face_up_on_field(ctx.me, MOLTEN)).then(|| (88.0, vec![])),
            MOLTEN => (!ctx.face_up_on_field(ctx.me, MOLTEN) && (ours(&ctx).iter().any(|c| fire(&ctx, c)) || ctx.hand().len() <= 3)).then(|| (89.0, vec![])),
            SOUL_EXCHANGE => {
                let ruler = ours(&ctx).iter().any(|c| code(&ctx, c) == RULER);
                let pays = ctx.in_hand(THESTALOS) || !ruler && LARGE.iter().any(|l| ctx.in_hand(*l)) && !ours(&ctx).is_empty();
                ctx.monsters(ctx.opp).into_iter().max_by_key(|c| ctx.threat(c)).filter(|c| pays && !ctx.obs.summon_used && ctx.threat(c) >= 1700).map(|c| (56.0, vec![c.at]))
            }
            GOKA if field => (ctx.my_turn() && ctx.main1() && ours(&ctx).iter().any(|c| code(&ctx, c) == CRATER && holds(&ctx, &[GAIA_SOUL, THESTALOS]).is_some())).then(|| (40.0, vec![])),
            KID if field => (ctx.opp_lp() <= 500 * (ours(&ctx).len() as i32 - 1)).then(|| (95.0, vec![])),
            GAIA_SOUL if field => {
                let me = t.view(c)?;
                let spare: Vec<_> = ours(&ctx).into_iter().filter(|o| o.at != me.at && pyro(&ctx, o) && o.attack <= 1000).collect();
                let reach = ctx.monsters(ctx.opp).iter().any(|m| ctx.battle_stat(m) >= me.attack && ctx.battle_stat(m) < me.attack + 1000);
                (ctx.main1() && !spare.is_empty() && reach).then(|| (60.0, spare.iter().take(1).map(|c| c.at).collect()))
            }
            ARCHER if field => None,
            // Tokens are for the turn they are attacked in.
            FIRE_WALL => None,
            _ => return None,
        })
    }

    /// Worth of a Normal Summon face-up, an attacker counting about its ATK.
    fn body(&self, t: &Turn, k: u32) -> Option<f64> {
        let ctx = t.ctx;
        let data = ctx.data(k);
        let threat = ctx.opp_best_attack();
        let open = ctx.monsters(ctx.opp).is_empty();
        let attack = self.strength(&ctx, k);
        let tunes = if data.is_tuner() { self.tuned(&ctx, data.level) } else {
            ours(&ctx).iter().filter(|c| ctx.view_data(c).is_tuner() && c.level > 0).filter_map(|c| tactics::synchro_worth(self, &ctx, c.level + data.level)).max().unwrap_or(0)
        };
        let tuned = if tunes > 0 { 1200.0 + tunes as f64 * 0.3 } else { 0.0 };
        let stands = open || attack > threat;
        let fighter = if stands || attack >= 1600 { attack as f64 + if attack >= 1600 { 1500.0 } else { 300.0 } } else { 200.0 };
        let pyros = ours(&ctx).iter().filter(|c| pyro(&ctx, c)).count();
        let burial = ctx.graveyard(ctx.me).iter().filter(|c| pyro(&ctx, c) && ctx.view_data(c).is_monster()).count();
        let large = LARGE.iter().any(|l| ctx.in_hand(*l));
        Some(tuned + match k {
            // Two of them, or one beside another Pyro, cannot be attacked and burn every turn.
            SOLAR_FLARE if ours(&ctx).iter().any(|c| code(&ctx, c) == SOLAR_FLARE) => 4600.0,
            SOLAR_FLARE if pyros > 0 => 3900.0,
            SOLAR_FLARE => fighter.max(3000.0),
            TURTLE => 3150.0 + if ctx.obs.turn == 1 || ctx.in_hand(GOKA) { 400.0 } else { 0.0 },
            RULER if large => 3950.0,
            GUARDS if burial >= 4 && !ctx.in_hand(REKINDLING) => 5200.0,
            LANCELORD if tunes > 0 => 3600.0,
            LANCELORD if ctx.main1() && t.has(ChoiceKind::EnterBattle) && (open || ctx.monsters(ctx.opp).iter().any(|m| ctx.battle_stat(m) < attack)) => 3300.0,
            LANCELORD => return None,
            CANNON if ctx.banished(ctx.me).iter().any(|c| ctx.view_data(c).in_set(LAVAL) && ctx.view_data(c).attack >= 1500) => 4800.0,
            FIREDOG if ctx.monsters(ctx.opp).iter().any(|m| ctx.battle_stat(m) < attack) => fighter + 900.0,
            CRATER if ctx.in_hand(GOKA) => 4300.0,
            CRATER if holds(&ctx, &[GAIA_SOUL, THESTALOS, SOLAR_FLARE]).is_some() => 2600.0,
            CHIMERA if ctx.in_hand(GOKA) => 3500.0,
            KID => fighter,
            GAIA_SOUL if ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.monsters(ctx.opp).iter().any(|m| ctx.battle_stat(m) < attack && ctx.battle_stat(m) >= 1500) => 3400.0,
            GAIA_SOUL => return None,
            FLAME_SPRITE => if threat <= 1100 || ctx.face_up_on_field(ctx.me, BIND) { 3600.0 } else { 1500.0 },
            DATATRON => 1500.0,
            HANDMAIDEN | SPRITE | ORIGIN | GUARD | SHELL | ARCHER if tunes == 0 => return None,
            HIITA if ctx.in_hand(TYRANT) && ours(&ctx).iter().any(|c| fire(&ctx, c)) => 5200.0,
            _ => fighter,
        })
    }

    /// Whom UFO Turtle, or another recruiter of ours, brings from the Deck.
    fn recruit(&self, t: &Turn, k: u32) -> f64 {
        let ctx = t.ctx;
        let threat = ctx.opp_best_attack();
        let attack = self.strength(&ctx, k);
        let mine = ctx.my_turn();
        let more = !mine && ctx.monsters(ctx.opp).iter().filter(|m| m.position.attack).count() >= 2;
        let pyros = ours(&ctx).iter().filter(|c| pyro(&ctx, c)).count();
        let fights = if attack > threat { 1500.0 } else { 0.0 };
        attack as f64 + fights + match k {
            RULER if LARGE.iter().any(|l| ctx.in_hand(*l)) => 3000.0,
            TURTLE if more => 2500.0,
            TURTLE => 600.0,
            SOLAR_FLARE if pyros > 0 => 2400.0,
            SOLAR_FLARE => 1000.0,
            MILLER if !mine && names(&ctx) < 3 => 2600.0,
            CRATER if ctx.in_hand(GOKA) => 1900.0,
            SHELL => -500.0,
            _ => 0.0,
        }
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let own = matches!(t.decision.kind, DecisionKind::Idle) || matches!(t.decision.kind, DecisionKind::Chain { triggers: false, .. }) && ctx.my_turn() && ctx.obs.chain.is_empty();
        own && c.kind == ChoiceKind::Activate && matches!(self.play(t, c), Some(None))
    }

    fn value(&self, ctx: &Ctx, k: u32) -> Option<i32> {
        Some(match k {
            STENNON => 2750,
            DEITY => 2800,
            GREATER => 2420,
            DUAL_SLASHER => 2450,
            LAVALVAL => if ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).in_set(LAVAL)).count() >= 2 { 2600 } else { 2000 },
            URUQUIZAS => 2300,
            ANDROID => 2350,
            FENIX => 3400,
            SOLAR_FLARE => 1900,
            SABRE => 2100,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let best = t.choices().filter(|(i, c)| c.kind == ChoiceKind::Activate && t.fresh(*i)).filter_map(|(i, c)| self.play(t, c).flatten().map(|(w, at)| (w, i, at))).max_by(|a, b| a.0.total_cmp(&b.0));
        let (_, i, at) = best?;
        t.pick_targeting(i, at)
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        let data = ctx.data(k);
        let threat = ctx.opp_best_attack();
        if c.kind == ChoiceKind::NormalSummon {
            let ruler = ours(&ctx).iter().any(|c| code(&ctx, c) == RULER);
            let open = ctx.monsters(ctx.opp).is_empty();
            let attacks = ctx.main1() && t.has(ChoiceKind::EnterBattle);
            match k {
                HINO => {
                    let hits = attacks && (open || ctx.monsters(ctx.opp).iter().any(|m| m.position.face_up && m.position.attack && ctx.battle_stat(m) < 2800));
                    return Some((ruler && hits).then_some(if open { 7000.0 } else { 5900.0 }));
                }
                INFERNAL => {
                    let fuel = ctx.graveyard(ctx.me).iter().filter(|c| fire(&ctx, c) && ctx.view_data(c).is_monster()).count().min(ctx.spell_traps(ctx.opp).len());
                    return Some(ruler.then_some(5600.0 + 500.0 * fuel as f64));
                }
                TYRANT => return Some(ruler.then_some(6200.0)),
                THESTALOS if ruler && LARGE.iter().any(|l| ctx.in_hand(*l)) => return Some(None),
                COMMANDO => {
                    let shots = embers(&ctx).iter().filter(|c| ctx.view_data(c).attack >= 1000).count();
                    return Some((shots > 0).then_some(5000.0 + 300.0 * shots.min(3) as f64));
                }
                BURNER | JUDGMENT_LORD => return Some(None),
                LANCELORD => return Some(self.body(t, k)),
                _ => {}
            }
            if data.tributes() > 0 {
                return None;
            }
            return Some(self.body(t, k));
        }
        if data.tributes() > 0 {
            return Some(None);
        }
        Some(match k {
            // Destroyed by battle he sends two Lavals; nobody needs to see him first.
            MILLER if names(&ctx) < 4 => Some(3300.0),
            GUARD => Some(2300.0),
            CRATER if threat > 1000 => Some(2300.0),
            GARUDA | HIITA | DATATRON => Some(1700.0),
            FOX_FIRE => Some(2000.0),
            HEDGEHOG if threat > 800 => Some(1600.0),
            TURTLE | SOLAR_FLARE | RULER | INPACHI | FIREDOG | SABRE | SHAMAN => None,
            SHELL | HANDMAIDEN | SPRITE | ORIGIN | CHIMERA | DRAGNOV | FLAME_SPRITE => if ctx.monsters(ctx.me).is_empty() && threat > 0 && ctx.my_lp() <= threat + 1500 { Some(400.0) } else { None },
            _ if data.attack >= 1600 => None,
            _ if threat > self.strength(&ctx, k) => Some(data.defense as f64 + 200.0),
            _ => return None,
        })
    }

    fn brings(&self, _: &Ctx, k: u32) -> bool {
        matches!(k, GUARDS | CANNON | GOKA | SOLAR_FLARE)
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        Some(match k {
            GOKA => {
                // Best what wants to be destroyed; else a small body, when his own is needed.
                let fodder = ours(&ctx).into_iter().filter(|c| fire(&ctx, c) && code(&ctx, c) != GOKA).min_by_key(|c| c.attack);
                let wants = ours(&ctx).iter().any(|c| matches!(code(&ctx, c), CRATER | HEDGEHOG | FOX_FIRE) || ctx.view_data(c).attack <= 700);
                wants || fodder.is_some_and(|f| f.attack < 1900 && (ctx.opp_best_attack() >= f.attack || ctx.monsters(ctx.opp).is_empty()))
            }
            QUEEN => ctx.opp_best_attack() >= 2400,
            ORIGIN => self.tuned(&ctx, 2) > 0 || ctx.main1() && ctx.monsters(ctx.opp).is_empty(),
            _ => return None,
        })
    }

    fn extra_summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        (ctx.canonical(c.code()?) == BLACK_ROSE).then(|| (ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 1500).then_some(3500.0))
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        let k = ctx.canonical(c.code()?);
        Some(match k {
            HANDMAIDEN | MILLER | CANNON | TURTLE | CRATER | HEDGEHOG | FOX_FIRE | FIREDOG | CYBER_PHOENIX | WARRIOR | SHAMAN | GARUDA | SOLAR_FLARE | DEITY | INFERNAL => Response::new(130.0),
            LANCELORD => Response::new(120.0),
            FIRE_WALL => match ctx.incoming_attack() {
                Some((a, None)) if a.attack >= 1500 || a.attack >= ctx.my_lp() => Response::new(65.0),
                _ => Response::no(),
            },
            GUARDS => if ctx.in_hand(REKINDLING) && self.rekindled(&ctx) > 0 { Response::no() } else { Response::new(130.0) },
            VOLCANNON => {
                // Two for one: only for a monster Fenix would not beat, or for the last points.
                ctx.monsters(ctx.opp).into_iter().filter(|m| m.position.face_up && ctx.reaches(m, VOLCANNON, true, true)).max_by_key(|m| m.attack)
                    .filter(|m| m.attack >= 1900 || m.attack >= ctx.opp_lp()).map(|m| Response::targeting(125.0, vec![m.at])).unwrap_or_else(Response::no)
            }
            COUNTER => {
                let worth = match t.hostile_top() {
                    ygo_policies::agent::Hostile::Link(link) => {
                        let field = !ctx.monsters(ctx.me).is_empty() || ctx.spell_traps(ctx.me).len() >= 2;
                        field && !ctx.data(link.code).is(types::CONTINUOUS | types::EQUIP) || matches!(link.code, 53129443 | 83764718 | 19613556)
                    }
                    ygo_policies::agent::Hostile::Unseen => true,
                    ygo_policies::agent::Hostile::No => false,
                };
                if worth { Response::new(85.0) } else { Response::no() }
            }
            FENIX | COMMANDO | HIITA | IGNIS | KID | GOKA if c.at().is_some_and(|a| a.location == Location::MonsterZone) && !matches!(t.decision.kind, DecisionKind::Chain { triggers: true, .. }) => Response::no(),
            GOKA => Response::new(130.0),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let hint = t.decision.hint;
        let k = ctx.canonical(m.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        if m.at.controller != ctx.me {
            return None;
        }
        let copies = |k: u32| ctx.count_in(ctx.me, Location::Graveyard, k) as f64;
        if m.at.location == Location::Deck && hint == Hint::ToGraveyard {
            // A Handmaiden brings the next one; the last of them a name that is not there yet.
            return Some(match k {
                HANDMAIDEN if kindled(&ctx) || source == Some(MILLER) => 9000.0,
                HANDMAIDEN => 500.0,
                LANCELORD => 6000.0,
                SPRITE => 5500.0,
                WARRIOR => 5000.0,
                MILLER => 4500.0,
                CANNON => 4000.0,
                BURNER => 3500.0,
                SHELL => 6500.0,
                _ if ctx.data(k).in_set(LAVAL) => 3000.0,
                TURTLE => 2000.0,
                _ => return None,
            } - if k == HANDMAIDEN { 0.0 } else { 3000.0 * copies(k) });
        }
        if hint == Hint::SpecialSummon && m.at.location == Location::Deck {
            if source == Some(FIREDOG) {
                // It comes in our Battle Phase and attacks as well.
                return Some(self.strength(&ctx, k) as f64 + if ctx.data(k).is_tuner() { 300.0 } else { 0.0 });
            }
            return Some(self.recruit(t, k));
        }
        if hint == Hint::SpecialSummon && m.at.location == Location::Hand && source == Some(CRATER) {
            return Some(self.strength(&ctx, k) as f64 + if k == THESTALOS { 500.0 } else { 0.0 });
        }
        if hint == Hint::Destroy && m.at.location == Location::MonsterZone {
            return Some(match k {
                GOKA => -9000.0,
                CRATER if holds(&ctx, &[GAIA_SOUL, THESTALOS, SOLAR_FLARE]).is_some() => 5000.0,
                HEDGEHOG => 4000.0,
                _ => -(ctx.card(m.at).map_or(1000, |v| v.attack) as f64),
            });
        }
        if hint == Hint::AddToHand && m.at.location == Location::Graveyard && source == Some(HEDGEHOG) {
            return Some(self.strength(&ctx, k) as f64);
        }
        if hint == Hint::ToDeck {
            // Guards and Lavalval Dragon shuffle back what the Graveyard has twice.
            return Some(1000.0 * copies(k) - ctx.data(k).attack as f64 / 10.0 - if k == SHELL { 500.0 } else { 0.0 });
        }
        if hint == Hint::Banish && m.at.location == Location::Graveyard {
            if source == Some(COMMANDO) {
                return Some(ctx.data(k).attack as f64);
            }
            return Some(1000.0 * (copies(k) - 1.0) - ctx.data(k).attack as f64 / 10.0 - if ctx.data(k).defense == 200 { 400.0 } else { 0.0 } - if k == SHELL { 900.0 } else { 0.0 });
        }
        if hint == Hint::FusionMaterial {
            return Some(match k {
                SHELL => 900.0,
                ELECTRO => 300.0,
                TURTLE => 400.0,
                CYBER_PHOENIX => 350.0,
                SPARROW => 1000.0,
                SOLAR_FLARE => -500.0,
                _ => 0.0,
            } + if m.at.location == Location::Hand { 100.0 } else { 0.0 });
        }
        if hint == Hint::Tribute && ours(&ctx).iter().any(|c| code(&ctx, c) == RULER) && k == RULER {
            return Some(3000.0);
        }
        if matches!(hint, Hint::Discard | Hint::Tribute | Hint::Release) || hint == Hint::ToGraveyard {
            if source == Some(KURENAI) {
                return None;
            }
            let keep = self.keep(&ctx, k);
            if keep > 0 {
                return Some(-keep as f64);
            }
        }
        if hint == Hint::SynchroMaterial {
            let d = ctx.data(k);
            let ember = d.defense == 200 && d.attribute & attributes::FIRE != 0;
            return Some(-(value(self, &ctx, Some(k), None) as f64) - if d.is(types::SYNCHRO) { 1500.0 } else { 0.0 } + if ember { 600.0 } else { 0.0 });
        }
        None
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // UFO Turtle runs into something larger for the one that beats it, who still attacks this turn.
        if !ctx.is(attacker, TURTLE) || !target.position.face_up || !target.position.attack || ctx.effects_drained() || ctx.monsters_banished() {
            return None;
        }
        let gap = ctx.battle_stat(target) - attacker.attack;
        let bonus = attacker.attack - 1400;
        let sabre = ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).in_set(FLAMVELL)) && ctx.graveyard(ctx.opp).len() <= 4;
        let next = bonus + if sabre { 2100 } else { 1500 };
        (gap > 0 && gap <= 700 && next > ctx.battle_stat(target) && ctx.my_lp() > gap + 1500).then_some(Outcome::Trade)
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        // UFO Turtle stands to be attacked, and Datatron burns lying down.
        let ctx = t.ctx;
        let k = code(&ctx, card);
        !(k == TURTLE && card.position.attack && card.position.face_up)
    }

    fn position(&self, t: &Turn, k: u32) -> Option<Position> {
        let ctx = t.ctx;
        let k = ctx.canonical(k);
        let small = ctx.data(k).attack <= 500 && k != KID;
        (small && !ctx.monsters(ctx.opp).is_empty()).then_some(Position::FACE_UP_DEFENSE)
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        let k = t.decision.subject.map(|k| ctx.canonical(k))?;
        (k == GUARDS).then(|| !(ctx.in_hand(REKINDLING) && self.rekindled(&ctx) > 0))
    }
}
