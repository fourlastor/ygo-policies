//! The `worms` theme: LIGHT Reptiles that lie face-down.
//!
//! What the deck wants: Worm Xex sends Worm Yagan, who lies down beside him from the Graveyard; turned up the next turn
//! he bounces their best monster and is then the one Tribute of a King or a Queen (2700). Worm Cartaros, turned up,
//! searches Xex. The King turns spent Worms into destroyed cards, the Queen into a fresh Xex. Where a list fills the
//! Graveyard (Snake Rain, Future Fusion), Victory and Vennominon are worth 500 ATK a Reptile there, and whatever revives
//! a monster of 0 ATK brings them.
//!
//! How the pilot goes about it: it turns its Worms up in its own turn when their effect has something to do, pays with
//! the Worm that has done its work, sends to the Graveyard what lives there, and revives the biggest body only when it
//! can attack with it or needs it as a wall.
use ygo_policies::agent::{Hostile, Response, Strategy, Turn};
use ygo_policies::cards::races;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::staples;

const XEX: u32 = 11722335;
const YAGAN: u32 = 47111934;
const CARTAROS: u32 = 51043243;
const KING: u32 = 10026986;
const QUEEN: u32 = 81254059;
const VICTORY: u32 = 2088870;
const APOCALYPSE: u32 = 88650530;
const BARSES: u32 = 15658249;
const DIMIKLES: u32 = 88438982;
const EROKIN: u32 = 14936691;
const FALCO: u32 = 58760121;
const GULSE: u32 = 85754829;
const HOPE: u32 = 11159464;
const ILLIDAN: u32 = 57543573;
const JETELIKPSE: u32 = 84932271;
const LINX: u32 = 44811425;
const PRINCE: u32 = 54860010;
const RAKUYEH: u32 = 17649753;
const TENTACLES: u32 = 30299166;
const UGLY: u32 = 76683171;
const WARLORD: u32 = 35638627;
const ZERO: u32 = 74506079;
const VENNOMINON: u32 = 72677437;
const ANANTA: u32 = 8400623;

const SNAKE_RAIN: u32 = 17189677;
const FOOLISH_BURIAL: u32 = 81439173;
const FUTURE_FUSION: u32 = 77565204;
const VIPERS_REBIRTH: u32 = 64973456;
const SHALLOW_GRAVE: u32 = 43434803;
const WORM_CALL: u32 = 28506708;
const BOOK_OF_TAIYOU: u32 = 38699854;
const OFFERINGS_TO_THE_DOOMED: u32 = 19230407;
const LIMIT_REVERSE: u32 = 27551;
const DAMAGE_REPTILE: u32 = 44584775;
const DAMAGE_GATE: u32 = 87106146;
const SNAKE_DEITY: u32 = 93217231;
const SNAKE_WHISTLE: u32 = 81791932;
const DESERT_SUNLIGHT: u32 = 93747864;
const RIVALRY: u32 = 90846359;
const GOZEN_MATCH: u32 = 53334471;
const SWORDS: u32 = 72302403;

const WORM: u16 = 0x3e;

/// `revived`: the turn and the monster Viper's Rebirth brought, which dies in the End Phase.
#[derive(Clone, Default)]
pub struct Pilot {
    revived: Option<(u32, u32)>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn worm(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).in_set(WORM) && ctx.view_data(card).race == races::REPTILE
}

fn reptiles_below(ctx: &Ctx) -> i32 {
    ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).race == races::REPTILE).count() as i32
}

/// ATK a monster of the Graveyard, the Deck or the hand has once it stands on the field.
fn stands_with(ctx: &Ctx, code: u32, from_grave: bool) -> i32 {
    let itself = from_grave as i32;
    let below = match code {
        VICTORY => 500 * (ctx.graveyard(ctx.me).iter().filter(|c| worm(ctx, c)).count() as i32 - itself),
        VENNOMINON => 500 * (reptiles_below(ctx) - itself),
        RAKUYEH => return 900,
        _ => ctx.data(code).attack.max(0),
    };
    let solidarity = 800 * ctx.count_in(ctx.me, Location::SpellTrapZone, 86780027) as i32;
    below.max(0) + solidarity
}

fn can_battle(t: &Turn) -> bool {
    t.ctx.main1() && t.has(ChoiceKind::EnterBattle)
}

/// Their face-up monsters a Flip may take.
fn faces(ctx: &Ctx) -> usize {
    ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).count()
}

impl Pilot {
    /// What a Worm on the field is still good for: the least is the Tribute.
    fn spent(&self, t: &Turn, c: &CardView) -> i32 {
        let ctx = t.ctx;
        let code = c.code.map_or(0, |k| ctx.canonical(k));
        let up = c.position.face_up;
        // What Viper's Rebirth brought dies in the End Phase: it pays for anything once it has attacked.
        if up && self.dying(t, c) && (!can_battle(t) || (self.royal_waits(t) && code != QUEEN && code != KING)) {
            return 0;
        }
        match code {
            UGLY => 20,
            JETELIKPSE => 200,
            LINX if up => 150,
            LINX => 700,
            CARTAROS if up => 300,
            CARTAROS => 1300,
            APOCALYPSE if up => 180,
            APOCALYPSE => 900,
            YAGAN if up => 500,
            YAGAN if faces(&ctx) > 0 => 1900,
            YAGAN => 900,
            FALCO => 400,
            HOPE => 600,
            BARSES => 800,
            GULSE => 1500 + 300 * c.counters as i32,
            RAKUYEH => 1900,
            XEX => 1700,
            VICTORY if up => c.attack.max(400),
            VICTORY => 2600,
            KING | QUEEN => 3200,
            ZERO => 9000,
            _ => ctx.view_data(c).attack.max(c.attack),
        }
    }

    fn dying(&self, t: &Turn, c: &CardView) -> bool {
        self.revived.map_or(false, |(turn, code)| turn == t.ctx.obs.turn && t.ctx.is(c, code))
    }

    /// A King or a Queen in the hand can still be Summoned this turn.
    fn royal_waits(&self, t: &Turn) -> bool {
        !t.ctx.obs.summon_used && t.ctx.my_turn() && (t.ctx.in_hand(KING) || t.ctx.in_hand(QUEEN))
    }

    /// The Queen may pay with herself: a Level 8 for another one of the Deck, which stays.
    fn successor(ctx: &Ctx) -> bool {
        // Two or three lie in the Main Deck: one that is not in sight is still there, as far as we know.
        [KING, QUEEN].iter().map(|k| Self::seen(ctx, *k)).sum::<usize>() < 2 || Self::seen(ctx, KING) == 0
    }

    fn seen(ctx: &Ctx, code: u32) -> usize {
        [Location::Hand, Location::MonsterZone, Location::Graveyard, Location::Banished].iter().map(|l| ctx.count_in(ctx.me, *l, code)).sum()
    }

    /// The Worm to Tribute, and what it costs.
    fn tribute(&self, t: &Turn, but: Option<CardRef>) -> Option<(i32, CardRef)> {
        let ctx = t.ctx;
        ctx.monsters(ctx.me)
            .into_iter()
            .filter(|c| Some(c.at) != but && worm(&ctx, c))
            .map(|c| (self.spent(t, c), c.at))
            .min_by_key(|(cost, _)| *cost)
    }

    /// The best body in the Graveyard for a card that revives, with its ATK there.
    fn revival(&self, ctx: &Ctx, most: Option<i32>) -> Option<(i32, CardRef, u32)> {
        ctx.graveyard(ctx.me)
            .into_iter()
            .filter_map(|c| c.code.map(|k| (c, ctx.canonical(k))))
            .filter(|(_, code)| !matches!(*code, WARLORD | EROKIN | ANANTA | ZERO | RAKUYEH) && ctx.data(*code).is_monster())
            .filter(|(_, code)| most.map_or(true, |m| ctx.data(*code).attack.max(0) <= m))
            .map(|(c, code)| (stands_with(ctx, code, true), c.at, code))
            .max_by_key(|(attack, _, code)| *attack + if *code == QUEEN && most.is_none() && Self::successor(ctx) { 600 } else { 0 })
    }

    /// A body of this ATK, attacking this turn, does something.
    fn swings(t: &Turn, attack: i32) -> bool {
        let ctx = t.ctx;
        if !can_battle(t) || attack < 1500 || !ctx.attack_locks().is_empty() {
            return false;
        }
        let theirs = ctx.monsters(ctx.opp);
        theirs.is_empty() || theirs.iter().any(|c| ctx.battle_stat(c) < attack && !ctx.battle_proof(c))
    }

    /// Is turning this Set Worm up now worth it?
    fn turns_up(&self, t: &Turn, code: u32) -> bool {
        let ctx = t.ctx;
        let fights = |attack: i32| {
            can_battle(t)
                && (ctx.monsters(ctx.opp).is_empty()
                    || ctx.monsters(ctx.opp).iter().any(|c| !c.position.face_up || ctx.battle_stat(c) < attack))
        };
        match code {
            YAGAN => ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.targetable(c, false)),
            CARTAROS => ctx.deck_size(ctx.me) > 0,
            VICTORY => {
                let theirs: i32 = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).map(|c| ctx.sweep_worth(c)).sum();
                let ours: i32 = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up && !worm(&ctx, c)).map(|c| c.attack).sum();
                theirs > ours || fights(stands_with(&ctx, VICTORY, false).max(1))
            }
            APOCALYPSE => !ctx.spell_traps(ctx.opp).is_empty(),
            RAKUYEH => fights(2100 + 800 * ctx.count_in(ctx.me, Location::SpellTrapZone, 86780027) as i32),
            DIMIKLES => fights(2000),
            LINX => ctx.my_lp() > ctx.opp_attack_potential() + 1500,
            FALCO => ctx.monsters(ctx.me).iter().any(|c| {
                c.position.face_up && matches!(c.code, Some(YAGAN | CARTAROS | APOCALYPSE | VICTORY | LINX))
            }),
            _ => false,
        }
    }

    /// The card of theirs an effect that destroys should take: what we cannot beat first, then a Set card.
    fn prey<'a>(&self, ctx: &Ctx<'a>, by: u32) -> Option<&'a CardView> {
        let best = ctx.my_best_attack();
        ctx.monsters(ctx.opp)
            .into_iter()
            .chain(ctx.spell_traps(ctx.opp))
            .filter(|c| ctx.reaches(c, by, true, true))
            .max_by_key(|c| {
                let beaten = c.at.location == Location::MonsterZone && c.position.face_up && ctx.battle_stat(c) < best;
                ctx.threat(c) - if beaten { 900 } else { 0 }
            })
    }

    /// What goes from the Deck to the Graveyard: those that work from there.
    fn sent(&self, t: &Turn, code: u32, rain: bool) -> f64 {
        let ctx = t.ctx;
        let there = |k: u32| ctx.count_in(ctx.me, Location::Graveyard, k) > 0;
        let revives = [VIPERS_REBIRTH, LIMIT_REVERSE, SHALLOW_GRAVE, 83764719, 97077563]
            .iter()
            .any(|k| ctx.in_hand(*k) || ctx.count_in(ctx.me, Location::SpellTrapZone, *k) > 0);
        let fusing = ctx.count_in(ctx.me, Location::SpellTrapZone, FUTURE_FUSION) > 0;
        match code {
            VICTORY if !there(VICTORY) => 6000.0,
            VENNOMINON if !there(VENNOMINON) => 6100.0,
            YAGAN if !there(YAGAN) => 5500.0,
            QUEEN if !there(QUEEN) && Self::successor(&ctx) && ctx.in_hand(VIPERS_REBIRTH) => 9500.0,
            KING if !there(KING) && !fusing => if revives { 5800.0 } else { 5000.0 },
            LINX | HOPE | UGLY | JETELIKPSE => 3500.0,
            PRINCE | WARLORD | EROKIN if !fusing => 3300.0,
            YAGAN => 3000.0,
            CARTAROS if rain => 2500.0,
            VICTORY => 2800.0,
            XEX => 500.0,
            _ => 2000.0 - ctx.data(code).attack as f64 / 10.0,
        }
    }
}

/// What the plan says of a play: how early it comes, and its targets.
type Play = Option<(i32, Vec<CardRef>)>;

impl Pilot {
    /// Our word on a play of our Main Phase: `None` when it is not ours to judge, `Some(None)`: not now.
    fn plan(&self, t: &Turn, choice: &Choice) -> Option<Play> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let card = ctx.card(at);
        if choice.kind == ChoiceKind::ChangePosition {
            let card = card?;
            if card.position.face_up {
                // Under Limit Reverse a turn to Defense destroys them; anywhere else they are attackers.
                return (card.position.attack && matches!(code, VICTORY | VENNOMINON)).then_some(None);
            }
            let order = match code {
                CARTAROS => 960,
                YAGAN => 950,
                APOCALYPSE => 940,
                VICTORY => 930,
                LINX => 920,
                FALCO => 910,
                DIMIKLES => 900,
                RAKUYEH => 890,
                _ => return None,
            };
            let drained = ctx.effects_drained() && !matches!(code, DIMIKLES | RAKUYEH);
            return Some((!drained && self.turns_up(t, code)).then(|| (order, Vec::new())));
        }
        if choice.kind != ChoiceKind::Activate {
            return None;
        }
        let plain = |order: i32| Some(Some((order, Vec::new())));
        let aimed = |order: i32, targets: Vec<CardRef>| Some(Some((order, targets)));
        match code {
            // Yagan first: Xex is alone only until something else comes down.
            YAGAN => plain(1000),
            FUTURE_FUSION => plain(880),
            SNAKE_RAIN => plain(870),
            FOOLISH_BURIAL => plain(860),
            // Worm Zero: a card, a removal for each Reptile below, a Worm for the next turn.
            ZERO => match choice.description - ((ZERO as u64) << 20) {
                2 => plain(850),
                1 => {
                    let prey = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, ZERO, true, false)).max_by_key(|c| ctx.threat(c));
                    match prey {
                        Some(c) if ctx.threat(c) >= 1000 => aimed(840, vec![c.at]),
                        _ => Some(None),
                    }
                }
                _ if ctx.free_monster_zones(ctx.me) > 0 => plain(830),
                _ => Some(None),
            },
            ILLIDAN => match self.prey(&ctx, ILLIDAN) {
                Some(c) => aimed(820, vec![c.at]),
                None => Some(None),
            },
            // The Queen trades a spent Worm for Xex's 1800, or a King about to die for one that stays.
            // Brought back for a turn, she turns herself into one that stays.
            QUEEN => {
                let dying = card.map_or(false, |c| self.dying(t, c));
                if dying && Self::successor(&ctx) && (!can_battle(t) || !ctx.can_attack(card?)) {
                    return aimed(815, vec![at]);
                }
                let worm = ctx
                    .monsters(ctx.me)
                    .into_iter()
                    .filter(|c| c.at != at && worm(&ctx, c) && c.level.max(ctx.view_data(c).level) >= 4)
                    .map(|c| (self.spent(t, c), c.at))
                    .min_by_key(|(cost, _)| *cost);
                match worm {
                    Some((cost, worm)) if cost <= 1000 && (can_battle(t) || cost <= 500) => aimed(810, vec![worm]),
                    _ => Some(None),
                }
            }
            KING => {
                let (Some((cost, worm)), Some(prey)) = (self.tribute(t, None), self.prey(&ctx, KING)) else { return Some(None) };
                let opens = ctx.monsters(ctx.opp).len() == 1
                    && prey.at.location == Location::MonsterZone
                    && can_battle(t)
                    && ctx.my_best_attack() >= 2000;
                if ctx.threat(prey) > cost + if opens { -300 } else { 300 } { aimed(800, vec![worm, prey.at]) } else { Some(None) }
            }
            // A Set Worm of this turn is turned up by Taiyou or by Barses' Summon.
            BOOK_OF_TAIYOU => {
                let set = ctx
                    .monsters(ctx.me)
                    .into_iter()
                    .filter(|c| !c.position.face_up && c.code.map_or(false, |k| k != LINX && k != FALCO && self.turns_up(t, k)))
                    .max_by_key(|c| self.spent(t, c));
                match set {
                    Some(c) => aimed(790, vec![c.at]),
                    None => Some(None),
                }
            }
            WORM_CALL if !card.map_or(false, |c| c.position.face_up) => plain(780),
            WORM_CALL => Some(ctx.monsters(ctx.me).is_empty().then(|| (780, Vec::new()))),
            VIPERS_REBIRTH => {
                let Some((attack, body, code)) = self.revival(&ctx, None) else { return Some(None) };
                if code == QUEEN && Self::successor(&ctx) {
                    return aimed(865, vec![body]);
                }
                let royal = code == KING && self.prey(&ctx, KING).is_some();
                let pays = self.royal_waits(t) && self.tribute(t, None).map_or(true, |(cost, _)| cost > 1000);
                if pays && !matches!(code, KING) {
                    return aimed(770, vec![body]);
                }
                let ours: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
                let lethal = ctx.monsters(ctx.opp).is_empty() && attack + ours >= ctx.opp_lp();
                let clears = ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up && ctx.battle_stat(c) < attack && c.attack >= 1500);
                let now = Self::swings(t, attack) && (lethal || clears || royal || attack >= 2000);
                Some(now.then(|| (770, vec![body])))
            }
            LIMIT_REVERSE => {
                let Some((attack, body, _)) = self.revival(&ctx, Some(1000)) else { return Some(None) };
                Some((attack >= 1800 && Self::swings(t, attack)).then(|| (760, vec![body])))
            }
            SHALLOW_GRAVE => {
                let set = ctx.graveyard(ctx.me).into_iter().find(|c| ctx.is(c, VICTORY));
                Some(set.filter(|_| faces(&ctx) > 0 || ctx.monsters(ctx.me).is_empty()).map(|c| (750, vec![c.at])))
            }
            // Two attacks: only when both do something.
            TENTACLES => {
                let ready = card.map_or(false, |c| ctx.can_attack(c) && c.position.attack);
                let walls = ctx.monsters(ctx.opp).iter().filter(|c| c.attack >= 1700 || !c.position.attack).count();
                Some((ready && can_battle(t) && walls == 0 && !t.memory.activated.contains(&TENTACLES)).then(|| (740, Vec::new())))
            }
            // After the battle a turned-up Worm lies down again, for the next turn.
            EROKIN => {
                let fought = !can_battle(t) || !ctx.monsters(ctx.me).iter().any(|c| ctx.can_attack(c));
                let again = ctx
                    .monsters(ctx.me)
                    .into_iter()
                    .filter(|c| c.position.face_up)
                    .filter_map(|c| {
                        let rank = match c.code? {
                            VICTORY => 5,
                            YAGAN => 4,
                            CARTAROS => 3,
                            APOCALYPSE => 2,
                            LINX if fought => 1,
                            _ => return None,
                        };
                        Some((rank, c.at))
                    })
                    .max_by_key(|(rank, _)| *rank);
                Some(again.filter(|_| fought).map(|(_, at)| (730, vec![at])))
            }
            SNAKE_DEITY | DESERT_SUNLIGHT => Some(None),
            // Three turns for Future Fusion, or for a Set Worm to turn up.
            SWORDS => {
                let theirs = ctx.opp_attack_potential();
                let waits = ctx.count_in(ctx.me, Location::SpellTrapZone, FUTURE_FUSION) > 0 || ctx.my_best_attack() < ctx.opp_best_attack();
                Some((theirs >= 1400 && waits).then(|| (700, Vec::new())))
            }
            _ => None,
        }
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            XEX => 2400,
            YAGAN => 1500,
            CARTAROS => 1900,
            KING => 3000,
            QUEEN => 2900,
            VICTORY | VENNOMINON => stands_with(ctx, code, false).clamp(1000, 3500),
            ZERO => 3600,
            RAKUYEH => 2000,
            APOCALYPSE => 1000,
            LINX => 700,
            UGLY => 300,
            HOPE => 500,
            JETELIKPSE => 700,
            FUTURE_FUSION => 2800,
            SNAKE_RAIN => 2500,
            _ => return None,
        })
    }

    fn brings(&self, _: &Ctx, code: u32) -> bool {
        code == XEX
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let ours = ctx.my_turn() && matches!(ctx.phase(), Some(Phase::Main1 | Phase::Main2)) && ctx.obs.chain.is_empty();
        if ours && matches!(self.plan(t, choice), Some(None)) {
            return true;
        }
        // Nothing of theirs to destroy: it would take a monster of ours.
        choice.kind == ChoiceKind::Activate && choice.code() == Some(OFFERINGS_TO_THE_DOOMED) && faces(&ctx) == 0
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        // The plan's plays in their order; what the plan wants to wait, [`Strategy::leaves`] has already put aside.
        let mut best: Option<(i32, usize, Vec<CardRef>)> = None;
        for (i, choice) in t.choices() {
            let Some(Some((order, targets))) = self.plan(t, choice) else { continue };
            if t.fresh(i) && best.as_ref().map_or(true, |b| order > b.0) {
                best = Some((order, i, targets));
            }
        }
        let (_, i, targets) = best?;
        if t.choice(i).code() == Some(VIPERS_REBIRTH) {
            self.revived = targets.first().and_then(|at| t.ctx.card(*at)).and_then(|c| c.code).map(|code| (t.ctx.obs.turn, code));
        }
        t.pick_targeting(i, targets)
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let summon = choice.kind == ChoiceKind::NormalSummon;
        let theirs = ctx.opp_best_attack();
        let empty = ctx.monsters(ctx.opp).is_empty();
        // One Worm is the Tribute of a big one, when it has done its work.
        let big = |attack: i32| {
            self.tribute(t, None).and_then(|(cost, _)| {
                let grows = cost <= 1000 || (theirs >= 1800 && theirs < attack && cost <= 2000);
                grows.then_some(3000.0 + attack as f64 / 2.0 - cost as f64 / 4.0)
            })
        };
        Some(match (summon, code) {
            (true, XEX) => Some(3500.0),
            (true, KING) => big(2750),
            (true, QUEEN) => big(2700),
            (true, WARLORD | EROKIN | ILLIDAN | PRINCE) => big(ctx.data(code).attack),
            (false, KING | QUEEN | WARLORD | EROKIN | ILLIDAN | PRINCE | XEX) => None,
            (_, VICTORY | VENNOMINON) => None,
            // Barses turns a Worm Set this turn up, or theirs before a stronger attacker.
            (true, BARSES) => {
                let mine = ctx.monsters(ctx.me).into_iter().any(|c| {
                    !c.position.face_up
                        && c.code.map_or(false, |k| self.turns_up(t, k))
                        && !t.choices().any(|(_, o)| o.kind == ChoiceKind::ChangePosition && o.at() == Some(c.at))
                });
                if mine {
                    Some(3700.0)
                } else if empty || theirs <= 1400 {
                    Some(1650.0)
                } else {
                    None
                }
            }
            (false, BARSES) => Some(1000.0),
            (false, CARTAROS) => Some(2600.0),
            (false, YAGAN) => Some(if theirs > 0 { 2300.0 } else { 1900.0 }),
            (false, RAKUYEH) => Some(2400.0),
            (false, APOCALYPSE) => Some(if ctx.spell_traps(ctx.opp).is_empty() { 700.0 } else { 1500.0 }),
            (false, LINX) => Some(1200.0),
            (false, HOPE) => Some(1250.0),
            (false, JETELIKPSE | FALCO) => Some(1000.0),
            (false, UGLY) => (ctx.in_hand(KING) || ctx.in_hand(QUEEN) || ctx.monsters(ctx.me).is_empty()).then_some(900.0),
            (true, CARTAROS | YAGAN | RAKUYEH | APOCALYPSE | LINX | HOPE | JETELIKPSE | FALCO | UGLY) => None,
            (true, TENTACLES | DIMIKLES | GULSE) => (empty || theirs <= ctx.data(code).attack).then_some(ctx.data(code).attack as f64),
            (false, TENTACLES | DIMIKLES | GULSE) => (!empty && theirs > ctx.data(code).attack).then_some(900.0),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        if ctx.canonical(choice.code()?) != ANANTA {
            return None;
        }
        // Ananta eats the Graveyard the deck lives on: when it is all we have, and big.
        let ours = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.view_data(c).race == races::REPTILE).count() as i32;
        let attack = 600 * (reptiles_below(&ctx) + ours);
        let busy = ctx.face_up_on_field(ctx.me, ZERO) || ctx.count_in(ctx.me, Location::SpellTrapZone, FUTURE_FUSION) > 0;
        let ends = can_battle(t) && ctx.monsters(ctx.opp).is_empty() && attack >= ctx.opp_lp();
        Some(ends || (!busy && attack >= 3000 && ctx.my_best_attack() < 2400 && attack > ctx.opp_best_attack()))
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let from = choice.at().map(|a| a.location);
        let up = t.view(choice).map_or(false, |c| c.position.face_up);
        let ending = !ctx.my_turn() && ctx.phase() == Some(Phase::End);
        Some(match code {
            XEX | YAGAN | CARTAROS | VICTORY | BARSES | PRINCE | UGLY | JETELIKPSE | LINX | VENNOMINON | ANANTA => Response::new(130.0),
            APOCALYPSE if !ctx.spell_traps(ctx.opp).is_empty() => Response::new(120.0),
            KING | QUEEN | ZERO | ILLIDAN | TENTACLES | EROKIN | APOCALYPSE => Response::no(),
            FUTURE_FUSION if from == Some(Location::SpellTrapZone) && up => Response::new(130.0),
            OFFERINGS_TO_THE_DOOMED if faces(&ctx) == 0 => Response::no(),
            LIMIT_REVERSE => {
                let Some((attack, at, _)) = self.revival(&ctx, Some(1000)) else { return Some(Response::no()) };
                let wall = ctx.incoming_attack().map_or(false, |(a, target)| target.is_none() && attack > a.attack);
                if wall || (ending && attack >= 2000 && attack > ctx.opp_best_attack()) {
                    Response::targeting(110.0, vec![at])
                } else {
                    Response::no()
                }
            }
            // One Type, one Attribute: ours have one of each. They come up when they take something, or before it comes.
            RIVALRY | GOZEN_MATCH if up => return None,
            RIVALRY | GOZEN_MATCH => {
                let kind = |c: &&CardView| if code == RIVALRY { ctx.view_data(c).race } else { ctx.view_data(c).attribute };
                let count = |cards: Vec<&CardView>| {
                    let mut kinds: Vec<u32> = cards.iter().filter(|c| c.known() && ctx.view_data(c).is_monster()).map(kind).collect();
                    kinds.sort_unstable();
                    kinds.dedup();
                    kinds.len()
                };
                let field = count(ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).collect());
                let known = count(ctx.monsters(ctx.opp).into_iter().chain(ctx.graveyard(ctx.opp)).collect());
                if ctx.face_up_on_field(ctx.me, code) {
                    Response::no()
                } else if field >= 2 {
                    Response::new(108.0)
                } else if !ctx.my_turn() && known >= 2 && ctx.obs.chain.is_empty() && ctx.phase() == Some(Phase::Standby) {
                    Response::new(60.0)
                } else {
                    Response::no()
                }
            }
            DAMAGE_REPTILE if up => Response::new(130.0),
            DAMAGE_REPTILE => {
                let hurts = ctx.incoming_attack().map_or(false, |(a, target)| {
                    target.map_or(false, |c| {
                        ctx.view_data(c).race == races::REPTILE && c.position.attack && a.attack > c.attack
                    })
                });
                if hurts { Response::new(90.0) } else { Response::no() }
            }
            DAMAGE_GATE => match self.revival(&ctx, Some(8000)) {
                Some((attack, at, code)) if attack >= 1500 || ctx.data(code).attack >= 1500 => Response::targeting(110.0, vec![at]),
                _ => Response::new(60.0),
            },
            SNAKE_WHISTLE => Response::new(115.0),
            DESERT_SUNLIGHT => {
                // In their turn: the Flips that answer an attack or a full field.
                let worth = ctx
                    .monsters(ctx.me)
                    .iter()
                    .filter(|c| !c.position.face_up && matches!(c.code, Some(VICTORY | YAGAN)))
                    .count();
                let struck = ctx.incoming_attack().map_or(false, |(_, target)| target.map_or(false, |c| c.position.attack));
                if worth > 0 && faces(&ctx) > 0 && (struck || !ctx.my_turn() && ctx.incoming_attack().is_some()) {
                    Response::new(100.0)
                } else {
                    return None;
                }
            }
            SNAKE_DEITY => self.offering(t),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if m.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(m.code?);
        let source = t.memory.last_activated.map(|k| ctx.canonical(k));
        let on_field = m.at.location == Location::MonsterZone;
        match t.decision.hint {
            Hint::Tribute | Hint::Release if on_field => {
                let card = ctx.card(m.at)?;
                Some(5000.0 - self.spent(t, card) as f64)
            }
            Hint::FusionMaterial | Hint::ToGraveyard | Hint::Confirm if source == Some(FUTURE_FUSION) && m.at.location != Location::Extra => {
                // Every name once: 500 ATK each, and food for Zero's effect.
                let twice = t.decision.selected.iter().any(|at| {
                    t.decision.choices.iter().flat_map(|c| c.members.iter().chain(c.card.iter())).any(|o| o.at == *at && o.code == Some(code))
                });
                Some(if twice { -5000.0 } else { 5000.0 - ctx.data(code).attack as f64 / 10.0 })
            }
            Hint::ToGraveyard if m.at.location == Location::Deck => {
                let alone = ctx.monsters(ctx.me).len() == 1;
                if source == Some(XEX) && alone && code == YAGAN && ctx.count_in(ctx.me, Location::Graveyard, YAGAN) == 0 {
                    return Some(9000.0);
                }
                Some(self.sent(t, code, source == Some(SNAKE_RAIN)))
            }
            Hint::AddToHand => Some(match code {
                XEX if !ctx.in_hand(XEX) => 6000.0,
                KING if ctx.monsters(ctx.me).len() > 1 && !ctx.in_hand(KING) && !ctx.in_hand(QUEEN) => 5800.0,
                RAKUYEH if !ctx.in_hand(RAKUYEH) => 4000.0,
                CARTAROS if !ctx.in_hand(CARTAROS) => 3800.0,
                BARSES if ctx.monsters(ctx.me).iter().any(|c| !c.position.face_up) => 3500.0,
                XEX => 3400.0,
                TENTACLES | DIMIKLES => 3000.0,
                YAGAN if !ctx.in_hand(YAGAN) => 2500.0,
                _ => ctx.data(code).attack as f64,
            }),
            Hint::SpecialSummon => {
                let grave = m.at.location == Location::Graveyard;
                if matches!(source, Some(ZERO | WORM_CALL | SHALLOW_GRAVE)) {
                    // Face-down: what a Flip next turn does.
                    let duplicate = ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, code) && !c.position.face_up);
                    let worth = match code {
                        VICTORY if faces(&ctx) > 0 => 6000.0,
                        KING if source == Some(ZERO) => 5200.0,
                        YAGAN if faces(&ctx) > 0 => 5000.0,
                        CARTAROS => 4800.0,
                        VICTORY => 4000.0,
                        RAKUYEH => 3900.0,
                        YAGAN => 3500.0,
                        KING | QUEEN => 2000.0,
                        XEX => 1000.0,
                        _ => 1500.0 + ctx.data(code).defense as f64 / 10.0,
                    };
                    return Some(if duplicate { worth - 2500.0 } else { worth });
                }
                if source == Some(QUEEN) && matches!(code, KING | QUEEN) {
                    return Some(6000.0 + if code == KING { 10.0 } else { 0.0 });
                }
                Some(stands_with(&ctx, code, grave) as f64 + if code == XEX { 50.0 } else { 0.0 })
            }
            Hint::Target if m.at.location == Location::Graveyard && source.map_or(false, |s| staples::is_revival(s) || matches!(s, VIPERS_REBIRTH | LIMIT_REVERSE | DAMAGE_GATE)) => {
                Some(stands_with(&ctx, code, true) as f64)
            }
            Hint::Discard if m.at.location == Location::Hand => {
                let twin = ctx.count_in(ctx.me, Location::Hand, code) > 1;
                let xex = ctx.in_hand(XEX) || ctx.face_up_on_field(ctx.me, XEX);
                Some(match code {
                    VENNOMINON => 6000.0,
                    VICTORY => 5800.0,
                    YAGAN if xex && ctx.count_in(ctx.me, Location::Graveyard, YAGAN) == 0 => 5500.0,
                    KING | QUEEN if ctx.monsters(ctx.me).is_empty() => 4800.0,
                    LINX | HOPE | UGLY | JETELIKPSE => 4500.0,
                    WARLORD | PRINCE | EROKIN => 4000.0,
                    SNAKE_RAIN if twin => 3900.0,
                    YAGAN => 3800.0,
                    XEX => if twin { 1500.0 } else { -2400.0 },
                    CARTAROS => if twin { 2000.0 } else { -1900.0 },
                    _ => return None,
                })
            }
            Hint::Banish if m.at.location == Location::Graveyard => Some(match code {
                VICTORY | VENNOMINON => 100.0,
                KING => 200.0,
                YAGAN | XEX => 300.0,
                _ => 1000.0,
            }),
            _ => None,
        }
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        t.memory.last_activated == Some(FUTURE_FUSION)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        match ctx.canonical(code) {
            VICTORY | VENNOMINON => {
                let stands = stands_with(&ctx, ctx.canonical(code), false);
                Some(if stands >= 1500 && (stands > ctx.opp_best_attack() || ctx.my_turn()) { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE })
            }
            XEX | TENTACLES if ctx.my_turn() && can_battle(t) => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn set_spell_trap(&self, _: &Turn, code: u32) -> Option<bool> {
        // Offerings to the Doomed is as good from the hand.
        (code == OFFERINGS_TO_THE_DOOMED).then_some(false)
    }
}

impl Pilot {
    /// Offering to the Snake Deity: a Worm that is lost anyway for two of their cards, or a small one for two good ones.
    fn offering(&self, t: &Turn) -> Response {
        let ctx = t.ctx;
        let mut theirs: Vec<&CardView> = ctx
            .monsters(ctx.opp)
            .into_iter()
            .chain(ctx.spell_traps(ctx.opp))
            .filter(|c| ctx.reaches(c, SNAKE_DEITY, true, true))
            .collect();
        if theirs.len() < 2 {
            return Response::no();
        }
        theirs.sort_by_key(|c| -ctx.threat(c));
        let gain = ctx.threat(theirs[0]) + ctx.threat(theirs[1]);
        let ours: Vec<&CardView> = ctx
            .monsters(ctx.me)
            .into_iter()
            .filter(|c| c.position.face_up && ctx.view_data(c).race == races::REPTILE)
            .collect();
        let two = |mine: &CardView| vec![mine.at, theirs[0].at, theirs[1].at];
        // Lost in this battle: the attacker goes with it.
        if let Some((attacker, Some(target))) = ctx.incoming_attack() {
            if ours.iter().any(|c| c.at == target.at) && attacker.attack >= ctx.battle_stat(target) {
                let other = theirs.iter().find(|c| c.at != attacker.at).map_or(theirs[1].at, |c| c.at);
                return Response::targeting(118.0, vec![target.at, attacker.at, other]);
            }
        }
        if let Hostile::Link(link) = t.hostile_top() {
            if let Some(mine) = ours.iter().find(|c| staples::doomed(&ctx, link, c.at)) {
                return Response::targeting(118.0, two(mine));
            }
        }
        let Some(cheap) = ours.into_iter().min_by_key(|c| self.spent(t, c)) else { return Response::no() };
        let revived = self.revived.map_or(false, |(turn, code)| turn == ctx.obs.turn && ctx.is(cheap, code));
        if (revived && !can_battle(t)) || gain >= self.spent(t, cheap) + 2300 {
            return Response::targeting(70.0, two(cheap));
        }
        Response::no()
    }
}
