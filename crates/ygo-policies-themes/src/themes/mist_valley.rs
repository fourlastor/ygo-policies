//! The `mist-valley` theme: WIND birds that take their own cards back to the hand and gain by it.
//!
//! Mist Valley Thunderbird comes back at once, so she pays for everything: Falcon's attack, Shaman, Birdman, Condor, Thunder
//! Lord, Apex Avian's negation. Each return is a monster out of the Deck with Divine Wind, and each landing a destroyed card
//! with Judgment of Thunder. Falcon without her takes back a Set card, which is Set first for that and again after the
//! battle. Whirlwind Prodigy and Wind Effigy are kept for the large birds, who clear the way as they land.
//! Baby Roc is discarded only by an effect whose last step that is, and pays for nothing else.
use ygo_policies::agent::{value, Hostile, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{staples, tactics};

const THUNDERBIRD: u32 = 69448290;
const FALCON: u32 = 82199284;
const SOLDIER: u32 = 22837504;
const SHAMAN: u32 = 95443805;
const CONDOR: u32 = 65549080;
const BABY_ROC: u32 = 14983497;
const EXECUTOR: u32 = 41978142;
const WINDMASTER: u32 = 92933195;
const WATCHER: u32 = 29054481;
const APEX: u32 = 29587993;
const LORD: u32 = 89310929;
const BIRDMAN: u32 = 64034255;
const DIVINE_WIND: u32 = 15854426;
const AIR_CURRENT: u32 = 45778932;
const TERRAFORMING: u32 = 73628505;
const JUDGMENT: u32 = 85080048;
const KAMAKIRI: u32 = 84834865;
const STATUE: u32 = 73356503;
const PRIME_FALCON: u32 = 1287123;
const SLATE: u32 = 78636495;
const PRODIGY: u32 = 15090429;
const EFFIGY: u32 = 99865167;
const WYNN: u32 = 29013526;
const DOLL: u32 = 2903036;
const ANCESTRY: u32 = 86489182;
const DIVINITY: u32 = 14989021;
const JOE: u32 = 81896370;
const ALECTOR: u32 = 17573739;
const OWL: u32 = 51962254;
const BATTLESTORM: u32 = 69695704;
const SILPHEED: u32 = 73001017;
const GARUDA: u32 = 12800777;
const TRICKY: u32 = 14778250;
const ATMOSPHERE: u32 = 14466224;
const YAE: u32 = 82005435;
const DEALINGS: u32 = 74117290;
const LIGHTNING: u32 = 93554166;
const KARMA_CUT: u32 = 71587526;
const NEST: u32 = 94145683;
const RELIEVE: u32 = 37507488;
const KUNAI: u32 = 37390589;
const HAUNTED: u32 = 97077563;
const FIENDISH_CHAIN: u32 = 50078509;
const BLACK_ROSE: u32 = 73580471;

const MIST_VALLEY: u16 = 0x37;
/// The large birds that two Tributes, or one that counts for two, are for.
const LARGE: [u32; 3] = [ANCESTRY, APEX, DIVINITY];

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

type Play = (f64, Vec<CardRef>);

fn ours<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).collect()
}

fn code(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn wind(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).attribute & attributes::WIND != 0
}

fn holds<'a>(ctx: &Ctx<'a>, codes: &[u32]) -> Option<&'a CardView> {
    codes.iter().find_map(|k| ctx.hand().into_iter().find(|c| ctx.is(c, *k)))
}

fn set_card(ctx: &Ctx, k: u32) -> bool {
    ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up && ctx.is(c, k))
}

fn worst<'a>(ctx: &Ctx<'a>, by: u32, destroys: bool) -> Option<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, by, true, destroys)).max_by_key(|c| ctx.threat(c))
}

/// Can one of our monsters with this ATK do something in the coming battle?
fn has_prey(ctx: &Ctx, attack: i32) -> bool {
    let theirs = ctx.monsters(ctx.opp);
    theirs.is_empty() || theirs.iter().any(|m| !m.known() || ctx.battle_stat(m) < attack)
}

impl Pilot {
    /// How gladly a card of ours goes back to the hand: Thunderbird returns by herself, a Set card is Set again,
    /// a trap that has nothing left to hold is used twice.
    fn returns(&self, ctx: &Ctx, card: &CardView) -> f64 {
        let k = code(ctx, card);
        let engine = ctx.face_up_on_field(ctx.me, DIVINE_WIND);
        match card.at.location {
            Location::MonsterZone => {
                if !card.position.face_up {
                    return -1500.0;
                }
                if k == THUNDERBIRD {
                    return 5000.0;
                }
                if ctx.view_data(card).is_extra() {
                    return -5000.0;
                }
                if k == BIRDMAN {
                    // He is banished on the way: only his body is lost, and after his attack not much of that.
                    return if ctx.can_attack(card) { -3500.0 } else { -2000.0 };
                }
                let spent = !ctx.can_attack(card);
                let body = card.attack.max(card.defense) as f64;
                let again = if engine && wind(ctx, card) && !ctx.phase().is_some_and(|p| p.is_damage_step()) { 2600.0 } else { 0.0 };
                again - body + if spent && !ctx.obs.summon_used { 600.0 } else { 0.0 } - if k == FALCON { 900.0 } else { 0.0 } - if matches!(k, APEX | ANCESTRY | DIVINITY) { 3000.0 } else { 0.0 }
            }
            _ if !card.position.face_up => 2500.0,
            _ => match k {
                KUNAI => 1200.0,
                HAUNTED | FIENDISH_CHAIN => {
                    // Holding something still, it stays.
                    if k == HAUNTED && ours(ctx).iter().any(|c| c.attack >= 1100) { -4000.0 } else if k == FIENDISH_CHAIN && ctx.monsters(ctx.opp).iter().any(|m| m.negated) { -1500.0 } else { 3000.0 }
                }
                DIVINE_WIND | AIR_CURRENT => -900.0,
                _ => 500.0,
            },
        }
    }

    fn tuned(&self, ctx: &Ctx, tuner: u32, without: Option<CardRef>) -> i32 {
        ours(ctx).iter().filter(|c| Some(c.at) != without && !ctx.view_data(c).is_tuner() && c.level > 0 && !ctx.view_data(c).is_extra()).filter_map(|c| tactics::synchro_worth(self, ctx, c.level + tuner)).max().unwrap_or(0)
    }

    /// Our cheapest monster to Tribute, of those the summon can take.
    fn spent<'a>(&self, ctx: &Ctx<'a>, only_wind: bool) -> Option<&'a CardView> {
        ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.view_data(c).is_extra() && (!only_wind || wind(ctx, c))).min_by_key(|c| self.body_kept(ctx, c))
    }

    fn body_kept(&self, ctx: &Ctx, card: &CardView) -> i32 {
        match code(ctx, card) {
            THUNDERBIRD => 1700,
            KAMAKIRI => 1000,
            SOLDIER => 1900,
            FALCON => 2200,
            _ => card.attack.max(ctx.view_data(card).attack).max(ctx.view_data(card).defense / 2),
        }
    }

    /// What a card is worth keeping in the hand; costs are paid with the least.
    fn keep(&self, ctx: &Ctx, k: u32) -> i32 {
        let several = ctx.count_in(ctx.me, Location::Hand, k) > 1;
        match k {
            ATMOSPHERE => 700,
            WINDMASTER => 800,
            YAE => 900,
            BABY_ROC => 1700,
            THUNDERBIRD if several || ctx.face_up_on_field(ctx.me, THUNDERBIRD) => 900,
            THUNDERBIRD => 1900,
            SHAMAN => 1300,
            WATCHER | OWL => 1200,
            SILPHEED | GARUDA => 1500,
            EXECUTOR => 1500,
            SOLDIER => if several { 1200 } else { 1900 },
            FALCON => 2300,
            DIVINITY => 1000,
            APEX | ANCESTRY => 2200,
            AIR_CURRENT | DIVINE_WIND if several || ctx.face_up_on_field(ctx.me, k) => 200,
            _ => 0,
        }
    }

    /// A Tribute that counts for two is face-up on our field, or two cheap ones are there.
    fn pays_two(&self, ctx: &Ctx, large: u32) -> bool {
        ours(ctx).iter().any(|c| match code(ctx, c) {
            PRODIGY => true,
            EFFIGY => large == ANCESTRY,
            _ => false,
        })
    }

    fn play(&self, t: &Turn, c: &Choice) -> Option<Option<Play>> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        let from = c.at().map(|a| a.location);
        let field = from == Some(Location::MonsterZone);
        let engine = ctx.face_up_on_field(ctx.me, DIVINE_WIND);
        let bird = ours(&ctx).into_iter().find(|c| code(&ctx, c) == THUNDERBIRD);
        let attacks = ctx.main1() && t.has(ChoiceKind::EnterBattle);
        Some(match k {
            DIVINE_WIND | AIR_CURRENT => (!ctx.face_up_on_field(ctx.me, k)).then(|| (95.0, vec![])),
            TERRAFORMING => (![DIVINE_WIND, AIR_CURRENT].iter().any(|f| ctx.in_hand(*f) || ctx.face_up_on_field(ctx.me, *f))).then(|| (96.0, vec![])),
            SHAMAN if field => {
                let other = ours(&ctx).into_iter().filter(|o| Some(o.at) != c.at()).map(|o| (self.returns(&ctx, o), o)).max_by(|a, b| a.0.total_cmp(&b.0));
                other.filter(|(w, _)| *w > 500.0).map(|(_, o)| (80.0, vec![o.at]))
            }
            BIRDMAN if from == Some(Location::Hand) => {
                let again = !ctx.obs.summon_used;
                ours(&ctx).into_iter().filter(|o| !ctx.view_data(o).is_extra()).filter_map(|o| {
                    let left = self.tuned(&ctx, 3, Some(o.at).filter(|_| code(&ctx, o) != THUNDERBIRD));
                    let back = if code(&ctx, o) == THUNDERBIRD { 1100.0 } else { 0.0 };
                    let worth = 1400.0 + if wind(&ctx, o) { 500.0 } else { 0.0 } - o.attack as f64 + back + if engine && wind(&ctx, o) { 1800.0 } else { 0.0 } + left as f64 * 0.7 + if again && ctx.view_data(o).tributes() == 0 { 500.0 } else { 0.0 };
                    (worth >= 1500.0).then_some((worth, o))
                }).max_by(|a, b| a.0.total_cmp(&b.0)).map(|(w, o)| (60.0 + w / 500.0, vec![o.at]))
            }
            LORD if field => {
                let gain = engine || set_card(&ctx, JUDGMENT) && worst(&ctx, JUDGMENT, true).is_some() || attacks;
                bird.filter(|b| gain && (!ctx.can_attack(b) || !has_prey(&ctx, b.attack) || !attacks)).map(|b| (70.0, vec![b.at]))
            }
            WYNN if field => {
                let big = holds(&ctx, &[APEX, ANCESTRY, ALECTOR]);
                let fodder = ours(&ctx).into_iter().filter(|o| wind(&ctx, o) && !matches!(code(&ctx, o), WYNN | APEX | ANCESTRY)).min_by_key(|o| self.body_kept(&ctx, o));
                big.zip(fodder).map(|(b, f)| (75.0, vec![f.at, b.at]))
            }
            DOLL => {
                let big = holds(&ctx, &[APEX]);
                // The one who is paid attacks first: what comes for him cannot this turn.
                let fodder = self.spent(&ctx, false).filter(|f| self.body_kept(&ctx, f) <= 2300 && !(attacks && f.position.attack && ctx.can_attack(f) && has_prey(&ctx, f.attack)));
                big.zip(fodder).map(|(b, f)| (74.0, vec![f.at, b.at]))
            }
            YAE if field => {
                let theirs = ctx.spell_traps(ctx.opp).len();
                let swing: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
                (attacks && (theirs >= 3 || theirs >= 1 && ctx.monsters(ctx.opp).is_empty() && swing >= ctx.opp_lp())).then(|| (50.0, vec![]))
            }
            ALECTOR if field => {
                ctx.monsters(ctx.opp).into_iter().filter(|m| m.position.face_up && !m.negated && ctx.view_data(m).is(types::EFFECT)).max_by_key(|m| ctx.threat(m)).map(|m| (30.0, vec![m.at]))
            }
            BATTLESTORM if field => ctx.spell_traps(ctx.opp).into_iter().max_by_key(|c| ctx.threat(c)).map(|c| (78.0, vec![c.at])),
            // Two cards for one Set card, or for nothing with Baby Roc.
            LIGHTNING => {
                let target = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| !c.position.face_up).max_by_key(|c| ctx.threat(c));
                target.filter(|_| ctx.in_hand(BABY_ROC) || attacks && ctx.hand().len() >= 4 && holds(&ctx, &[SILPHEED, GARUDA]).is_some()).map(|c| (72.0, vec![c.at]))
            }
            DEALINGS => (ctx.in_hand(BABY_ROC) || ctx.hand().len() >= 3 && holds(&ctx, &[ATMOSPHERE, WINDMASTER]).is_some() || holds(&ctx, &[SILPHEED, GARUDA]).is_some()).then(|| (73.0, vec![])),
            _ => return None,
        })
    }

    /// Worth of a Normal Summon face-up, an attacker counting about its ATK.
    fn body(&self, t: &Turn, k: u32) -> Option<f64> {
        let ctx = t.ctx;
        let data = ctx.data(k);
        let threat = ctx.opp_best_attack();
        let open = ctx.monsters(ctx.opp).is_empty();
        let mut attack = data.attack;
        if data.attribute & attributes::WIND != 0 && ctx.face_up_on_field(ctx.me, AIR_CURRENT) {
            attack += 500;
        }
        match k {
            OWL => attack += 500 * (1 + ours(&ctx).iter().filter(|c| wind(&ctx, c)).count() as i32),
            BATTLESTORM => attack += 100 * (1 + ours(&ctx).iter().filter(|c| ctx.view_data(c).race & races::WINGED_BEAST != 0).count() as i32),
            _ => {}
        }
        let tunes = if data.is_tuner() { self.tuned(&ctx, data.level, None) } else {
            ours(&ctx).iter().filter(|c| ctx.view_data(c).is_tuner() && c.level > 0).filter_map(|c| tactics::synchro_worth(self, &ctx, c.level + data.level)).max().unwrap_or(0)
        };
        let tuned = if tunes > 0 { 1200.0 + tunes as f64 * 0.3 } else { 0.0 };
        let stands = open || attack > threat;
        let fighter = if stands || attack >= 1600 { attack as f64 + if attack >= 1600 { 1500.0 } else { 300.0 } } else { 200.0 };
        let large = LARGE.iter().any(|l| ctx.in_hand(*l));
        let strikes = set_card(&ctx, JUDGMENT) && worst(&ctx, JUDGMENT, true).is_some();
        let bird = ctx.face_up_on_field(ctx.me, THUNDERBIRD);
        Some(tuned + match k {
            THUNDERBIRD if strikes => 5600.0,
            THUNDERBIRD if bird => 800.0,
            THUNDERBIRD => {
                let used = ctx.face_up_on_field(ctx.me, DIVINE_WIND) as i32 + holds(&ctx, &[BIRDMAN, CONDOR]).is_some() as i32 * 2 + ours(&ctx).iter().any(|c| matches!(code(&ctx, c), FALCON | SHAMAN | APEX | LORD)) as i32 * 2;
                1300.0 + 1300.0 * used.min(3) as f64
            }
            SHAMAN if bird => 3500.0,
            SHAMAN => fighter.max(900.0),
            FALCON => fighter + 200.0,
            SLATE => fighter,
            KAMAKIRI => 3100.0,
            PRODIGY if large => 4200.0,
            EFFIGY if ctx.in_hand(ANCESTRY) => 4300.0,
            WYNN if holds(&ctx, &[APEX, ANCESTRY]).is_some() && ours(&ctx).iter().any(|c| wind(&ctx, c) && c.attack < 2000) => 4600.0,
            // With her out nobody Special Summons but WIND: she needs a guard more than she needs ATK.
            STATUE if ctx.face_up_on_field(ctx.me, STATUE) => 600.0,
            STATUE => {
                let guard = ctx.spell_traps(ctx.me).iter().filter(|c| !c.position.face_up).count();
                if attack > threat && guard > 0 || open && guard > 0 { 3600.0 } else if open { 2400.0 } else { 700.0 }
            }
            YAE => if ctx.spell_traps(ctx.opp).len() >= 3 && ctx.hand().iter().filter(|c| wind(&ctx, c)).count() >= 2 && !ours(&ctx).is_empty() { 3300.0 } else { fighter.min(1300.0) },
            BABY_ROC | WINDMASTER | BIRDMAN if tunes == 0 => if k == BIRDMAN { 900.0 } else { return None },
            _ => fighter,
        })
    }

    /// Whom Divine Wind, Kamakiri or another recruiter of ours brings from the Deck.
    fn recruit(&self, t: &Turn, k: u32) -> f64 {
        let ctx = t.ctx;
        let threat = ctx.opp_best_attack();
        let data = ctx.data(k);
        let mine = ctx.my_turn();
        let bird = ctx.face_up_on_field(ctx.me, THUNDERBIRD) || ctx.in_hand(THUNDERBIRD);
        let more = !mine && ctx.monsters(ctx.opp).iter().filter(|m| m.position.attack).count() >= 2;
        let made = if data.is_tuner() { self.tuned(&ctx, data.level, None) } else {
            ours(&ctx).iter().filter(|c| ctx.view_data(c).is_tuner() && c.level > 0).filter_map(|c| tactics::synchro_worth(self, &ctx, c.level + data.level)).max().unwrap_or(0)
        };
        let strikes = set_card(&ctx, JUDGMENT) && worst(&ctx, JUDGMENT, true).is_some();
        data.attack as f64 + if data.attack > threat { 900.0 } else { 0.0 } + if mine { made as f64 * 0.4 } else { 0.0 } + match k {
            THUNDERBIRD if strikes => 3500.0,
            THUNDERBIRD if !bird => 1700.0,
            PRODIGY if LARGE.iter().any(|l| ctx.in_hand(*l)) => 3000.0,
            EFFIGY if ctx.in_hand(ANCESTRY) => 3000.0,
            STATUE if !ctx.face_up_on_field(ctx.me, STATUE) => 2600.0,
            KAMAKIRI if more => 2300.0,
            WATCHER if !mine => 900.0,
            _ => 0.0,
        }
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let own = matches!(t.decision.kind, DecisionKind::Idle) || matches!(t.decision.kind, DecisionKind::Chain { triggers: false, .. }) && ctx.my_turn() && ctx.obs.chain.is_empty() && matches!(ctx.phase(), Some(Phase::Main1 | Phase::Main2));
        own && c.kind == ChoiceKind::Activate && matches!(self.play(t, c), Some(None))
    }

    fn value(&self, _: &Ctx, k: u32) -> Option<i32> {
        Some(match k {
            LORD => 2950,
            APEX => 3300,
            ANCESTRY => 3200,
            FALCON => 2400,
            THUNDERBIRD => 2000,
            SOLDIER => 2200,
            PRODIGY => 1900,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Turned up, they count for two again.
        if !ctx.obs.summon_used {
            let wanted: &[u32] = if ctx.in_hand(ANCESTRY) { &[PRODIGY, EFFIGY] } else if LARGE.iter().any(|l| ctx.in_hand(*l)) { &[PRODIGY] } else { &[] };
            if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && c.at().and_then(|at| ctx.card(at)).is_some_and(|v| !v.position.face_up && wanted.contains(&code(&ctx, v)))) {
                return t.pick(i);
            }
        }
        let best = t.choices().filter(|(i, c)| c.kind == ChoiceKind::Activate && t.fresh(*i)).filter_map(|(i, c)| self.play(t, c).flatten().map(|(w, at)| (w, i, at))).max_by(|a, b| a.0.total_cmp(&b.0));
        let (_, i, at) = best?;
        t.pick_targeting(i, at)
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        // Falcon attacks for a card taken back: a Set one costs nothing, for it is Set again after the battle.
        let ctx = t.ctx;
        let falcon = ours(&ctx).into_iter().filter(|c| code(&ctx, c) == FALCON && ctx.can_attack(c)).max_by_key(|c| c.attack)?;
        if !ctx.main1() || !t.has(ChoiceKind::EnterBattle) || !has_prey(&ctx, falcon.attack) {
            return None;
        }
        let needed = ours(&ctx).iter().filter(|c| code(&ctx, c) == FALCON && ctx.can_attack(c)).count();
        let free = ours(&ctx).into_iter().chain(ctx.spell_traps(ctx.me)).filter(|c| c.at != falcon.at && self.returns(&ctx, c) > 0.0).count();
        if free >= needed {
            return None;
        }
        let i = t.choices().filter(|(i, c)| c.kind == ChoiceKind::SetSpellTrap && t.fresh(*i)).min_by_key(|(_, c)| {
            let k = c.code().map_or(0, |k| ctx.canonical(k));
            (ctx.data(k).is(types::FIELD), value(self, &ctx, Some(k), None))
        })?.0;
        t.pick(i)
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        let data = ctx.data(k);
        let threat = ctx.opp_best_attack();
        if c.kind == ChoiceKind::NormalSummon {
            let two = self.pays_two(&ctx, k);
            let ancestry = ctx.face_up_on_field(ctx.me, ANCESTRY);
            let all: Vec<i32> = { let mut v: Vec<i32> = ctx.monsters(ctx.me).iter().filter(|c| !ctx.view_data(c).is_extra()).map(|c| self.body_kept(&ctx, c)).collect(); v.sort_unstable(); v };
            let pair = if ancestry { all.first().copied() } else { (all.len() >= 2).then(|| all[0] + all[1]) };
            let one = if ancestry { Some(0) } else { all.first().copied() };
            let theirs = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
            match k {
                ANCESTRY => return Some(if two { Some(7200.0) } else { pair.filter(|p| *p <= 3000 && theirs > 0).map(|p| 7000.0 - p as f64) }),
                APEX => return Some(if two { Some(7000.0) } else { pair.filter(|p| *p <= 2700).map(|p| 6500.0 - p as f64) }),
                DIVINITY => return Some(if two { Some(5600.0) } else { pair.filter(|p| *p <= 2000).map(|p| 5000.0 - p as f64) }),
                JOE => {
                    let set = ctx.spell_traps(ctx.opp).len() as f64;
                    return Some(one.filter(|o| *o <= 1500 || set >= 2.0 && *o <= 1900).map(|o| 4200.0 + 700.0 * set - o as f64 * 0.8));
                }
                EXECUTOR => {
                    let strikes = set_card(&ctx, JUDGMENT) && worst(&ctx, JUDGMENT, true).is_some();
                    let up = ctx.spell_traps(ctx.opp).iter().filter(|c| c.position.face_up).count() as f64;
                    return Some(one.filter(|o| *o <= 1500 || strikes || up >= 1.0).map(|o| 3700.0 + 900.0 * up + if strikes { 2000.0 } else { 0.0 } - o as f64 * 0.7));
                }
                PRIME_FALCON => return Some(one.filter(|o| *o <= 1500).map(|o| 4300.0 - o as f64 * 0.7)),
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
        let large = LARGE.iter().any(|l| ctx.in_hand(*l));
        Some(match k {
            PRODIGY if large && threat >= 1500 => Some(4250.0),
            PRODIGY | WYNN if threat > data.attack => Some(2000.0),
            WATCHER if threat >= 1500 || ctx.obs.turn == 1 => Some(3100.0),
            KAMAKIRI | FALCON | SOLDIER | STATUE | THUNDERBIRD | EFFIGY => None,
            BABY_ROC | WINDMASTER | SHAMAN => if ctx.monsters(ctx.me).is_empty() && ctx.my_lp() <= threat + 1500 { Some(400.0) } else { None },
            _ if data.attack >= 1600 => None,
            _ if threat > data.attack => Some(data.defense as f64 + 200.0),
            _ => return None,
        })
    }

    fn brings(&self, _: &Ctx, k: u32) -> bool {
        matches!(k, THUNDERBIRD | ANCESTRY | APEX | JOE | EXECUTOR | CONDOR)
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        Some(match k {
            CONDOR => ours(&ctx).iter().any(|c| ctx.view_data(c).in_set(MIST_VALLEY) && (code(&ctx, c) == THUNDERBIRD || self.returns(&ctx, c) > 500.0)),
            TRICKY => {
                // A card for a body: when what is thrown away comes back or was idle, or when he tunes at once.
                let tuner = ours(&ctx).iter().any(|c| ctx.view_data(c).is_tuner() && tactics::synchro_worth(self, &ctx, c.level + 5).is_some());
                let idle = ctx.hand().iter().any(|h| { let k = code(&ctx, h); k != TRICKY && k != 0 && matches!(self.keep(&ctx, k), 1..=1300) });
                tuner || idle && ctx.obs.turn > 1
            }
            ATMOSPHERE => {
                let prey = ctx.monsters(ctx.opp).into_iter().filter(|m| m.position.face_up && ctx.reaches(m, ATMOSPHERE, true, false)).map(|m| m.attack).max().unwrap_or(0);
                let mut bodies: Vec<i32> = ctx.monsters(ctx.me).iter().map(|c| self.body_kept(&ctx, c)).collect();
                bodies.sort_unstable();
                prey >= 2000 && bodies.len() >= 2 && bodies[0] + bodies[1] <= prey + 1300
            }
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
        let bird = ours(&ctx).into_iter().find(|c| code(&ctx, c) == THUNDERBIRD);
        let engine = ctx.face_up_on_field(ctx.me, DIVINE_WIND);
        Some(match k {
            THUNDERBIRD | DIVINE_WIND | ANCESTRY | BABY_ROC | KAMAKIRI | EXECUTOR | SOLDIER | SILPHEED | JOE => Response::new(130.0),
            JUDGMENT => worst(&ctx, JUDGMENT, true).map(|w| Response::targeting(125.0, vec![w.at])).unwrap_or_else(Response::no),
            APEX if c.at().is_some_and(|a| a.location == Location::MonsterZone) => {
                let Hostile::Link(link) = t.hostile_top() else { return Some(Response::no()) };
                // Free with Thunderbird, or with the field card that replaces what goes back.
                if let Some(b) = bird {
                    return Some(Response::targeting(140.0, vec![b.at]));
                }
                let mine: Vec<_> = ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me)).filter(|c| ctx.view_data(c).in_set(MIST_VALLEY)).collect();
                let doomed = mine.iter().find(|c| staples::doomed(&ctx, link, c.at));
                let cheap = mine.iter().filter(|c| code(&ctx, c) != APEX).max_by(|a, b| self.returns(&ctx, a).total_cmp(&self.returns(&ctx, b)));
                let strong = ctx.data(link.code).is_spell() && !ctx.data(link.code).is(types::QUICKPLAY) || !link.targets.is_empty() && link.targets.iter().any(|a| a.controller == ctx.me);
                match (doomed, cheap) {
                    (Some(d), _) => Response::targeting(95.0, vec![d.at]),
                    (None, Some(c)) if strong && (engine || self.returns(&ctx, c) > -1800.0) => Response::targeting(90.0, vec![c.at]),
                    _ => Response::no(),
                }
            }
            LORD if !ctx.my_turn() => {
                let strikes = set_card(&ctx, JUDGMENT) && worst(&ctx, JUDGMENT, true).is_some_and(|w| ctx.threat(w) >= 1500);
                let late = ctx.phase() == Some(Phase::End) || ctx.incoming_attack().is_some();
                match bird {
                    Some(b) if strikes || engine && late => Response::targeting(60.0, vec![b.at]),
                    _ => Response::no(),
                }
            }
            NEST => {
                // The bird that is about to go becomes another of its Level.
                let attacked = ctx.incoming_attack().and_then(|(a, d)| d.filter(|d| d.position.face_up && ctx.battle_stat(d) <= a.attack));
                let aimed = match t.hostile_top() {
                    Hostile::Link(link) => ours(&ctx).into_iter().find(|c| ctx.view_data(c).race & races::WINGED_BEAST != 0 && staples::doomed(&ctx, link, c.at)),
                    _ => None,
                };
                aimed.or(attacked).filter(|c| ctx.view_data(c).race & races::WINGED_BEAST != 0 && c.position.face_up).map(|c| Response::targeting(86.0, vec![c.at])).unwrap_or_else(Response::no)
            }
            RELIEVE => {
                // The one attacked goes home, and another stands there; Thunderbird does both.
                let next = ctx.hand().iter().any(|h| ctx.view_data(h).is_monster() && ctx.view_data(h).level == 4);
                match ctx.incoming_attack() {
                    Some((a, Some(d))) if next && (d.position.face_up && ctx.battle_stat(d) <= a.attack || code(&ctx, d) == THUNDERBIRD) && !ctx.view_data(d).is_extra() => Response::targeting(83.0, vec![d.at]),
                    Some((_, None)) => match bird { Some(b) if next => Response::targeting(83.0, vec![b.at]), _ => Response::no() },
                    _ => Response::no(),
                }
            }
            LORD | SHAMAN | WYNN | YAE | BATTLESTORM | ALECTOR | BIRDMAN if !matches!(t.decision.kind, DecisionKind::Chain { triggers: true, .. }) => Response::no(),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let hint = t.decision.hint;
        let k = ctx.canonical(m.code?);
        if m.at.controller != ctx.me {
            return None;
        }
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let view = ctx.card(m.at);
        if hint == Hint::ReturnToHand {
            return view.map(|v| self.returns(&ctx, v));
        }
        if hint == Hint::SpecialSummon && m.at.location == Location::Deck {
            return Some(self.recruit(t, k));
        }
        if hint == Hint::Tribute {
            return Some(match k {
                PRODIGY => 3000.0,
                EFFIGY => 2900.0,
                _ => -(view.map_or(1500, |v| self.body_kept(&ctx, v)) as f64),
            });
        }
        if matches!(hint, Hint::Discard | Hint::ToGraveyard) && m.at.location == Location::Hand {
            // Only an effect that ends with the discard lets Baby Roc come.
            if k == BABY_ROC && matches!(source, Some(DEALINGS | LIGHTNING | WINDMASTER)) {
                return Some(5000.0);
            }
            let keep = self.keep(&ctx, k);
            let feeds = ctx.data(k).attribute & attributes::WIND != 0 && holds(&ctx, &[SILPHEED, GARUDA]).is_some_and(|h| h.at != m.at);
            if keep > 0 {
                return Some(-keep as f64 + if feeds { 400.0 } else { 0.0 });
            }
        }
        if hint == Hint::Release && m.at.location == Location::MonsterZone {
            return Some(-(view.map_or(1500, |v| self.body_kept(&ctx, v)) as f64));
        }
        if hint == Hint::Banish && m.at.location == Location::MonsterZone {
            return Some(-(view.map_or(1500, |v| self.body_kept(&ctx, v)) as f64));
        }
        if hint == Hint::SynchroMaterial {
            let d = ctx.data(k);
            let kept = if k == THUNDERBIRD { 2300.0 } else { value(self, &ctx, Some(k), None) as f64 };
            return Some(-kept - if d.is(types::SYNCHRO) { 1500.0 } else { 0.0 });
        }
        None
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // What Soldier fights and does not destroy goes back to the hand, if he is still there.
        if ctx.effects_drained() || attacker.negated {
            return None;
        }
        if ctx.is(attacker, FALCON) {
            // With nothing to take back but what holds the field together, he stays.
            let best = ours(ctx).into_iter().chain(ctx.spell_traps(ctx.me)).filter(|c| c.at != attacker.at).map(|c| self.returns(ctx, c)).fold(f64::MIN, f64::max);
            return (best < -2500.0).then_some(Outcome::Bounce);
        }
        if ctx.is(attacker, SOLDIER) && target.position.face_up && !target.position.attack {
            let gap = ctx.battle_stat(target) - attacker.attack;
            return (gap <= 1500 && ctx.my_lp() > gap + 1500).then_some(Outcome::Win { trick: false });
        }
        // Kamakiri falls for one that attacks as well.
        if ctx.is(attacker, KAMAKIRI) && target.position.face_up && target.position.attack && !ctx.monsters_banished() {
            let gap = ctx.battle_stat(target) - attacker.attack;
            let next = 1500 + attacker.attack - 1400;
            return (gap > 0 && gap <= 500 && next > ctx.battle_stat(target)).then_some(Outcome::Trade);
        }
        None
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        !(t.ctx.is(card, KAMAKIRI) && card.position.attack && card.position.face_up)
    }

    fn position(&self, t: &Turn, k: u32) -> Option<Position> {
        let ctx = t.ctx;
        let k = ctx.canonical(k);
        let threat = ctx.opp_best_attack();
        match k {
            THUNDERBIRD | BABY_ROC | WINDMASTER | SHAMAN if threat > ctx.data(k).attack => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, k: u32) -> Option<bool> {
        // Karma Cut waits in the hand no longer than anything else; a second field card stays hidden there.
        let ctx = t.ctx;
        match ctx.canonical(k) {
            KARMA_CUT => Some(true),
            _ => None,
        }
    }
}
