//! The `psychic-debt` theme: Psychics whose effects are paid with Life Points,
//! and the Gusto among them, who fall for the next to come.
//!
//! What the deck wants: to pay for what wins the field at once and for nothing
//! else. One rule says what is still affordable (`pays`): something must be
//! left after the payment, more where his attackers would take it.
//!
//! free-current: Teleport brings Master Gig over an empty field; the second
//! Psychic is Summoned before his effect, which destroys as many as we have;
//! Telekinetic Charging Cell makes him free. Overdrive Teleporter is Psychic
//! Commander out of the Deck and with him Hyper Psychic Blaster.
//! in-the-red: Armored Axon Kicker beside any Psychic, Psychic Sword and
//! Megamorph while we are behind, Psychic Snail for the second attack.
//! strike-team: Reinforced Human Psychic Borg keeps the 500 ATK of each fallen
//! Psychic he banishes; Psychic Tuning makes a Tuner of whoever comes back.
//! gusto: played by the hand-made pilot of the Gusto, below this one.
use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::races;
use ygo_policies::ctx::Ctx;
use ygo_policies::decks::gusto::Gusto;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{staples, tactics};

const GIG: u32 = 16191953;
const TELEPORTER: u32 = 1834753;
const AXON: u32 = 62742651;
const OGRE: u32 = 87622767;
const SNAIL: u32 = 58453942;
const SHOCKER: u32 = 84847656;
const PANDABORG: u32 = 39091951;
const BORG: u32 = 80102359;
const WOMAN: u32 = 98147766;
const DESTRUCT: u32 = 11232355;
const COMMANDER: u32 = 21454943;
const KREBONS: u32 = 59575539;
const PROTECTOR: u32 = 85060248;
const MASTER: u32 = 96782886;
const DOCTOR: u32 = 22171591;

const BLASTER: u32 = 95526884;
const THOUGHT: u32 = 70780151;
const LIFETRANCER: u32 = 45379225;
const ANDROID: u32 = 43385557;
const GUSTOS: [u32; 3] = [29552709, 10755984, 84766279];

const TELEPORT: u32 = 6795211;
const EMERGENCY: u32 = 67723438;
const CELL: u32 = 68392533;
const LAB: u32 = 85668449;
const STATION: u32 = 4230620;
const PATH: u32 = 25401880;
const WELL: u32 = 28741524;
const UPSTART: u32 = 70368879;
const SWORD: u32 = 92346415;
const MEGAMORPH: u32 = 22046459;
const MASK: u32 = 82432018;
const BERRY: u32 = 98380593;
const REBORN: u32 = 83764718;

const CURSE: u32 = 16678947;
const OVERLOAD: u32 = 82633308;
const TUNING: u32 = 3891471;
const REGENERATION: u32 = 49980185;
const ROAR: u32 = 66518841;
const HOPE: u32 = 80036543;
const TRIGGER: u32 = 55673611;
const BATTLE_TELEPORT: u32 = 71652522;
const SOUL: u32 = 33323657;

#[derive(Clone, Default)]
pub struct Pilot {
    /// Who carries Telekinetic Charging Cell, by zone and name.
    charged: Option<(CardRef, u32)>,
    /// The turn, and the Psychics that lay in the Graveyard as it began.
    fallen: (u32, usize),
}

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<Gusto>::default(), Box::<ygo_policies::decks::psychic::Psychic>::default()]))
}

/// The list of the Gusto, which another pilot plays.
fn gusto(ctx: &Ctx) -> bool {
    ctx.pile(ctx.me, Location::Extra).iter().any(|c| GUSTOS.contains(&code_of(ctx, c)))
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |code| ctx.canonical(code))
}

fn psychic(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).race & races::PSYCHIC != 0
}

/// Our face-up Psychics.
fn psychics(ctx: &Ctx) -> usize {
    ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && psychic(ctx, c)).count()
}

fn up<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me)).find(|c| c.position.face_up && ctx.is(c, code))
}

fn buried(ctx: &Ctx) -> usize {
    ctx.graveyard(ctx.me).iter().filter(|c| psychic(ctx, c)).count()
}

/// The field changed under our attack: not into what it does not beat.
fn declined(ctx: &Ctx, m: &Member) -> Option<f64> {
    let (attacker, target) = (ctx.battle_attacker()?, ctx.card(m.at)?);
    let beaten = matches!(tactics::default_outcome(ctx, attacker, target, 0), Outcome::Win { .. });
    (attacker.at.controller == ctx.me && !beaten).then_some(-1000.0)
}

/// How little a Psychic of the Graveyard is needed there.
fn spare(ctx: &Ctx, code: u32) -> f64 {
    // Who is banished can come back to the hand.
    let back = ctx.in_hand(PATH) || up(ctx, WOMAN).is_some();
    match code {
        COMMANDER | KREBONS if back => 1000.0,
        PROTECTOR | DOCTOR => 900.0,
        MASTER => 850.0,
        DESTRUCT | PANDABORG => 800.0,
        SHOCKER => 700.0,
        KREBONS => 600.0,
        COMMANDER => 550.0,
        TELEPORTER => 540.0,
        WOMAN | BORG => 500.0,
        SNAIL => 300.0,
        OGRE | AXON => 100.0,
        GIG => 0.0,
        _ => 400.0,
    }
}

impl Pilot {
    /// Are the effects of this monster free?
    fn free(&self, ctx: &Ctx, card: &CardView) -> bool {
        let charged = up(ctx, CELL).is_some() && self.charged.is_some_and(|(at, code)| at == card.at && ctx.is(card, code));
        charged || up(ctx, LAB).is_some_and(|lab| lab.counters < 3)
    }

    /// May we pay this much? Something has to be left, more where his
    /// attackers would take it.
    fn pays(ctx: &Ctx, cost: i32) -> bool {
        let left = ctx.my_lp() - cost;
        let walls = ctx.monsters(ctx.me).len() as i32;
        left >= 800 && (left > ctx.opp_attack_potential() || walls > 0 && left >= 1500)
    }

    fn affords(&self, ctx: &Ctx, card: &CardView, cost: i32) -> bool {
        self.free(ctx, card) || Self::pays(ctx, cost)
    }

    /// Our monster that is worth least where it stands.
    fn price(&self, ctx: &Ctx, card: &CardView) -> i32 {
        match code_of(ctx, card) {
            MASTER | DOCTOR => 400,
            PROTECTOR => 600,
            DESTRUCT => 900,
            KREBONS => 1200,
            PANDABORG | SHOCKER => 1400,
            COMMANDER => 1500,
            _ => value(self, ctx, None, Some(card)),
        }
    }

    fn food(&self, ctx: &Ctx) -> i32 {
        ctx.monsters(ctx.me).into_iter().map(|c| self.price(ctx, c)).min().unwrap_or(9999)
    }

    /// The Tuner that makes most of who stands here, and how much that is.
    fn tuned(ctx: &Ctx) -> Option<(u32, i32)> {
        let threat = ctx.opp_best_attack();
        ctx.monsters(ctx.me)
            .into_iter()
            .filter(|c| c.position.face_up && !ctx.view_data(c).is_tuner() && !ctx.view_data(c).is_extra())
            .filter_map(|c| {
                let (tuner, attack) = match c.level {
                    6 => (COMMANDER, 3000),
                    5 => (COMMANDER, 2700),
                    4 => (KREBONS, 2600),
                    3 => (KREBONS, 2400),
                    _ => return None,
                };
                let gain = attack - c.attack.max(0);
                // Two bodies become one: only for something his field asks for.
                (gain >= 700 || threat >= c.attack && threat < attack).then_some((tuner, gain))
            })
            .max_by_key(|(_, gain)| *gain)
    }

    /// Psychic Snail: who attacks twice in her place, where that wins more.
    fn twice(ctx: &Ctx) -> Option<CardRef> {
        let snail = up(ctx, SNAIL)?;
        let best = ctx.monsters(ctx.me).into_iter().filter(|c| c.at != snail.at && psychic(ctx, c) && ctx.can_attack(c)).max_by_key(|c| c.attack)?;
        let own = if ctx.can_attack(snail) { snail.attack } else { 0 };
        let rest: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c) && c.at != best.at && c.at != snail.at).map(|c| c.attack).sum();
        let theirs = ctx.monsters(ctx.opp);
        let stat = |c: &CardView| if c.position.face_up { ctx.battle_stat(c) } else { ctx.view_data(c).defense.max(1500) };
        let better = match theirs.len() {
            0 => rest + best.attack + own < ctx.opp_lp() && rest + 2 * best.attack >= ctx.opp_lp(),
            1 if stat(theirs[0]) < best.attack => {
                let through = if theirs[0].position.attack { best.attack - stat(theirs[0]) } else { 0 };
                through + rest + own < ctx.opp_lp() && through + rest + best.attack >= ctx.opp_lp()
            }
            _ => theirs.iter().filter(|c| stat(c) < best.attack).count() >= 2 && !theirs.iter().any(|c| stat(c) < own),
        };
        better.then_some(best.at)
    }

    /// ATK this Equip gives now.
    fn gain(ctx: &Ctx, equip: u32, bearer: &CardView) -> i32 {
        let behind = ctx.opp_lp() - ctx.my_lp();
        match equip {
            SWORD => behind.clamp(0, 2000),
            MEGAMORPH if behind > 0 => 2 * ctx.view_data(bearer).attack - bearer.attack,
            MASK => 1000,
            _ => 0,
        }
    }

    /// Who carries an Equip into a battle that turns by it.
    fn armed(ctx: &Ctx, equip: u32) -> Option<CardRef> {
        let bearer = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && psychic(ctx, c) && ctx.can_attack(c)).max_by_key(|c| c.attack)?;
        let gain = Self::gain(ctx, equip, bearer);
        if gain < 500 {
            return None;
        }
        let theirs = ctx.monsters(ctx.opp);
        let all: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
        let again = up(ctx, SNAIL).is_some_and(|c| c.at != bearer.at) && ctx.my_lp() >= 1000;
        let most = if again { (all + gain).max(all + 2 * gain + bearer.attack - 1900) } else { all + gain };
        let wall = theirs.iter().map(|c| if c.position.face_up { ctx.battle_stat(c) } else { ctx.view_data(c).defense.max(1500) }).filter(|stat| *stat >= bearer.attack).max();
        let worth = match (theirs.len(), wall) {
            (0, _) => all < ctx.opp_lp() && most >= ctx.opp_lp() || equip == SWORD && gain >= 1500,
            (_, Some(wall)) => wall < bearer.attack + gain,
            (1, None) => all < ctx.opp_lp() && most - ctx.battle_stat(theirs[0]) >= ctx.opp_lp(),
            _ => false,
        };
        worth.then_some(bearer.at)
    }

    /// The best Psychic of our Graveyard that may be Special Summoned.
    fn returning<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
        ctx.graveyard(ctx.me).into_iter().filter(|c| psychic(ctx, c) && !ctx.is(c, TELEPORTER) && !ctx.view_data(c).is_extra()).max_by_key(|c| ctx.view_data(c).attack)
    }

    /// Worth of a Psychic that comes to the hand.
    fn wanted(&self, ctx: &Ctx, code: u32) -> f64 {
        let stands = psychics(ctx) > 0;
        let tuner = Self::tuned(ctx).map(|(code, _)| code);
        match code {
            _ if tuner == Some(code) => 3500.0,
            AXON if stands => 3200.0,
            TELEPORTER if stands && ctx.my_lp() >= 4500 => 3100.0,
            GIG if up(ctx, TELEPORT).is_some() || ctx.in_hand(TELEPORT) => 3300.0,
            SNAIL => 2600.0,
            COMMANDER => 2300.0,
            KREBONS => 2200.0,
            GIG | AXON | OGRE | TELEPORTER => 1500.0,
            _ => f64::from(ctx.data(code).attack),
        }
    }

    /// Psychic Commander takes just what turns the battle.
    fn difference(ctx: &Ctx) -> Option<i32> {
        let (a, b) = (ctx.battle_attacker()?, ctx.battle_target()?);
        let (ours, his) = if a.at.controller == ctx.me { (a, b) } else { (b, a) };
        (psychic(ctx, ours) && ours.position.face_up).then_some(ctx.battle_stat(his) - ctx.battle_stat(ours))
    }

    /// Counts who fell this turn.
    fn count(&mut self, ctx: &Ctx) {
        if self.fallen.0 != ctx.obs.turn {
            self.fallen = (ctx.obs.turn, buried(ctx));
        }
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        if gusto(ctx) {
            return None;
        }
        Some(match code {
            GIG => 2700,
            TELEPORTER => 2500,
            AXON => 2300,
            OGRE => 2200,
            SNAIL => 2100,
            BORG => 1900,
            SHOCKER | PANDABORG | WOMAN => 1700,
            COMMANDER => 1900,
            KREBONS => 1700,
            DESTRUCT => 1400,
            PROTECTOR | MASTER => 1300,
            DOCTOR => 1100,
            BLASTER => 3300,
            THOUGHT => 3200,
            LIFETRANCER => 2500,
            ANDROID => 2450,
            TELEPORT => if ctx.in_hand(GIG) { 2300 } else { 1000 },
            EMERGENCY => 1900,
            CELL => if up(ctx, GIG).is_some() || ctx.in_hand(GIG) { 1900 } else { 1000 },
            LAB => 1300,
            STATION => 800,
            PATH => if ctx.banished(ctx.me).len() >= 2 { 2000 } else { 700 },
            WELL => 1300,
            SWORD => 1300,
            MEGAMORPH => 1700,
            MASK => 1000,
            BERRY => 600,
            TUNING => 1700,
            OVERLOAD | TRIGGER => 1300,
            HOPE => 1300,
            CURSE => 1500,
            ROAR => 1500,
            SOUL => 600,
            REGENERATION => 500,
            BATTLE_TELEPORT => 1000,
            _ => return None,
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        let Some(at) = choice.at() else { return false };
        if at.controller != ctx.me || choice.kind != ChoiceKind::Activate || gusto(&ctx) {
            return false;
        }
        let idle = t.planning();
        let card = ctx.card(at);
        let field = at.location == Location::MonsterZone;
        let affords = |cost: i32| card.is_some_and(|c| self.affords(&ctx, c, cost));
        let theirs = ctx.monsters(ctx.opp);
        match code {
            GIG if field => {
                let worth = theirs.iter().map(|c| ctx.threat(c)).max().unwrap_or(0);
                // He leaves nobody who could take the rest.
                let clears = theirs.len() <= psychics(&ctx) && ctx.my_lp() >= 1500;
                !clears && !affords(1000) || worth < 1000
            }
            TELEPORTER if field => !affords(2000) || ctx.free_monster_zones(ctx.me) < 2,
            SNAIL if field => !affords(800) || Self::twice(&ctx).is_none(),
            MASTER if field => {
                let spent = ctx.monsters(ctx.me).iter().any(|c| self.price(&ctx, c) <= 600);
                !affords(800) || !spent
            }
            WOMAN if field => ctx.my_lp() < 3500 && !affords(9999) || !ctx.banished(ctx.me).iter().any(|c| psychic(&ctx, c) && self.wanted(&ctx, code_of(&ctx, c)) >= 1700.0),
            DESTRUCT if field => ctx.my_lp() < 3000 || t.memory.activated.contains(&DESTRUCT),
            BORG if field => {
                let kept = usize::from(ctx.in_hand(REBORN) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, TUNING) && !c.position.face_up));
                buried(&ctx) <= kept
            }
            TELEPORT if at.location == Location::Hand => {
                let big = ctx.in_hand(GIG) || ctx.in_hand(AXON) || ctx.in_hand(OGRE);
                let hand = ctx.hand().iter().filter(|c| psychic(&ctx, c) && !ctx.is(c, TELEPORTER)).count();
                let now = ctx.monsters(ctx.me).is_empty() && !theirs.is_empty() && Self::pays(&ctx, 800);
                up(&ctx, TELEPORT).is_some() || !((big || hand >= 2) && now) && !(ctx.in_hand(GIG) && !ctx.main1())
            }
            TELEPORT => {
                let big = ctx.in_hand(GIG) || ctx.in_hand(AXON) || ctx.in_hand(OGRE);
                let hand = ctx.hand().iter().filter(|c| psychic(&ctx, c) && !ctx.is(c, TELEPORTER)).count();
                !Self::pays(&ctx, 800) || !big && hand < 2
            }
            EMERGENCY => Self::tuned(&ctx).is_none() || !ctx.my_turn(),
            WELL => {
                let tuner = ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, KREBONS));
                Self::tuned(&ctx).is_none() || !tuner || !Self::pays(&ctx, 600)
            }
            PATH => ctx.banished(ctx.me).iter().filter(|c| psychic(&ctx, c)).count() < 2 || !Self::pays(&ctx, 800),
            LAB => {
                let hand = ctx.hand().iter().filter(|c| psychic(&ctx, c)).count();
                up(&ctx, LAB).is_some() || hand < 2 && up(&ctx, GIG).is_none()
            }
            STATION => up(&ctx, STATION).is_some() || !ctx.hand().iter().any(|c| psychic(&ctx, c)),
            SWORD | MASK => Self::armed(&ctx, code).is_none(),
            CELL if idle => ![GIG, TELEPORTER, KREBONS, SNAIL].iter().any(|c| up(&ctx, *c).is_some()),
            BERRY => ctx.my_lp() >= ctx.opp_lp() || ctx.my_lp() > 3000,
            TUNING if idle => {
                let best = Self::returning(&ctx).map_or(0, |c| ctx.view_data(c).attack);
                best < 1900 || ctx.my_lp() < 2500 || !ctx.main1()
            }
            BATTLE_TELEPORT => !ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && psychic(&ctx, c) && c.attack >= ctx.opp_lp()),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if gusto(&ctx) {
            return None;
        }
        self.count(&ctx);
        let theirs = ctx.monsters(ctx.opp);
        for code in [UPSTART, PATH, LAB, STATION, BERRY] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        for place in [Location::SpellTrapZone, Location::Hand] {
            if let Some(i) = t.activate_from(TELEPORT, place) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(CELL) {
            let ready = t.activate_from(TELEPORTER, Location::MonsterZone).is_some();
            let bearer = [GIG, TELEPORTER, KREBONS, SNAIL].iter().filter(|c| **c != TELEPORTER || ready).find_map(|c| up(&ctx, *c));
            if let Some(bearer) = bearer.filter(|c| !self.free(&ctx, c)) {
                self.charged = Some((bearer.at, code_of(&ctx, bearer)));
                return t.pick_targeting(i, vec![bearer.at]);
            }
        }
        if let Some(i) = t.activate_from(TELEPORTER, Location::MonsterZone) {
            return t.pick(i);
        }
        // Master Gig destroys as many as we have Psychics: the second first.
        if let Some(i) = t.activate_from(GIG, Location::MonsterZone) {
            if theirs.len() > psychics(&ctx) && !ctx.obs.summon_used {
                // A chain window offers his effect, and no Summon.
                let body = |c: &CardView| psychic(&ctx, c) && (ctx.view_data(c).tributes() == 0 || ctx.is(c, AXON)) && !ctx.is(c, DOCTOR);
                if t.decision.kind != DecisionKind::Idle && ctx.free_monster_zones(ctx.me) > 0 && ctx.hand().into_iter().any(body) {
                    return None;
                }
                let more = [AXON, SNAIL, SHOCKER, PANDABORG, COMMANDER, KREBONS, MASTER].iter().find_map(|c| t.find(ChoiceKind::NormalSummon, Some(*c), Some(Location::Hand)));
                if let Some(more) = more {
                    return t.pick(more);
                }
            }
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(MASTER, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(WOMAN, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(BORG, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(LIFETRANCER, Location::MonsterZone) {
            let spares = ctx.graveyard(ctx.me).iter().any(|c| psychic(&ctx, c) && spare(&ctx, code_of(&ctx, c)) >= 500.0);
            if spares || ctx.my_lp() <= 3000 {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(DESTRUCT, Location::MonsterZone) {
            let set = ctx.spell_traps(ctx.opp).into_iter().find(|c| !c.position.face_up);
            if let Some(set) = set {
                return t.pick_targeting(i, vec![set.at]);
            }
        }
        if let Some(i) = t.activate(TUNING) {
            if let Some(best) = Self::returning(&ctx) {
                return t.pick_targeting(i, vec![best.at]);
            }
        }
        for code in [EMERGENCY, WELL] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) {
            // Ahead, it halves his best.
            if let Some(i) = t.activate(MEGAMORPH) {
                if let Some(at) = Self::armed(&ctx, MEGAMORPH) {
                    return t.pick_targeting(i, vec![at]);
                }
                let best = theirs.iter().filter(|c| c.position.face_up && c.position.attack && c.attack >= 2000).max_by_key(|c| c.attack);
                if let Some(best) = best.filter(|c| ctx.my_lp() > ctx.opp_lp() && ctx.my_best_attack() <= c.attack && ctx.my_best_attack() > ctx.view_data(c).attack / 2) {
                    return t.pick_targeting(i, vec![best.at]);
                }
            }
            for code in [SWORD, MASK] {
                if let Some(i) = t.activate(code) {
                    if let Some(at) = Self::armed(&ctx, code) {
                        return t.pick_targeting(i, vec![at]);
                    }
                }
            }
            if let Some(i) = t.activate_from(SNAIL, Location::MonsterZone) {
                if let Some(at) = Self::twice(&ctx) {
                    return t.pick_targeting(i, vec![at]);
                }
            }
            if let Some(i) = t.activate(BATTLE_TELEPORT) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        if gusto(&ctx) {
            return None;
        }
        let code = ctx.canonical(c.code()?);
        let summon = c.kind == ChoiceKind::NormalSummon;
        let threat = ctx.opp_best_attack();
        let stands = psychics(&ctx) > 0;
        let food = self.food(&ctx);
        let tuner = Self::tuned(&ctx).map(|(code, _)| code);
        let lp = ctx.my_lp();
        Some(match code {
            COMMANDER | KREBONS if summon && tuner == Some(code) => Some(3500.0),
            AXON if summon && stands => Some(3400.0),
            AXON if summon => (threat >= 1900 && threat < 2200 && food <= 1000).then_some(2700.0),
            TELEPORTER if summon => {
                if food <= 1900 && (lp >= 4000 || up(&ctx, LAB).is_some() || ctx.in_hand(CELL)) {
                    Some(4300.0)
                } else {
                    (food <= 1000 && threat < 2100).then_some(2600.0)
                }
            }
            OGRE if summon => (food <= 1500 && threat < 2200 || food <= 1900 && threat >= 1900 && threat < 2200).then_some(2800.0),
            GIG => None,
            AXON | TELEPORTER | OGRE => None,
            SNAIL if summon => Some(2250.0),
            BORG if summon => Some(2000.0 + 250.0 * buried(&ctx).min(3) as f64),
            PANDABORG if summon => Some(if threat > 1700 { 2150.0 } else { 1950.0 }),
            WOMAN | SHOCKER if summon => Some(1900.0),
            DESTRUCT if summon => Some(if stands { 1700.0 } else { 1300.0 }),
            COMMANDER if summon => Some(if (1400..1900).contains(&threat) || stands { 2100.0 } else { 1700.0 }),
            // A wall that costs 800 an attack.
            KREBONS if summon => Some(if threat >= 1700 && (ctx.in_hand(CELL) || up(&ctx, CELL).is_some()) { 2700.0 } else if threat >= 1900 && lp >= 3000 { 2300.0 } else { 1600.0 }),
            MASTER if summon => Some(if Self::pays(&ctx, 800) { 1800.0 } else { 500.0 }),
            DOCTOR => if summon { None } else { Some(if lp >= 2500 { 2200.0 } else { 900.0 }) },
            PROTECTOR => if summon { None } else { Some(if threat >= 1500 { 2050.0 } else { 1400.0 }) },
            KREBONS | COMMANDER | MASTER => Some(400.0),
            _ => return None,
        })
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        if gusto(&ctx) {
            return None;
        }
        self.count(&ctx);
        let choice = t.choice(i);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let card = ctx.card(at);
        let affords = |cost: i32| card.map_or(Self::pays(&ctx, cost), |c| self.affords(&ctx, c, cost));
        let calm = ctx.obs.chain.is_empty();
        let end = ctx.phase() == Some(Phase::End);
        Some(match code {
            COMMANDER => {
                let turns = Self::difference(&ctx).is_some_and(|gap| (0..500).contains(&gap));
                if turns && ctx.my_lp() > 600 { Response::new(85.0) } else { Response::no() }
            }
            KREBONS => {
                let hurts = ctx.incoming_attack().is_some_and(|(a, b)| ctx.attack_hurts(a, b));
                if hurts && affords(800) { Response::new(80.0) } else { Response::no() }
            }
            THOUGHT if t.hostile_top().matches(|_| true) => if affords(1000) { Response::new(95.0) } else { Response::no() },
            PANDABORG | DOCTOR | OGRE => if ctx.my_lp() >= 1600 { Response::new(130.0) } else { Response::no() },
            AXON | THOUGHT | ANDROID | BLASTER => Response::new(130.0),
            STATION => {
                // Not where it spoils the sum of a Synchro Summon.
                if ctx.my_lp() >= 3000 && Self::tuned(&ctx).is_none() { Response::new(120.0) } else { Response::no() }
            }
            CELL => if ctx.my_lp() >= 3000 { Response::new(120.0) } else { Response::no() },
            CURSE => Response::new(125.0),
            ROAR => {
                let (Some(a), Some(b)) = (ctx.battle_attacker(), ctx.battle_target()) else { return Some(Response::no()) };
                let (ours, his) = if a.at.controller == ctx.me { (a, b) } else { (b, a) };
                let gap = his.attack - ours.attack;
                if gap >= 0 && ctx.my_lp() - gap >= 800 && ctx.threat(his) >= 1500 { Response::new(90.0) } else { Response::no() }
            }
            OVERLOAD | TRIGGER => {
                let least = if code == OVERLOAD { 3 } else { 2 };
                let kept = usize::from(ctx.in_hand(REBORN) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, TUNING) && !c.position.face_up));
                if calm && buried(&ctx) >= least + kept { Response::new(50.0) } else { Response::no() }
            }
            HOPE => {
                let cards = (ctx.opp_lp() - ctx.my_lp() + 1000) / 2000;
                if calm && cards >= 2 && ctx.my_lp() >= 2000 { Response::new(60.0) } else { Response::no() }
            }
            REGENERATION => {
                let lost = buried(&ctx).saturating_sub(self.fallen.1);
                if end && lost >= 2 || end && lost >= 1 && ctx.my_lp() <= 3000 { Response::new(60.0) } else { Response::no() }
            }
            TUNING => {
                let best = Self::returning(&ctx)?;
                let direct = ctx.incoming_attack().is_some_and(|(a, b)| b.is_none() && a.attack <= ctx.view_data(best).attack.max(ctx.my_lp()));
                if direct && ctx.view_data(best).attack >= 1700 { Response::targeting(70.0, vec![best.at]) } else { Response::no() }
            }
            SOUL => {
                let lost = ctx.monsters(ctx.me).into_iter().find(|c| t.hostile_top().matches(|link| staples::doomed(&ctx, link, c.at)));
                match lost {
                    Some(card) if ctx.my_lp() <= 5000 => Response::targeting(60.0, vec![card.at]),
                    _ => Response::no(),
                }
            }
            BATTLE_TELEPORT => {
                let ends = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && psychic(&ctx, c) && ctx.can_attack(c) && c.attack >= ctx.opp_lp());
                if ctx.my_turn() && ends { Response::new(95.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if gusto(&ctx) {
            return None;
        }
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
        let attack = f64::from(ctx.data(code).attack);
        let tuner = Self::tuned(&ctx).map(|(code, _)| code);
        match (hint, m.at.location) {
            (Hint::SpecialSummon, Location::Deck) if by == TELEPORTER => {
                // Psychic Commander for the Synchro Summon, and a wall.
                let first = t.decision.selected.is_empty();
                let low = ctx.monsters(ctx.opp).iter().all(|c| c.attack <= 2000) && ctx.my_lp() >= 2000;
                Some(match code {
                    COMMANDER if first => 3000.0,
                    PROTECTOR if low => 2500.0,
                    COMMANDER => 2000.0,
                    _ => 1000.0,
                })
            }
            (Hint::SpecialSummon, _) if matches!(by, EMERGENCY | WELL) => Some(if tuner == Some(code) { 3000.0 } else { attack }),
            (Hint::SpecialSummon, Location::Deck) if matches!(by, MASTER | PANDABORG) => Some(match code {
                _ if tuner == Some(code) => 3000.0,
                BORG if buried(&ctx) >= 2 => 2500.0,
                _ => attack,
            }),
            (Hint::SpecialSummon, Location::Hand) => Some(attack + if code == GIG && ctx.my_lp() >= 2600 { 1000.0 } else { 0.0 }),
            (Hint::SpecialSummon, Location::Graveyard) => Some(attack),
            (Hint::AddToHand, _) => Some(self.wanted(&ctx, code)),
            (Hint::Release | Hint::Tribute, Location::MonsterZone) => Some(-f64::from(self.price(&ctx, ctx.card(m.at)?))),
            (Hint::Banish | Hint::ToDeck, Location::Graveyard) => Some(spare(&ctx, code)),
            _ => None,
        }
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        if gusto(&ctx) {
            return None;
        }
        match t.decision.subject.map(|c| ctx.canonical(c))? {
            // In the place of a better one.
            SHOCKER => Some(ctx.my_lp() >= 1500 && ctx.monsters(ctx.me).iter().any(|c| psychic(&ctx, c) && c.position.face_up && c.attack >= 2100)),
            LAB => Some(up(&ctx, LAB).is_some_and(|lab| lab.counters < 3 && ctx.my_lp() > 1000 * (lab.counters as i32 + 1))),
            MASK => Some(ctx.my_lp() >= 3500),
            AXON | OGRE => Some(true),
            _ => None,
        }
    }

    /// Armored Axon Kicker beside a Psychic: without the Tribute, which is
    /// the other way of the same Summon.
    fn option(&self, t: &Turn) -> Option<usize> {
        t.choices().find(|(_, c)| [AXON, OGRE].iter().any(|k| c.description >> 20 == *k as u64 || c.description >> 4 == *k as u64)).map(|(i, _)| i)
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        if t.memory.last_activated.map(|c| ctx.canonical(c)) != Some(COMMANDER) {
            return None;
        }
        let needed = (Self::difference(&ctx)?.max(0) / 100 + 1) * 100;
        t.choices().filter(|(_, c)| c.kind == ChoiceKind::Announce && c.description >= needed as u64).min_by_key(|(_, c)| c.description).map(|(i, _)| i)
    }

    fn attack_trick(&self, ctx: &Ctx, card: &CardView) -> i32 {
        let helped = !gusto(ctx) && psychic(ctx, card) && ctx.my_lp() > 1500 && up(ctx, COMMANDER).is_some();
        // The last hundred only draws the battle level.
        if helped { 500 } else { 0 }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            KREBONS => Some(if ctx.my_lp() >= 2000 { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE }),
            PROTECTOR => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        match t.ctx.canonical(code) {
            WELL | EMERGENCY | TELEPORT | PATH | SWORD | MEGAMORPH | MASK | CELL | BERRY | UPSTART => Some(false),
            _ => None,
        }
    }
}
