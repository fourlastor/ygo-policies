//! The `genex` theme: small machines that search one another as they are Normal Summoned.
//!
//! The pilot summons a searcher a turn, takes a used one back with Genex Ally Birdman, who stands beside the next as a
//! Tuner, and lets each go for something larger: Genex Worker for Genex Solar out of the hand, a used Genex as Solar's or
//! Genex Army's Tribute, Genex Undine for two cards with Genex Ally Solid, and the Synchro Monsters of Level 6 to 8.
//! Ultimate Offering and Double Summon are paid for only when the body they bring searches, tunes or fights.
//! Duradark and the Ally Crusher remove a card a turn: what they need (one Attribute, a Normal Summon) is made for them.
use ygo_policies::agent::{value, Hostile, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Position};
use ygo_policies::{staples, tactics};

const PLANNER: u32 = 30399511;
const UNDINE: u32 = 4904812;
const CONTROLLER: u32 = 68505803;
const NEUTRON: u32 = 19182751;
const WORKER: u32 = 93882364;
const SOLAR: u32 = 15605085;
const BLASTFAN: u32 = 24432029;
const ARMY: u32 = 93211836;
const FURNACE: u32 = 53944920;
const DOCTOR: u32 = 89211486;
const BIRDMAN: u32 = 64034255;
const MAGMA: u32 = 1533292;
const CRUSHER: u32 = 65149697;
const TURBO: u32 = 6256844;
const ACCELERATOR: u32 = 73783043;
const ORACLE: u32 = 10178757;
const RECYCLED: u32 = 51827737;
const OVERSEER: u32 = 32744558;
const DURADARK: u32 = 68450517;
const ALLY_CRUSHER: u32 = 27827903;
const POWERCELL: u32 = 94622638;
const CHANGER: u32 = 20127343;
const CHEMISTRER: u32 = 38049541;
const VOLCANNON: u32 = 56511382;
const TRANSPLANT: u32 = 56769674;
const TRAGOEDIA: u32 = 98777036;
const SYNCHRO_MATERIAL: u32 = 14507213;
const URGENT_TUNING: u32 = 94634433;
const TURBINE: u32 = 52222372;
const SEARCHER: u32 = 67483216;
const RELIEVER: u32 = 63211608;
const GAIA: u32 = 89333528;
const SPARE: u32 = 16828633;
const REMOTE: u32 = 57238939;
const SOLID: u32 = 83500096;
const ABYSS_SOLDIER: u32 = 18318842;
const AQUA_SPIRIT: u32 = 40916023;
const FENRIR: u32 = 218704;
const OFFERING: u32 = 80604091;
const DOUBLE_SUMMON: u32 = 43422537;
const SYMBOLS: u32 = 78794994;
const TRIBUTE_TO_THE_DOOMED: u32 = 79759861;
const BACK_TO_SQUARE_ONE: u32 = 47453433;
const MAGIC_DRAIN: u32 = 59344077;
const TRIARM: u32 = 17760003;
const TRIFORCE: u32 = 52709508;
const HYDRO: u32 = 47421985;
const WINDMILL: u32 = 43925870;
const AXEL: u32 = 66165755;
const VINDIKITE: u32 = 73483491;
const LOCOMOTION: u32 = 38354937;
const BLACK_ROSE: u32 = 73580471;
const BUREI: u32 = 23874409;
const BUREIDO: u32 = 66976526;

/// Those that bring a card as they are Normal Summoned.
const SEARCHERS: [u32; 6] = [PLANNER, UNDINE, NEUTRON, MAGMA, CRUSHER, TURBO];

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    // What this pilot does not answer is asked of the one who plays the pool's own deck of these cards.
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<ygo_policies::decks::genex::Genex>::default()]))
}

type Play = (f64, Vec<CardRef>);

fn ours<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).collect()
}

fn code(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn is_genex(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).in_set(0x2)
}

fn dark(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).attribute & attributes::DARK != 0
}

fn hand_card<'a>(ctx: &Ctx<'a>, codes: &[u32]) -> Option<&'a CardView> {
    codes.iter().find_map(|k| ctx.hand().into_iter().find(|c| ctx.is(c, *k)))
}

/// Their monsters in face-up Attack Position, the worst first.
fn standing<'a>(ctx: &Ctx<'a>, by: u32) -> Vec<&'a CardView> {
    let mut v: Vec<_> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack && ctx.reaches(c, by, true, true)).collect();
    v.sort_by_key(|c| -ctx.threat(c));
    v
}

/// The card of theirs we most want gone.
fn worst<'a>(ctx: &Ctx<'a>, by: u32, destroys: bool) -> Option<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, by, true, destroys)).max_by_key(|c| ctx.threat(c))
}

impl Pilot {
    /// Their monster that makes the best Synchro Monster with a Tuner of ours.
    fn with_theirs(&self, ctx: &Ctx) -> Option<CardRef> {
        let tuners: Vec<u32> = ours(ctx).iter().filter(|c| ctx.view_data(c).is_tuner() && c.level > 0).map(|c| c.level).collect();
        ctx.monsters(ctx.opp).into_iter().filter(|m| m.position.face_up && m.level > 0 && !ctx.view_data(m).is_tuner() && ctx.reaches(m, SYNCHRO_MATERIAL, true, false))
            .filter_map(|m| tuners.iter().filter_map(|l| tactics::synchro_worth(self, ctx, l + m.level)).max().map(|w| (w + ctx.threat(m), m.at))).max_by_key(|x| x.0).map(|x| x.1)
    }

    /// Two of ours that tune, once both have attacked or one of them is about to go: the new one still attacks this turn.
    fn urgent(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let field = ours(&ctx);
        let going = |c: &CardView| match (t.hostile_top(), ctx.incoming_attack()) {
            (Hostile::Link(link), _) if staples::doomed(&ctx, link, c.at) => true,
            (_, Some((a, Some(d)))) => d.at == c.at && ctx.battle_stat(d) <= a.attack,
            _ => false,
        };
        field.iter().filter(|c| ctx.view_data(c).is_tuner() && c.level > 0).any(|a| {
            field.iter().filter(|b| !ctx.view_data(b).is_tuner() && b.level > 0).any(|b| {
                let made = tactics::synchro_worth(self, &ctx, a.level + b.level).unwrap_or(0);
                made >= 2000 && if ctx.my_turn() { !ctx.can_attack(a) && !ctx.can_attack(b) } else { going(a) || going(b) }
            })
        })
    }

    /// Levels that our face-up monsters which are no Tuners add up to, one, two or three of them.
    fn sums(ctx: &Ctx, without: Option<CardRef>) -> Vec<u32> {
        let levels: Vec<u32> = ours(ctx).iter().filter(|c| Some(c.at) != without && !ctx.view_data(c).is_tuner() && c.level > 0 && !matches!(code(ctx, c), SOLAR)).map(|c| c.level).collect();
        let mut out = vec![0];
        for l in levels {
            let more: Vec<u32> = out.iter().map(|s| s + l).collect();
            out.extend(more);
        }
        out.retain(|s| *s > 0);
        out
    }

    /// The best Synchro Monster a Tuner of this Level would make with what lies face-up.
    fn tuned(&self, ctx: &Ctx, tuner: u32, without: Option<CardRef>) -> i32 {
        Self::sums(ctx, without).into_iter().filter_map(|s| tactics::synchro_worth(self, ctx, s + tuner)).max().unwrap_or(0)
    }

    /// What Birdman should take back: a searcher that has done its work, best where another body is left to tune with.
    fn birdman(&self, t: &Turn) -> Option<Play> {
        let ctx = t.ctx;
        let again = !ctx.obs.summon_used;
        ours(&ctx)
            .into_iter()
            .filter(|c| !ctx.view_data(c).is_extra())
            .filter_map(|c| {
                let k = code(&ctx, c);
                let searches = SEARCHERS.contains(&k);
                let left = self.tuned(&ctx, 3, Some(c.at)).max(if again && ctx.data(k).tributes() == 0 { tactics::synchro_worth(self, &ctx, 3 + ctx.data(k).level).unwrap_or(0) } else { 0 });
                let mut worth = 1400.0 - c.attack as f64 + if searches { 700.0 } else { 0.0 } + if searches && again { 900.0 } else { 0.0 };
                if left > 0 {
                    worth += left as f64 * 0.8;
                }
                if matches!(k, SOLAR | DURADARK | POWERCELL) {
                    worth -= 1500.0;
                }
                (worth >= 1500.0).then_some((worth, vec![c.at]))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The monster of the hand an extra Normal Summon should bring now.
    fn extra_body(&self, t: &Turn) -> Option<(f64, CardRef)> {
        let ctx = t.ctx;
        if ctx.free_monster_zones(ctx.me) < 2 {
            return None;
        }
        ctx.hand()
            .into_iter()
            .filter(|c| c.code.is_some_and(|k| ctx.data(k).is_monster() && ctx.data(k).tributes() == 0))
            .filter_map(|c| self.body(t, code(&ctx, c)).filter(|w| *w >= 3000.0).map(|w| (w, c.at)))
            .max_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Worth of a Normal Summon, face-up, in the units of the shared rules (an attacker counts about its ATK).
    fn body(&self, t: &Turn, k: u32) -> Option<f64> {
        let ctx = t.ctx;
        let threat = ctx.opp_best_attack();
        let open = ctx.monsters(ctx.opp).is_empty();
        let accelerator = ctx.face_up_on_field(ctx.me, ACCELERATOR);
        let extra = ctx.face_up_on_field(ctx.me, OFFERING) || ctx.in_hand(DOUBLE_SUMMON);
        let data = ctx.data(k);
        let tunes = if data.is_tuner() { self.tuned(&ctx, data.level, None) } else {
            ours(&ctx).iter().filter(|c| ctx.view_data(c).is_tuner() && c.level > 0).filter_map(|c| tactics::synchro_worth(self, &ctx, c.level + data.level)).max().unwrap_or(0)
        };
        let tuned = if tunes > 0 { 1200.0 + tunes as f64 * 0.3 } else { 0.0 };
        let faster = if accelerator { 700.0 } else { 0.0 };
        let duradark = ctx.face_up_on_field(ctx.me, ALLY_CRUSHER) && data.attribute & attributes::DARK != 0 && worst(&ctx, ALLY_CRUSHER, true).is_some();
        let destroys = if duradark { 1500.0 } else { 0.0 };
        Some(destroys + match k {
            WORKER if self.worker(&ctx).is_some() => 6200.0,
            WORKER => 1300.0 + tuned,
            // She brings a card and no body: with enough to summon in the hand already, a fighter goes first.
            PLANNER => {
                let ready = ctx.hand().iter().filter(|c| c.code.is_some_and(|k| ctx.data(k).attack >= 1500 && ctx.data(k).tributes() == 0)).count();
                let behind = !open && ours(&ctx).is_empty();
                (if ready >= 2 || ready == 1 && behind { 2900.0 } else { 3700.0 }) + faster + if ctx.in_hand(BIRDMAN) { 300.0 } else { 0.0 }
            }
            NEUTRON => 4000.0 + tuned,
            UNDINE => 3600.0 + faster + if ctx.in_hand(SOLID) || ctx.face_up_on_field(ctx.me, SOLID) { 400.0 } else { 0.0 } + tuned * 0.5,
            MAGMA => 3500.0 + faster,
            CRUSHER => 3450.0 + faster,
            TURBO => 3900.0 + faster + tuned * 0.5,
            ACCELERATOR if extra && !accelerator && hand_card(&ctx, &SEARCHERS).is_some() => 4700.0,
            ACCELERATOR => 1700.0 + tuned,
            DURADARK if standing(&ctx, DURADARK).iter().any(|c| (dark(&ctx, c) || self.darkens(&ctx)) && c.attack >= 1500) => 5000.0,
            DURADARK => 3300.0 + tuned,
            SOLID if ours(&ctx).iter().any(|c| code(&ctx, c) == UNDINE) => 4500.0,
            SOLID => 700.0 + tuned,
            CHANGER if ctx.face_up_on_field(ctx.me, DURADARK) && standing(&ctx, DURADARK).iter().any(|c| !dark(&ctx, c)) => 4200.0,
            ALLY_CRUSHER => 900.0 + tuned,
            TURBINE => 3250.0 + tuned,
            CONTROLLER if ctx.in_hand(SYMBOLS) && self.fallen(&ctx).is_some() => 5200.0,
            CONTROLLER if ctx.in_hand(FURNACE) => 3000.0,
            BIRDMAN if tunes == 0 => 1000.0,
            ORACLE | RECYCLED | CHEMISTRER if tunes == 0 => 100.0,
            OVERSEER if hand_card(&ctx, &[PLANNER, UNDINE, MAGMA, CRUSHER, WORKER, CONTROLLER]).is_some() => 2600.0,
            _ if data.is_monster() && data.tributes() == 0 => {
                let stands = open || data.attack > threat || data.attack >= 1600;
                (if stands { data.attack as f64 + if data.attack >= 1600 { 1500.0 } else { 0.0 } } else { 200.0 }) + tuned
            }
            _ => return None,
        })
    }

    /// A card of ours can give their monster Duradark's Attribute this turn.
    fn darkens(&self, ctx: &Ctx) -> bool {
        ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, TRANSPLANT)) || ctx.in_hand(CHEMISTRER) || ctx.face_up_on_field(ctx.me, CHANGER)
    }

    /// The best body Symbols of Duty would bring back for the Controller.
    fn fallen<'a>(&self, ctx: &Ctx<'a>) -> Option<&'a CardView> {
        ctx.graveyard(ctx.me).into_iter().chain(ctx.graveyard(ctx.opp)).filter(|c| ctx.view_data(c).is_monster()).max_by_key(|c| ctx.view_data(c).attack).filter(|c| ctx.view_data(c).attack >= 2200)
    }

    /// Whom Worker should bring from the hand.
    fn worker(&self, ctx: &Ctx) -> Option<CardRef> {
        hand_card(ctx, &[SOLAR, BLASTFAN, ARMY, FURNACE, RELIEVER]).map(|c| c.at)
    }

    /// Our cheapest Genex to Tribute.
    fn spent<'a>(&self, ctx: &Ctx<'a>) -> Option<&'a CardView> {
        ctx.monsters(ctx.me).into_iter().filter(|c| is_genex(ctx, c) && !ctx.view_data(c).is_extra() && code(ctx, c) != SOLAR).min_by_key(|c| self.keep(ctx, code(ctx, c)))
    }

    /// What a card of ours is worth keeping, in the hand or on the field: costs are paid with the least.
    fn keep(&self, ctx: &Ctx, k: u32) -> i32 {
        match k {
            PLANNER => 500,
            ORACLE => 450,
            CRUSHER => 800,
            MAGMA => 850,
            UNDINE => 1000,
            WORKER => 1150,
            FENRIR => 600,
            AQUA_SPIRIT => 900,
            GAIA => 1100,
            SPARE => 1150,
            CONTROLLER if ctx.count_in(ctx.me, Location::Hand, CONTROLLER) > 1 => 900,
            CONTROLLER => 1300,
            RECYCLED => 1200,
            TURBO => 1500,
            CHEMISTRER => 1000,
            DOCTOR => 1500,
            NEUTRON => 1800,
            DURADARK => 2100,
            ALLY_CRUSHER => 1900,
            POWERCELL => 1900,
            TURBINE => 1900,
            ACCELERATOR => 1700,
            BIRDMAN => 2200,
            ABYSS_SOLDIER => 2300,
            SOLID => 1500,
            RELIEVER => 2300,
            ARMY => 2300,
            SOLAR => 2900,
            _ => 0,
        }
    }

    /// Our cards with a plan of their own: what the activation offered is worth now, `Some(None)` where it waits.
    fn play(&self, t: &Turn, c: &Choice) -> Option<Option<Play>> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        let from = c.at().map(|a| a.location);
        let theirs = ctx.opp_best_attack();
        let best = ctx.my_best_attack();
        Some(match k {
            WORKER if from == Some(Location::MonsterZone) => self.worker(&ctx).map(|at| (95.0, vec![at])),
            SOLID if from == Some(Location::MonsterZone) => ours(&ctx).into_iter().filter(|c| code(&ctx, c) == UNDINE).map(|c| (90.0, vec![c.at])).next(),
            DURADARK if from == Some(Location::MonsterZone) => {
                let me = t.view(c);
                let all = standing(&ctx, DURADARK);
                let others = ours(&ctx).iter().any(|o| Some(o.at) != c.at() && ctx.can_attack(o) && o.attack >= 1000);
                let worth = all.first().is_some_and(|x| x.attack >= me.map_or(1800, |m| m.attack) || others || !ctx.main1());
                worth.then(|| (85.0, all.iter().map(|c| c.at).collect()))
            }
            VOLCANNON if from == Some(Location::MonsterZone) => {
                let all = standing(&ctx, VOLCANNON);
                all.first().filter(|x| x.attack >= 1700).map(|_| (80.0, all.iter().map(|c| c.at).collect()))
            }
            CHANGER if from == Some(Location::MonsterZone) => {
                let hunts = ours(&ctx).iter().any(|c| code(&ctx, c) == DURADARK);
                standing(&ctx, CHANGER).into_iter().filter(|c| hunts && !dark(&ctx, c) && c.attack >= 1400).map(|c| (88.0, vec![c.at])).next()
            }
            SYNCHRO_MATERIAL => {
                // Their monster and a Tuner of ours make one Synchro Monster: two for one, for a turn without a battle.
                let late = !(ctx.main1() && t.has(ChoiceKind::EnterBattle)) || ctx.opp_best_attack() > ctx.my_best_attack();
                self.with_theirs(&ctx).filter(|_| late).map(|at| (58.0, vec![at]))
            }
            TRANSPLANT => {
                let hunts = ours(&ctx).iter().any(|c| code(&ctx, c) == DURADARK);
                (hunts && standing(&ctx, DURADARK).iter().any(|c| !dark(&ctx, c) && c.attack >= 1400)).then(|| (89.0, vec![]))
            }
            CHEMISTRER if from == Some(Location::Hand) => {
                let hunter = ours(&ctx).into_iter().find(|c| code(&ctx, c) == DURADARK);
                let prey = standing(&ctx, DURADARK).into_iter().find(|c| !dark(&ctx, c) && c.attack >= 1700);
                hunter.filter(|_| prey.is_some() && !ctx.face_up_on_field(ctx.me, TRANSPLANT)).map(|h| (70.0, vec![h.at]))
            }
            DOCTOR if from == Some(Location::MonsterZone) => {
                worst(&ctx, DOCTOR, true).filter(|w| w.at.location == Location::MonsterZone && w.attack >= 1900 && w.attack > best).map(|w| (60.0, vec![w.at]))
            }
            BIRDMAN if from == Some(Location::Hand) => self.birdman(t).map(|(w, at)| (50.0 + w / 200.0, at)),
            OFFERING => {
                // Flipped or used: only for a body that brings something, and never with the last Life Points.
                let floor = if theirs == 0 { 1500 } else { 2000 };
                self.extra_body(t).filter(|_| ctx.obs.summon_used && ctx.my_lp() > floor).map(|(_, at)| (55.0, vec![at]))
            }
            DOUBLE_SUMMON => self.extra_body(t).filter(|_| ctx.obs.summon_used).map(|_| (55.0, vec![])),
            SYMBOLS => {
                let Some(controller) = ours(&ctx).into_iter().find(|c| code(&ctx, c) == CONTROLLER) else { return Some(None) };
                self.fallen(&ctx).map(|best| (65.0, vec![controller.at, best.at]))
            }
            ABYSS_SOLDIER if from == Some(Location::MonsterZone) => {
                let me = t.view(c).map_or(1800, |m| m.attack);
                let monsters = ctx.monsters(ctx.opp);
                let big = monsters.iter().filter(|x| ctx.reaches(x, ABYSS_SOLDIER, true, false)).filter(|x| ctx.view_data(x).is_extra() || ctx.battle_stat(x) >= me).max_by_key(|x| ctx.threat(x) + if ctx.view_data(x).is_extra() { 1500 } else { 0 });
                let spare = ctx.hand().iter().filter(|h| ctx.view_data(h).attribute & attributes::WATER != 0).count();
                let set = ctx.set_backrow(ctx.opp).into_iter().next();
                big.map(|x| (75.0, vec![x.at])).or_else(|| set.filter(|_| spare >= 2 && ctx.main1()).map(|s| (40.0, vec![s.at])))
            }
            TRIBUTE_TO_THE_DOOMED | BACK_TO_SQUARE_ONE => {
                let hand = ctx.hand().len();
                ctx.monsters(ctx.opp).into_iter().filter(|x| ctx.reaches(x, k, true, k == TRIBUTE_TO_THE_DOOMED)).max_by_key(|x| ctx.threat(x))
                    .filter(|x| hand >= 2 && (x.attack.max(x.defense) >= best.max(1500) || !x.position.face_up && hand >= 4)).map(|x| (45.0, vec![x.at]))
            }
            _ => return None,
        })
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let own = matches!(t.decision.kind, DecisionKind::Idle) || matches!(t.decision.kind, DecisionKind::Chain { triggers: false, .. }) && ctx.my_turn() && ctx.obs.chain.is_empty();
        own && c.kind == ChoiceKind::Activate && matches!(self.play(t, c), Some(None))
    }

    fn value(&self, _: &Ctx, k: u32) -> Option<i32> {
        Some(match k {
            SOLAR => 2900,
            BIRDMAN => 2200,
            ACCELERATOR => 1900,
            TRIARM => 2550,
            HYDRO => 2350,
            TRIFORCE => 2700,
            WINDMILL => 2300,
            BUREI => 2720,
            BUREIDO => 2850,
            AXEL => 2650,
            VINDIKITE => 2500,
            LOCOMOTION => 3100,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Turned up, the Ally Crusher destroys a card at this turn's Normal Summon.
        if !ctx.obs.summon_used && worst(&ctx, ALLY_CRUSHER, true).is_some() {
            let dark_hand = ctx.hand().iter().any(|c| c.code.is_some_and(|k| ctx.data(k).attribute & attributes::DARK != 0 && ctx.data(k).is_monster() && ctx.data(k).tributes() == 0));
            if dark_hand {
                if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::ChangePosition && ctx.card(c.at().unwrap()).is_some_and(|v| !v.position.face_up && ctx.is(v, ALLY_CRUSHER))) {
                    return t.pick(i);
                }
            }
        }
        let best = t.choices().filter(|(i, c)| c.kind == ChoiceKind::Activate && t.fresh(*i)).filter_map(|(i, c)| self.play(t, c).flatten().map(|(w, at)| (w, i, at))).max_by(|a, b| a.0.total_cmp(&b.0));
        // Before the Normal Summon only what needs none of it, or gives it more to do.
        let (_, i, at) = best?;
        t.pick_targeting(i, at)
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        let data = ctx.data(k);
        let threat = ctx.opp_best_attack();
        if c.kind == ChoiceKind::NormalSummon {
            let spent = self.spent(&ctx);
            match k {
                SOLAR => return Some(spent.map(|s| if self.keep(&ctx, code(&ctx, s)) <= 1900 { 6500.0 } else { 3000.0 })),
                ARMY => return Some(spent.map(|s| if worst(&ctx, ARMY, true).is_some() { 6000.0 } else { 3800.0 - self.keep(&ctx, code(&ctx, s)) as f64 })),
                RELIEVER => return Some(spent.filter(|s| self.keep(&ctx, code(&ctx, s)) <= 1300).map(|_| 3600.0)),
                FURNACE if ours(&ctx).iter().any(|c| code(&ctx, c) == CONTROLLER) => return Some(Some(4300.0)),
                _ => {}
            }
            if data.tributes() > 0 {
                return None;
            }
            return Some(Some(self.body(t, k)?));
        }
        // Set: walls, and a body that would only be run over.
        if data.tributes() > 0 {
            return None;
        }
        let tunes = data.is_tuner() && self.tuned(&ctx, data.level, None) > 0;
        Some(match k {
            ALLY_CRUSHER if !ctx.obs.summon_used => Some(2900.0),
            ACCELERATOR if threat > 1500 || ctx.obs.turn == 1 => Some(2300.0),
            GAIA | CHANGER | REMOTE => Some(2100.0),
            _ if SEARCHERS.contains(&k) || tunes => None,
            _ if data.attack >= 1600 => None,
            _ if threat > data.attack => Some(data.defense as f64 + 300.0),
            _ => return None,
        })
    }

    fn brings(&self, _: &Ctx, k: u32) -> bool {
        SEARCHERS.contains(&k) || matches!(k, SOLAR | ARMY | WORKER | DURADARK)
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        let k = ctx.canonical(c.code()?);
        Some(match k {
            ALLY_CRUSHER => worst(&ctx, ALLY_CRUSHER, true).map(|w| Response::targeting(130.0, vec![w.at])).unwrap_or_else(Response::no),
            ARMY => worst(&ctx, ARMY, true).map(|w| Response::targeting(130.0, vec![w.at])).unwrap_or_else(Response::no),
            // A searcher found may be worth more in the hand, when another Normal Summon is there for it.
            ACCELERATOR => {
                let more = ctx.face_up_on_field(ctx.me, OFFERING) && ctx.my_lp() > 2500 && ctx.free_monster_zones(ctx.me) > 2;
                let searcher = ctx.obs.event_cards.iter().any(|(_, k)| k.is_some_and(|k| SEARCHERS.contains(&ctx.canonical(k))));
                if more && searcher { Response::no() } else { Response::new(130.0) }
            }
            PLANNER | UNDINE | NEUTRON | MAGMA | CRUSHER | TURBO | BLASTFAN | ORACLE | OVERSEER | SEARCHER | VINDIKITE => Response::new(130.0),
            URGENT_TUNING => if self.urgent(t) { Response::new(87.0) } else { Response::no() },
            // 600 ATK for each card left in the hand: he comes when the damage is taken and the hand is still full.
            TRAGOEDIA if c.at().is_some_and(|a| a.location == Location::Hand) => if ctx.hand().len() >= 3 { Response::new(130.0) } else { Response::no() },
            RELIEVER if c.at().is_some_and(|a| a.location == Location::Hand) => Response::new(130.0),
            MAGIC_DRAIN => match t.hostile_top() {
                ygo_policies::agent::Hostile::Link(link) if ctx.data(link.code).is_spell() => Response::new(88.0),
                _ => Response::no(),
            },
            TRANSPLANT | OFFERING | CHEMISTRER | BIRDMAN | WORKER | SOLID | DURADARK | CHANGER | DOCTOR | ABYSS_SOLDIER | VOLCANNON => Response::no(),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let hint = t.decision.hint;
        if m.at.controller != ctx.me {
            return (hint == Hint::SynchroMaterial).then_some(20000.0);
        }
        let k = ctx.canonical(m.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let have = |k: u32| ctx.in_hand(k) || ctx.face_up_on_field(ctx.me, k);
        if hint == Hint::AddToHand && m.at.location == Location::Deck {
            let tuner = ctx.hand().iter().any(|c| c.code.is_some_and(|k| ctx.data(k).is_tuner())) || ours(&ctx).iter().any(|c| ctx.view_data(c).is_tuner());
            let score = match k {
                BIRDMAN if !ctx.in_hand(BIRDMAN) => 5000.0,
                WORKER if self.worker(&ctx).is_some() && !have(WORKER) => 5600.0,
                MAGMA if !have(MAGMA) => 4700.0,
                UNDINE if !have(UNDINE) => if tuner { 4300.0 } else { 5200.0 },
                CHANGER if have(DURADARK) && !have(CHANGER) => 4800.0,
                WORKER => 3000.0,
                CONTROLLER if !have(CONTROLLER) && (ctx.in_hand(FURNACE) || ctx.in_hand(SYMBOLS)) => 5500.0,
                CONTROLLER if !have(CONTROLLER) => 4600.0,
                CRUSHER if !have(CRUSHER) => 5000.0,
                OVERSEER => 3000.0,
                TURBO if !have(TURBO) => 5000.0,
                ACCELERATOR if !have(ACCELERATOR) => 4000.0,
                // Oracle comes for nothing and tunes for a Genex; Recycled tunes for all; Planner searches on.
                ORACLE if self.tuned(&ctx, 1, None) > 0 => 5500.0,
                RECYCLED if self.tuned(&ctx, 1, None) > 0 => 5200.0,
                PLANNER if !ctx.in_hand(PLANNER) => 5000.0,
                RECYCLED => 3500.0,
                ORACLE => 3000.0,
                DOCTOR => 2500.0,
                REMOTE | SPARE | GAIA => 2000.0,
                _ => return None,
            };
            return Some(score - 700.0 * ctx.count_in(ctx.me, Location::Hand, k) as f64);
        }
        if source == Some(UNDINE) && hint == Hint::ToGraveyard && m.at.location == Location::Deck {
            return Some(match k {
                FENRIR => 5000.0,
                AQUA_SPIRIT => 4000.0,
                UNDINE => 3000.0,
                _ => 1000.0,
            });
        }
        if source == Some(OFFERING) && matches!(hint, Hint::Summon | Hint::Set | Hint::None) && m.at.location == Location::Hand {
            return self.body(t, k);
        }
        if hint == Hint::SpecialSummon && m.at.location == Location::Hand {
            return Some(ctx.data(k).attack as f64 + if k == SOLAR { 3000.0 } else if k == BLASTFAN { 1500.0 } else { 0.0 });
        }
        if matches!(hint, Hint::Discard | Hint::Tribute | Hint::Release) || hint == Hint::ToGraveyard && m.at.location != Location::Deck {
            let keep = self.keep(&ctx, k);
            if keep > 0 {
                // WATER in the Graveyard is what Aqua Spirit and Fenrir come for.
                let feeds = ctx.data(k).attribute & attributes::WATER != 0 && k != ABYSS_SOLDIER && m.at.location == Location::Hand;
                return Some(-(keep as f64) + if feeds { 300.0 } else { 0.0 });
            }
        }
        if hint == Hint::SynchroMaterial {
            let keep = self.keep(&ctx, k);
            let d = ctx.data(k);
            return Some(-(if keep > 0 { keep } else { value(self, &ctx, Some(k), None) }) as f64 - if d.is(types::SYNCHRO) { 1500.0 } else { 0.0 });
        }
        None
    }

    fn position(&self, t: &Turn, k: u32) -> Option<Position> {
        let ctx = t.ctx;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let k = ctx.canonical(k);
        (source == Some(OFFERING) && (SEARCHERS.contains(&k) || matches!(k, ACCELERATOR | WORKER) || ctx.data(k).is_tuner() && self.tuned(&ctx, ctx.data(k).level, None) > 0)).then_some(Position::FACE_UP_ATTACK)
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let wanted = match source {
            Some(TRANSPLANT | CHANGER) => attributes::DARK,
            Some(CHEMISTRER) => standing(&ctx, DURADARK).into_iter().find(|c| !dark(&ctx, c)).map(|c| ctx.view_data(c).attribute)?,
            _ => return None,
        };
        t.choices().find(|(_, c)| c.kind == ChoiceKind::Announce && c.description == wanted as u64).map(|(i, _)| i)
    }

    fn extra_summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        if t.memory.activated.contains(&SYNCHRO_MATERIAL) {
            return Some(Some(7000.0 + value(self, &ctx, c.code(), None) as f64));
        }
        // Black Rose Dragon comes to clear the field; to fight, the others are larger.
        (ctx.canonical(c.code()?) == BLACK_ROSE).then(|| (ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 1500).then_some(3500.0))
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        if c.at().map(|a| a.location) == Some(Location::Extra) && k == LOCOMOTION {
            return Some(ctx.monsters(ctx.opp).iter().any(|c| c.position.face_up));
        }
        None
    }
}
