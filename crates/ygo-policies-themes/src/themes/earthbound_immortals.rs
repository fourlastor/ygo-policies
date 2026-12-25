//! The `earthbound-immortals` theme: Level 10 monsters who attack directly
//! and cannot be attacked, as long as a Field Spell lies face-up.
//!
//! What the deck wants: Mausoleum of the Emperor and 2000 LP for an Immortal
//! as the Normal Summon of the turn; Terraforming fetches it, a Tribute that
//! costs nothing (Double Coston, Tokens) saves the LP. An Immortal alone on
//! our side stops every attack, so nothing weak is Summoned beside it.
//! Earthbound Whirlwind clears the traps before it attacks, Earthbound Wave
//! is kept for what removes it or the Field Spell, and Revival of the
//! Immortals brings it back in their End Phase.
//!
//! How the variants win: Aslla attacks and then leaves (Swallow's Nest,
//! Interdimensional Matter Transporter, Advance Draw), which destroys their
//! face-up monsters; Chacu burns where an attack is not safe; Uru takes a
//! monster for a small Insect, and Pinch Hopper brings him out of the hand;
//! Rescue Cat is a Synchro Monster while the Immortal is not there.
use ygo_policies::agent::{value, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{staples, tactics};

const ADVANCE: u32 = 51630558;
const GOFER: u32 = 41224658;
const AZTEKIPEDE: u32 = 75081613;
const BEHEMOTH: u32 = 22996376;
const GHIBLI: u32 = 26775203;
const GOLEM: u32 = 17313545;
const CAIUS: u32 = 9748752;
const FOREST: u32 = 78082039;
const NEPHTHYS: u32 = 38107923;
const DARK_ROOM: u32 = 85562745;
const DOZER: u32 = 76039636;
const COSTON: u32 = 44436472;
const DOUBLE_SUMMON: u32 = 43422537;
const DRAINING: u32 = 43250041;
const ASLLA: u32 = 10875327;
const CCAPAC: u32 = 46263076;
const CCARAYHUA: u32 = 79798060;
const CHACU: u32 = 69931927;
const CUSILLU: u32 = 33537328;
const EI_REVIVAL: u32 = 64187086;
const URU: u32 = 15187079;
const RASCA: u32 = 41181774;
const LINEWALKER: u32 = 67987302;
const WAVE: u32 = 29934351;
const WHIRLWIND: u32 = 96907086;
const BARRIER: u32 = 7153114;
const FIRES: u32 = 46173679;
const FOOLISH: u32 = 81439173;
const GERM: u32 = 95178994;
const GOKIPON: u32 = 14472500;
const BABOON: u32 = 46668237;
const HOWLING: u32 = 93107608;
const ICARUS: u32 = 53567095;
const KNIGHT: u32 = 35052053;
const TRANSPORTER: u32 = 36261276;
const MAUSOLEUM: u32 = 80921533;
const MOLE: u32 = 94079037;
const ANTS: u32 = 22493811;
const PLASMA: u32 = 18161786;
const NEWDORIA: u32 = 4335645;
const MOMONGA: u32 = 22567609;
const OFFERING: u32 = 82340056;
const SKYBLASTER: u32 = 12958919;
const HOPPER: u32 = 26185991;
const RAIZA: u32 = 73125233;
const MOBIUS: u32 = 4929256;
const CAT: u32 = 14878871;
const REVIVAL: u32 = 39967326;
const BEETLE: u32 = 49645921;
const SANGAN: u32 = 26202165;
const STEALTH: u32 = 3510565;
const HAMSTER: u32 = 5220687;
const NEST: u32 = 94145683;
const TERRAFORMING: u32 = 73628505;
const VANITY: u32 = 47084486;
const SANCTUARY: u32 = 80402389;
const BAIT: u32 = 43140791;
const AIRBELLUM: u32 = 90508760;
const PEACE: u32 = 44656491;
const LEVEL_LIMIT: u32 = 3136426;
const WAVE_CANNON: u32 = 38992735;


#[derive(Clone, Default)]
pub struct Pilot {
    /// The turn our Wave-Motion Cannon came.
    cannon: u32,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |code| ctx.canonical(code))
}

fn extra_value(code: u32) -> Option<i32> {
    Some(match code {
        7391448 => 3000,  // Goyo Guardian
        50321796 => 2700, // Brionac
        2956282 => 2700,  // Naturia Barkion
        33198837 => 2600, // Naturia Beast
        26593852 => 2500, // Catastor
        13995824 => 2300, // Voltic Bicorn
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

fn immortal(code: u32) -> bool {
    matches!(code, ASLLA | CCAPAC | CCARAYHUA | CHACU | CUSILLU | URU | RASCA)
}

/// Our Immortal on the field.
fn standing<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && immortal(code_of(ctx, c)))
}

/// There can only be one on the whole field.
fn taken(ctx: &Ctx) -> bool {
    ctx.monsters(ctx.me).into_iter().chain(ctx.monsters(ctx.opp)).any(|c| c.position.face_up && immortal(code_of(ctx, c)))
}

/// Does an Immortal stay where it is Summoned now?
fn ground(ctx: &Ctx) -> bool {
    let field = ctx.spell_traps(ctx.me).into_iter().chain(ctx.spell_traps(ctx.opp)).any(|c| c.position.face_up && ctx.view_data(c).is(types::FIELD));
    field || ctx.face_up_on_field(ctx.me, LINEWALKER)
}

fn held(ctx: &Ctx, pred: impl Fn(u32) -> bool) -> bool {
    ctx.hand().iter().any(|c| pred(code_of(ctx, c)))
}

/// Monsters of one Tribute that these decks pay 1000 LP for.
fn lord(code: u32) -> bool {
    matches!(code, GOFER | GOLEM | CAIUS | VANITY | RAIZA | MOBIUS | BEETLE | BEHEMOTH)
}

/// Rescue Cat is a Synchro Monster for no LP: he is the Normal Summon.
fn cat(ctx: &Ctx) -> bool {
    ctx.in_hand(CAT) && !taken(ctx)
}

/// What their face-up monsters are worth to us when they all go.
fn wiped(ctx: &Ctx) -> i32 {
    ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).map(|c| ctx.threat(c)).sum()
}

impl Pilot {
    /// What it costs to Tribute this monster of ours.
    fn price(&self, ctx: &Ctx, card: &CardView) -> i32 {
        let code = code_of(ctx, card);
        let data = ctx.view_data(card);
        if data.is(types::TOKEN) {
            return 50;
        }
        match code {
            // He has attacked: leaving is what he is for.
            ASLLA if card.battles > 0 && wiped(ctx) >= 1500 => 0,
            HOPPER if held(ctx, |c| c == URU && ground(ctx) && !taken(ctx) || matches!(c, BEETLE | KNIGHT)) => 0,
            COSTON => 900,
            CAT => 2200,
            SANGAN | NEWDORIA => 400,
            GERM | GOKIPON | HOWLING | MOMONGA | GHIBLI | HAMSTER | MOLE | HOPPER => 600,
            LINEWALKER if standing(ctx).is_some() => 2500,
            LINEWALKER | STEALTH | SKYBLASTER | AIRBELLUM => 1000,
            _ if immortal(code) => 5000,
            _ if matches!(code, KNIGHT | AZTEKIPEDE | GOFER | GOLEM | CAIUS | VANITY | RAIZA | MOBIUS | BEETLE | BEHEMOTH | BABOON | DOZER | NEPHTHYS) || extra_value(code).is_some() => value(self, ctx, None, Some(card)),
            // Borrowed.
            _ => 0,
        }
    }

    /// Cheapest Tributes for so many, Double Coston counted twice for DARK.
    fn food(&self, ctx: &Ctx, tributes: u32, dark: bool) -> i32 {
        let mut prices: Vec<i32> = Vec::new();
        for card in ctx.monsters(ctx.me) {
            let price = self.price(ctx, card);
            if dark && ctx.is(card, COSTON) {
                prices.push(price / 2);
            }
            prices.push(if dark && ctx.is(card, COSTON) { price / 2 } else { price });
        }
        prices.sort_unstable();
        if (prices.len() as u32) < tributes { 99_999 } else { prices.iter().take(tributes as usize).sum() }
    }

    fn mausoleum(t: &Turn) -> Option<usize> {
        t.find_where(|c| c.kind == ChoiceKind::Activate && c.code() == Some(MAUSOLEUM) && c.at().map_or(false, |at| at.location != Location::Hand))
    }

    /// Would we pay for an Immortal now?
    fn summons(ctx: &Ctx) -> bool {
        held(ctx, |c| immortal(c) && c != RASCA) && !taken(ctx) && ctx.my_lp() > 2000
    }

    /// Would we pay for a monster of one Tribute now?
    fn employs(ctx: &Ctx) -> bool {
        let waits = held(ctx, |c| immortal(c) && c != RASCA) && !taken(ctx);
        held(ctx, lord) && !waits && ctx.my_lp() >= if standing(ctx).is_some() { 4000 } else { 3000 }
    }

    /// Their Set cards make an attack a risk for the monster we have paid for.
    fn wary(ctx: &Ctx, attack: i32) -> bool {
        ctx.set_backrow(ctx.opp).len() >= 2 && ctx.opp_lp() > attack
    }
}

impl Strategy for Pilot {
    fn flips_for_synchro(&self) -> bool {
        true
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            RASCA => 1500,
            _ if immortal(code) => if ground(ctx) || ctx.in_hand(MAUSOLEUM) { 3600 } else { 2500 },
            MAUSOLEUM => if ground(ctx) { 1200 } else { 2700 },
            FOREST => 1200,
            GOFER | GOLEM | VANITY | MOBIUS => 2500,
            NEPHTHYS => 2300,
            BEHEMOTH | BABOON => 2500,
            BEETLE => 2300,
            DOZER => 2800,
            CAT => 2700,
            LINEWALKER | HOPPER => 1700,
            STEALTH => 1800,
            COSTON => 1900,
            GHIBLI => 1400,
            SKYBLASTER => 1700,
            AIRBELLUM => 1700,
            GERM => 1300,
            GOKIPON => 1200,
            HOWLING => 1500,
            HAMSTER => 1700,
            MOLE | MOMONGA => 1300,
            AZTEKIPEDE => 1900,
            KNIGHT => 1900,
            WHIRLWIND => if standing(ctx).is_some() { 2300 } else { 1400 },
            WAVE => 1800,
            REVIVAL => 1700,
            EI_REVIVAL => 1500,
            NEST => 1600,
            BARRIER => 1300,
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
        let idle = t.planning();
        let open = !ctx.obs.summon_used;
        match code {
            _ if immortal(code) && matches!(c.kind, ChoiceKind::NormalSummon | ChoiceKind::SetMonster) => {
                c.kind == ChoiceKind::SetMonster || !ground(&ctx) || taken(&ctx) || self.food(&ctx, 2, true) > 2600
            }
            MAUSOLEUM if act && hand => ground(&ctx) && !ctx.face_up_on_field(ctx.me, LINEWALKER) || !(held(&ctx, |c| immortal(c) || lord(c)) && open),
            MAUSOLEUM if act && ctx.my_turn() => cat(&ctx) || !(Self::summons(&ctx) || Self::employs(&ctx)),
            FOREST if act => ground(&ctx) || !(ctx.in_hand(CUSILLU) && self.food(&ctx, 2, true) <= 2600 && open),
            PLASMA if act => ground(&ctx) || ctx.in_hand(MAUSOLEUM) || !held(&ctx, |c| immortal(c) || lord(c)),
            TERRAFORMING => ctx.in_hand(MAUSOLEUM) || ctx.face_up_on_field(ctx.me, MAUSOLEUM) || ctx.face_up_on_field(ctx.me, BARRIER),
            WHIRLWIND if act => ctx.spell_traps(ctx.opp).is_empty() || !t.has(ChoiceKind::EnterBattle) && ctx.spell_traps(ctx.opp).len() < 2,
            BARRIER if act => !ctx.face_up_on_field(ctx.me, MAUSOLEUM),
            NEST | FIRES | TRANSPORTER | ICARUS if act && idle => true,
            ADVANCE if act => !ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, ASLLA) && c.battles > 0 && wiped(&ctx) >= 1000 || ctx.is(c, NEPHTHYS) && c.battles > 0 && ctx.opp_best_attack() >= 2400),
            DOUBLE_SUMMON if act => open || !(held(&ctx, immortal) && ground(&ctx) && !taken(&ctx) && self.food(&ctx, 2, true) <= 2600 || ctx.in_hand(CAT) || ctx.in_hand(BEHEMOTH) && self.food(&ctx, 1, false) <= 700),
            EI_REVIVAL if act => ctx.hand_size(ctx.me) < 2,
            ANTS if act => !(ctx.face_up_on_field(ctx.me, HOPPER) && held(&ctx, |c| c == URU && ground(&ctx) && !taken(&ctx) || matches!(c, BEETLE | KNIGHT))),
            BAIT if act => {
                let uru = ctx.in_hand(URU) && ground(&ctx) && !taken(&ctx) && open;
                let steals = ctx.face_up_on_field(ctx.me, URU) && ctx.opp_best_attack() >= 1800;
                !(uru || steals || ctx.in_hand(BEETLE) && open)
            }
            PEACE | LEVEL_LIMIT | WAVE_CANNON if act && hand => ctx.face_up_on_field(ctx.me, code),
            // He burns where the attack is a risk, else he attacks.
            CHACU if act && idle => t.has(ChoiceKind::EnterBattle) && ctx.main1() && !Self::wary(&ctx, 2900) && ctx.card(at).map_or(false, |c| ctx.can_attack(c)) && ctx.opp_lp() > 1200,
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Stealth Bird: 1000 each turn, and down again.
        if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at().and_then(|at| ctx.card(at)).map_or(false, |v| !v.position.face_up && matches!(code_of(&ctx, v), STEALTH | HAMSTER))) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(STEALTH, Location::MonsterZone) {
            return t.pick(i);
        }
        for code in [SANCTUARY, DARK_ROOM, TERRAFORMING, EI_REVIVAL, NEPHTHYS] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(WAVE_CANNON, Location::Hand) {
            self.cannon = ctx.obs.turn;
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(WAVE_CANNON, Location::SpellTrapZone) {
            // 1000 for each of our Standby Phases it has seen.
            let load = (ctx.obs.turn.saturating_sub(self.cannon) / 2) as i32 * 1000;
            if load >= ctx.opp_lp() || load >= 5000 {
                return t.pick(i);
            }
        }
        for code in [PEACE, LEVEL_LIMIT] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        for code in [MAUSOLEUM, FOREST, PLASMA] {
            if let Some(i) = t.activate_from(code, Location::Hand) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(WHIRLWIND) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(BARRIER, Location::Hand) {
            return t.pick(i);
        }
        for code in [CAT, CHACU] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        // Up to two of theirs, unless they show a monster of the hand.
        if let Some(i) = t.activate_from(GOFER, Location::MonsterZone) {
            let mut targets: Vec<_> = ctx.monsters(ctx.opp).into_iter().map(|c| (ctx.threat(c), c.at)).collect();
            targets.sort_by_key(|(threat, _)| -threat);
            return t.pick_targeting(i, targets.into_iter().take(2).map(|(_, at)| at).collect());
        }
        for code in [ANTS, BAIT, DOUBLE_SUMMON, ADVANCE] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(DOZER), None) {
            return t.pick(i);
        }
        // One Tribute takes the best of theirs until the End Phase.
        if let Some(i) = t.activate_from(URU, Location::MonsterZone) {
            let payer = ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.is(c, URU)).map(|c| self.price(&ctx, c)).min().unwrap_or(9999);
            let best = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, URU, true, false)).max_by_key(|c| ctx.threat(c));
            if let Some(best) = best {
                if ctx.main1() && ctx.threat(best) >= payer.max(1400) {
                    return t.pick_targeting(i, vec![best.at]);
                }
            }
        }
        // The Tributes when they cost less than the LP, else the Mausoleum.
        if !ctx.obs.summon_used && !cat(&ctx) {
            if Self::summons(&ctx) && ground(&ctx) && self.food(&ctx, 2, true) <= 1300 {
                let best = [CCAPAC, URU, CHACU, ASLLA, CUSILLU, CCARAYHUA].into_iter().find_map(|code| t.find(ChoiceKind::NormalSummon, Some(code), Some(Location::Hand)));
                if let Some(i) = best {
                    return t.pick(i);
                }
            }
            if let Some(i) = Self::mausoleum(t) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        let data = ctx.data(code);
        let threat = ctx.opp_best_attack();
        let theirs = !ctx.monsters(ctx.opp).is_empty();
        let up = standing(&ctx).is_some();
        let summon = c.kind == ChoiceKind::NormalSummon;
        if summon && immortal(code) {
            return Some(Some(4200.0));
        }
        if summon && lord(code) {
            let price = self.food(&ctx, 1, false);
            return Some(match code {
                BEHEMOTH if ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, CAT)) => (price <= 1300).then_some(3700.0),
                BEHEMOTH => (price <= 600).then_some(2100.0),
                CAIUS | RAIZA if theirs => (price <= 1700).then_some(3400.0),
                MOBIUS if ctx.spell_traps(ctx.opp).len() >= 2 => (price <= 1700).then_some(3300.0),
                _ => (price <= 1300 && f64::from(data.attack) > f64::from(threat)).then_some(3000.0),
            });
        }
        // Beside an Immortal a small one is only something to attack.
        if up && summon && data.attack <= threat && !matches!(code, CAT | LINEWALKER) {
            return Some(None);
        }
        Some(match (summon, code) {
            (true, CAT) => Some(3900.0),
            (true, COSTON) if held(&ctx, |c| immortal(c) || matches!(c, GOFER | GOLEM | CAIUS | VANITY)) => Some(if threat < 1700 { 2400.0 } else { 1500.0 }),
            (false, COSTON) if threat >= 1700 => Some(1800.0),
            (true, HOPPER) => {
                // To be destroyed: Uru comes out of the hand.
                let waits = held(&ctx, |c| c == URU && ground(&ctx) && !taken(&ctx));
                (waits && theirs).then_some(3300.0)
            }
            (false, HOPPER) => Some(if held(&ctx, |c| matches!(c, URU | BEETLE | KNIGHT)) { 2300.0 } else { 1500.0 }),
            (false, STEALTH) => Some(2500.0),
            (false, HAMSTER) => Some(2300.0),
            (false, HOWLING) => Some(2100.0),
            (false, LINEWALKER) => Some(1900.0),
            (true, LINEWALKER) if up && !ctx.face_up_on_field(ctx.me, MAUSOLEUM) => Some(3500.0),
            (true, SKYBLASTER) => Some(if ctx.monsters(ctx.me).is_empty() { 1900.0 } else { 2300.0 }),
            (false, GERM) => Some(1700.0),
            (false, GOKIPON | MOMONGA | GHIBLI) => Some(1500.0),
            (true, STEALTH | HAMSTER | HOWLING | LINEWALKER | GERM | GOKIPON | MOMONGA | GHIBLI | MOLE) => None,
            (true, AIRBELLUM) if !theirs => Some(2200.0),
            _ => return None,
        })
    }

    fn battle(&mut self, t: &mut Turn) -> Option<usize> {
        // Pinch Hopper's death is Uru's Summon, who attacks after him.
        let ctx = t.ctx;
        if !(held(&ctx, |c| c == URU) && ground(&ctx) && !taken(&ctx)) || ctx.my_lp() < 3000 {
            return None;
        }
        let i = t.find_where(|c| c.kind == ChoiceKind::Attack && t.view(c).map_or(false, |v| ctx.is(v, HOPPER)))?;
        if !t.fresh(i) {
            return None;
        }
        let target = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack && (1000..=2600).contains(&c.attack)).min_by_key(|c| c.attack)?;
        t.pick_targeting(i, vec![target.at])
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(i);
        let code = ctx.canonical(choice.code()?);
        let own = standing(&ctx);
        let lost = own.map_or(false, |c| t.hostile_top().matches(|link| staples::doomed(&ctx, link, c.at)));
        let theirs = !ctx.my_turn();
        let after = ctx.my_turn() && ctx.phase() != Some(Phase::Main1) && own.map_or(false, |c| c.battles > 0);
        Some(match code {
            _ if immortal(code) => Response::new(130.0),
            MOBIUS => if ctx.spell_traps(ctx.opp).is_empty() { Response::no() } else { Response::new(130.0) },
            HOPPER | HOWLING | GOKIPON | HAMSTER | MOMONGA | GERM | STEALTH | BEHEMOTH | NEPHTHYS | AIRBELLUM | MOLE | SANCTUARY | SANGAN => Response::new(130.0),
            SKYBLASTER => Response::new(120.0),
            BABOON => if ctx.my_lp() > 1500 { Response::new(115.0) } else { Response::no() },
            GHIBLI => Response::new(95.0),
            WAVE => {
                // For what takes the Immortal or the ground under it.
                let field = ctx.spell_traps(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).is(types::FIELD)).any(|c| t.hostile_top().matches(|link| staples::doomed(&ctx, link, c.at)));
                let trap = after || ctx.my_turn() && ctx.battle_attacker().map_or(false, |c| immortal(code_of(&ctx, c)));
                if lost || field || trap && t.hostile_top().matches(|link| ctx.data(link.code).is_trap()) { Response::new(114.0) } else { Response::no() }
            }
            NEST => {
                // The second Aslla attacks in the same Battle Phase.
                let wins = own.map_or(false, |c| ctx.is(c, ASLLA)) && ctx.count_in(ctx.me, Location::Graveyard, ASLLA) + ctx.count_in(ctx.me, Location::Hand, ASLLA) < 2;
                let bird = ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && matches!(code_of(&ctx, c), GHIBLI | STEALTH) && t.hostile_top().matches(|link| staples::doomed(&ctx, link, c.at)));
                match (own, bird) {
                    (Some(own), _) if wins && (lost || after) => Response::targeting(112.0, vec![own.at]),
                    (_, Some(bird)) => Response::targeting(80.0, vec![bird.at]),
                    _ => Response::no(),
                }
            }
            TRANSPORTER => match own {
                // Gone until the End Phase, and with him all of theirs.
                Some(own) if lost => Response::targeting(113.0, vec![own.at]),
                Some(own) if ctx.is(own, ASLLA) && wiped(&ctx) >= 1500 && (after || theirs && matches!(ctx.phase(), Some(Phase::Main1 | Phase::Battle | Phase::BattleStart | Phase::BattleStep))) => Response::targeting(92.0, vec![own.at]),
                Some(_) => Response::no(),
                None => return None,
            },
            ICARUS => {
                let doomed = ctx.monsters(ctx.me).into_iter().find(|c| ctx.view_data(c).race & races::WINGED_BEAST != 0 && t.hostile_top().matches(|link| staples::doomed(&ctx, link, c.at)));
                let small = ctx.monsters(ctx.me).into_iter().filter(|c| matches!(code_of(&ctx, c), GHIBLI | STEALTH | RAIZA) || ctx.is(c, ASLLA) && c.battles > 0).min_by_key(|c| self.price(&ctx, c));
                let cards = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
                match (doomed, small) {
                    (Some(doomed), _) if cards >= 1 => Response::targeting(109.0, vec![doomed.at]),
                    (_, Some(small)) if cards >= 2 && theirs && wiped(&ctx) >= 1500 => Response::targeting(75.0, vec![small.at]),
                    _ => Response::no(),
                }
            }
            REVIVAL => {
                let late = theirs && ctx.phase() == Some(Phase::End);
                let saves = matches!(ctx.incoming_attack(), Some((attacker, None)) if attacker.attack >= 1500);
                if ground(&ctx) && !taken(&ctx) && (late || saves) { Response::new(90.0) } else { Response::no() }
            }
            OFFERING => Response::new(96.0),
            FIRES => {
                let use_for = held(&ctx, |c| immortal(c) || matches!(c, GOFER | GOLEM | VANITY | CAIUS)) && !taken(&ctx);
                let late = theirs && ctx.phase() == Some(Phase::End) && use_for;
                let saves = theirs && matches!(ctx.incoming_attack(), Some((attacker, None)) if attacker.attack >= 1500);
                if (late || saves) && ctx.free_monster_zones(ctx.me) >= 2 { Response::new(70.0) } else { Response::no() }
            }
            DRAINING => match ctx.incoming_attack() {
                Some((attacker, target)) if attacker.attack >= 1500 && ctx.attack_hurts(attacker, target) => Response::targeting(75.0, vec![attacker.at]),
                _ => Response::no(),
            },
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
        if hint == Hint::AttackTarget && !mine {
            return declined(&ctx, m);
        }
        if !mine {
            return None;
        }
        let rank = |code: u32| match code {
            RASCA => 100.0,
            CCAPAC | URU | CHACU => 4300.0,
            _ if immortal(code) => 4000.0,
            _ => f64::from(data.attack),
        };
        match (hint, m.at.location) {
            (Hint::Summon | Hint::Set, Location::Hand) => Some(match code {
                GOFER if ctx.monsters(ctx.opp).len() >= 2 => 3000.0,
                MOBIUS if ctx.spell_traps(ctx.opp).len() >= 2 => 2950.0,
                CAIUS | RAIZA if !ctx.monsters(ctx.opp).is_empty() => 2900.0,
                _ => rank(code),
            }),
            (Hint::SpecialSummon, Location::Deck) if by == CAT => Some(match code {
                // One Tuner, and what makes Level 6 with it.
                AIRBELLUM => {
                    let first = t.choices().flat_map(|(_, c)| c.members.iter().chain(c.card.iter())).find(|x| x.code.map(|c| ctx.canonical(c)) == Some(AIRBELLUM)).map(|x| x.at);
                    if t.decision.selected.is_empty() && first == Some(m.at) { 3000.0 } else { 100.0 }
                }
                MOLE => 2500.0,
                MOMONGA => 2000.0,
                _ => 500.0,
            }),
            (Hint::SpecialSummon, Location::Deck) if by == HOWLING => Some(match code {
                HOPPER if held(&ctx, |c| matches!(c, URU | BEETLE | KNIGHT)) => 3000.0,
                HOWLING => 2000.0,
                _ => 1000.0 + f64::from(data.attack) / 10.0,
            }),
            (Hint::SpecialSummon, _) if immortal(code) => Some(if ground(&ctx) && !taken(&ctx) || by == NEST { rank(code) } else { -4000.0 }),
            (Hint::SpecialSummon, _) => Some(f64::from(data.attack)),
            (Hint::Release | Hint::Tribute, Location::MonsterZone) => {
                let card = ctx.card(m.at)?;
                Some(-f64::from(if hint == Hint::Tribute && code == COSTON { 100 } else { self.price(&ctx, card) }))
            }
            (Hint::ToGraveyard, Location::Deck) if by == FOOLISH => Some(match code {
                CHACU | ASLLA | URU if held(&ctx, |c| c == REVIVAL) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, REVIVAL)) => 4000.0,
                BABOON => 3000.0,
                _ => 500.0,
            }),
            (Hint::Discard | Hint::ToGraveyard, Location::Hand) => Some(match code {
                BABOON => 3500.0,
                RASCA => 2500.0,
                _ if immortal(code) && (ctx.count_in(ctx.me, Location::Hand, code) > 1 || held(&ctx, |c| c == REVIVAL || c == EI_REVIVAL)) => 2000.0,
                NEPHTHYS => 1500.0,
                MAUSOLEUM | TERRAFORMING if ctx.face_up_on_field(ctx.me, MAUSOLEUM) => 1800.0,
                _ => -f64::from(value(self, &ctx, Some(code), None)),
            }),
            (Hint::Banish, Location::Graveyard) => Some(match code {
                _ if immortal(code) => -4000.0,
                BABOON | CAT => -3000.0,
                HOPPER | HOWLING | GOKIPON => 500.0,
                _ => -f64::from(data.attack) / 10.0,
            }),
            (Hint::AddToHand, _) => Some(match code {
                MAUSOLEUM => 4000.0,
                _ if immortal(code) => rank(code),
                COSTON => 2500.0,
                _ if ctx.in_hand(code) => 100.0,
                _ => f64::from(value(self, &ctx, Some(code), None)),
            }),
            (Hint::Destroy | Hint::Target, Location::SpellTrapZone) if by == MOBIUS => Some(-5000.0),
            (Hint::SynchroMaterial, _) => Some(-f64::from(data.attack.max(data.defense)) - if data.is(types::SYNCHRO) { 2000.0 } else { 0.0 }),
            _ => None,
        }
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        // 1000 LP for one Tribute, 2000 LP for two.
        let ctx = t.ctx;
        if t.memory.last_activated.map(|c| ctx.canonical(c)) != Some(MAUSOLEUM) {
            return None;
        }
        let number = if Self::summons(&ctx) { 2 } else { 1 };
        t.choices().find(|(_, c)| c.kind == ChoiceKind::Option && c.description & 0xfffff == number).map(|(i, _)| i)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            // Defending he ends their Battle Phase for the others too.
            CHACU if !ctx.my_turn() && !ctx.monsters(ctx.me).is_empty() => Some(Position::FACE_UP_DEFENSE),
            code if immortal(code) || lord(code) => Some(Position::FACE_UP_ATTACK),
            GHIBLI | STEALTH | LINEWALKER => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        // Nobody attacks an Immortal: it stays as it is.
        !(immortal(code_of(&t.ctx, card)) && card.position.attack)
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        (ctx.canonical(c.code()?) == 73580471).then(|| standing(&ctx).is_none() && ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 1800)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            FIRES => Some(held(&ctx, |c| immortal(c) || matches!(c, GOFER | GOLEM | VANITY | CAIUS))),
            // Out of the hand it is a surprise of our own Battle Phase.
            NEST => Some(false),
            _ => None,
        }
    }
}
