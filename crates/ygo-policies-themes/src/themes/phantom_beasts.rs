//! Phantom Beasts and the strongest of the other Beast-Warriors.
//!
//! What the deck wants: Phantom Beast Cross-Wing in the Graveyard, where each
//! gives every Phantom Beast 300 ATK: he is the first discard, the first
//! burial and the first Tribute. The big Level 4 monsters hold the field until
//! then. Beast King Barbaros and Fusilier Dragon come down small, and Skill
//! Drain makes them whole. Mausoleum of the Emperor is paid when what it
//! brings is bigger than anything opposite. Minoan Centaur is one Tribute for
//! two Warwolves. What has attacked, or is about to fall, pays for White
//! Elephant's Gift, Order to Charge and Tribute Doll.
use ygo_policies::agent::{Hostile, Response, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::Strategy;

const WARWOLF: u32 = 69247929;
const VORSE: u32 = 14898066;
const ANDAL: u32 = 90582719;
const GAZELLE: u32 = 5818798;
const CENTAUR: u32 = 43708640;
const WILDHORN: u32 = 7576264;
const CROSSWING: u32 = 71181155;
const LIZARD: u32 = 70969517;
const PEGASUS: u32 = 34961968;
const PITCH: u32 = 88975532;
const BERFOMET: u32 = 77207191;
const SWAMP: u32 = 79109599;
const CHIMERA: u32 = 4796100;
const BARBAROS: u32 = 78651105;
const FUSILIER: u32 = 51632798;
const UR: u32 = 19028307;
const PANTHER: u32 = 42035044;
const MANTICORE: u32 = 77121851;
const JACKAL: u32 = 98745000;
const GHOST: u32 = 13386503;
const SKILL_DRAIN: u32 = 82732705;
const NATURE: u32 = 61166988;
const SOGEN: u32 = 86318356;
const SPIRITUAL_FOREST: u32 = 69112325;
const GIFT: u32 = 18756904;
const ORDER: u32 = 78986941;
const FACTORY: u32 = 90928333;
const BIRTHRIGHT: u32 = 35539880;
const HAND_DESTRUCTION: u32 = 74519184;
const DEALINGS: u32 = 74117290;
const MAUSOLEUM: u32 = 80921533;
const DOLL: u32 = 2903036;
const POLYMERIZATION: u32 = 24094653;
const FOOLISH: u32 = 81439173;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn face_up<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).collect()
}

/// Gazelle and Chimera count as Phantom Beasts.
fn phantom(code: u32) -> bool {
    matches!(code, WILDHORN | CROSSWING | LIZARD | PEGASUS | GAZELLE | CHIMERA)
}

fn wings(ctx: &Ctx) -> i32 {
    [ctx.me, ctx.opp].into_iter().flat_map(|p| ctx.graveyard(p)).filter(|c| ctx.is(c, CROSSWING)).count() as i32
}

fn best_foe(ctx: &Ctx) -> i32 {
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).map(|c| ctx.battle_stat(c)).max().unwrap_or(0)
}

/// One of ours that Skill Drain makes whole.
fn freed(ctx: &Ctx, card: &CardView) -> bool {
    ctx.is(card, BARBAROS) && card.attack < 2800 || ctx.is(card, FUSILIER) && card.attack < 2400
}

/// What one of ours is worth as a price: the least goes first.
fn price(ctx: &Ctx, code: u32, on_field: bool) -> f64 {
    let copies = ctx.hand().iter().filter(|c| ctx.is(c, code)).count();
    let spare = if !on_field && copies >= 2 { 300.0 } else { 0.0 };
    let base = match code {
        CROSSWING => if on_field { -200.0 } else { -600.0 },
        PEGASUS => if on_field { 600.0 } else { -300.0 },
        MANTICORE if !on_field => if ctx.my_turn() { 0.0 } else { 700.0 },
        GAZELLE => 700.0,
        SWAMP => 600.0,
        BERFOMET => 700.0,
        LIZARD if !on_field => 1500.0,
        JACKAL | FUSILIER if !on_field => 1700.0,
        UR if !on_field => 900.0,
        WILDHORN => 1500.0 + 300.0 * wings(ctx) as f64,
        BARBAROS => 2600.0,
        _ => {
            let data = ctx.data(code);
            if data.is_monster() { data.attack.max(data.defense) as f64 } else { 1500.0 }
        }
    };
    base - spare
}

/// The engine asks once more whether to attack when their field has changed
/// under the attack (its question 30): on only where there is something left
/// to win.
fn goes_on(t: &Turn) -> Option<bool> {
    if !t.choices().any(|(_, c)| c.description == 30) {
        return None;
    }
    let ctx = t.ctx;
    let attacker = ctx.battle_attacker()?;
    let foes = ctx.monsters(ctx.opp);
    let beats = |c: &&CardView| if c.position.face_up { matches!(ygo_policies::tactics::default_outcome(&ctx, attacker, c, 0), ygo_policies::agent::Outcome::Win { .. }) } else { attacker.attack >= 1500 };
    Some(foes.is_empty() || foes.iter().any(beats))
}

impl Pilot {
    /// Manticore comes back for a card that wants to go, once a turn: two of
    /// them would call each other for ever.
    fn returns(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let kin = |c: &&CardView| ctx.view_data(c).race & (races::BEAST | races::BEAST_WARRIOR | races::WINGED_BEAST) != 0 && !ctx.is(c, MANTICORE);
        let hand = ctx.hand().into_iter().filter(kin).map(|c| price(&ctx, code_of(&ctx, c), false)).fold(f64::MAX, f64::min);
        let field = face_up(&ctx).into_iter().filter(|c| kin(c)).map(|c| c.attack as f64).fold(f64::MAX, f64::min);
        !t.memory.activated.iter().any(|c| ctx.canonical(*c) == MANTICORE) && hand.min(field) <= 1800.0
    }

    /// What the Mausoleum would bring now, and its price in thousands.
    fn throne(&self, t: &Turn) -> Option<(u32, i32)> {
        let ctx = t.ctx;
        if ctx.obs.summon_used || ctx.free_monster_zones(ctx.me) == 0 {
            return None;
        }
        let threat = ctx.opp_best_attack();
        let beside = face_up(&ctx).iter().any(|c| phantom(code_of(&ctx, c)));
        ctx.hand()
            .into_iter()
            .filter_map(|c| match code_of(&ctx, c) {
                BARBAROS => Some((BARBAROS, 2, 3000)),
                JACKAL => Some((JACKAL, 2, 2700)),
                LIZARD if !beside => Some((LIZARD, 2, 2200 + 300 * wings(&ctx))),
                GHOST => Some((GHOST, 1, 1700)),
                _ => None,
            })
            .filter(|(_, cost, attack)| ctx.my_lp() - 1000 * cost >= 2000 && *attack >= threat && (*attack >= 2500 || *attack > threat + 100 || ctx.monsters(ctx.opp).is_empty()))
            .max_by_key(|(_, _, attack)| *attack)
            .map(|(code, cost, _)| (code, cost))
    }

    /// Wild Nature's Release: the last points, or the way past a big one for
    /// a body that is worth less.
    fn release(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        if !ctx.main1() || !t.has(ChoiceKind::EnterBattle) {
            return None;
        }
        let fighters: Vec<&CardView> = face_up(&ctx).into_iter().filter(|c| ctx.can_attack(c) && ctx.view_data(c).race & (races::BEAST | races::BEAST_WARRIOR) != 0).collect();
        let total: i32 = fighters.iter().map(|c| c.attack.max(0)).sum();
        if ctx.monsters(ctx.opp).is_empty() {
            return fighters.iter().filter(|c| total + c.defense >= ctx.opp_lp()).min_by_key(|c| c.attack).map(|c| c.at);
        }
        let foe = best_foe(&ctx);
        fighters
            .into_iter()
            .filter(|c| c.attack <= foe && c.attack + c.defense > foe && foe >= 2100 && (ctx.is(c, CHIMERA) || foe >= 2200 && c.attack <= 2100))
            .min_by_key(|c| (!ctx.is(c, CHIMERA), c.attack))
            .map(|c| c.at)
    }

    /// A Normal Monster that has done its work this turn or will not live
    /// through the next.
    fn spent(&self, t: &Turn) -> Option<(CardRef, i32)> {
        let ctx = t.ctx;
        let threat = ctx.opp_best_attack();
        let fights_yet = ctx.main1() && t.has(ChoiceKind::EnterBattle);
        face_up(&ctx)
            .into_iter()
            .filter(|c| ctx.view_data(c).is(types::NORMAL) && !(fights_yet && ctx.can_attack(c) && (ctx.monsters(ctx.opp).is_empty() || c.attack > best_foe(&ctx))))
            .filter(|c| c.attack < threat || ctx.monsters(ctx.me).len() >= 2 && c.attack <= 1900)
            .min_by_key(|c| c.attack)
            .map(|c| (c.at, c.attack))
    }

    fn lasting(&self, t: &Turn, code: u32) -> bool {
        let ctx = t.ctx;
        !ctx.face_up_on_field(ctx.me, code) && (code != SOGEN || !face_up(&ctx).is_empty() || !ctx.obs.summon_used)
    }
}

impl Strategy for Pilot {
    fn patient(&self) -> bool {
        true
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            CROSSWING => 400,
            PEGASUS => 700,
            WILDHORN => 1700 + 300 * wings(ctx),
            LIZARD => 2400 + 300 * wings(ctx),
            CHIMERA => 2300 + 300 * wings(ctx),
            GAZELLE => 1200,
            BARBAROS => 2600,
            FUSILIER => if ctx.effects_drained() { 2900 } else { 1500 },
            JACKAL => 2800,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let own = face_up(&ctx);
        let foes = ctx.monsters(ctx.opp);
        for code in [SOGEN, SPIRITUAL_FOREST] {
            if self.lasting(t, code) {
                if let Some(i) = t.activate(code) {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = t.activate(CENTAUR) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(FOOLISH) {
            return t.pick(i);
        }
        // What wants to be below goes there, and two new cards come.
        let cheap = ctx.hand().iter().filter(|c| price(&ctx, code_of(&ctx, c), false) < 400.0).count();
        if cheap >= 2 {
            if let Some(i) = t.activate(HAND_DESTRUCTION) {
                return t.pick(i);
            }
        }
        if cheap >= 1 {
            if let Some(i) = t.activate(DEALINGS) {
                return t.pick(i);
            }
        }
        if own.iter().any(|c| freed(&ctx, c)) && !ctx.effects_drained() && ctx.my_lp() > 1500 {
            if let Some(i) = t.activate(SKILL_DRAIN) {
                return t.pick(i);
            }
        }
        // The Swamp fetches the Polymerization that is missing.
        if !ctx.in_hand(POLYMERIZATION) && ctx.in_hand(GAZELLE) && (ctx.in_hand(BERFOMET) || ctx.hand().iter().filter(|c| ctx.is(c, SWAMP)).count() >= 2) {
            if let Some(i) = t.activate_from(SWAMP, Location::Hand) {
                return t.pick(i);
            }
        }
        // The Swamp stands for either half; no Summon is spent on the Fusion.
        let half = |code: u32| ctx.in_hand(code) || own.iter().any(|c| ctx.is(c, code) && c.attack < 2100);
        let halves = [GAZELLE, BERFOMET, SWAMP].into_iter().filter(|c| half(*c)).count();
        if halves >= 2 && ctx.free_monster_zones(ctx.me) > 0 {
            if let Some(i) = t.activate(POLYMERIZATION) {
                return t.pick(i);
            }
        }
        if self.throne(t).is_some() {
            if let Some(i) = t.activate_from(MAUSOLEUM, Location::SpellTrapZone).or_else(|| t.activate(MAUSOLEUM)) {
                return t.pick(i);
            }
        }
        if ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).is(types::NORMAL) && ctx.view_data(c).attack >= 1500) && ctx.free_monster_zones(ctx.me) > 0 {
            if let Some(i) = t.activate(BIRTHRIGHT) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(FACTORY) {
            return t.pick(i);
        }
        if let Some(at) = self.release(t) {
            if let Some(i) = t.activate(NATURE) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if let Some((at, attack)) = self.spent(t) {
            let prey = foes.iter().filter(|c| ctx.targetable(c, true)).max_by_key(|c| ctx.threat(c));
            if let Some(card) = prey.filter(|c| ctx.threat(c) >= attack.min(2000)) {
                if let Some(i) = t.activate(ORDER) {
                    return t.pick_targeting(i, vec![at, card.at]);
                }
            }
            if let Some(i) = t.activate(GIFT) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // What it brings cannot attack, so it comes after the battle, over a
        // body that has done its work.
        if !ctx.main1() || !t.has(ChoiceKind::EnterBattle) {
            let least = ctx.monsters(ctx.me).into_iter().map(|c| if c.position.face_up { c.attack.max(c.defense) } else { 1000 }).min();
            let brings = ctx.hand().iter().map(|c| match code_of(&ctx, c) {
                JACKAL => 2700,
                LIZARD => 2200 + 300 * wings(&ctx),
                _ => 0,
            }).max().unwrap_or(0);
            if least.is_some_and(|l| brings >= l + 400) {
                if let Some(i) = t.activate(DOLL) {
                    return t.pick(i);
                }
            }
        }
        None
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        match code {
            NATURE => self.release(t).is_none(),
            MAUSOLEUM => self.throne(t).is_none(),
            GIFT => self.spent(t).is_none(),
            DOLL => ctx.main1() && t.has(ChoiceKind::EnterBattle),
            SWAMP => choice.at().is_some_and(|at| at.location == Location::Hand) && (ctx.in_hand(POLYMERIZATION) || !ctx.in_hand(GAZELLE)),
            SOGEN | SPIRITUAL_FOREST => choice.at().is_some_and(|at| at.location == Location::Hand) && !self.lasting(t, code),
            _ => false,
        }
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let threat = ctx.opp_best_attack();
        let own = ctx.monsters(ctx.me);
        let open = ctx.monsters(ctx.opp).is_empty();
        let drained = ctx.effects_drained();
        let ready = !drained && ctx.my_lp() > 1500 && t.activate(SKILL_DRAIN).is_some();
        let has = |code: u32| own.iter().any(|c| ctx.is(c, code));
        let wing = 300 * wings(&ctx);
        let bare = own.is_empty() && !open;
        Some(match (up, code) {
            (true, BARBAROS) => Some(if drained || ready { 5500.0 } else { 2450.0 }),
            (true, FUSILIER) => (drained || ready).then_some(5300.0),
            (false, BARBAROS | FUSILIER | LIZARD | JACKAL | GHOST | MANTICORE | CENTAUR | BERFOMET) => None,
            (true, CENTAUR) => own.iter().any(|c| c.attack <= 1800 && !ctx.view_data(c).is_extra()).then_some(4600.0),
            (true, LIZARD) => {
                let attack = 2200 + wing;
                if has(CROSSWING) {
                    (attack + 300 >= threat || threat >= 2600).then_some(4400.0)
                } else if has(GAZELLE) {
                    (attack >= threat).then_some(4000.0)
                } else if own.iter().any(|c| phantom(code_of(&ctx, c)) && !ctx.is(c, LIZARD) && !ctx.is(c, CHIMERA) && c.attack < threat && attack > threat) {
                    Some(3500.0)
                } else {
                    None
                }
            }
            (true, MANTICORE) if has(CROSSWING) => Some(3000.0),
            (true, BERFOMET) => (has(CROSSWING) || has(SWAMP)).then_some(2000.0),
            (true, WARWOLF) => Some(2600.0),
            (true, VORSE | ANDAL) => Some(2500.0),
            (true, WILDHORN) => Some(2150.0 + wing as f64),
            (true, PANTHER) => Some(if drained { 2650.0 } else { 1900.0 }),
            (true, PITCH) => Some(if !ctx.set_backrow(ctx.opp).is_empty() && own.iter().any(|c| ctx.can_attack(c)) { 2700.0 } else { 1950.0 }),
            // Below or in the hand as a price he does more than here.
            (true, CROSSWING) => None,
            // Set he is Rock-Lizard's Tribute, and fallen he is worth 300 to
            // each of the others.
            (false, CROSSWING) => Some(if ctx.in_hand(LIZARD) { 1650.0 } else if bare { 1300.0 } else { 900.0 }),
            (false, PEGASUS) => bare.then_some(1500.0),
            (true, PEGASUS | SWAMP) => None,
            (false, SWAMP) => bare.then_some(600.0),
            (false, GAZELLE) => bare.then_some(1000.0),
            (true, GAZELLE) => (open && ctx.obs.turn > 1 || ctx.in_hand(LIZARD) && open).then_some(1500.0),
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        (matches!(ctx.canonical(code), BARBAROS | JACKAL | LIZARD | WARWOLF) && ctx.my_turn()).then_some(Position::FACE_UP_ATTACK)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let own = face_up(&ctx);
        Some(match code {
            CHIMERA | LIZARD | JACKAL | GHOST | BERFOMET => Response::new(120.0),
            // Once a turn, and for a card that wants to go: two of them
            // would call each other for ever.
            MANTICORE => if self.returns(t) { Response::new(110.0) } else { Response::no() },
            PEGASUS => match ctx.incoming_attack() {
                Some((attacker, Some(target))) if target.at.controller == ctx.me && phantom(code_of(&ctx, target)) && attacker.attack >= ctx.battle_stat(target) => Response::targeting(75.0, vec![target.at]),
                _ => Response::no(),
            },
            SKILL_DRAIN => {
                if ctx.effects_drained() || ctx.my_lp() <= 1500 || t.own_top() {
                    return Some(Response::no());
                }
                let grown = own.iter().any(|c| freed(&ctx, c));
                let attacked = ctx.incoming_attack().is_some_and(|(_, target)| target.is_some_and(|c| c.at.controller == ctx.me && freed(&ctx, c)));
                let effect = matches!(t.hostile_top(), Hostile::Link(l) if ctx.data(l.code).is_monster() && l.source.location == Location::MonsterZone && ctx.card(l.source).is_some_and(|c| c.position.face_up));
                if attacked { Response::new(90.0) } else if effect { Response::new(84.0) } else if grown && matches!(ctx.phase(), Some(Phase::Draw | Phase::Standby | Phase::End)) { Response::new(45.0) } else { Response::no() }
            }
            HAND_DESTRUCTION => Response::no(),
            BIRTHRIGHT => {
                if !ctx.my_turn() && ctx.phase() == Some(Phase::End) { Response::new(40.0) } else { Response::no() }
            }
            // The one who falls anyway takes another with him.
            ORDER => match ctx.incoming_attack() {
                Some((attacker, Some(target))) if !ctx.my_turn() && target.at.controller == ctx.me && ctx.view_data(target).is(types::NORMAL) && attacker.attack >= target.attack => Response::targeting(68.0, vec![target.at, attacker.at]),
                _ => Response::no(),
            },
            _ => return None,
        })
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        if t.memory.last_activated.map(|c| t.ctx.canonical(c)) != Some(MAUSOLEUM) {
            return None;
        }
        let (_, cost) = self.throne(t)?;
        t.choices().find(|(_, c)| c.description & 0xfffff == cost as u64).map(|(i, _)| i)
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        if let Some(on) = goes_on(t) {
            return Some(on);
        }
        if t.decision.subject.map(|c| t.ctx.canonical(c)) == Some(MANTICORE) {
            return Some(self.returns(t));
        }
        matches!(t.decision.subject.map(|c| t.ctx.canonical(c)), Some(CHIMERA | JACKAL | GHOST | BERFOMET)).then_some(true)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let data = ctx.data(code);
        let on_field = member.at.location == Location::MonsterZone;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        if source == Some(MANTICORE) && code == MANTICORE && t.decision.hint.is_cost() {
            return Some(-9000.0);
        }
        match t.decision.hint {
            Hint::Summon if source == Some(MAUSOLEUM) => Some(match self.throne(t) {
                Some((wanted, _)) if wanted == code => 9000.0,
                _ => data.attack as f64,
            }),
            Hint::ToGraveyard if member.at.location == Location::Deck => Some(match code {
                CROSSWING => 5000.0,
                PEGASUS => 2000.0,
                _ => data.attack as f64 / 10.0,
            }),
            Hint::Discard | Hint::Release | Hint::Tribute | Hint::ToGraveyard | Hint::FusionMaterial => {
                if data.is_monster() || on_field {
                    // A body that still fights is dearer than one that sits.
                    let view = ctx.card(member.at).filter(|c| on_field && c.position.face_up);
                    let now = view.map_or(0.0, |c| if ctx.can_attack(c) { 200.0 } else { 0.0 });
                    Some(-price(&ctx, code, on_field) - now)
                } else if code == POLYMERIZATION && ctx.hand().iter().filter(|c| ctx.is(c, POLYMERIZATION)).count() >= 2 {
                    Some(-300.0)
                } else {
                    None
                }
            }
            Hint::Banish if member.at.location == Location::Graveyard => Some(match code {
                CROSSWING => -5000.0,
                PEGASUS => -1500.0,
                _ => -(data.attack as f64) / 10.0,
            }),
            Hint::SpecialSummon | Hint::AddToHand if data.is_monster() => Some(match code {
                WARWOLF => 2700.0,
                CROSSWING => 100.0,
                LIZARD => 2500.0 + 300.0 * wings(&ctx) as f64,
                WILDHORN => 1900.0 + 300.0 * wings(&ctx) as f64,
                BARBAROS => 3000.0,
                GAZELLE if ctx.in_hand(LIZARD) => 2300.0,
                _ => data.attack as f64,
            }),
            _ => None,
        }
    }
}
