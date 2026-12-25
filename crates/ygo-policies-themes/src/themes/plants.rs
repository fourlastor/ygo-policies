//! The `plants` theme: Plants who are worth more together, and a big one out
//! of the Deck.
//!
//! What the deck wants: Botanical Lion beside other Plants (300 ATK for each),
//! and Lonefire Blossom's effect paid with the smallest Plant of the field
//! for Tytannial, who then denies what aims at them: she pays with whoever is
//! lost anyway, and not for a trifle. A small Plant in Attack
//! Position before a Set Wall of Thorns is bait. Lord Poison attacks into
//! what is bigger once a big Plant lies in the Graveyard.
//!
//! How the variants go about it: seed-cannon and world-tree lay their
//! Continuous Spell before anything is Summoned or destroyed; Black Garden
//! comes after our own Summon, and under it our monsters are Set, not
//! Summoned; roses return a small Plant for Fallen Angel of Roses and Summon
//! it again; Twilight Rose Knight brings a second Plant and is tuned away.
use ygo_policies::agent::{value, Hostile, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{staples, tactics};

const BIRD: u32 = 75252099;
const BLACK_ROSE: u32 = 73580471;
const GARDEN: u32 = 71645242;
const BOMBARDMENT: u32 = 13438207;
const LION: u32 = 20546916;
const BOUNCER: u32 = 31615285;
const FIGHTER: u32 = 74440055;
const COPY: u32 = 66457407;
const DANDY: u32 = 15341821;
const EVIL: u32 = 85431040;
const FAIRY_KING: u32 = 45425051;
const FALLEN: u32 = 49674183;
const FRAGRANCE: u32 = 69584564;
const CEPHALOTUS: u32 = 82116191;
const HEDGE: u32 = 59042331;
const SHACKLES: u32 = 14730606;
const GRAVIROSE: u32 = 41201555;
const LEKUNGA: u32 = 62543393;
const LONEFIRE: u32 = 48686504;
const POISON: u32 = 40320754;
const MARK: u32 = 45247637;
const FERTILIZER: u32 = 44887817;
const NETTLES: u32 = 19505896;
const OVERDOOM: u32 = 87046457;
const AMARYLLIS: u32 = 23558733;
const PHOENIXIAN: u32 = 96553688;
const FOOD_CHAIN: u32 = 54451023;
const QUEEN: u32 = 96470883;
const THORN_QUEEN: u32 = 45500495;
const MAD: u32 = 95507060;
const REVIVAL: u32 = 12469386;
const REAVER: u32 = 39180960;
const TENTACLES: u32 = 41160533;
const WITCH: u32 = 23087070;
const CANNON: u32 = 81524977;
const DECEPTION: u32 = 18752938;
const FLAME: u32 = 38041940;
const SNAPDRAGON: u32 = 75673220;
const SPLENDID: u32 = 4290468;
const NUTRIENT: u32 = 28529976;
const CORN: u32 = 74983881;
const TERRAFORMING: u32 = 73628505;
const TREE: u32 = 5973663;
const TWILIGHT: u32 = 2986553;
const TYTANNIAL: u32 = 11819616;
const WALL: u32 = 2779999;
const POLLINOSIS: u32 = 91078716;
const OPPRESSION: u32 = 93016201;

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
        97204936 => 2600, // Gaia Knight
        50321796 => 2700, // Brionac
        26593852 => 2500, // Catastor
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

fn plant(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).race & races::PLANT != 0
}

fn plants(ctx: &Ctx) -> i32 {
    ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && plant(ctx, c)).count() as i32
}

/// Under Black Garden whatever is Summoned loses half its ATK for good, and
/// the other side gets a Token.
fn garden(ctx: &Ctx) -> bool {
    ctx.face_up_on_field(ctx.me, GARDEN) || ctx.face_up_on_field(ctx.opp, GARDEN)
}

/// Would both fields gone be a gain?
fn behind(ctx: &Ctx) -> bool {
    ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 1500
}

/// Copies of a card we have seen go by.
fn seen(ctx: &Ctx, code: u32) -> usize {
    [Location::Hand, Location::MonsterZone, Location::SpellTrapZone, Location::Graveyard, Location::Banished].iter().map(|l| ctx.count_in(ctx.me, *l, code)).sum()
}

/// Worth of a Plant that comes to the field without being Normal Summoned.
fn body(ctx: &Ctx, code: u32) -> f64 {
    let attack = f64::from(ctx.data(code).attack.max(0));
    match code {
        TYTANNIAL => 3400.0,
        QUEEN => 2700.0,
        // A Lonefire Blossom is the next big one.
        LONEFIRE if !garden(ctx) && (seen(ctx, TYTANNIAL) == 0 || seen(ctx, QUEEN) == 0) => 2900.0,
        LION => 1900.0 + 300.0 * f64::from(plants(ctx)),
        SPLENDID | THORN_QUEEN => 2600.0,
        FAIRY_KING => 2300.0,
        BOUNCER | AMARYLLIS => 0.0,
        _ => attack,
    }
}

impl Pilot {
    /// What it costs to give this monster of ours away, or to lose it.
    fn price(&self, ctx: &Ctx, card: &CardView) -> i32 {
        let code = code_of(ctx, card);
        if !plant(ctx, card) && code != TWILIGHT && extra_value(code).is_none() {
            return 0;
        }
        if ctx.view_data(card).is(types::TOKEN) {
            return 100 + card.attack / 10;
        }
        match code {
            DANDY => 50,
            EVIL | CORN | SNAPDRAGON | PHOENIXIAN | COPY => 300,
            LONEFIRE => 500,
            REVIVAL => 700,
            FLAME | NETTLES => 1200,
            LION => 2300,
            _ => value(self, ctx, None, Some(card)),
        }
    }

    fn cheapest<'a>(&self, ctx: &Ctx<'a>, up: bool) -> Option<(i32, &'a CardView)> {
        ctx.monsters(ctx.me).into_iter().filter(|c| (!up || c.position.face_up) && plant(ctx, c)).map(|c| (self.price(ctx, c), c)).min_by_key(|(price, _)| *price)
    }

    /// The Plant most worth raising.
    fn risen(ctx: &Ctx) -> Option<(f64, u32)> {
        ctx.graveyard(ctx.me).into_iter().filter(|c| plant(ctx, c)).map(|c| code_of(ctx, c)).filter(|c| !matches!(*c, POISON | AMARYLLIS | TENTACLES | BOUNCER)).map(|c| (body(ctx, c), c)).max_by(|a, b| a.0.total_cmp(&b.0))
    }

    fn effect(t: &Turn, code: u32, number: u64) -> Option<usize> {
        t.find_where(|c| c.kind == ChoiceKind::Activate && c.code() == Some(code) && c.description == (u64::from(code) << 20) + number && c.at().map(|at| at.location) == Some(Location::SpellTrapZone))
    }

    /// All our Plants once Raging Mad Plants made them bigger.
    fn mad(ctx: &Ctx) -> bool {
        let lies = ctx.graveyard(ctx.me).iter().filter(|c| plant(ctx, c)).count() as i32;
        let hits: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c) && plant(ctx, c)).map(|c| c.attack + 300 * lies).sum();
        let stops: i32 = ctx.monsters(ctx.opp).iter().map(|c| if c.position.attack { ctx.battle_stat(c) } else { 3000 }).sum();
        hits - stops >= ctx.opp_lp()
    }

    /// Splendid Rose halves the one in the way.
    fn splendid(t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let i = t.find_where(|c| c.kind == ChoiceKind::Activate && c.code() == Some(SPLENDID) && c.description == u64::from(SPLENDID) << 20)?;
        let target = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack && c.attack > 1400 && ctx.reaches(c, SPLENDID, true, false)).max_by_key(|c| c.attack)?;
        (ctx.main1() && t.has(ChoiceKind::EnterBattle)).then_some(())?;
        t.pick_targeting(i, vec![target.at])
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            TYTANNIAL => 3200,
            QUEEN => 2600,
            FALLEN => 2300,
            TENTACLES | FAIRY_KING => 2300,
            SPLENDID | THORN_QUEEN => 2600,
            LION => 2200 + 150 * plants(ctx).min(3),
            LONEFIRE => 2500,
            BOUNCER | BIRD | TWILIGHT => 2000,
            CEPHALOTUS => 1950,
            FIGHTER | GRAVIROSE => 1900,
            POISON => if Self::risen(ctx).map_or(false, |(worth, _)| worth >= 2300.0) { 2000 } else { 1600 },
            LEKUNGA | WITCH => 1700,
            FLAME | REAVER => 1600,
            DANDY | AMARYLLIS => 1500,
            HEDGE => 1400,
            NETTLES => 1300,
            REVIVAL => 1200,
            EVIL => 1100,
            COPY | SNAPDRAGON | PHOENIXIAN => 900,
            CORN => 800,
            GARDEN | TREE => 2300,
            CANNON => 2000,
            WALL => 2000,
            FERTILIZER => 2000,
            MARK => 2200,
            NUTRIENT => 1800,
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
        let act = c.kind == ChoiceKind::Activate;
        match code {
            // The Garden's second effect ends it with all our Plants.
            GARDEN if act && !hand && t.planning() => true,
            // After our own Summon.
            GARDEN if act && hand => ctx.face_up_on_field(ctx.me, GARDEN) || !ctx.obs.summon_used && t.has(ChoiceKind::NormalSummon) && ctx.monsters(ctx.me).len() < 2,
            TERRAFORMING => ctx.face_up_on_field(ctx.me, GARDEN) || ctx.in_hand(GARDEN),
            TREE | FERTILIZER if act && hand => ctx.face_up_on_field(ctx.me, code),
            LONEFIRE if act => garden(&ctx) || self.cheapest(&ctx, true).map_or(true, |(price, _)| price > 1300),
            MAD if act => !(ctx.main1() && t.has(ChoiceKind::EnterBattle) && Self::mad(&ctx)),
            DECEPTION if act => {
                let loaded = ctx.face_up_on_field(ctx.me, CANNON);
                !(ctx.in_hand(EVIL) || ctx.in_hand(CORN) && loaded || ctx.in_hand(PHOENIXIAN) && (loaded || ctx.in_hand(AMARYLLIS)))
            }
            NUTRIENT if act => garden(&ctx),
            EVIL if act => seen(&ctx, EVIL) >= 3 && ctx.opp_lp() > 300,
            CORN if act => ctx.my_lp() <= 2500 || garden(&ctx),
            FRAGRANCE if act => {
                let theirs = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && plant(&ctx, c));
                !theirs && self.cheapest(&ctx, true).map_or(true, |(price, _)| price > 700)
            }
            // The one who returns is Summoned again: not for what is as big.
            FALLEN if c.kind == ChoiceKind::SpecialSummon => garden(&ctx) || self.cheapest(&ctx, true).map_or(true, |(price, _)| price > 2050),
            COPY if act => true,
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [CANNON, TREE] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        // The Cannon: full, or enough.
        if let Some(i) = t.activate_from(CANNON, Location::SpellTrapZone) {
            let loads: Vec<i32> = ctx.spell_traps(ctx.me).iter().filter(|c| c.position.face_up && ctx.is(c, CANNON)).map(|c| c.counters as i32).collect();
            let most = loads.iter().copied().max().unwrap_or(0);
            if loads.iter().sum::<i32>() * 500 >= ctx.opp_lp() || most >= 5 || (most >= 4 && !ctx.spell_traps(ctx.opp).is_empty()) {
                let at = ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.is(c, CANNON)).max_by_key(|c| c.counters).map(|c| c.at);
                let i = t.find_where(|c| c.kind == ChoiceKind::Activate && c.code() == Some(CANNON) && c.at() == at).unwrap_or(i);
                return t.pick(i);
            }
        }
        // Flower Counters: three raise, two destroy.
        if Self::risen(&ctx).map_or(false, |(worth, _)| worth >= 2300.0) && !garden(&ctx) {
            if let Some(i) = Self::effect(t, TREE, 2) {
                return t.pick(i);
            }
        }
        if let Some(i) = Self::effect(t, TREE, 1) {
            let target = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, TREE, true, true)).max_by_key(|c| if c.known() { ctx.threat(c) } else { 1500 });
            if let Some(target) = target {
                if !target.known() || ctx.threat(target) >= 1400 {
                    return t.pick_targeting(i, vec![target.at]);
                }
            }
        }
        if let Some(i) = t.activate_from(FERTILIZER, Location::Hand) {
            return t.pick(i);
        }
        // Instead of the Normal Summon of this turn.
        if let Some(i) = t.activate_from(FERTILIZER, Location::SpellTrapZone) {
            let next = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0).map(|c| body(&ctx, code_of(&ctx, c))).fold(0.0, f64::max);
            if let Some((worth, code)) = Self::risen(&ctx) {
                if !garden(&ctx) && worth > next + 200.0 {
                    let at = ctx.graveyard(ctx.me).into_iter().find(|c| ctx.is(c, code)).map(|c| c.at);
                    return t.pick_targeting(i, at.into_iter().collect());
                }
            }
        }
        for code in [LONEFIRE, EVIL, PHOENIXIAN] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        for code in [DECEPTION, NUTRIENT, TERRAFORMING, FRAGRANCE, MAD] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(FALLEN), None) {
            return t.pick(i);
        }
        if let Some(i) = Self::splendid(t) {
            return Some(i);
        }
        // Black Rose Dragon turns a defender to 0 ATK.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) {
            if let Some(i) = t.activate_from(BLACK_ROSE, Location::MonsterZone) {
                let target = ctx.monsters(ctx.opp).into_iter().filter(|c| !c.position.attack && ctx.reaches(c, BLACK_ROSE, true, false)).max_by_key(|c| ctx.threat(c));
                if let Some(target) = target {
                    return t.pick_targeting(i, vec![target.at]);
                }
            }
        }
        if let Some(i) = t.activate_from(LEKUNGA, Location::MonsterZone) {
            return t.pick(i);
        }
        // 500 ATK for good, and a Plant raised if they destroy it.
        if let Some(i) = t.activate(FOOD_CHAIN).filter(|_| ctx.main1() && t.has(ChoiceKind::EnterBattle)) {
            if let Some(best) = ctx.monsters(ctx.me).into_iter().filter(|c| plant(&ctx, c) && c.attack >= 1400 && ctx.can_attack(c)).max_by_key(|c| c.attack) {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        if ctx.face_up_on_field(ctx.me, TENTACLES) && ctx.main1() && !ctx.monsters(ctx.opp).is_empty() {
            if let Some(i) = t.activate(SHACKLES) {
                return t.pick(i);
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        if let Some(i) = t.activate_from(GARDEN, Location::Hand) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(CORN, Location::MonsterZone) {
            return t.pick(i);
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        let data = ctx.data(code);
        let battle = t.has(ChoiceKind::EnterBattle);
        let threat = ctx.opp_best_attack();
        let food = self.cheapest(&ctx, false).map_or(9999, |(price, _)| price);
        let friend = ctx.hand().iter().any(|c| plant(&ctx, c) && ctx.view_data(c).level <= 4 && !ctx.is(c, BOUNCER));
        let big = seen(&ctx, TYTANNIAL) == 0 || seen(&ctx, QUEEN) == 0;
        if garden(&ctx) && data.tributes() == 0 {
            // Set and turned later it keeps all its ATK.
            return match c.kind {
                ChoiceKind::SetMonster => Some(Some(1500.0 + f64::from(data.attack.max(data.defense)) / 4.0)),
                _ => Some(None),
            };
        }
        Some(match (c.kind, code) {
            (ChoiceKind::NormalSummon, LONEFIRE) if big => Some(3800.0),
            (ChoiceKind::NormalSummon, TWILIGHT) => friend.then_some(3400.0),
            (ChoiceKind::NormalSummon, TYTANNIAL) if ctx.face_up_on_field(ctx.me, WITCH) => Some(3900.0),
            (ChoiceKind::NormalSummon, QUEEN) => (food <= 1700 || threat >= 2000 && food <= 2000).then_some(3500.0),
            (ChoiceKind::NormalSummon, FAIRY_KING | TENTACLES) => (food <= 1200).then_some(2700.0),
            (ChoiceKind::NormalSummon, FALLEN) => (food <= 1200).then_some(2600.0),
            (ChoiceKind::NormalSummon, LION) => Some(2500.0 + 300.0 * f64::from(plants(&ctx)) - if threat > 1900 + 300 * plants(&ctx) { 700.0 } else { 0.0 }),
            (ChoiceKind::NormalSummon, EVIL) => {
                let uses = ctx.in_hand(NUTRIENT) || ctx.face_up_on_field(ctx.me, CANNON) || ctx.in_hand(QUEEN) || ctx.face_up_on_field(ctx.me, LION);
                (uses && seen(&ctx, EVIL) == 1).then_some(3000.0)
            }
            (ChoiceKind::NormalSummon, REAVER) if threat < 1600 => Some(2000.0),
            (ChoiceKind::NormalSummon, REVIVAL) if threat < 1300 => Some(1700.0),
            (ChoiceKind::NormalSummon, PHOENIXIAN) if ctx.in_hand(AMARYLLIS) => Some(2600.0),
            (ChoiceKind::NormalSummon, CORN) if ctx.face_up_on_field(ctx.me, CANNON) && threat < 1500 => Some(1700.0),
            (ChoiceKind::NormalSummon, NETTLES) if ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.view_data(c).level == 4 && plant(&ctx, c)) => Some(2900.0),
            // Nobody Special Summons while a second Plant stands beside him.
            (ChoiceKind::NormalSummon, BOUNCER) => Some(if plants(&ctx) > 0 { 2900.0 } else { 2100.0 }),
            // Without a Plant to show he is gone at the end of the turn.
            (ChoiceKind::NormalSummon, GRAVIROSE) if ctx.hand().iter().filter(|c| plant(&ctx, c)).count() < 2 => Some(1200.0),
            (ChoiceKind::NormalSummon, WITCH) if ctx.in_hand(TYTANNIAL) || ctx.in_hand(QUEEN) => Some(2600.0),
            (ChoiceKind::NormalSummon, POISON) if threat >= 1500 && battle => Self::risen(&ctx).map_or(false, |(worth, _)| worth >= 2300.0).then_some(3000.0),
            (ChoiceKind::SetMonster, POISON) => Some(1900.0),
            (ChoiceKind::SetMonster, DANDY) => Some(2000.0),
            (ChoiceKind::SetMonster, REAVER) if threat >= 1600 => Some(1700.0),
            (ChoiceKind::NormalSummon, DANDY | SNAPDRAGON | HEDGE | COPY | CORN | NETTLES | PHOENIXIAN) => None,
            _ => return None,
        })
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        // Lord Poison's death raises a big one, who attacks after him.
        let ctx = t.ctx;
        let (worth, _) = Self::risen(&ctx)?;
        if worth < 2300.0 || garden(&ctx) || ctx.my_lp() < 2500 {
            return None;
        }
        let i = t.find_where(|c| c.kind == ChoiceKind::Attack && t.view(c).map_or(false, |v| ctx.is(v, POISON)))?;
        if !t.fresh(i) {
            return None;
        }
        let attack = t.view(t.choice(i))?.attack;
        let target = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack && c.attack >= attack && c.attack - attack <= 1300).min_by_key(|c| c.attack)?;
        t.pick_targeting(i, vec![target.at])
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(i);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        Some(match code {
            POISON | DANDY | SNAPDRAGON | FLAME | BIRD | TWILIGHT | REAVER | QUEEN | LEKUNGA => Response::new(130.0),
            REVIVAL | GARDEN => Response::new(120.0),
            BLACK_ROSE => if behind(&ctx) { Response::new(120.0) } else { Response::no() },
            GRAVIROSE => Response::new(125.0),
            AMARYLLIS => {
                let fuel = ctx.graveyard(ctx.me).iter().filter(|c| plant(&ctx, c) && !ctx.is(c, AMARYLLIS)).count();
                if at.location != Location::Graveyard || fuel >= 1 { Response::new(110.0) } else { Response::no() }
            }
            SPLENDID if ctx.my_turn() && ctx.phase() != Some(Phase::Main1) && ctx.monsters(ctx.opp).is_empty() => Response::new(110.0),
            TYTANNIAL => {
                let link = match t.hostile_top() {
                    Hostile::Link(link) => link,
                    _ => return Some(Response::no()),
                };
                // What it takes, or only holds, is saved for the Plant she
                // pays with; one that is lost anyway pays nothing, saves not
                // itself.
                let lost = |at: CardRef| link.targets.contains(&at) && staples::doomed(&ctx, link, at);
                let aimed: Vec<&CardView> = link.targets.iter().filter(|x| x.controller == ctx.me).filter_map(|x| ctx.card(*x)).collect();
                let saved = |payer: &CardView| -> i32 {
                    let others = aimed.iter().filter(|v| v.at != payer.at);
                    let kept: i32 = others.map(|v| value(self, &ctx, None, Some(v)) * if lost(v.at) { 10 } else if v.at.location == Location::MonsterZone { 4 } else { 0 } / 10).sum();
                    kept - if lost(payer.at) { -350 } else { self.price(&ctx, payer) }
                };
                let payer = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && plant(&ctx, c)).max_by_key(|c| saved(c))?;
                if saved(payer) >= 300 { Response::targeting(112.0, vec![payer.at]) } else { Response::no() }
            }
            // Turned up before they Special Summon; then each one costs 800.
            OPPRESSION => {
                let up = ctx.card(at).map_or(false, |c| c.position.face_up);
                if up {
                    Response::new(if !t.own_top() && !ctx.my_turn() && ctx.my_lp() > 1200 { 95.0 } else { 0.0 })
                } else {
                    Response::new(if !ctx.my_turn() && ctx.my_lp() > 2000 { 60.0 } else { 0.0 })
                }
            }
            POLLINOSIS => {
                let (price, payer) = self.cheapest(&ctx, false)?;
                match t.hostile_top() {
                    Hostile::Link(link) => {
                        let lost = |c: &CardView| staples::doomed(&ctx, link, c.at);
                        let total: i32 = ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me)).filter(|c| c.at != at && lost(c)).map(|c| value(self, &ctx, None, Some(c))).sum();
                        let paid = if lost(payer) { 0 } else { price };
                        if total >= paid + 700 { Response::targeting(81.0, vec![payer.at]) } else { return None }
                    }
                    _ => {
                        let Some((card, summoned)) = staples::opponent_summoning(&ctx) else { return None };
                        let data = ctx.data(summoned);
                        let theirs = card.attack.max(data.attack) + if data.is_extra() { 400 } else { 0 };
                        // It costs one of ours for one that ours do not beat.
                        if !t.own_top() && theirs >= 2000 && theirs >= price && card.attack.max(data.attack) >= ctx.my_best_attack() { Response::targeting(78.0, vec![payer.at]) } else { return None }
                    }
                }
            }
            BOMBARDMENT => Response::new(90.0),
            HEDGE => match ctx.incoming_attack() {
                Some((attacker, Some(target))) if ctx.attack_hurts(attacker, Some(target)) && value(self, &ctx, None, Some(target)) >= 2200 && (!target.position.attack || ctx.my_lp() > 4000) => Response::new(75.0),
                _ => Response::no(),
            },
            OVERDOOM => {
                let next = ctx.face_up_on_field(ctx.me, FERTILIZER) && ctx.my_turn() && ctx.main1() && Self::risen(&ctx).is_some();
                let dies = matches!(ctx.incoming_attack(), Some((a, Some(b))) if ctx.is(b, POISON) && ctx.attack_hurts(a, Some(b))) && Self::risen(&ctx).is_some();
                if next || dies { Response::new(70.0) } else { Response::no() }
            }
            FOOD_CHAIN => match (ctx.battle_attacker(), ctx.battle_target()) {
                (Some(a), Some(b)) => {
                    let (own, their) = if a.at.controller == ctx.me { (a, b) } else { (b, a) };
                    let close = own.position.face_up && plant(&ctx, own) && own.attack <= ctx.battle_stat(their) && own.attack + 500 > ctx.battle_stat(their) && own.position.attack;
                    if close { Response::targeting(80.0, vec![own.at]) } else { Response::no() }
                }
                _ => Response::no(),
            },
            SHACKLES => {
                let ready = ctx.my_turn() && ctx.main1() && ctx.face_up_on_field(ctx.me, TENTACLES) && !ctx.monsters(ctx.opp).is_empty();
                if ready { Response::new(60.0) } else { Response::no() }
            }
            MAD if t.decision.kind != DecisionKind::Idle => Response::no(),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(m.code?);
        let by = t.memory.last_activated.map(|c| ctx.canonical(c)).unwrap_or(0);
        let mine = m.at.controller == ctx.me;
        let hint = t.decision.hint;
        if hint == Hint::AttackTarget && !mine {
            return declined(&ctx, m);
        }
        if by == FRAGRANCE && matches!(hint, Hint::Destroy | Hint::Target) {
            let card = ctx.card(m.at)?;
            return Some(match (mine, code) {
                (true, FLAME) if !ctx.graveyard(ctx.me).is_empty() => 900.0,
                (true, _) => 600.0 - f64::from(self.price(&ctx, card)),
                _ => 700.0 + f64::from(ctx.threat(card)) / 10.0,
            });
        }
        if !mine {
            return None;
        }
        match hint {
            Hint::SpecialSummon if by == NUTRIENT => Some(if code == LONEFIRE { 3000.0 } else { body(&ctx, code) }),
            // Level 3 beside the Knight is Splendid Rose or Queen of Thorns.
            Hint::SpecialSummon if by == TWILIGHT && code == FLAME => Some(2700.0),
            Hint::SpecialSummon if by == DECEPTION => Some(match code {
                EVIL => 3000.0,
                PHOENIXIAN if ctx.in_hand(AMARYLLIS) => 2900.0,
                PHOENIXIAN => 2000.0,
                _ => 1000.0,
            }),
            Hint::SpecialSummon => Some(body(&ctx, code)),
            Hint::Release | Hint::Tribute | Hint::ReturnToHand if m.at.location == Location::MonsterZone => {
                let card = ctx.card(m.at)?;
                // Rose Witch counts double for a big Plant.
                let price = if hint == Hint::Tribute && code == WITCH && t.decision.minimum > 1 { 0 } else { self.price(&ctx, card) };
                let back = match code {
                    _ if hint != Hint::ReturnToHand => 0,
                    DANDY | EVIL => 500,
                    _ => 0,
                };
                Some(-f64::from(price + back))
            }
            Hint::ToGraveyard if m.at.location == Location::Deck => Some(match code {
                DANDY => 5000.0,
                LONEFIRE if ctx.face_up_on_field(ctx.me, FERTILIZER) || ctx.in_hand(FERTILIZER) => 4000.0,
                SNAPDRAGON => 3500.0,
                FLAME | REAVER => 2000.0,
                EVIL | COPY | NETTLES => 1500.0,
                _ => 500.0,
            }),
            Hint::Discard | Hint::ToGraveyard if m.at.location == Location::Hand => Some(match code {
                DANDY => 5000.0,
                SNAPDRAGON => 3500.0,
                TYTANNIAL | QUEEN if ctx.in_hand(FERTILIZER) || ctx.face_up_on_field(ctx.me, FERTILIZER) || ctx.in_hand(POISON) => 3000.0,
                AMARYLLIS => 2900.0,
                _ => -f64::from(value(self, &ctx, Some(code), None)),
            }),
            Hint::Banish if m.at.location == Location::Graveyard => Some(match code {
                TYTANNIAL | QUEEN | AMARYLLIS => -3000.0,
                LONEFIRE | LION => -2000.0,
                REVIVAL => -1500.0,
                _ => -f64::from(ctx.data(code).attack),
            }),
            Hint::AddToHand => Some(if ctx.in_hand(code) { 0.0 } else { f64::from(value(self, &ctx, Some(code), None)) }),
            Hint::SynchroMaterial => {
                let card = ctx.card(m.at)?;
                Some(-f64::from(self.price(&ctx, card)) - if ctx.data(code).is(types::SYNCHRO) { 2000.0 } else { 0.0 } + if code == TWILIGHT { 1500.0 } else { 0.0 })
            }
            _ => None,
        }
    }

    /// Queen Angel of Roses comes for one Plant, not for two.
    fn option(&self, t: &Turn) -> Option<usize> {
        t.choices().find(|(_, c)| c.description == u64::from(QUEEN) << 20).map(|(i, _)| i)
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        match t.decision.subject.map(|c| t.ctx.canonical(c))? {
            GRAVIROSE | POISON | FRAGRANCE | EVIL | TWILIGHT => Some(true),
            BLACK_ROSE => Some(behind(&t.ctx)),
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        match t.ctx.canonical(code) {
            // Two others of ours gain 500 each while he defends.
            FAIRY_KING if plants(&t.ctx) >= 2 => Some(Position::FACE_UP_DEFENSE),
            LONEFIRE | DANDY | CORN | EVIL => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        // Or as a body, when Twilight Rose Knight is all they may attack.
        let bait = ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, TWILIGHT)) && ctx.opp_best_attack() > 1000 && ctx.opp_best_attack() < 2400;
        (ctx.canonical(c.code()?) == BLACK_ROSE).then(|| bait || behind(&ctx))
    }
}
