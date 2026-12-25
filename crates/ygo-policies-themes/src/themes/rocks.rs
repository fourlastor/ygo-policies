//! The `rocks` theme: walls that turn themselves over, giants that rise from
//! a full Graveyard, and plain bodies of stone.
//!
//! What the pilot does. The flip Rocks (Golem Sentry, Guardian Statue,
//! Guardian Sphinx, Medusa Worm) are Set and never Summoned face-up. Each of
//! our turns begins with turning them down by their own effect and up again by
//! a Flip Summon, which clears the way for the attack; in Main Phase 2 they
//! hide. Walls are Set, and the traps that double their DEF or force the
//! attack wait for an attacker that breaks itself on them. Rock Bombardment
//! and Foolish Burial send what the Graveyard is to give back: a Rock for
//! Gaia Plate and Megarock Dragon, Gem-Knight Crystal for Birthright. Big
//! Piece Golem comes without a Tribute before a monster of theirs, and brings
//! the smaller pieces; with a Medium one Polymerization makes the giant that
//! falls apart into both after its battle.
use ygo_policies::agent::{Response, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Position};
use ygo_policies::Strategy;

const ALPHA_THE_MAGNET_WARRIOR: u32 = 99785935;
const ARSENAL_SUMMONER: u32 = 85489096;
const BATTLE_MANIA: u32 = 31245780;
const BETA_THE_MAGNET_WARRIOR: u32 = 39256679;
const BIG_PIECE_GOLEM: u32 = 25247218;
const BIRTHRIGHT: u32 = 35539880;
const BLACK_ROSE_DRAGON: u32 = 73580471;
const CANYON: u32 = 28120197;
const CARD_TROOPER: u32 = 85087012;
const COLOSSAL_FIGHTER: u32 = 23693634;
const CROSS_COUNTER: u32 = 37083210;
const D2_SHIELD: u32 = 71249758;
const EXXOD: u32 = 55737443;
const FOOLISH_BURIAL: u32 = 81439173;
const FOSSIL_DYNA: u32 = 42009836;
const GAIA_KNIGHT: u32 = 97204936;
const GAIA_PLATE: u32 = 14258627;
const GAMMA_THE_MAGNET_WARRIOR: u32 = 11549357;
const GEM_KNIGHT_ALEXANDRITE: u32 = 90019393;
const GEM_KNIGHT_CRYSTAL: u32 = 76908448;
const GIANT_RAT: u32 = 97017120;
const GIANT_SOLDIER_OF_STONE: u32 = 13039848;
const GIGANTES: u32 = 47606319;
const GOLEM_SENTRY: u32 = 52323207;
const GREAT_SPIRIT: u32 = 92736188;
const GUARDIAN_SPHINX: u32 = 40659562;
const GUARDIAN_STATUE: u32 = 75209824;
const HIERACOSPHINX: u32 = 82260502;
const JUSTI_BREAK: u32 = 62271284;
const LABYRINTH_WALL: u32 = 67284908;
const LEGENDARY_JUJITSU_MASTER: u32 = 25773409;
const MAGIC_HOLE_GOLEM: u32 = 82458280;
const MAGICAL_MERCHANT: u32 = 32362575;
const MEDIUM_PIECE_GOLEM: u32 = 58843503;
const MEDUSA_WORM: u32 = 2694423;
const MEGAROCK_DRAGON: u32 = 71544954;
const MINE_GOLEM: u32 = 76321376;
const MOAI: u32 = 45159319;
const MULTIPLE_PIECE_GOLEM: u32 = 71628381;
const NATURIA_BARKION: u32 = 2956282;
const NATURIA_LANDOISE: u32 = 43932460;
const ORDEAL_OF_A_TRAVELER: u32 = 39537362;
const POLYMERIZATION: u32 = 24094653;
const POWER_GIANT: u32 = 7025445;
const RAREGOLD_ARMOR: u32 = 7625614;
const ROCK_BOMBARDMENT: u32 = 20781762;
const ROCKSTONE_WARRIOR: u32 = 51987571;
const SCRAP_DRAGON: u32 = 76774528;
const SMALL_PIECE_GOLEM: u32 = 22754505;
const SOLIDARITY: u32 = 86780027;
const STARDUST_DRAGON: u32 = 44508094;
const STATUE_OF_THE_AZTECS: u32 = 31812496;
const STAUNCH_DEFENDER: u32 = 92854392;
const THE_ROCK_SPIRIT: u32 = 76305638;
const TUNE_WARRIOR: u32 = 74093656;
const UNITY: u32 = 14731897;
const VALKYRION: u32 = 75347539;

/// Rocks that turn themselves face-down, and do something when they are Flip
/// Summoned again.
const TURNERS: [u32; 5] = [GUARDIAN_SPHINX, GOLEM_SENTRY, GUARDIAN_STATUE, MEDUSA_WORM, GREAT_SPIRIT];
/// These need a monster of theirs for it.
const REMOVERS: [u32; 4] = [GUARDIAN_SPHINX, GOLEM_SENTRY, GUARDIAN_STATUE, MEDUSA_WORM];
/// Bodies that hold the field face-down.
const WALLS: [u32; 8] = [
    STATUE_OF_THE_AZTECS,
    GIANT_SOLDIER_OF_STONE,
    LEGENDARY_JUJITSU_MASTER,
    MOAI,
    MINE_GOLEM,
    MAGIC_HOLE_GOLEM,
    LABYRINTH_WALL,
    FOSSIL_DYNA,
];
const MAGNETS: [u32; 3] = [ALPHA_THE_MAGNET_WARRIOR, BETA_THE_MAGNET_WARRIOR, GAMMA_THE_MAGNET_WARRIOR];

fn is_rock(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).race & races::ROCK != 0
}

/// Rocks in our Graveyard.
fn buried(ctx: &Ctx) -> usize {
    ctx.graveyard(ctx.me).into_iter().filter(|c| is_rock(ctx, c)).count()
}

/// Is this card of the game in our hand, on our field or in our Graveyard so
/// often that the Deck can hold no more of it?
fn seen(ctx: &Ctx, code: u32) -> usize {
    [Location::Hand, Location::MonsterZone, Location::Graveyard, Location::Banished].into_iter().map(|from| ctx.count_in(ctx.me, from, code)).sum()
}

fn face_up<'a>(ctx: &Ctx<'a>, code: u32) -> Option<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().find(|c| c.position.face_up && ctx.is(c, code))
}

/// What a Synchro Monster of this deck is worth to us.
fn synchro(ctx: &Ctx, code: u32) -> Option<i32> {
    Some(match code {
        SCRAP_DRAGON => 3200,
        STARDUST_DRAGON => 2900,
        COLOSSAL_FIGHTER => 2850,
        GAIA_KNIGHT => 2600,
        NATURIA_BARKION => 2650,
        NATURIA_LANDOISE => 2400,
        MULTIPLE_PIECE_GOLEM => 2700,
        BLACK_ROSE_DRAGON if ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 1800 => 2900,
        BLACK_ROSE_DRAGON => 1500,
        _ => return None,
    })
}

/// The best Synchro Monster Tune Warrior makes with a body of ours.
fn tuned(ctx: &Ctx, besides: Option<u32>) -> i32 {
    let extra = ctx.pile(ctx.me, Location::Extra);
    let made = |level: u32| {
        extra
            .iter()
            .filter_map(|c| c.code)
            .filter(|code| ctx.data(*code).is(types::SYNCHRO) && ctx.data(*code).level == level + 3)
            .map(|code| synchro(ctx, ctx.canonical(code)).unwrap_or(ctx.data(code).attack))
            .max()
            .unwrap_or(0)
    };
    ctx.monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up && !ctx.view_data(c).is_tuner())
        .map(|c| c.level)
        .chain(besides)
        .map(made)
        .max()
        .unwrap_or(0)
}

#[derive(Clone, Default)]
pub struct Pilot {
    /// The turn, and the Rocks Flip Summoned in it.
    turned: (u32, Vec<u32>),
    /// The giant whose Summon eats the Graveyard.
    rising: Option<u32>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

impl Pilot {
    /// Up they come, face-down by their own effect first where they lie
    /// face-up, and what stands before us goes.
    fn turn_over(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if ctx.effects_drained() || !ctx.main1() {
            return None;
        }
        let theirs = ctx.monsters(ctx.opp);
        let swings = t.has(ChoiceKind::EnterBattle);
        let mut order = REMOVERS.to_vec();
        if theirs.len() == 1 {
            // One monster is a smaller Rock's work.
            order.rotate_left(1);
        }
        for code in order {
            let reached = theirs.iter().any(|c| ctx.reaches(c, code, code != GUARDIAN_SPHINX, code == MEDUSA_WORM));
            if !reached && !(theirs.is_empty() && swings && code != MEDUSA_WORM) {
                continue;
            }
            let up = t.find_where(|c| {
                c.kind == ChoiceKind::ChangePosition && c.at().and_then(|at| ctx.card(at)).map_or(false, |v| !v.position.face_up && ctx.is(v, code))
            });
            if let Some(i) = up {
                if self.turned.0 != ctx.obs.turn {
                    self.turned = (ctx.obs.turn, Vec::new());
                }
                self.turned.1.push(code);
                return t.pick(i);
            }
            let again = !theirs.is_empty() && !(self.turned.0 == ctx.obs.turn && self.turned.1.contains(&code));
            if let Some(i) = t.activate_from(code, Location::MonsterZone).filter(|_| again) {
                return t.pick(i);
            }
        }
        // Great Spirit lends a big wall's DEF to an attacker.
        None
    }

    /// Before the turn ends they hide.
    fn hide(&self, t: &mut Turn) -> Option<usize> {
        if t.has(ChoiceKind::EnterBattle) && t.ctx.main1() {
            return None;
        }
        for code in TURNERS.iter().chain(&[MOAI]) {
            if let Some(i) = t.activate_from(*code, Location::MonsterZone) {
                return t.pick(i);
            }
        }
        None
    }

    /// Giants out of the Graveyard, each at its price.
    fn rise(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        self.rising = None;
        let rocks = buried(&ctx);
        let best = ctx.opp_best_attack();
        let comes = |code: u32| t.find(ChoiceKind::SpecialSummon, Some(code), Some(Location::Hand));
        let fights = ctx.main1() && ctx.obs.turn > 1;
        // It eats one more in each of our Standby Phases.
        if rocks >= 3 || rocks == 2 && fights && ctx.monsters(ctx.me).len() <= 1 {
            if let Some(i) = comes(GAIA_PLATE) {
                self.rising = Some(GAIA_PLATE);
                return t.pick(i);
            }
        }
        let plate = ctx.in_hand(GAIA_PLATE);
        if fights && !plate && (rocks >= 4 || rocks >= 3 && 700 * rocks as i32 > best || 700 * rocks as i32 >= ctx.opp_lp()) {
            if let Some(i) = comes(MEGAROCK_DRAGON) {
                self.rising = Some(MEGAROCK_DRAGON);
                return t.pick(i);
            }
        }
        let waits = plate || ctx.in_hand(MEGAROCK_DRAGON);
        for code in [GIGANTES, THE_ROCK_SPIRIT] {
            let useful = fights || ctx.monsters(ctx.me).is_empty();
            if useful && (!waits || rocks >= 4 || ctx.monsters(ctx.me).is_empty()) {
                if let Some(i) = comes(code) {
                    self.rising = Some(code);
                    return t.pick(i);
                }
            }
        }
        None
    }

    /// The pieces of the great Golem.
    fn pieces(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let owned = |code: u32| ctx.in_hand(code) || face_up(&ctx, code).is_some();
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) && owned(BIG_PIECE_GOLEM) && owned(MEDIUM_PIECE_GOLEM) {
            // It attacks for 2600, then both stand there.
            if let Some(i) = t.activate(POLYMERIZATION) {
                return t.pick(i);
            }
        }
        None
    }

    /// The damage of the attacks of theirs that break on this wall of ours.
    fn breaks_on(&self, ctx: &Ctx, wall: &CardView, defense: i32) -> i32 {
        let doubled = ctx.is(wall, STATUE_OF_THE_AZTECS) || ctx.face_up_on_field(ctx.me, CANYON) && is_rock(ctx, wall);
        let each = |attack: i32| (defense - attack) * if doubled { 2 } else { 1 };
        ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.battles == 0).map(|c| if c.attack < defense { each(c.attack) } else { -2000 }).sum()
    }
}

impl Strategy for Pilot {
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            GUARDIAN_SPHINX => 2700,
            GOLEM_SENTRY => 2300,
            GUARDIAN_STATUE => 2100,
            MEDUSA_WORM => 1900,
            VALKYRION => 3500,
            GAIA_PLATE => 2800,
            MEGAROCK_DRAGON => 2700,
            SOLIDARITY => 1800,
            LABYRINTH_WALL => 1700,
            _ => return synchro(ctx, code),
        })
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|code| ctx.canonical(code)) else { return false };
        match (choice.kind, code) {
            // They stand face-down, and turn over by the plan above.
            (ChoiceKind::Activate, GUARDIAN_SPHINX | GOLEM_SENTRY | GUARDIAN_STATUE | MEDUSA_WORM | GREAT_SPIRIT | MOAI) => {
                t.has(ChoiceKind::EnterBattle)
                    && choice.at().map(|at| at.location) == Some(Location::MonsterZone)
                    && (ctx.monsters(ctx.opp).is_empty() || self.turned.0 == ctx.obs.turn && self.turned.1.contains(&code))
            }
            // Only a wall of ours wears it.
            (ChoiceKind::Activate, RAREGOLD_ARMOR) => {
                !ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && !c.position.attack && c.defense >= ctx.opp_best_attack())
            }
            // 0 ATK, 4000 DEF, and 1000 damage for every Rock turned up.
            (ChoiceKind::SpecialSummon, EXXOD) => {
                ctx.monsters(ctx.me).iter().filter(|c| TURNERS.iter().any(|code| ctx.is(c, *code))).count() < 2
            }
            // A card and a monster for one body: only where it stands.
            (ChoiceKind::SpecialSummon, POWER_GIANT) => {
                let best = ctx.opp_best_attack();
                ctx.obs.turn == 1 || best >= 2200 && tuned(&ctx, None) == 0 || best < 1500 && ctx.my_best_attack() > best
            }
            // Solidarity asks for a Graveyard of one kind.
            (ChoiceKind::Activate, SOLIDARITY) => {
                choice.at().map(|at| at.location) == Some(Location::Hand) && ctx.graveyard(ctx.me).iter().any(|c| ctx.view_data(c).is_monster() && !is_rock(&ctx, c))
            }
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        if let Some(i) = self.turn_over(t) {
            return Some(i);
        }
        // A Rock in the Graveyard and 500 damage, now where a giant waits.
        if [GAIA_PLATE, MEGAROCK_DRAGON, GIGANTES, THE_ROCK_SPIRIT].iter().any(|code| ctx.in_hand(*code)) {
            for code in [ROCK_BOMBARDMENT, FOOLISH_BURIAL] {
                if let Some(i) = t.activate(code) {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = self.rise(t) {
            return Some(i);
        }
        if let Some(i) = self.pieces(t) {
            return Some(i);
        }
        if let Some(i) = t.activate_from(GEM_KNIGHT_ALEXANDRITE, Location::MonsterZone).filter(|_| seen(&ctx, GEM_KNIGHT_CRYSTAL) < 2) {
            return t.pick(i);
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(VALKYRION), Some(Location::Hand)) {
            return t.pick(i);
        }
        // The one wall they have to attack.
        if let Some(i) = t.activate(RAREGOLD_ARMOR) {
            let wall = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && !c.position.attack).max_by_key(|c| (ctx.is(c, STATUE_OF_THE_AZTECS), c.defense))?;
            return t.pick_targeting(i, vec![wall.at]);
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        self.hide(t)
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        let data = ctx.data(code);
        let up = c.kind == ChoiceKind::NormalSummon;
        let theirs = ctx.monsters(ctx.opp);
        let empty = ctx.monsters(ctx.me).is_empty();
        if TURNERS.contains(&code) && !ctx.effects_drained() {
            if up {
                return Some(None);
            }
            if code == GUARDIAN_SPHINX {
                // A body that has done its work is his Tribute.
                let spent = ctx.monsters(ctx.me).into_iter().filter(|c| !TURNERS.iter().any(|code| ctx.is(c, *code))).map(|c| c.attack.max(ctx.view_data(c).attack)).min();
                return Some(match spent {
                    Some(cost) if cost <= 1800 => Some(3200.0),
                    _ if theirs.len() >= 3 => Some(3100.0),
                    _ => None,
                });
            }
            return Some(Some(match code {
                GOLEM_SENTRY => 2950.0,
                GUARDIAN_STATUE => 2850.0,
                MEDUSA_WORM if !theirs.is_empty() => 2500.0,
                MEDUSA_WORM => 2100.0,
                _ => 1500.0,
            }));
        }
        if WALLS.contains(&code) {
            return Some(if up || data.tributes() > 0 && empty { None } else { Some(1000.0 + data.defense as f64 / 2.0 + if code == STATUE_OF_THE_AZTECS { 200.0 } else { 0.0 }) });
        }
        match code {
            ARSENAL_SUMMONER => Some((!up).then_some(if theirs.is_empty() { 3000.0 } else { 2700.0 })),
            MAGICAL_MERCHANT => Some((!up).then_some(if theirs.is_empty() { 2300.0 } else { 1700.0 })),
            HIERACOSPHINX if up => {
                let spent = ctx.monsters(ctx.me).into_iter().any(|c| !TURNERS.iter().any(|code| ctx.is(c, *code)));
                let guarded = ctx.monsters(ctx.me).iter().filter(|c| !c.position.face_up).count();
                Some((spent && guarded >= 1).then_some(3050.0))
            }
            HIERACOSPHINX => Some(None),
            BIG_PIECE_GOLEM if up && empty && !theirs.is_empty() => Some(Some(4500.0)),
            BIG_PIECE_GOLEM if up && empty => Some(None),
            BIG_PIECE_GOLEM => Some(None),
            MEDIUM_PIECE_GOLEM | SMALL_PIECE_GOLEM if up && face_up(&ctx, BIG_PIECE_GOLEM).is_some() && ctx.free_monster_zones(ctx.me) >= 2 => {
                Some(Some(4400.0 + data.attack as f64 / 10.0))
            }
            // The small ones wait for the Big one, where another body is there.
            SMALL_PIECE_GOLEM if up => Some(empty.then_some(600.0)),
            MEDIUM_PIECE_GOLEM if up && ctx.in_hand(BIG_PIECE_GOLEM) => Some(Some(900.0)),
            TUNE_WARRIOR if up => {
                let made = tuned(&ctx, None);
                (made >= 2300).then(|| Some(4600.0 + made as f64 / 100.0))
            }
            GEM_KNIGHT_ALEXANDRITE if up && seen(&ctx, GEM_KNIGHT_CRYSTAL) < 2 && !ctx.effects_drained() => Some(Some(3900.0)),
            CARD_TROOPER if up && ctx.deck_size(ctx.me) > 12 => Some(Some(2900.0)),
            ROCKSTONE_WARRIOR if up => Some(Some(2200.0)),
            _ => None,
        }
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        // The giants rise by the plan of the Main Phase, or not yet.
        let code = t.ctx.canonical(c.code()?);
        (c.at()?.location != Location::Extra).then_some(!matches!(code, GAIA_PLATE | MEGAROCK_DRAGON | GIGANTES | THE_ROCK_SPIRIT))
    }

    fn extra_summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(c.code()?);
        let worth = synchro(&ctx, code)?;
        if code == BLACK_ROSE_DRAGON {
            return Some((worth > 2000).then_some(worth as f64));
        }
        None
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        match code {
            EXXOD => Some(Position::FACE_UP_DEFENSE),
            _ if WALLS.contains(&code) => Some(Position::FACE_UP_DEFENSE),
            // It turns itself down in our next turn, and holds until then.
            _ if TURNERS.contains(&code) && !ctx.my_turn() => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = t.ctx;
        let Some(code) = card.code.map(|code| ctx.canonical(code)) else { return true };
        // A wall stays a wall, but for the attack that ends the duel.
        let swing: i32 = ctx.monsters(ctx.me).iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack.max(0)).sum();
        let last = ctx.monsters(ctx.opp).is_empty() && swing + card.attack.max(ctx.view_data(card).attack) >= ctx.opp_lp();
        !(WALLS.contains(&code) || code == EXXOD) || card.position.attack || last
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        (code == UNITY).then(|| t.ctx.spell_traps(t.ctx.me).len() < 4)
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(i);
        let attack = ctx.incoming_attack();
        let theirs_turn = !ctx.my_turn();
        let faced = |c: &&CardView| c.position.face_up && !c.position.attack;
        Some(match ctx.canonical(choice.code()?) {
            ORDEAL_OF_A_TRAVELER => {
                let standing = t.view(choice).map_or(false, |c| c.position.face_up);
                let hand = ctx.hand_size(ctx.me) > 0;
                if standing {
                    if hand { Response::new(110.0) } else { Response::no() }
                } else if theirs_turn && hand && attack.is_none() && !t.own_top() {
                    // Face-up before the attack, or it answers none.
                    Response::new(45.0)
                } else {
                    Response::no()
                }
            }
            D2_SHIELD => match attack {
                Some((attacker, Some(target))) if faced(&target) => {
                    let grown = 2 * ctx.view_data(target).defense;
                    if attacker.attack < grown && target.defense < grown { Response::targeting(105.0, vec![target.at]) } else { Response::no() }
                }
                _ => Response::no(),
            },
            UNITY => match attack {
                Some((attacker, Some(target))) if faced(&target) => {
                    let all: i32 = ctx.monsters(ctx.me).iter().filter(|c| c.position.face_up).map(|c| ctx.view_data(c).defense).sum();
                    if attacker.attack >= target.defense && all > attacker.attack { Response::targeting(100.0, vec![target.at]) } else { Response::no() }
                }
                _ => Response::no(),
            },
            STAUNCH_DEFENDER => {
                let shield = ctx.set_backrow(ctx.me).iter().any(|c| ctx.is(c, D2_SHIELD));
                let wall = ctx
                    .monsters(ctx.me)
                    .into_iter()
                    .filter(faced)
                    .map(|c| {
                        let defense = if shield { c.defense.max(2 * ctx.view_data(c).defense) } else { c.defense };
                        (self.breaks_on(&ctx, c, defense), c.at)
                    })
                    .max_by_key(|(damage, _)| *damage);
                match wall {
                    Some((damage, at)) if damage >= 600 || damage > 0 && attack.map_or(false, |(a, b)| ctx.attack_hurts(a, b)) => Response::targeting(98.0, vec![at]),
                    _ => Response::no(),
                }
            }
            BATTLE_MANIA => {
                let best = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up).map(|c| c.attack.max(ctx.view_data(c).attack)).max().unwrap_or(0);
                let least = ctx.monsters(ctx.me).iter().map(|c| if c.position.attack { c.attack } else { c.defense }).min().unwrap_or(-1);
                let shield = ctx.set_backrow(ctx.me).iter().any(|c| [D2_SHIELD, STAUNCH_DEFENDER, CROSS_COUNTER].iter().any(|k| ctx.is(c, *k)));
                let weak = ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up && ctx.view_data(c).attack < least).count();
                if least > best && weak > 0 || shield && weak > 0 && least > 0 { Response::new(90.0) } else { Response::no() }
            }
            CROSS_COUNTER => match attack {
                Some((attacker, Some(target))) if !target.position.attack && ctx.view_data(target).defense.max(target.defense) > attacker.attack => Response::new(96.0),
                _ => Response::no(),
            },
            JUSTI_BREAK => {
                let plain = |c: &&CardView| ctx.view_data(c).is(types::NORMAL) && c.position.attack && c.position.face_up;
                let gone: i32 = ctx.monsters(ctx.opp).into_iter().filter(|c| !plain(c)).map(|c| ctx.sweep_worth(c)).sum();
                let lost: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| !plain(c)).map(|c| ctx.view_data(c).attack.max(500)).sum();
                if gone >= lost + 800 { Response::new(97.0) } else { Response::no() }
            }
            // Out of reach of what destroys Set cards, and a Rock sooner.
            ROCK_BOMBARDMENT => if theirs_turn { Response::new(40.0) } else { Response::no() },
            MULTIPLE_PIECE_GOLEM => Response::new(120.0),
            GOLEM_SENTRY | GUARDIAN_STATUE | MEDUSA_WORM | GUARDIAN_SPHINX | EXXOD | MEDIUM_PIECE_GOLEM | SMALL_PIECE_GOLEM => {
                if choice.at().map(|at| at.location) == Some(Location::MonsterZone) && matches!(t.decision.kind, DecisionKind::Chain { triggers: false, .. }) && ctx.my_turn() {
                    // Turning over is the plan of the Main Phase.
                    return None;
                }
                Response::new(120.0)
            }
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        match t.ctx.canonical(t.decision.subject?) {
            MULTIPLE_PIECE_GOLEM | MEDIUM_PIECE_GOLEM | SMALL_PIECE_GOLEM | ORDEAL_OF_A_TRAVELER => Some(true),
            _ => None,
        }
    }

    fn continue_optional_selection(&self, _: &Turn) -> bool {
        // 700 ATK for each Rock it eats.
        self.rising == Some(MEGAROCK_DRAGON)
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(m.code?);
        let data = ctx.data(code);
        let source = t.memory.last_activated.map(|code| ctx.canonical(code)).unwrap_or(0);
        let mine = m.at.controller == ctx.me;
        let from = m.at.location;
        if !mine {
            return None;
        }
        // What the giants eat: first what no other giant would.
        if from == Location::Graveyard && t.decision.hint == Hint::Banish {
            if self.rising == Some(MEGAROCK_DRAGON) {
                return Some(100.0);
            }
            if self.rising.is_some() {
                return Some(if data.race & races::ROCK == 0 { 3000.0 } else { 1000.0 } - data.attack.max(0) as f64 / 10.0);
            }
        }
        if from == Location::Deck {
            match source {
                ROCK_BOMBARDMENT | FOOLISH_BURIAL => {
                    let raised = ctx.in_hand(BIRTHRIGHT) || ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, BIRTHRIGHT));
                    return Some(match code {
                        GEM_KNIGHT_CRYSTAL if raised => 5000.0,
                        GEM_KNIGHT_CRYSTAL => 100.0,
                        MAGIC_HOLE_GOLEM => 2600.0,
                        LABYRINTH_WALL => 2500.0,
                        GIANT_SOLDIER_OF_STONE => 2400.0,
                        _ if data.race & races::ROCK == 0 => 10.0,
                        GAIA_PLATE | MEGAROCK_DRAGON | GIGANTES | THE_ROCK_SPIRIT | GUARDIAN_SPHINX | BIG_PIECE_GOLEM => 200.0,
                        _ if MAGNETS.contains(&code) => 1500.0,
                        _ => 2000.0 - data.attack.max(0) as f64 / 10.0,
                    });
                }
                ARSENAL_SUMMONER => {
                    let have = ctx.in_hand(GUARDIAN_SPHINX) || ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, GUARDIAN_SPHINX));
                    return Some(match code {
                        GUARDIAN_SPHINX if !have => 3000.0,
                        GUARDIAN_STATUE => 2000.0,
                        GUARDIAN_SPHINX => 1000.0,
                        _ => 500.0,
                    });
                }
                GIANT_RAT if t.decision.hint == Hint::SpecialSummon => {
                    // While their attacks go on another Rat stands in the
                    // way; the last one brings what turns over next turn.
                    let coming = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack && c.battles == 0 && ctx.obs.battle_attacker != Some(c.at)).count();
                    return Some(match code {
                        GIANT_RAT if coming > 0 && !ctx.my_turn() => 5000.0,
                        GOLEM_SENTRY => 4000.0,
                        GUARDIAN_STATUE => 3800.0,
                        MEDUSA_WORM => 3500.0,
                        GIANT_RAT => 3000.0,
                        _ => return None,
                    });
                }
                _ => {}
            }
        }
        match t.decision.hint {
            Hint::Tribute | Hint::Release if from == Location::MonsterZone => {
                // Exxod asks for a Sphinx, the others for what is spent.
                let price = match code {
                    GUARDIAN_SPHINX => 2700,
                    HIERACOSPHINX => 2000,
                    _ if TURNERS.contains(&code) => 2200,
                    ARSENAL_SUMMONER => 300,
                    _ => data.attack.max(300),
                };
                Some(-price as f64)
            }
            Hint::Equip if source == RAREGOLD_ARMOR => Some(data.defense as f64),
            Hint::SynchroMaterial => Some(-(data.attack.max(data.defense) as f64) - if data.is(types::SYNCHRO) { 3000.0 } else { 0.0 }),
            _ => None,
        }
    }

}
