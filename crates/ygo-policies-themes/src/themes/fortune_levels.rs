//! The `fortune-levels` theme: the Fortune Ladies, who gain a Level in each
//! Standby Phase of ours and ATK with it.
//!
//! What the deck wants: Fortune Lady Light face-up and then taken off the field
//! by a card effect, for she brings any other Lady out of the Deck: Fire, who
//! destroys his best monster and burns its ATK, Water beside another Lady for
//! two cards, else Earth or Dark, who grow by 400 a turn. So the pilot counts
//! what can move her this turn (Dimensionhole, Future Visions, Interdimensional
//! Matter Transporter, Slip of Fortune, Dark Hole, Kinka-byo, who takes her
//! along when it goes back to the hand) and Summons her when there is something.
//!
//! ladder: with a Tuner of Level 2 a Lady who has grown is any Synchro Monster
//! from 5 to 8. solitaire: Solitaire Magician takes three Levels of a Lady and
//! destroys a monster each turn; Time Passage gives them. visions: under Future
//! Visions whoever is Normal Summoned steps out until the next Standby Phase:
//! Beast King Barbaros returns with 3000 ATK.
//!
//! What this does not answer the hand-made pilot of the Fortune Ladies does.
use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::races;
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::fortune_lady::FortuneLady;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{staples, tactics};

const LIGHT: u32 = 34471458;
const FIRE: u32 = 71870152;
const WIND: u32 = 82693917;
const WATER: u32 = 29088922;
const DARK: u32 = 55586621;
const EARTH: u32 = 82971335;
const LADIES: [u32; 6] = [LIGHT, FIRE, WIND, WATER, DARK, EARTH];

const SOLITAIRE: u32 = 28966434;
const VALKYRIA: u32 = 80304126;
const CATOBLEPAS: u32 = 54360049;
const BARBAROS: u32 = 78651105;
const KINKA: u32 = 45452224;
const MONK: u32 = 423585;
const BREAKER: u32 = 71413901;
const NIGHTS_END: u32 = 36107810;
const KREBONS: u32 = 59575539;
const PLAGUE: u32 = 33420078;
const ARCANITE: u32 = 31924889;
const EXPLOSIVE: u32 = 33413279;

const HOLE: u32 = 22959079;
const VISIONS: u32 = 87902575;
const TERRAFORMING: u32 = 73628505;
const TIME: u32 = 94068856;
const DIMENSION: u32 = 28553439;
const STAR_BLAST: u32 = 67196946;
const FUTURE: u32 = 68663748;
const ONE: u32 = 2295440;
const TELEPORT: u32 = 67723438;
const BOOST: u32 = 98143165;
const DARK_HOLE: u32 = 53129443;
const REBORN: u32 = 83764718;

const TRANSPORTER: u32 = 36261276;
const SLIP: u32 = 72885174;
const DORA: u32 = 67464807;
const CIRCLE: u32 = 50755;
const MINIATURIZE: u32 = 34815282;

#[derive(Clone, Default)]
pub struct Pilot {
    /// Dora of Fate: the turn it was activated and the Level it waits for.
    fate: Option<(u32, u32)>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<FortuneLady>::default()]))
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |code| ctx.canonical(code))
}

fn caster(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).race & races::SPELLCASTER != 0
}

fn lady(ctx: &Ctx, card: &CardView) -> bool {
    LADIES.contains(&code_of(ctx, card))
}

/// ATK a Lady has for each Level; none for who is no Lady.
fn rate(code: u32) -> i32 {
    match code {
        LIGHT | FIRE => 200,
        WIND | WATER => 300,
        DARK | EARTH => 400,
        _ => 0,
    }
}

/// ATK with which this card comes.
fn arrives(ctx: &Ctx, code: u32) -> i32 {
    let data = ctx.data(code);
    if rate(code) > 0 { rate(code) * data.level as i32 } else { data.attack }
}

fn up<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me)).find(|c| c.position.face_up && ctx.is(c, code))
}

fn set(ctx: &Ctx, code: u32) -> bool {
    ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up && ctx.is(c, code))
}

/// Ladies face-up who let Fortune Lady Water draw.
fn company(ctx: &Ctx) -> usize {
    ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && lady(ctx, c) && !ctx.is(c, WATER)).count()
}

/// The best face-up monster of theirs, by the ATK Fire would burn.
fn burned(ctx: &Ctx) -> i32 {
    ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up && ctx.reaches(c, FIRE, true, true)).map(|c| c.attack).max().unwrap_or(0)
}

/// Our Deck is not shown to us: what has not been seen of the copies the lists
/// play lies there.
fn in_deck(ctx: &Ctx, code: u32) -> bool {
    let ladder = !ctx.pile(ctx.me, Location::Extra).is_empty();
    let copies = match code {
        WATER if ladder => 3,
        LIGHT if !ladder => 3,
        FIRE if ladder => 1,
        WIND if !ladder => 1,
        EARTH if ladder => 1,
        _ => 2,
    };
    let places = [Location::Hand, Location::MonsterZone, Location::SpellTrapZone, Location::Graveyard, Location::Banished];
    places.iter().map(|place| ctx.count_in(ctx.me, *place, code)).sum::<usize>() < copies
}

/// The field changed under our attack: not into what it does not beat.
fn declined(ctx: &Ctx, m: &Member) -> Option<f64> {
    let (attacker, target) = (ctx.battle_attacker()?, ctx.card(m.at)?);
    let beaten = matches!(tactics::default_outcome(ctx, attacker, target, 0), Outcome::Win { .. });
    (attacker.at.controller == ctx.me && !beaten).then_some(-1000.0)
}

/// What a Lady does who comes by the effect of another.
fn called(ctx: &Ctx, code: u32) -> f64 {
    let attack = burned(ctx);
    match code {
        FIRE if attack >= ctx.opp_lp() => 9999.0,
        FIRE if attack >= 1000 => 3000.0 + f64::from(attack) / 10.0,
        WATER if company(ctx) > 0 => 2950.0,
        // She revives who falls, when one of ours wins a battle.
        DARK => {
            let fallen = ctx.graveyard(ctx.me).iter().any(|c| lady(ctx, c));
            let prey = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.battle_stat(c) < 2000);
            if fallen && prey && ctx.my_turn() { 2750.0 } else { 2500.0 }
        }
        EARTH => 2650.0,
        WIND => 900.0,
        FIRE => 500.0,
        LIGHT => 400.0,
        _ => f64::from(arrives(ctx, code)),
    }
}

/// What a card of the hand or the Deck is worth where it comes by another
/// effect.
fn brought(ctx: &Ctx, code: u32) -> i32 {
    match code {
        WATER if company(ctx) > 0 => 3000,
        EARTH => 2700,
        DARK => 2300,
        VALKYRIA if up(ctx, VALKYRIA).is_some() => 2400,
        LIGHT | FIRE => 100,
        _ => arrives(ctx, code),
    }
}

/// Can Light be moved by an effect of ours after she is Summoned?
fn moves_now(ctx: &Ctx) -> bool {
    up(ctx, VISIONS).is_some() || ctx.in_hand(HOLE)
}

/// Something waits that moves her when she is attacked.
fn guarded(ctx: &Ctx) -> bool {
    [TRANSPORTER, SLIP].iter().any(|c| set(ctx, *c) || ctx.in_hand(*c))
}

impl Pilot {
    fn price(&self, ctx: &Ctx, card: &CardView) -> i32 {
        match code_of(ctx, card) {
            KINKA | MONK => 300,
            LIGHT => if moves_now(ctx) || guarded(ctx) { 1500 } else { 400 },
            KREBONS | NIGHTS_END | PLAGUE => 900,
            BREAKER if card.counters == 0 => 1000,
            BARBAROS => card.attack,
            code if rate(code) > 0 => card.attack + 500,
            _ => value(self, ctx, None, Some(card)),
        }
    }

    fn payer<'a>(&self, ctx: &Ctx<'a>) -> Option<(i32, &'a CardView)> {
        ctx.monsters(ctx.me).into_iter().map(|c| (self.price(ctx, c), c)).min_by_key(|(price, _)| *price)
    }

    /// Who is Tributed for Magical Dimension, where it pays.
    fn swapped(&self, ctx: &Ctx) -> Option<(i32, CardRef)> {
        let best = ctx.hand().iter().filter(|c| caster(ctx, c)).map(|c| brought(ctx, code_of(ctx, c))).max().filter(|b| *b >= 1500)?;
        let threat = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, DIMENSION, false, true)).map(|c| ctx.threat(c)).max()?;
        let (price, payer) = self.payer(ctx)?;
        Some((best - price + threat, payer.at)).filter(|(gain, _)| *gain >= 1500)
    }

    /// Solitaire Magician: who loses three Levels, and who is destroyed.
    fn duet(ctx: &Ctx) -> Option<(CardRef, CardRef)> {
        let lowered = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && lady(ctx, c) && c.level >= 4).min_by_key(|c| (rate(code_of(ctx, c)) * 3, c.attack))?;
        let target = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, SOLITAIRE, true, true)).max_by_key(|c| ctx.threat(c))?;
        (ctx.threat(target) >= 1200).then_some((lowered.at, target.at))
    }

    /// A Lady a Tuner of Level 2 would make more of.
    fn rung(ctx: &Ctx) -> bool {
        let threat = ctx.opp_best_attack();
        ctx.monsters(ctx.me).iter().any(|c| {
            c.position.face_up
                && !ctx.view_data(c).is_tuner()
                && !ctx.view_data(c).is_extra()
                && (3..=6).contains(&c.level)
                && (c.attack <= 1600 || threat >= c.attack)
        })
    }

    /// The best of both Graveyards for Monster Reborn.
    fn returned(ctx: &Ctx) -> Option<(i32, CardRef)> {
        let own = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).is_monster()).map(|c| (brought(ctx, code_of(ctx, c)), c.at));
        let his = ctx.graveyard(ctx.opp).into_iter().filter(|c| ctx.view_data(c).is_monster()).map(|c| (ctx.view_data(c).attack, c.at));
        own.chain(his).max_by_key(|(worth, _)| *worth).filter(|(worth, _)| *worth >= 2000)
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            LIGHT => 1700,
            BARBAROS => 2300,
            KINKA => if ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, LIGHT)) { 2000 } else { 1000 },
            SOLITAIRE => 2000,
            CATOBLEPAS | VALKYRIA => 1900,
            NIGHTS_END | KREBONS => 1300,
            HOLE => 1600,
            VISIONS => if up(ctx, VISIONS).is_some() { 200 } else { 2400 },
            TERRAFORMING => if up(ctx, VISIONS).is_some() || ctx.in_hand(VISIONS) { 150 } else { 2300 },
            TIME => 1200,
            DIMENSION => 1900,
            STAR_BLAST => 900,
            FUTURE => 1900,
            ONE => 1300,
            TRANSPORTER => 1500,
            SLIP => 1600,
            DORA => 300,
            BOOST => 700,
            ARCANITE => 3300,
            EXPLOSIVE => 2700,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        let Some(at) = choice.at() else { return false };
        if at.controller != ctx.me || choice.kind != ChoiceKind::Activate {
            return false;
        }
        let idle = t.planning();
        match code {
            VISIONS => up(&ctx, VISIONS).is_some(),
            TERRAFORMING => up(&ctx, VISIONS).is_some() || ctx.in_hand(VISIONS),
            // Light, or Barbaros who returns with all his ATK.
            HOLE => {
                let light = up(&ctx, LIGHT).is_some() && [FIRE, WATER, DARK, EARTH].iter().any(|c| in_deck(&ctx, *c));
                let king = up(&ctx, BARBAROS).is_some_and(|c| c.attack < 3000 && !ctx.can_attack(c)) && (ctx.monsters(ctx.me).len() > 1 || ctx.opp_attack_potential() + 1500 < ctx.my_lp());
                !light && !king
            }
            SOLITAIRE => Self::duet(&ctx).is_none(),
            TIME if idle => true,
            DIMENSION if idle => {
                let walled = ctx.opp_best_attack() >= ctx.my_best_attack();
                !self.swapped(&ctx).is_some_and(|(gain, _)| gain >= 2500 && walled)
            }
            STAR_BLAST => {
                let big = ctx.in_hand(DARK) || ctx.in_hand(EARTH);
                !big || ctx.obs.summon_used || ctx.my_lp() < 2500 || !ctx.main1()
            }
            ONE => {
                let use_of_her = ctx.in_hand(HOLE) || set(&ctx, TRANSPORTER) || set(&ctx, SLIP) || !ctx.obs.summon_used && (ctx.in_hand(DARK) || ctx.in_hand(EARTH));
                !use_of_her || ctx.hand_size(ctx.me) < 3
            }
            TELEPORT => !Self::rung(&ctx),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let theirs = ctx.monsters(ctx.opp);
        if let Some(i) = t.activate(FUTURE) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(VISIONS, Location::Hand).or_else(|| t.activate(TERRAFORMING)) {
            return t.pick(i);
        }
        // All of his for what little we have, and Light brings another.
        if let Some(i) = t.activate(DARK_HOLE) {
            let lost: i32 = ctx.monsters(ctx.me).iter().map(|c| if ctx.is(c, LIGHT) && c.position.face_up { -1500 } else { self.price(&ctx, c) }).sum();
            let gone: i32 = theirs.iter().map(|c| ctx.threat(c)).sum();
            if gone - lost >= 1800 {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(HOLE) {
            let who = up(&ctx, LIGHT).or_else(|| up(&ctx, BARBAROS));
            if let Some(who) = who {
                return t.pick_targeting(i, vec![who.at]);
            }
        }
        if let Some(i) = t.activate(REBORN) {
            if let Some((_, at)) = Self::returned(&ctx) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some(i) = t.activate_from(SOLITAIRE, Location::MonsterZone) {
            if let Some((who, target)) = Self::duet(&ctx) {
                return t.pick_targeting(i, vec![who, target]);
            }
        }
        // Three Levels for a Lady who has none to give.
        if up(&ctx, SOLITAIRE).is_some() && !t.memory.activated.contains(&SOLITAIRE) && theirs.iter().any(|c| c.position.face_up && ctx.threat(c) >= 1700) {
            let short = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && lady(&ctx, c)).max_by_key(|c| c.level);
            if let (Some(who), Some(i)) = (short.filter(|c| c.level < 4), t.find_where(|c| c.kind == ChoiceKind::Activate && c.code().map(|c| ctx.canonical(c)) == Some(TIME))) {
                return t.pick_targeting(i, vec![who.at]);
            }
        }
        for code in [ONE, STAR_BLAST, TELEPORT] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(DIMENSION) {
            if let Some((_, payer)) = self.swapped(&ctx) {
                return t.pick_targeting(i, vec![payer]);
            }
        }
        if let Some(i) = t.activate_from(ARCANITE, Location::MonsterZone) {
            let rank = |c: &CardView| if c.at.location == Location::SpellTrapZone && !c.position.face_up { 1600 } else { ctx.threat(c) };
            let best = theirs.iter().copied().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, ARCANITE, true, true)).max_by_key(|c| rank(c));
            if let Some(best) = best.filter(|c| rank(c) >= 1000) {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        let summon = c.kind == ChoiceKind::NormalSummon;
        let threat = ctx.opp_best_attack();
        let visions = up(&ctx, VISIONS).is_some();
        let theirs = !ctx.monsters(ctx.opp).is_empty();
        let ladies = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && lady(&ctx, c)).count();
        let backrow = ctx.spell_traps(ctx.opp).len();
        // Dora of Fate waits for this Level.
        if summon && self.fate.is_some_and(|(turn, level)| ctx.obs.turn == turn + 1 && ctx.data(code).level == level) {
            return Some(Some(4200.0));
        }
        Some(match code {
            LIGHT if summon => {
                if moves_now(&ctx) {
                    Some(3600.0)
                } else if guarded(&ctx) {
                    Some(2450.0)
                } else if !theirs {
                    Some(1500.0)
                } else {
                    None
                }
            }
            LIGHT => (theirs && !moves_now(&ctx) && !guarded(&ctx)).then_some(900.0),
            // She takes Light along when she goes.
            KINKA => (summon && ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, LIGHT)) && ctx.free_monster_zones(ctx.me) >= 2).then_some(3500.0),
            BARBAROS if summon => Some(if visions { if ctx.monsters(ctx.me).is_empty() && ctx.opp_attack_potential() >= ctx.my_lp() { 500.0 } else { 3000.0 } } else { 2450.0 }),
            CATOBLEPAS if summon => Some(if threat <= 1800 { 2350.0 } else { 1700.0 }),
            SOLITAIRE if summon => {
                let ready = !visions && ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && lady(&ctx, c) && (c.level >= 4 || ctx.in_hand(TIME)));
                Some(if ready && threat >= 1200 { 3450.0 } else if threat <= 1600 { 1800.0 } else { 1200.0 })
            }
            WIND if summon && backrow > 0 => Some(1900.0 + 500.0 * backrow.min(ladies + 1) as f64),
            VALKYRIA if summon => {
                if up(&ctx, VALKYRIA).is_some() {
                    Some(3300.0)
                } else {
                    Some(if ladies > 0 { 2550.0 } else if threat <= 1600 { 2200.0 } else { 1500.0 })
                }
            }
            NIGHTS_END | KREBONS | PLAGUE if summon && Self::rung(&ctx) => Some(3200.0),
            NIGHTS_END | PLAGUE if summon => (!theirs).then_some(1000.0),
            KREBONS if summon => Some(1500.0),
            MONK if summon => {
                let spell = ctx.hand().iter().any(|c| ctx.view_data(c).is_spell() && value(self, &ctx, c.code, None) < 1700);
                spell.then_some(if company(&ctx) > 0 && in_deck(&ctx, WATER) { 3300.0 } else { 2100.0 })
            }
            _ => return None,
        })
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(i);
        let code = ctx.canonical(choice.code()?);
        let theirs = ctx.monsters(ctx.opp);
        let opening = !ctx.my_turn() && ctx.phase() == Some(Phase::BattleStart);
        Some(match code {
            LIGHT | FIRE | WATER | DARK | EARTH | WIND | KINKA | NIGHTS_END => Response::new(130.0),
            CATOBLEPAS => {
                let fresh = ctx.obs.event_cards.iter().filter(|(at, _)| at.controller == ctx.opp).filter_map(|(at, _)| ctx.card(*at)).map(|c| ctx.threat(c)).max().unwrap_or(1500);
                if fresh >= 1000 { Response::new(130.0) } else { Response::no() }
            }
            TRANSPORTER => {
                let light = up(&ctx, LIGHT);
                if let Some(light) = light {
                    let hit = ctx.incoming_attack().is_some_and(|(_, b)| b.is_none_or(|b| b.at == light.at));
                    let gone = t.hostile_top().matches(|link| staples::doomed(&ctx, link, light.at));
                    // In our turn who comes attacks; Fire is worth it always.
                    let ours = ctx.my_turn() && ctx.main1() && ctx.obs.chain.is_empty() && ctx.obs.turn > 1;
                    if hit || gone || opening && burned(&ctx) >= 1000 || ours {
                        return Some(Response::targeting(92.0, vec![light.at]));
                    }
                }
                // Barbaros comes back with 3000.
                let saved = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.attack >= 1500).find(|c| {
                    let hurt = ctx.incoming_attack().is_some_and(|(a, b)| b.is_some_and(|b| b.at == c.at) && ctx.attack_hurts(a, b));
                    hurt || t.hostile_top().matches(|link| staples::doomed(&ctx, link, c.at))
                });
                match saved {
                    Some(card) if light.is_none() || ctx.is(card, BARBAROS) => Response::targeting(75.0, vec![card.at]),
                    _ => Response::no(),
                }
            }
            SLIP => match ctx.incoming_attack() {
                Some((attacker, Some(target))) if ctx.is(target, LIGHT) && target.position.face_up || ctx.attack_hurts(attacker, Some(target)) => Response::new(if ctx.is(target, LIGHT) { 91.0 } else { 60.0 }),
                _ => Response::no(),
            },
            TIME => {
                let (Some(a), b) = (ctx.battle_attacker(), ctx.battle_target()) else { return Some(Response::no()) };
                let (ours, his) = if a.at.controller == ctx.me { (a, b) } else { (b?, Some(a)) };
                let boost = 3 * rate(code_of(&ctx, ours));
                if boost == 0 || !ours.position.face_up {
                    return Some(Response::no());
                }
                let wins = match his {
                    Some(his) => {
                        let gap = ctx.battle_stat(his) - ctx.battle_stat(ours);
                        his.position.face_up && (0..boost).contains(&gap) || his.position.attack && ours.position.attack && boost - gap >= ctx.opp_lp()
                    }
                    None => ours.attack < ctx.opp_lp() && ours.attack + boost >= ctx.opp_lp(),
                };
                if wins { Response::targeting(88.0, vec![ours.at]) } else { Response::no() }
            }
            // A thousand ATK less, where a battle turns by it.
            MINIATURIZE => {
                let (Some(a), Some(b)) = (ctx.battle_attacker(), ctx.battle_target()) else { return Some(Response::no()) };
                let (ours, his) = if a.at.controller == ctx.me { (a, b) } else { (b, a) };
                let gap = ctx.battle_stat(his) - ctx.battle_stat(ours);
                if his.position.face_up && his.position.attack && (0..1000).contains(&gap) && ctx.view_data(his).attack > 1000 && ours.position.face_up {
                    Response::targeting(86.0, vec![his.at])
                } else {
                    Response::no()
                }
            }
            CIRCLE => {
                // Theirs come too: not against a Deck of Spellcasters.
                let known = theirs.iter().chain(ctx.graveyard(ctx.opp).iter()).any(|c| caster(&ctx, c));
                if ctx.my_turn() && !known && ctx.free_monster_zones(ctx.me) > 0 { Response::new(70.0) } else { Response::no() }
            }
            DORA => {
                if ctx.phase() != Some(Phase::End) {
                    return Some(Response::no());
                }
                let next = |level: u32| ctx.hand().iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level + 1 == level && ctx.view_data(c).level <= 4);
                let target = theirs.iter().filter(|c| c.position.face_up && next(c.level)).max_by_key(|c| c.level);
                match target {
                    Some(target) => {
                        self.fate = Some((ctx.obs.turn, target.level - 1));
                        Response::targeting(60.0, vec![target.at])
                    }
                    None => Response::no(),
                }
            }
            DIMENSION => {
                let lost = ctx.monsters(ctx.me).into_iter().find(|c| t.hostile_top().matches(|link| staples::doomed(&ctx, link, c.at)) && !ctx.is(c, LIGHT));
                let Some((gain, payer)) = self.swapped(&ctx) else { return Some(Response::no()) };
                if let Some(lost) = lost {
                    return Some(Response::targeting(110.0, vec![lost.at]));
                }
                if let Some((attacker, Some(target))) = ctx.incoming_attack() {
                    if ctx.attack_hurts(attacker, Some(target)) && !(ctx.is(target, LIGHT) && guarded(&ctx)) {
                        return Some(Response::targeting(90.0, vec![target.at]));
                    }
                }
                let calm = ctx.obs.chain.is_empty();
                let big = !ctx.my_turn() && theirs.iter().any(|c| ctx.threat(c) >= 2100) && gain >= 2200;
                if big || calm && (ctx.my_turn() && ctx.main1() && gain >= 2300 || opening) {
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
        let own = m.at.controller == ctx.me;
        if hint == Hint::AttackTarget && !own {
            return declined(&ctx, m);
        }
        if !own {
            return None;
        }
        match (hint, m.at.location) {
            (Hint::SpecialSummon, Location::Deck) if by == MONK => Some(match code {
                SOLITAIRE if Self::duet(&ctx).is_some() => 3100.0,
                LIGHT if moves_now(&ctx) => 3050.0,
                _ => f64::from(brought(&ctx, code)),
            }),
            (Hint::SpecialSummon, Location::Deck) if by == CIRCLE => Some(f64::from(brought(&ctx, code))),
            (Hint::SpecialSummon, Location::Deck) if by == TELEPORT => Some(if code == KREBONS { 3000.0 } else { 100.0 }),
            (Hint::SpecialSummon, Location::Deck | Location::Graveyard) if rate(code) > 0 => Some(called(&ctx, code)),
            (Hint::SpecialSummon, Location::Hand) => Some(f64::from(brought(&ctx, code))),
            // Fortune's Future: who would not come back by herself.
            (_, Location::Banished) if rate(code) > 0 => Some(if code == LIGHT { 1000.0 } else { 1500.0 }),
            (Hint::Banish, Location::Graveyard) if by == CATOBLEPAS => Some(match code {
                WIND => 1000.0,
                EARTH => 800.0,
                DARK => 700.0,
                WATER => 600.0,
                LIGHT => if ctx.in_hand(KINKA) || in_deck(&ctx, KINKA) { 300.0 } else { 900.0 },
                _ => 400.0,
            }),
            (Hint::Discard | Hint::ToGraveyard, Location::Hand) => Some(match code {
                VISIONS | TERRAFORMING if up(&ctx, VISIONS).is_some() => 3000.0,
                LIGHT if by == ONE => -5000.0,
                LIGHT if ctx.in_hand(KINKA) => 1000.0,
                DORA => 500.0,
                _ => -f64::from(value(self, &ctx, Some(code), None)),
            }),
            (Hint::Release | Hint::Tribute, Location::MonsterZone) => Some(-f64::from(self.price(&ctx, ctx.card(m.at)?))),
            (Hint::SynchroMaterial, Location::MonsterZone) => Some(-f64::from(ctx.card(m.at)?.attack)),
            // Star Blast.
            (_, Location::Hand) if by == STAR_BLAST => Some(match code {
                EARTH if ctx.my_lp() >= 3500 => 3000.0,
                DARK => 2900.0,
                EARTH => 2800.0,
                _ => 0.0,
            }),
            _ => None,
        }
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        if t.memory.last_activated.map(|c| ctx.canonical(c)) != Some(STAR_BLAST) {
            return None;
        }
        // Down to Level 4, 500 for each.
        let earth = ctx.in_hand(EARTH) && (ctx.my_lp() >= 3500 || !ctx.in_hand(DARK));
        let price = if earth { 1000 } else { 500 };
        t.find_where(|c| c.description == price)
    }

    fn special_summon(&self, _: &Turn, _: &Choice) -> Option<bool> {
        None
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

    fn attack_trick(&self, ctx: &Ctx, card: &CardView) -> i32 {
        let ready = ctx.my_turn() && ctx.in_hand(TIME) || set(ctx, TIME);
        if ready && card.position.face_up { 3 * rate(code_of(ctx, card)) } else { 0 }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        match t.decision.subject.map(|c| t.ctx.canonical(c))? {
            LIGHT | FIRE | WATER | DARK | WIND | KINKA => Some(true),
            DIMENSION => Some(!t.ctx.monsters(t.ctx.opp).is_empty()),
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            MONK => Some(Position::FACE_UP_DEFENSE),
            // Who may attack this turn over an open field does.
            DARK | EARTH | WATER | WIND if ctx.my_turn() && ctx.main1() && ctx.monsters(ctx.opp).is_empty() => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            VISIONS | TERRAFORMING | HOLE | STAR_BLAST | ONE | FUTURE | BOOST | TELEPORT => Some(false),
            TIME => Some(ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && rate(code_of(&ctx, c)) >= 300)),
            _ => None,
        }
    }
}
