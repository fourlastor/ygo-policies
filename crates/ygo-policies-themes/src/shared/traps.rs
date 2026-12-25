//! Traps that many themes share.
//!
//! A Trap is one card: it is spent for what it takes from them or saves us,
//! and not for what battle, or another card of ours, does for nothing. That
//! is asked of the duel at each window ([`Attack`], [`taken`], [`given`]), in
//! the scores of the staples (`ygo_policies::staples`), so that of several
//! answers offered the right one goes: about 100 for a Summon, 60 to 90 for
//! an attack, less for what could as well wait.
use ygo_policies::agent::{self, Hostile, Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, effect_categories as cat, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::model::{CardRef, CardView, ChainLink, Choice, ChoiceKind, DecisionKind, Location, Phase};
use ygo_policies::{knowledge, staples, tactics};

// Attacks.
const WIDESPREAD_RUIN: u32 = 77754944;
const KUNAI_WITH_CHAIN: u32 = 37390589;
const NIGHTMARE_WHEEL: u32 = 54704216;
const SHADOW_SPELL: u32 = 29267084;
const SPELLBINDING_CIRCLE: u32 = 18807108;
const HALLOWED_LIFE_BARRIER: u32 = 88789641;
const JUSTI_BREAK: u32 = 62271284;
const RADIANT_MIRROR_FORCE: u32 = 21481146;
const DARK_MIRROR_FORCE: u32 = 20522190;
const WALL_OF_THORNS: u32 = 2779999;
const WINDSTORM_OF_ETAQUA: u32 = 59744639;
const ZERO_GRAVITY: u32 = 83133491;
const NO_ENTRY: u32 = 60306104;
const DESERT_SUNLIGHT: u32 = 93747864;
const MIRROR_WALL: u32 = 22359980;
const MAGICAL_ARM_SHIELD: u32 = 96008713;
const DIMENSION_WALL: u32 = 67095270;
const CHAOS_BURST: u32 = 4923662;
const MAGICAL_HATS: u32 = 81210420;
const POWER_FRAME: u32 = 53656677;
const SYNCHRO_DEFLECTOR: u32 = 24545464;
const HATE_BUSTER: u32 = 93895605;
const CROSS_COUNTER: u32 = 37083210;
const STAUNCH_DEFENDER: u32 = 92854392;
const THUNDER_OF_RULER: u32 = 91781589;
const BATTLE_MANIA: u32 = 31245780;
// ATK for a battle of ours.
const BLAST_WITH_CHAIN: u32 = 98239899;
const SKILL_SUCCESSOR: u32 = 73729209;
const RARE_METALMORPH: u32 = 12503902;
const HORN_OF_THE_PHANTOM_BEAST: u32 = 21350571;
const BARK_OF_DARK_RULER: u32 = 41925941;
const SECRETS_OF_THE_GALLANT: u32 = 95096437;
const REINFORCEMENTS: u32 = 17814387;
const ROYAL_DECREE: u32 = 51452091;
const TUTAN_MASK: u32 = 3149764;
/// In the Graveyard a Gemini Monster is a Normal Monster.
const NORMAL_WHEN_BURIED: u32 = types::NORMAL | types::GEMINI;
const PRIDEFUL_ROAR: u32 = 66518841;
// Losses of ours.
const MICHIZURE: u32 = 37580756;
const TRANSPORTER: u32 = 36261276;
const CHTHONIAN_BLAST: u32 = 18271561;
const TELEPATHIC_POWER: u32 = 23323812;
const ALIEN_BRAIN: u32 = 17490535;
const AOI: u32 = 6540606;
const MIYABI: u32 = 79333300;
const KURENAI: u32 = 42945701;
const KUROGANE: u32 = 70156997;
const GREED: u32 = 38167722;
const ERADICATOR_EPIDEMIC_VIRUS: u32 = 54974237;
const DECK_DEVASTATION_VIRUS: u32 = 35027493;
// Sweeps.
const PROOF_OF_POWERLESSNESS: u32 = 11373345;
const NEEDLE_CEILING: u32 = 38411870;
const TRAGEDY: u32 = 35686187;
const BURST_BREATH: u32 = 80163754;
// What helps from the moment it is up, or could be done at any time.
const ROBBIN_GOBLIN: u32 = 88279736;
const HARD_SELLIN_GOBLIN: u32 = 68875140;
const SOLEMN_WISHES: u32 = 35346968;
const DRAGONS_RAGE: u32 = 54178050;
const BACKFIRE: u32 = 82705573;
const IMPERIAL_CUSTOM: u32 = 9995766;
const ULTIMATE_OFFERING: u32 = 80604091;
const NEEDLEBUG_NEST: u32 = 84968490;
const ROCK_BOMBARDMENT: u32 = 20781762;
const COMMON_CHARITY: u32 = 40465719;
const HERO_BLAST: u32 = 37412656;
const LAIR_WIRE: u32 = 81128478;
const HIDDEN_SOLDIERS: u32 = 2047519;
const STARLIGHT_ROAD: u32 = 58120309;
const WICKED_REBIRTH: u32 = 23440062;
const BIRTHRIGHT: u32 = 35539880;
const LIMIT_REVERSE: u32 = 27551;
const MIRACLES_WAKE: u32 = 21636650;
const HERO_SIGNAL: u32 = 22020907;
const DRASTIC_DROP_OFF: u32 = 4440873;
const DESPERATE_TAG: u32 = 34149830;
const ATTACK_AND_RECEIVE: u32 = 63689843;
const DESTRUCTION_RING: u32 = 21219755;
const DD_TRAP_HOLE: u32 = 5606466;
const RIVALRY_OF_WARLORDS: u32 = 90846359;
const RETURN_FROM_THE_DIFFERENT_DIMENSION: u32 = 27174286;
const GOOD_GOBLIN_HOUSEKEEPING: u32 = 9744376;
const RED_SCREEN: u32 = 18634367;
// Activations of theirs.
const DARK_BRIBE: u32 = 77538567;
const TRAP_JAMMER: u32 = 19252988;
const TRAP_STUN: u32 = 59616123;
const DESTRUCTION_JAMMER: u32 = 98956134;
const DIVINE_WRATH: u32 = 49010598;
const DARK_ILLUSION: u32 = 5562461;
const CURSE_OF_ROYAL: u32 = 2926176;
const JUDGMENT_OF_ANUBIS: u32 = 55256016;
const OVERWHELM: u32 = 20140382;
const MALFUNCTION: u32 = 6137095;
const SPELL_SHIELD_TYPE_8: u32 = 38275183;
// Summons of theirs.
const FORCED_BACK: u32 = 43340443;
const HORN_OF_HEAVEN: u32 = 98069388;
const ADHESION_TRAP_HOLE: u32 = 62325062;
const POLLINOSIS: u32 = 91078716;

/// It attacks from Defense Position.
const TOTAL_DEFENSE_SHOGUN: u32 = 75372290;

/// Shields that already cover us for the rest of a turn of theirs: Waboku,
/// Threatening Roar, Swift Scarecrow, Battle Fader, and the Barrier here.
const SHIELDS: &[u32] = &[12607053, 36361633, 18964575, 19665973, HALLOWED_LIFE_BARRIER];

/// Answers that stop one attacker, the staples' and those here.
const ONE_ATTACKER: &[u32] = &[
    staples::DIMENSIONAL_PRISON,
    staples::SAKURETSU_ARMOR,
    staples::BOOK_OF_MOON,
    staples::COMPULSORY_EVACUATION_DEVICE,
    staples::ENEMY_CONTROLLER,
    staples::MAGIC_CYLINDER,
    staples::DRAINING_SHIELD,
    WIDESPREAD_RUIN,
    KUNAI_WITH_CHAIN,
    NIGHTMARE_WHEEL,
    SHADOW_SPELL,
    SPELLBINDING_CIRCLE,
];

/// Every answer to an attack: none is spent on one that is stopped already.
const ATTACK_ANSWERS: &[u32] = &[
    staples::MIRROR_FORCE,
    staples::WABOKU,
    staples::NEGATE_ATTACK,
    HALLOWED_LIFE_BARRIER,
    JUSTI_BREAK,
    RADIANT_MIRROR_FORCE,
    DARK_MIRROR_FORCE,
    WALL_OF_THORNS,
    WINDSTORM_OF_ETAQUA,
    ZERO_GRAVITY,
    NO_ENTRY,
    MIRROR_WALL,
    MAGICAL_ARM_SHIELD,
    DIMENSION_WALL,
    CHAOS_BURST,
    MAGICAL_HATS,
    POWER_FRAME,
    SYNCHRO_DEFLECTOR,
    HATE_BUSTER,
    AOI,
    KURENAI,
    KUROGANE,
    MIYABI,
    GREED,
    TRANSPORTER,
];

/// Traps that hold the attacker they are used on, and stay.
const HOLDERS: &[u32] = &[NIGHTMARE_WHEEL, SHADOW_SPELL, SPELLBINDING_CIRCLE];

/// The pool's cards that negate an attack, whatever their kind.
const NEGATORS: &[u32] = &[
    4906301, 7617253, 8279188, 10759529, 14315573, 18964575, 22201234, 22858242, 22991179, 24545464, 24673894, 24696097, 25866285, 29590905, 42110434, 43250041, 44676200, 49833312,
    50604950, 53656677, 56051648, 59575539, 62279055, 64268668, 72885174, 77972406, 78422252, 82340056, 89493368, 92720564, 92890308, 93599951, 94804055, 94845226, 97489701, 98427577,
];

/// What an effect does to the card it is used on when it takes it from us.
const TAKES: u64 = cat::DESTROY | cat::REMOVE | cat::TO_DECK | cat::TO_GRAVE | cat::CONTROL;

#[derive(Clone, Default)]
pub struct Traps {
    /// Attacks a card that stays was used on: the turn, the attacker, and our
    /// card. The attack is stopped, but its windows stay open.
    held: Vec<(u32, CardRef, CardRef)>,
    /// The last attack of theirs we were asked about: the turn, the attacker,
    /// and how many effects we had activated that turn when it came.
    seen: Option<(u32, CardRef, usize)>,
}

/// The layer as it is stacked: with nothing done yet.
#[allow(non_upper_case_globals)]
pub const Traps: Traps = Traps { held: Vec::new(), seen: None };

/// What a card of ours is worth, or a card of theirs would be to us.
fn worth(ctx: &Ctx, card: &CardView) -> i32 {
    agent::value(&Traps, ctx, None, Some(card))
}

/// An attack of theirs, and what it would do.
struct Attack<'a> {
    attacker: &'a CardView,
    target: Option<&'a CardView>,
    /// It costs us a monster or many Life Points.
    hurts: bool,
    /// The worth of the monster of ours it takes.
    lost: i32,
    /// The attacker goes with it: a man for a man.
    even: bool,
    /// Their attacks may end the duel, or nearly.
    stake: bool,
}

impl<'a> Attack<'a> {
    fn of(t: &Turn<'a>) -> Option<Self> {
        let ctx = t.ctx;
        let (attacker, target) = ctx.incoming_attack()?;
        let hurts = ctx.attack_hurts(attacker, target);
        let lost = target.filter(|_| hurts).map_or(0, |c| worth(&ctx, c));
        let even = target.map_or(false, |c| !matches!(tactics::default_outcome(&ctx, attacker, c, 0), Outcome::Win { .. }));
        Some(Attack { attacker, target, hurts, lost, even, stake: staples::at_stake(&ctx, Some(attacker)) })
    }

    /// Stopping it is worth one card.
    fn worth_a_card(&self, ctx: &Ctx) -> bool {
        let threat = ctx.threat(self.attacker);
        self.hurts && (self.stake || if self.even { self.lost - threat >= 800 } else { self.lost >= 1500 || threat >= 1500 })
    }

    /// The Life Points it takes.
    fn damage(&self) -> i32 {
        match self.target {
            None => self.attacker.attack,
            Some(c) if c.position.attack => self.attacker.attack - c.attack,
            Some(_) => 0,
        }
    }

    /// Stronger monsters of theirs can still attack this turn, as many as we
    /// have answers for one attacker: this attack is let through, unless it
    /// ends the duel.
    fn let_through(&self, t: &Turn, code: u32) -> bool {
        let ctx = t.ctx;
        if self.damage() >= ctx.my_lp() {
            return false;
        }
        let answers = t.choices().filter(|(_, c)| c.kind == ChoiceKind::Activate && c.code().map_or(false, |k| ONE_ATTACKER.contains(&ctx.canonical(k)))).count();
        let stronger = attackers(&ctx).into_iter().filter(|c| c.at != self.attacker.at && c.attack > self.attacker.attack && ctx.reaches(c, code, true, false)).count();
        stronger >= answers.max(1)
    }
}

/// Their monsters that can still attack this turn.
fn attackers<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack && ctx.can_attack(c)).collect()
}

/// The two monsters in battle: ours, and theirs.
fn battle<'a>(ctx: &Ctx<'a>) -> Option<(&'a CardView, &'a CardView)> {
    let (attacker, target) = (ctx.battle_attacker()?, ctx.battle_target()?);
    Some(if attacker.at.controller == ctx.me { (attacker, target) } else { (target, attacker) })
}

/// Our monster in battle, when this much more ATK makes it the winner, or
/// its attack the last.
fn turned_by<'a>(ctx: &Ctx<'a>, more: i32) -> Option<&'a CardView> {
    let ends = |c: &CardView| ctx.battle_target().is_none() && c.attack < ctx.opp_lp() && c.attack + more >= ctx.opp_lp();
    if let Some(ours) = ctx.battle_attacker().filter(|c| c.at.controller == ctx.me && ends(c)) {
        return Some(ours);
    }
    let (ours, theirs) = battle(ctx)?;
    if !ours.position.face_up || !ours.position.attack || !theirs.position.face_up {
        return None;
    }
    let we_attack = ctx.battle_attacker().map_or(false, |a| a.at == ours.at);
    let wins = |ours: &CardView| {
        if we_attack {
            matches!(tactics::default_outcome(ctx, ours, theirs, 0), Outcome::Win { .. })
        } else {
            tactics::default_outcome(ctx, theirs, ours, 0) == Outcome::Lose
        }
    };
    (!wins(ours) && wins(&CardView { attack: ours.attack + more, ..ours.clone() })).then_some(ours)
}

/// A chain link of theirs is on top, or their action opened this window.
fn hostile<'a>(t: &Turn<'a>) -> Option<&'a ChainLink> {
    match t.hostile_top() {
        Hostile::Link(link) => Some(link),
        _ => None,
    }
}

fn categories(ctx: &Ctx, code: u32) -> u64 {
    ctx.db.effects(code).iter().fold(0, |all, effect| all | effect.category)
}

/// What this link of theirs would take from us, in the worth of our cards.
/// `spent`: the card we would answer with, gone either way.
fn taken(t: &Turn, link: &ChainLink, spent: Option<CardRef>) -> i32 {
    let ctx = t.ctx;
    let code = ctx.canonical(link.code);
    let kinds = ctx.kind_of(code);
    let hit = |pred: &dyn Fn(&CardView) -> bool| -> Vec<&CardView> { ctx.monsters(ctx.me).into_iter().filter(|c| pred(c) && ctx.reached_by(c, ctx.opp, kinds, false, true)).collect() };
    let total = |cards: Vec<&CardView>| -> i32 { cards.into_iter().map(|c| worth(&ctx, c)).sum() };
    let up = |c: &CardView| c.position.face_up;
    match code {
        staples::DARK_HOLE | staples::TORRENTIAL_TRIBUTE => return total(hit(&|_| true)) - ctx.field_strength(ctx.opp),
        staples::RAIGEKI => return total(hit(&|_| true)),
        staples::MIRROR_FORCE => return total(hit(&|c| c.position.attack)),
        staples::HEAVY_STORM => {
            let ours = total(ctx.spell_traps(ctx.me).into_iter().filter(|c| Some(c.at) != spent).collect());
            return ours - ctx.spell_traps(ctx.opp).into_iter().filter(|c| c.at != link.source).map(|c| ctx.threat(c)).sum::<i32>();
        }
        staples::SMASHING_GROUND => return hit(&up).into_iter().max_by_key(|c| c.defense).map_or(0, |c| worth(&ctx, c)),
        staples::BOTTOMLESS_TRAP_HOLE | staples::TRAP_HOLE => {
            let summoned = ctx.obs.event_cards.iter().filter(|(at, _)| at.controller == ctx.me).filter_map(|(at, _)| ctx.card(*at));
            return total(summoned.filter(|c| ctx.reached_by(c, ctx.opp, kinds, false, true)).collect());
        }
        _ => {}
    }
    let does = categories(&ctx, code);
    let destroys = does & cat::DESTROY != 0;
    let aimed: Vec<&CardView> = link
        .targets
        .iter()
        .filter(|at| at.controller == ctx.me && at.location.is_field() && Some(**at) != spent)
        .filter_map(|at| ctx.card(*at))
        .filter(|c| ctx.reached_by(c, ctx.opp, kinds, true, destroys))
        .collect();
    if does & TAKES != 0 {
        if !link.targets.is_empty() {
            return total(aimed);
        }
        // It takes without aiming: one at least, and the best is not safe.
        let attacking = ctx.battle_attacker().filter(|a| a.at.controller == ctx.me);
        return attacking.or_else(|| hit(&|_| true).into_iter().max_by_key(|c| worth(&ctx, c))).map_or(0, |c| worth(&ctx, c));
    }
    // Back to the hand: the Extra Deck's monsters are lost.
    if does & cat::TO_HAND != 0 {
        return total(aimed.into_iter().filter(|c| ctx.view_data(c).is_extra()).collect());
    }
    0
}

/// What this Spell or Trap of theirs gives them.
fn given(ctx: &Ctx, link: &ChainLink) -> i32 {
    let code = ctx.canonical(link.code);
    let does = categories(ctx, code);
    let summons = if does & cat::SPECIAL_SUMMON != 0 {
        let from_grave = link.targets.iter().filter_map(|at| ctx.card(*at)).map(|c| ctx.view_data(c).attack).max();
        from_grave.unwrap_or(1900)
    } else {
        0
    };
    let draws = if does & cat::DRAW != 0 { 1200 } else { 0 };
    summons.max(draws).max(knowledge::owner_worth(code))
}

/// Our attack ends the duel if nothing stops it: whatever they answer with
/// is worth a card.
fn winning(ctx: &Ctx) -> bool {
    let Some(attacker) = ctx.battle_attacker().filter(|a| a.at.controller == ctx.me) else { return false };
    let through = match ctx.battle_target() {
        None => attacker.attack,
        Some(c) if c.position.face_up && c.position.attack => attacker.attack - c.attack,
        Some(_) => 0,
    };
    let open = ctx.battle_target().is_none() && ctx.monsters(ctx.opp).is_empty();
    let more: i32 = ctx.monsters(ctx.me).iter().filter(|c| open && c.at != attacker.at && ctx.can_attack(c)).map(|c| c.attack.max(0)).sum();
    through + more >= ctx.opp_lp()
}

/// The strongest monster of theirs in Attack Position goes, whoever attacks.
fn widespread_ruin(t: &Turn) -> Response {
    let ctx = t.ctx;
    let Some(attack) = Attack::of(t) else { return Response::no() };
    let standing: Vec<_> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.position.attack).collect();
    let most = standing.iter().map(|c| c.attack).max().unwrap_or(0);
    // Between equals the pick is ours: the attacker, or the dearer one.
    let hit = standing.into_iter().filter(|c| c.attack == most && ctx.reaches(c, WIDESPREAD_RUIN, false, true)).max_by_key(|c| (c.at == attack.attacker.at, ctx.sweep_worth(c)));
    let Some(hit) = hit else { return Response::no() };
    let stops = hit.at == attack.attacker.at;
    // It has still to attack: then the card stops that as well.
    if !stops && !attack.stake && ctx.can_attack(hit) {
        return Response::no();
    }
    let dear = ctx.sweep_worth(hit) >= 1900 && !staples::battle_takes(t, hit);
    if dear || attack.stake || stops && attack.worth_a_card(&ctx) {
        Response::targeting(76.0, vec![hit.at])
    } else {
        Response::no()
    }
}

/// Kunai with Chain's effects, as its script numbers them.
const TURNS_ATTACKER: u64 = 1;
const ARMS_OURS: u64 = 2;
const BOTH: u64 = 3;

/// What Kunai with Chain does best now: it stays on the monster it arms, so
/// it is not kept for a dear attacker as a card that is spent would be.
fn kunai(t: &Turn) -> Option<(u64, Response)> {
    let ctx = t.ctx;
    if let Some(ours) = turned_by(&ctx, 500) {
        return Some((ARMS_OURS, Response::targeting(84.0, vec![ours.at])));
    }
    let attack = Attack::of(t)?;
    let attacker = attack.attacker;
    if !attack.hurts || !attacker.position.attack || !ctx.reaches(attacker, KUNAI_WITH_CHAIN, true, false) || attack.let_through(t, KUNAI_WITH_CHAIN) {
        return None;
    }
    let armed = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).max_by_key(|c| (c.position.attack, c.attack));
    Some(match armed {
        Some(ours) => (BOTH, Response::targeting(62.0, vec![attacker.at, ours.at])),
        None if attack.worth_a_card(&ctx) => (TURNS_ATTACKER, Response::targeting(62.0, vec![attacker.at])),
        None => return None,
    })
}

/// Traps that stay and hold one monster of theirs where it is.
fn holder(t: &Turn, code: u32, score: f64) -> Response {
    let ctx = t.ctx;
    // Shadow Spell also takes 700 ATK: our battle is won.
    if code == SHADOW_SPELL {
        if let Some((_, theirs)) = battle(&ctx).filter(|(_, theirs)| theirs.position.attack && ctx.reaches(theirs, code, true, false)) {
            if turned_by(&ctx, 700).is_some() {
                return Response::targeting(75.0, vec![theirs.at]);
            }
        }
    }
    if let Some(attack) = Attack::of(t) {
        let reached = ctx.reaches(attack.attacker, code, true, false);
        return if reached && attack.worth_a_card(&ctx) && !attack.let_through(t, code) { Response::targeting(score, vec![attack.attacker.at]) } else { Response::no() };
    }
    // Nothing attacks: at the end of their turn it holds the monster that
    // battle does not take from them, and the Wheel's damage begins.
    let ending = !ctx.my_turn() && ctx.phase() == Some(Phase::End) && ctx.obs.chain.is_empty();
    if ending && code == NIGHTMARE_WHEEL {
        let held = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.attack >= 1500 && ctx.reaches(c, code, true, false) && !staples::battle_takes(t, c)).max_by_key(|c| c.attack);
        if let Some(c) = held {
            return Response::targeting(24.0, vec![c.at]);
        }
    }
    Response::no()
}

/// Hallowed Life Barrier is a Waboku that costs one more card: for the duel,
/// for a dear monster, or for several attacks at once.
fn life_barrier(t: &Turn) -> Response {
    let ctx = t.ctx;
    let Some(attack) = Attack::of(t).filter(|a| a.hurts) else { return Response::no() };
    if t.memory.activated.iter().any(|k| SHIELDS.contains(&ctx.canonical(*k))) {
        return Response::no();
    }
    let more = attackers(&ctx).into_iter().filter(|c| c.at != attack.attacker.at).count();
    if attack.stake || attack.lost >= 2300 || more > 0 && attack.lost + attack.damage() >= 2000 {
        Response::new(44.0 + 10.0 * more as f64)
    } else {
        Response::no()
    }
}

/// Justi-Break leaves only the face-up Normal Monsters in Attack Position,
/// on both sides.
fn justi_break(t: &Turn) -> Response {
    let ctx = t.ctx;
    let Some(attack) = Attack::of(t) else { return Response::no() };
    let goes = |c: &&CardView| !(c.position.face_up && c.position.attack && ctx.view_data(c).is(types::NORMAL)) && ctx.reached_by(c, ctx.me, knowledge::kind::TRAP, false, true);
    let theirs: Vec<_> = ctx.monsters(ctx.opp).into_iter().filter(goes).collect();
    let gain = theirs.iter().map(|c| ctx.sweep_worth(c)).sum::<i32>() - ctx.monsters(ctx.me).into_iter().filter(goes).map(|c| worth(&ctx, c)).sum::<i32>();
    let stops = theirs.iter().any(|c| c.at == attack.attacker.at);
    if gain >= 2500 || gain > 0 && stops && attack.worth_a_card(&ctx) {
        Response::new(50.0 + 20.0 * theirs.len() as f64)
    } else {
        Response::no()
    }
}

/// Their best monster that the card would destroy, when battle does not take
/// it for nothing.
fn worth_destroying<'a>(t: &Turn<'a>, code: u32) -> Option<&'a CardView> {
    let ctx = t.ctx;
    let stake = staples::at_stake(&ctx, None);
    let best = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, code, true, true)).max_by_key(|c| (stake && ctx.can_attack(c), ctx.threat(c)))?;
    let threat = ctx.threat(best);
    (stake || threat >= 2300 || threat >= 1400 && !staples::battle_takes(t, best)).then_some(best)
}

/// The monster of ours that this link of theirs is about to take.
fn doomed_by<'a>(ctx: &Ctx<'a>, link: &ChainLink) -> Vec<&'a CardView> {
    let takes = categories(ctx, ctx.canonical(link.code)) & (TAKES | cat::TO_HAND) != 0;
    ctx.monsters(ctx.me).into_iter().filter(|c| staples::doomed(ctx, link, c.at) || takes && link.targets.contains(&c.at)).collect()
}

/// Interdimensional Matter Transporter saves a monster of ours that is about
/// to be lost, and does nothing else.
fn transporter(t: &Turn) -> Response {
    let ctx = t.ctx;
    let saved = |cards: Vec<&CardView>, least: i32| {
        cards.into_iter().filter(|c| c.position.face_up && !ctx.view_data(c).is(types::TOKEN) && worth(&ctx, c) >= least).max_by_key(|c| worth(&ctx, c)).map(|c| c.at)
    };
    if let Some(link) = hostile(t) {
        return saved(doomed_by(&ctx, link), 1500).map_or(Response::no(), |at| Response::targeting(81.0, vec![at]));
    }
    // Out of an attack, when we can take the attacks that follow.
    let safe = ctx.my_lp() - ctx.opp_attack_potential() >= 2000;
    match Attack::of(t) {
        Some(Attack { target: Some(ours), hurts: true, .. }) if safe && ctx.monsters(ctx.me).len() > 1 || ctx.my_lp() >= 6000 => saved(vec![ours], 2000).map_or(Response::no(), |at| Response::targeting(56.0, vec![at])),
        _ => Response::no(),
    }
}

/// Counter Traps, and Trap Stun: spent on what takes a good card from us,
/// gives them one, or stands between us and the duel. Never on a link of ours.
fn counter(t: &Turn, code: u32, at: CardRef) -> Response {
    let ctx = t.ctx;
    let Some(link) = hostile(t) else { return Response::no() };
    let theirs = ctx.data(ctx.canonical(link.code));
    let taken = taken(t, link, Some(at));
    let given = given(&ctx, link);
    let winning = winning(&ctx);
    let source = ctx.card(link.source).filter(|c| c.at.location == Location::MonsterZone && c.position.face_up).map_or(0, |c| ctx.threat(c));
    let (pays, score) = match code {
        // They draw a card for it: only what is worth two.
        DARK_BRIBE => (taken >= 1700 || given >= 1900, 84.0),
        TRAP_JAMMER => (taken >= 1000 || given >= 1000, 92.0),
        TRAP_STUN => (theirs.is_trap() && !theirs.is(types::COUNTER) && taken >= 1000, 86.0),
        MALFUNCTION => (taken >= 1500, 76.0),
        OVERWHELM => (taken >= 1000 || source >= 1500 || given >= 1500, 91.0),
        SPELL_SHIELD_TYPE_8 => (taken >= 1000 && link.targets.len() == 1 || taken >= 2500, 83.0),
        // These cost a card of the hand besides.
        DESTRUCTION_JAMMER => (taken >= 1900, 83.0),
        DIVINE_WRATH => (taken >= 1700 || source >= 1900, 83.0),
        JUDGMENT_OF_ANUBIS => (true, 93.0),
        DARK_ILLUSION | CURSE_OF_ROYAL => (true, 94.0),
        // The Plant it costs.
        POLLINOSIS => {
            let price = plant(&ctx);
            (taken >= price + 1000 || given >= price + 1200, 81.0)
        }
        _ => (false, 0.0),
    };
    if pays || winning && code != DIVINE_WRATH {
        Response::new(score)
    } else {
        Response::no()
    }
}

/// The cheapest Plant of ours, the price of Pollinosis.
fn plant(ctx: &Ctx) -> i32 {
    ctx.monsters(ctx.me).into_iter().filter(|c| ctx.view_data(c).race & races::PLANT != 0).map(|c| worth(ctx, c)).min().unwrap_or(0)
}

/// Answers to a Summon of theirs, made or being made.
fn answers_summon(t: &Turn, code: u32) -> Response {
    let ctx = t.ctx;
    if hostile(t).is_some() || t.own_top() {
        return Response::no();
    }
    let Some((card, summoned)) = staples::opponent_summoning(&ctx) else { return Response::no() };
    let data = ctx.data(summoned);
    let attack = card.attack.max(data.attack);
    let plain = data.is(types::NORMAL) && !data.is_tuner();
    let stake = staples::at_stake(&ctx, None);
    match code {
        // Back in the hand, with the Normal Summon of the turn, and what was
        // Tributed, gone.
        // A monster they flip would only be Set again.
        FORCED_BACK if stake || !data.is(types::FLIP) && (data.tributes() > 0 || attack >= 1700 || !plain) => Response::new(78.0),
        // It costs a monster of ours too.
        HORN_OF_HEAVEN | POLLINOSIS => {
            let price = if code == POLLINOSIS { plant(&ctx) } else { ctx.monsters(ctx.me).into_iter().map(|c| worth(&ctx, c)).min().unwrap_or(0) };
            let theirs = attack.max(if data.is_extra() { 2300 } else { 0 });
            // It is of no use against the Summon when the others end the duel
            // over the monster it costs.
            let others = ctx.opp_attack_potential() - if card.position.attack { card.attack } else { 0 };
            let saves = stake && attack >= 1500 && others < ctx.my_lp();
            if theirs >= 1900 && theirs >= price + 700 || saves { Response::new(78.0) } else { Response::no() }
        }
        ADHESION_TRAP_HOLE if attack >= 1700 && ctx.reaches(card, code, false, false) && (stake || !staples::battle_takes(t, card)) => Response::new(72.0),
        _ => Response::no(),
    }
}

/// More answers to an attack: `None` for a card that is not one of them.
fn attack_answer(t: &Turn, code: u32) -> Option<Response> {
    let ctx = t.ctx;
    let trap = knowledge::kind::TRAP;
    let theirs = |pred: &dyn Fn(&CardView) -> bool| -> Vec<&CardView> { ctx.monsters(ctx.opp).into_iter().filter(|c| pred(c) && ctx.reached_by(c, ctx.me, trap, false, true)).collect() };
    let total = |cards: &[&CardView]| -> i32 { cards.iter().map(|c| ctx.sweep_worth(c)).sum() };
    let attack = Attack::of(t);
    // What the card does is measured in the cards of theirs it takes.
    let swept: Option<Vec<&CardView>> = match code {
        RADIANT_MIRROR_FORCE | WALL_OF_THORNS => Some(theirs(&|c| c.position.attack)),
        DARK_MIRROR_FORCE => Some(theirs(&|c| !c.position.attack)),
        _ => None,
    };
    if let Some(swept) = swept {
        let Some(attack) = attack else { return Some(Response::no()) };
        let stops = swept.iter().any(|c| c.at == attack.attacker.at);
        let pays = total(&swept) >= 2300 || stops && attack.worth_a_card(&ctx);
        return Some(if pays { Response::new(50.0 + 20.0 * swept.len() as f64) } else { Response::no() });
    }
    if code == STAUNCH_DEFENDER {
        return Some(staunch(t));
    }
    if !matches!(
        code,
        WINDSTORM_OF_ETAQUA | ZERO_GRAVITY | NO_ENTRY | DESERT_SUNLIGHT | MIRROR_WALL | MAGICAL_ARM_SHIELD | DIMENSION_WALL | CHAOS_BURST | MAGICAL_HATS | POWER_FRAME | SYNCHRO_DEFLECTOR | HATE_BUSTER | CROSS_COUNTER
    ) {
        return None;
    }
    let Some(attack) = attack else { return Some(Response::no()) };
    let attacker = attack.attacker;
    let pays = attack.worth_a_card(&ctx);
    let more = attackers(&ctx).into_iter().filter(|c| c.at != attacker.at).count() as f64;
    let yes = |score: f64, when: bool| if when { Response::new(score) } else { Response::no() };
    Some(match code {
        // All of them turned: the attacks of a whole turn.
        WINDSTORM_OF_ETAQUA | NO_ENTRY => yes(56.0 + 8.0 * more, pays && attacker.position.attack),
        ZERO_GRAVITY => yes(54.0 + 8.0 * more, pays && attacker.position.attack),
        DESERT_SUNLIGHT => {
            let holds = attack.target.map_or(false, |c| c.position.attack && ctx.view_data(c).defense >= attacker.attack);
            yes(57.0, attack.hurts && holds)
        }
        // Halved, the attacker loses the battle it chose, or does little.
        MIRROR_WALL => yes(74.0, pays),
        // Another of theirs stands in for ours; the one that beats the
        // attacker, or the dearest.
        MAGICAL_ARM_SHIELD => {
            let shields = ctx.monsters(ctx.opp).into_iter().filter(|c| c.at != attacker.at && c.position.face_up && ctx.reaches(c, code, true, false));
            shields.max_by_key(|c| (ctx.battle_stat(c) >= attacker.attack, ctx.threat(c))).filter(|c| pays || ctx.threat(c) >= 1500).map_or(Response::no(), |c| Response::targeting(82.0, vec![c.at]))
        }
        DIMENSION_WALL => yes(if attack.damage() >= ctx.opp_lp() { 99.0 } else { 80.0 }, attack.damage() >= 1900 || attack.damage() >= ctx.my_lp() || attack.damage() >= ctx.opp_lp()),
        // Its price is the monster under attack, lost anyway.
        CHAOS_BURST => {
            let price = attack.target.filter(|_| attack.hurts).or_else(|| ctx.monsters(ctx.me).into_iter().min_by_key(|c| worth(&ctx, c)));
            match price.filter(|c| ctx.reaches(attacker, code, true, true) && (attack.lost > 0 || attack.stake || worth(&ctx, c) + 500 <= ctx.threat(attacker))) {
                Some(c) => Response::targeting(77.0, vec![c.at]),
                None => Response::no(),
            }
        }
        // One in three finds the monster, and it is Set.
        MAGICAL_HATS => match attack.target.filter(|_| attack.hurts) {
            Some(c) => Response::targeting(58.0, vec![c.at]),
            None => Response::no(),
        },
        POWER_FRAME => yes(73.0, attack.hurts),
        SYNCHRO_DEFLECTOR => {
            let hit = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, code, true, true)).max_by_key(|c| ctx.threat(c));
            hit.map_or(Response::no(), |c| Response::targeting(86.0, vec![c.at]))
        }
        // Both go, and they take the attacker's ATK.
        HATE_BUSTER => yes(if attacker.attack >= ctx.opp_lp() { 99.0 } else { 78.0 }, attacker.attack >= ctx.opp_lp() || attack.hurts || ctx.threat(attacker) >= 1900),
        _ => yes(80.0, true),
    })
}

/// ATK a Set Trap of ours adds to this monster in the Damage Step.
fn boost(ctx: &Ctx, code: u32, card: &CardView) -> i32 {
    let race = ctx.view_data(card).race;
    match code {
        KUNAI_WITH_CHAIN | BLAST_WITH_CHAIN | REINFORCEMENTS => 500,
        SKILL_SUCCESSOR => 400,
        RARE_METALMORPH if race & races::MACHINE != 0 => 500,
        HORN_OF_THE_PHANTOM_BEAST if race & (races::BEAST | races::BEAST_WARRIOR) != 0 => 800,
        // As many Life Points, in hundreds: some to spare are kept.
        BARK_OF_DARK_RULER if race & races::FIEND != 0 => (ctx.my_lp() - 2000).clamp(0, 1500) / 100 * 100,
        _ => 0,
    }
}

/// The card is used on our monster in battle when its ATK decides it. Those
/// that stay on the monster are also worth it for a blow at the player.
fn boosts(t: &Turn, code: u32, amount: impl Fn(&CardView) -> i32) -> Response {
    let ctx = t.ctx;
    let ours = battle(&ctx).map(|(ours, _)| ours).or_else(|| ctx.battle_attacker().filter(|c| c.at.controller == ctx.me));
    let Some(ours) = ours else { return Response::no() };
    let more = amount(ours);
    if more > 0 && turned_by(&ctx, more).is_some() {
        return Response::targeting(74.0, vec![ours.at]);
    }
    let stays = matches!(code, RARE_METALMORPH | BLAST_WITH_CHAIN | HORN_OF_THE_PHANTOM_BEAST);
    let direct = ctx.battle_target().is_none() && ctx.battle_attacker().map_or(false, |a| a.at == ours.at);
    if stays && more > 0 && direct && ctx.obs.chain.is_empty() { Response::targeting(36.0, vec![ours.at]) } else { Response::no() }
}

/// Staunch Defender sends all of their attackers at one monster of ours: for
/// one that every attacker to come loses to.
fn staunch(t: &Turn) -> Response {
    let ctx = t.ctx;
    let Some(attack) = Attack::of(t) else { return Response::no() };
    let more: Vec<&CardView> = attackers(&ctx).into_iter().filter(|c| c.at != attack.attacker.at).collect();
    let most = more.iter().map(|c| c.attack).max().unwrap_or(i32::MAX);
    match ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.battle_stat(c) > most).max_by_key(|c| ctx.battle_stat(c)) {
        Some(wall) => Response::targeting(60.0, vec![wall.at]),
        None => Response::no(),
    }
}

/// Burst Breath: a Dragon of ours for every face-up monster with no more DEF
/// than its ATK.
fn burst_breath(t: &Turn) -> Response {
    let ctx = t.ctx;
    let trap = knowledge::kind::TRAP;
    let doomed = hostile(t).map_or(Vec::new(), |link| doomed_by(&ctx, link));
    let gain = |dragon: &CardView| {
        let hit = |c: &&CardView| c.position.face_up && c.at != dragon.at && ctx.view_data(c).defense <= dragon.attack && ctx.reached_by(c, ctx.me, trap, false, true);
        let price = if doomed.iter().any(|c| c.at == dragon.at) { 0 } else { worth(&ctx, dragon) };
        ctx.monsters(ctx.opp).into_iter().filter(hit).map(|c| ctx.sweep_worth(c)).sum::<i32>() - ctx.monsters(ctx.me).into_iter().filter(hit).map(|c| worth(&ctx, c)).sum::<i32>() - price
    };
    let dragons = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.view_data(c).race & races::DRAGON != 0);
    match dragons.map(|c| (gain(c), c)).max_by_key(|(gain, _)| *gain).filter(|(gain, _)| *gain >= 1400) {
        Some((_, c)) => Response::targeting(83.0, vec![c.at]),
        None => Response::no(),
    }
}

/// Our Set card is about to be destroyed: what it does now, when that is
/// worth anything at all.
fn use_or_lose(t: &Turn, code: u32) -> Option<Response> {
    let ctx = t.ctx;
    let cheapest = |attribute: u32| ctx.monsters(ctx.me).into_iter().filter(|c| ctx.view_data(c).attribute & attribute != 0).map(|c| (worth(&ctx, c), c)).min_by_key(|(price, _)| *price);
    let aim = || ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, code, true, false)).max_by_key(|c| ctx.threat(c));
    match code {
        ROCK_BOMBARDMENT => Some(Response::new(35.0)),
        NEEDLEBUG_NEST if ctx.deck_size(ctx.me) >= 15 => Some(Response::new(35.0)),
        HERO_BLAST => Some(Response::new(35.0)),
        LAIR_WIRE => ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, code, true, true)).max_by_key(|c| ctx.threat(c)).map(|c| Response::targeting(64.0, vec![c.at])),
        MIYABI => cheapest(attributes::WIND).zip(aim()).filter(|((price, _), best)| ctx.threat(best) >= price + 200).map(|((_, c), best)| Response::targeting(64.0, vec![c.at, best.at])),
        GREED => cheapest(attributes::DARK).filter(|(price, _)| *price <= 1800).map(|(_, c)| Response::targeting(50.0, vec![c.at])),
        _ => None,
    }
}

/// Our monster of this kind that is about to be lost: to Tribute it costs
/// nothing more.
fn going<'a>(t: &Turn<'a>, fits: &dyn Fn(&CardView) -> bool) -> Option<&'a CardView> {
    let ctx = t.ctx;
    let lost: Vec<&CardView> = match hostile(t) {
        Some(link) => doomed_by(&ctx, link),
        None => {
            // Out of an attack, this blow and those to come are at us; and
            // one that brings another when battle destroys it is not lost.
            let blows: i32 = attackers(&ctx).into_iter().map(|c| c.attack).sum();
            let attack = Attack::of(t).filter(|a| a.hurts && !a.even && blows.max(a.attacker.attack) + 1000 < ctx.my_lp());
            attack.and_then(|a| a.target.filter(|c| ctx.attack_meets(Some(a.attacker), c).facts.payoff == 0)).into_iter().collect()
        }
    };
    lost.into_iter().filter(|c| fits(c)).max_by_key(|c| worth(&ctx, c))
}

/// The end of their turn, with nothing happening: what waits for our turn.
fn closing(ctx: &Ctx) -> bool {
    !ctx.my_turn() && ctx.phase() == Some(Phase::End) && ctx.obs.chain.is_empty()
}

/// The Spiritual Arts pay with a monster: one that is lost anyway, or one
/// worth clearly less than what they bring.
fn spiritual_art(t: &Turn, code: u32) -> Response {
    let ctx = t.ctx;
    let attribute = match code {
        AOI => attributes::WATER,
        MIYABI => attributes::WIND,
        KURENAI => attributes::FIRE,
        KUROGANE => attributes::EARTH,
        _ => attributes::DARK,
    };
    let fits = |c: &CardView| ctx.view_data(c).attribute & attribute != 0;
    let going = going(t, &fits);
    let cheapest = ctx.monsters(ctx.me).into_iter().filter(|c| fits(c)).min_by_key(|c| worth(&ctx, c));
    let price = cheapest.map_or(i32::MAX / 2, |c| worth(&ctx, c));
    match code {
        KURENAI => {
            let burn = |c: &&CardView| ctx.view_data(c).attack;
            let hottest = ctx.monsters(ctx.me).into_iter().filter(|c| fits(c)).max_by_key(burn);
            match (hottest.filter(|c| burn(c) >= ctx.opp_lp()), going) {
                (Some(c), _) => Response::targeting(99.0, vec![c.at]),
                (_, Some(c)) if burn(&c) >= 1000 => Response::targeting(79.0, vec![c.at]),
                _ => Response::no(),
            }
        }
        MIYABI => {
            let cards = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, code, true, false));
            // The attacker rather than another as good: its blow would be at us.
            let blow = |c: &CardView| if ctx.incoming_attack().map_or(false, |(a, _)| a.at == c.at) { 1000 } else { 0 };
            let Some(best) = cards.max_by_key(|c| ctx.threat(c) + blow(c)) else { return Response::no() };
            let monster = best.at.location == Location::MonsterZone;
            match going {
                Some(c) => Response::targeting(79.0, vec![c.at, best.at]),
                None if ctx.threat(best) >= price + 900 && !(monster && staples::battle_takes(t, best)) => Response::targeting(64.0, cheapest.iter().map(|c| c.at).chain([best.at]).collect()),
                None => Response::no(),
            }
        }
        AOI => match going {
            Some(c) if ctx.hand_size(ctx.opp) > 0 => Response::targeting(79.0, vec![c.at]),
            _ if price <= 500 && ctx.hand_size(ctx.opp) > 0 && closing(&ctx) => Response::new(24.0),
            _ => Response::no(),
        },
        GREED => match going {
            Some(c) => Response::targeting(79.0, vec![c.at]),
            None if price <= 1000 && closing(&ctx) => Response::new(24.0),
            None => Response::no(),
        },
        _ => {
            let back = ctx.graveyard(ctx.me).into_iter().filter(|c| fits(c) && ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4).max_by_key(|c| ctx.view_data(c).attack);
            let Some(back) = back else { return Response::no() };
            match going {
                Some(c) => Response::targeting(79.0, vec![c.at, back.at]),
                None if ctx.view_data(back).attack >= price + 700 => Response::targeting(24.0, cheapest.iter().map(|c| c.at).chain([back.at]).collect()),
                None => Response::no(),
            }
        }
    }
}

/// The Viruses pay with a big DARK monster, for what they take from the hand
/// and the field of the other player.
fn virus(t: &Turn, code: u32) -> Response {
    let ctx = t.ctx;
    let least = if code == ERADICATOR_EPIDEMIC_VIRUS { 2500 } else { 2000 };
    let fits = |c: &CardView| ctx.view_data(c).attribute & attributes::DARK != 0 && c.attack >= least;
    let price = ctx.monsters(ctx.me).into_iter().filter(|c| fits(c)).min_by_key(|c| worth(&ctx, c));
    let Some(price) = price else { return Response::no() };
    let on_field: i32 = if code == ERADICATOR_EPIDEMIC_VIRUS {
        ctx.spell_traps(ctx.opp).iter().map(|c| ctx.threat(c) / 2).sum()
    } else {
        ctx.monsters(ctx.opp).iter().filter(|c| c.position.face_up && c.attack <= 1500).map(|c| ctx.sweep_worth(c).min(1500)).sum()
    };
    let takes = on_field + 350 * ctx.hand_size(ctx.opp) as i32;
    if let Some(c) = going(t, &fits).filter(|_| takes >= 700) {
        return Response::targeting(90.0, vec![c.at]);
    }
    if takes >= worth(&ctx, price) && t.ctx.obs.chain.is_empty() { Response::targeting(40.0, vec![price.at]) } else { Response::no() }
}

/// Sweeps of face-up monsters: what they take from them, less from us.
fn sweep(t: &Turn, code: u32) -> Response {
    let ctx = t.ctx;
    let trap = knowledge::kind::TRAP;
    let hit = |c: &&CardView| match code {
        PROOF_OF_POWERLESSNESS => c.position.face_up && c.level <= 5 && c.at.controller == ctx.opp,
        TRAGEDY => !c.position.attack && c.at.controller == ctx.opp,
        _ => c.position.face_up,
    } && ctx.reached_by(c, ctx.me, trap, false, true);
    let gain = ctx.monsters(ctx.opp).into_iter().filter(hit).map(|c| ctx.sweep_worth(c)).sum::<i32>() - ctx.monsters(ctx.me).into_iter().filter(hit).map(|c| worth(&ctx, c)).sum::<i32>();
    // Powerlessness costs our own attacks of the turn: it is for theirs.
    let time = code != PROOF_OF_POWERLESSNESS || !ctx.my_turn() && (ctx.incoming_attack().is_some() || closing(&ctx));
    if time && (gain >= 1500 || gain > 0 && staples::at_stake(&ctx, None)) { Response::new(83.0) } else { Response::no() }
}

/// Our monster was destroyed: what these take back.
fn avenger(t: &Turn, code: u32) -> Response {
    let ctx = t.ctx;
    match code {
        CHTHONIAN_BLAST => {
            // The lowest ATK on the field goes, and both take half of it.
            let up = ctx.monsters(ctx.opp).into_iter().chain(ctx.monsters(ctx.me)).filter(|c| c.position.face_up);
            let lowest = up.min_by_key(|c| (c.attack, c.at.controller == ctx.opp));
            match lowest.filter(|c| c.at.controller == ctx.opp && ctx.sweep_worth(c) >= 1000 && c.attack / 2 < ctx.my_lp()) {
                Some(c) => Response::targeting(66.0, vec![c.at]),
                None => Response::no(),
            }
        }
        _ => Response::new(82.0),
    }
}

/// A Continuous Trap that has something to do from now on.
fn has_work(ctx: &Ctx, code: u32) -> bool {
    let ours = |pred: &dyn Fn(&CardView) -> bool| ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && pred(c));
    match code {
        SOLEMN_WISHES => true,
        // A Warrior of the hand for the one that would have been lost.
        DESPERATE_TAG => ours(&|c| c.position.attack) && ctx.hand().into_iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level <= 4 && ctx.view_data(c).race & races::WARRIOR != 0),
        ROBBIN_GOBLIN => ctx.hand_size(ctx.opp) > 0 && ours(&|c| c.attack >= 1000),
        HARD_SELLIN_GOBLIN => !ctx.spell_traps(ctx.opp).is_empty() && ours(&|c| c.attack >= 1000),
        DRAGONS_RAGE => ours(&|c| ctx.view_data(c).race & races::DRAGON != 0),
        BACKFIRE => ours(&|c| ctx.view_data(c).attribute & attributes::FIRE != 0),
        // It protects the others, not itself.
        IMPERIAL_CUSTOM => ctx.spell_traps(ctx.me).into_iter().any(|c| c.position.face_up && ctx.view_data(c).is_trap() && ctx.view_data(c).is(types::CONTINUOUS)),
        _ => false,
    }
}

const TURNED_UP: &[u32] = &[SOLEMN_WISHES, DESPERATE_TAG, ROBBIN_GOBLIN, HARD_SELLIN_GOBLIN, DRAGONS_RAGE, BACKFIRE, IMPERIAL_CUSTOM];

/// Free effects, for the end of their turn: used later they would have done
/// no more, and earlier they would have told.
fn at_the_end(t: &Turn, code: u32) -> Response {
    let ctx = t.ctx;
    let normal_in_hand = || ctx.hand().into_iter().any(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).is(types::NORMAL));
    let useful = match code {
        NEEDLEBUG_NEST => ctx.deck_size(ctx.me) >= 15,
        ROCK_BOMBARDMENT if ctx.opp_lp() <= 500 => return Response::new(99.0),
        ROCK_BOMBARDMENT => true,
        // Two cards for a Normal Monster of the hand, or else the hand goes.
        COMMON_CHARITY if normal_in_hand() => return Response::new(35.0),
        COMMON_CHARITY => ctx.hand().is_empty(),
        // It draws one more for each copy in the Graveyard, and puts a card of
        // the hand back: with neither, the card it has drawn.
        GOOD_GOBLIN_HOUSEKEEPING => ctx.count_in(ctx.me, Location::Graveyard, code) > 0 || ctx.hand_size(ctx.me) >= 2,
        _ => has_work(&ctx, code),
    };
    if useful && closing(&ctx) { Response::new(22.0) } else { Response::no() }
}

/// No Trap but this one works any more.
fn decreed(ctx: &Ctx) -> bool {
    ctx.face_up_on_field(ctx.me, ROYAL_DECREE) || ctx.face_up_on_field(ctx.opp, ROYAL_DECREE)
}

/// They have a card Set, and we a monster to bring or an attack to make.
fn decree_opens(t: &Turn) -> bool {
    let ctx = t.ctx;
    let attacks = ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.my_best_attack() > 0;
    !ctx.set_backrow(ctx.opp).is_empty() && (attacks || t.has(ChoiceKind::NormalSummon))
}

/// The Normal Monster HERO that comes back to the hand, and the monster of
/// theirs with no more ATK that goes with it.
fn hero_blast(t: &Turn) -> Response {
    let ctx = t.ctx;
    const ELEMENTAL_HERO: u16 = 0x3008;
    let hero = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).in_set(ELEMENTAL_HERO) && ctx.view_data(c).is(NORMAL_WHEN_BURIED)).max_by_key(|c| ctx.view_data(c).attack);
    let Some(hero) = hero else { return Response::no() };
    let most = ctx.view_data(hero).attack;
    let hit = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.attack <= most && ctx.reaches(c, HERO_BLAST, false, true)).max_by_key(|c| ctx.sweep_worth(c));
    let attacked = Attack::of(t).map_or(false, |a| a.hurts && hit.map_or(false, |c| c.at == a.attacker.at));
    match hit {
        Some(c) if attacked || ctx.sweep_worth(c) >= 1000 => Response::targeting(74.0, vec![hero.at, c.at]),
        _ if closing(&ctx) && ctx.hand_size(ctx.me) <= 2 => Response::targeting(22.0, vec![hero.at]),
        _ => Response::no(),
    }
}

/// Traps that bring one monster back wait for the end of their turn, where
/// it is safe until ours begins, or for a direct attack it stands up to. In
/// our own turn the pilot of any deck uses them at once.
fn revival(t: &Turn, code: u32) -> Option<Response> {
    let ctx = t.ctx;
    if ctx.my_turn() {
        return None;
    }
    if closing(&ctx) {
        return Some(Response::new(35.0));
    }
    let Some(attack) = Attack::of(t).filter(|a| a.hurts && a.target.is_none()) else { return Some(Response::no()) };
    let fits = |c: &&CardView| {
        let data = ctx.view_data(c);
        data.is_monster()
            && match code {
                BIRTHRIGHT => data.is(NORMAL_WHEN_BURIED),
                LIMIT_REVERSE => data.attack <= 1000,
                WICKED_REBIRTH => data.is_extra(),
                _ => true,
            }
    };
    let best = ctx.graveyard(ctx.me).into_iter().filter(fits).max_by_key(|c| ctx.view_data(c).attack);
    Some(match best {
        Some(c) if attack.stake || ctx.view_data(c).attack >= attack.attacker.attack => Response::targeting(45.0, vec![c.at]),
        _ => Response::no(),
    })
}

/// Rivalry of Warlords: what they would lose, when our own monsters are of
/// one Type.
fn rivalry(ctx: &Ctx) -> Response {
    let types_of = |cards: &[&CardView]| -> Vec<u32> {
        let mut all: Vec<u32> = cards.iter().filter(|c| c.position.face_up).map(|c| ctx.view_data(c).race).collect();
        all.sort_unstable();
        all.dedup();
        all
    };
    let theirs = ctx.monsters(ctx.opp);
    if types_of(&ctx.monsters(ctx.me)).len() > 1 {
        return Response::no();
    }
    let kept = types_of(&theirs).into_iter().map(|race| theirs.iter().filter(|c| c.position.face_up && ctx.view_data(c).race == race).map(|c| ctx.sweep_worth(c)).sum::<i32>()).max().unwrap_or(0);
    let all: i32 = theirs.iter().filter(|c| c.position.face_up).map(|c| ctx.sweep_worth(c)).sum();
    if all - kept >= 1400 { Response::new(70.0) } else { Response::no() }
}

/// Return from the Different Dimension costs half our Life Points, and what
/// it brings back is gone at the end of the turn: for the last attack.
fn returns_to_win(ctx: &Ctx) -> bool {
    if !ctx.my_turn() || !ctx.main1() {
        return false;
    }
    let mut back: Vec<i32> = ctx.banished(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).is_monster()).map(|c| ctx.view_data(c).attack.max(0)).collect();
    back.sort_unstable_by(|a, b| b.cmp(a));
    let back: i32 = back.into_iter().take(ctx.free_monster_zones(ctx.me)).sum();
    let ready: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack.max(0)).sum();
    let wall: i32 = ctx.monsters(ctx.opp).into_iter().map(|c| ctx.battle_stat(c)).sum();
    back + ready - wall >= ctx.opp_lp()
}

impl Traps {
    /// The attack going on is stopped already, though it is still offered an
    /// answer: the attacker was turned, a card of ours holds it, or one has
    /// negated it.
    fn over(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let Some((attacker, _)) = ctx.incoming_attack() else { return false };
        let turned = !attacker.position.face_up || !attacker.position.attack && !ctx.is(attacker, TOTAL_DEFENSE_SHOGUN);
        let held = |(turn, at, card): &(u32, CardRef, CardRef)| *turn == ctx.obs.turn && *at == attacker.at && ctx.card(*card).map_or(false, |c| c.position.face_up);
        let since = self.seen.filter(|(turn, at, _)| *turn == ctx.obs.turn && *at == attacker.at).and_then(|(_, _, n)| t.memory.activated.get(n..));
        turned || self.held.iter().any(held) || since.map_or(false, |codes| codes.iter().any(|c| NEGATORS.contains(&ctx.canonical(*c))))
    }
}

impl Strategy for Traps {
    /// Face-up, a Trap that brought a monster back is worth what it holds:
    /// taken from the field, the monster goes with it.
    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        const HOLD_A_MONSTER: [u32; 2] = [staples::CALL_OF_THE_HAUNTED, staples::PREMATURE_BURIAL];
        (HOLD_A_MONSTER.contains(&code) && ctx.face_up_on_field(ctx.me, code) && !ctx.in_hand(code)).then(|| if ctx.monsters(ctx.me).is_empty() { 100 } else { ctx.my_best_attack().max(1600) })
    }

    /// The pilot of any deck uses these at once in our own Main Phase, where
    /// they are wasted.
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let own_main = ctx.my_turn() && matches!(ctx.phase(), Some(Phase::Main1 | Phase::Main2)) && ctx.obs.chain.is_empty();
        if !own_main || choice.kind != ChoiceKind::Activate {
            return false;
        }
        match choice.code().map(|c| ctx.canonical(c)) {
            // What it brings back cannot attack this turn.
            Some(WICKED_REBIRTH) => true,
            Some(RETURN_FROM_THE_DIFFERENT_DIMENSION) => !returns_to_win(&ctx),
            Some(KUROGANE) => spiritual_art(t, KUROGANE).score <= 0.0,
            Some(GOOD_GOBLIN_HOUSEKEEPING) => true,
            Some(ROYAL_DECREE) => decreed(&ctx) || !decree_opens(t),
            _ => false,
        }
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        // Before a monster of ours can fall into what is Set there.
        let i = t.activate_from(ROYAL_DECREE, Location::SpellTrapZone).filter(|_| !decreed(&t.ctx) && decree_opens(t))?;
        t.pick(i)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        (ctx.canonical(code) == ROYAL_DECREE).then(|| !ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, ROYAL_DECREE)))
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Before our attack, what pays for the damage it does.
        let attacks = ctx.main1() && ctx.monsters(ctx.me).into_iter().any(|c| ctx.can_attack(c));
        for &code in TURNED_UP {
            let now = code == SOLEMN_WISHES || attacks && code != IMPERIAL_CUSTOM && code != BACKFIRE;
            if now && has_work(&ctx, code) {
                if let Some(i) = t.activate_from(code, Location::SpellTrapZone) {
                    return t.pick(i);
                }
            }
        }
        // Ultimate Offering: a monster left in the hand, for 500, that fights
        // this very turn.
        let theirs = ctx.monsters(ctx.opp);
        let fights = |attack: i32| theirs.is_empty() || theirs.iter().any(|c| c.position.face_up && ctx.battle_stat(c) < attack);
        let more = ctx.hand().into_iter().map(|c| ctx.view_data(c)).any(|d| d.is_monster() && d.tributes() == 0 && d.attack >= 1000 && fights(d.attack));
        let ahead = ctx.main1() && t.has(ChoiceKind::EnterBattle);
        if ctx.obs.summon_used && more && ahead && ctx.my_lp() >= 3000 && ctx.free_monster_zones(ctx.me) > 0 {
            if let Some(i) = t.activate_from(ULTIMATE_OFFERING, Location::SpellTrapZone) {
                return t.pick(i);
            }
        }
        None
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let at = choice.at()?;
        let code = ctx.canonical(choice.code()?);
        if at.controller != ctx.me {
            return None;
        }
        if let Some((attacker, _)) = ctx.incoming_attack() {
            if self.seen.map_or(true, |(turn, at, _)| (turn, at) != (ctx.obs.turn, attacker.at)) {
                self.seen = Some((ctx.obs.turn, attacker.at, t.memory.activated.len()));
            }
        }
        if code == SKILL_SUCCESSOR && at.location == Location::Graveyard {
            return Some(boosts(t, code, |_| 800));
        }
        if at.location != Location::SpellTrapZone {
            return None;
        }
        let answers_attack = ATTACK_ANSWERS.contains(&code) || ONE_ATTACKER.contains(&code);
        if answers_attack && hostile(t).is_none() && self.over(t) {
            return Some(Response::no());
        }
        if hostile(t).map_or(false, |link| staples::destroys(&ctx, link, at)) {
            if let Some(response) = use_or_lose(t, code) {
                return Some(response);
            }
        }
        let response = match code {
            WIDESPREAD_RUIN => widespread_ruin(t),
            KUNAI_WITH_CHAIN => kunai(t).map_or(Response::no(), |(_, response)| response),
            NIGHTMARE_WHEEL => holder(t, code, 72.0),
            SHADOW_SPELL => holder(t, code, 71.0),
            SPELLBINDING_CIRCLE => holder(t, code, 70.0),
            HALLOWED_LIFE_BARRIER => life_barrier(t),
            JUSTI_BREAK => justi_break(t),
            MICHIZURE => worth_destroying(t, code).map_or(Response::no(), |c| Response::targeting(66.0, vec![c.at])),
            TRANSPORTER => transporter(t),
            DARK_BRIBE | TRAP_JAMMER | TRAP_STUN | MALFUNCTION | OVERWHELM | SPELL_SHIELD_TYPE_8 | DESTRUCTION_JAMMER | DIVINE_WRATH | JUDGMENT_OF_ANUBIS | DARK_ILLUSION
            | CURSE_OF_ROYAL => counter(t, code, at),
            FORCED_BACK | HORN_OF_HEAVEN | ADHESION_TRAP_HOLE => answers_summon(t, code),
            POLLINOSIS if hostile(t).is_some() => counter(t, code, at),
            POLLINOSIS => answers_summon(t, code),
            BLAST_WITH_CHAIN | SKILL_SUCCESSOR | RARE_METALMORPH | HORN_OF_THE_PHANTOM_BEAST | BARK_OF_DARK_RULER | REINFORCEMENTS => boosts(t, code, |c| boost(&ctx, code, c)),
            AOI | MIYABI | KURENAI | KUROGANE | GREED => spiritual_art(t, code),
            ERADICATOR_EPIDEMIC_VIRUS | DECK_DEVASTATION_VIRUS => virus(t, code),
            PROOF_OF_POWERLESSNESS | NEEDLE_CEILING | TRAGEDY => sweep(t, code),
            BURST_BREATH => burst_breath(t),
            CHTHONIAN_BLAST | TELEPATHIC_POWER | ALIEN_BRAIN => avenger(t, code),
            NEEDLEBUG_NEST | ROCK_BOMBARDMENT | COMMON_CHARITY | GOOD_GOBLIN_HOUSEKEEPING => at_the_end(t, code),
            // None of theirs attacks any more, for 1000 Life Points a turn.
            RED_SCREEN if t.view(choice).map_or(true, |c| !c.position.face_up) => {
                let pays = Attack::of(t).map_or(false, |a| a.worth_a_card(&ctx)) && ctx.my_lp() > 2000;
                if pays { Response::new(68.0) } else { Response::no() }
            }
            HERO_BLAST => hero_blast(t),
            // Their first Trap, and every one after it.
            ROYAL_DECREE => match hostile(t) {
                Some(link) if ctx.data(link.code).is_trap() && !decreed(&ctx) => Response::new(95.0),
                _ => Response::no(),
            },
            // Offered only where it negates what is aimed at one Zombie.
            TUTAN_MASK if hostile(t).is_some() => Response::new(92.0),
            // An Insect in the Graveyard is a small price.
            LAIR_WIRE => worth_destroying(t, code).map_or(Response::no(), |c| Response::targeting(64.0, vec![c.at])),
            HIDDEN_SOLDIERS => Response::new(40.0),
            STARLIGHT_ROAD => Response::new(96.0),
            BIRTHRIGHT | LIMIT_REVERSE | MIRACLES_WAKE | WICKED_REBIRTH => return revival(t, code),
            // A monster for the one that battle destroyed.
            HERO_SIGNAL => Response::new(60.0),
            DESPERATE_TAG if t.view(choice).map_or(false, |c| c.position.face_up) => Response::new(60.0),
            ATTACK_AND_RECEIVE => Response::new(40.0),
            DESTRUCTION_RING => {
                let doomed = hostile(t).map_or(Vec::new(), |link| doomed_by(&ctx, link)).into_iter().find(|c| c.position.face_up);
                match doomed {
                    _ if ctx.my_lp() <= 1000 => Response::no(),
                    _ if ctx.opp_lp() <= 1000 => Response::new(99.0),
                    Some(c) => Response::targeting(72.0, vec![c.at]),
                    None => Response::no(),
                }
            }
            // Their Set monster for one of ours.
            DD_TRAP_HOLE => match ctx.monsters(ctx.me).into_iter().min_by_key(|c| worth(&ctx, c)) {
                Some(c) if worth(&ctx, c) <= 1100 => Response::targeting(60.0, vec![c.at]),
                _ => Response::no(),
            },
            // Two cards of their hand, when a Normal Monster's blow lands.
            SECRETS_OF_THE_GALLANT => match ctx.battle_attacker().filter(|a| a.at.controller == ctx.me && ctx.battle_target().is_none() && ctx.view_data(a).is(types::NORMAL)) {
                Some(a) if ctx.hand_size(ctx.opp) > 0 && ctx.obs.chain.is_empty() => Response::targeting(60.0, vec![a.at]),
                _ => Response::no(),
            },
            // A card they searched for, not the one they drew for the turn.
            DRASTIC_DROP_OFF => if ctx.phase() == Some(Phase::Draw) { Response::no() } else { Response::new(40.0) },
            RIVALRY_OF_WARLORDS if t.view(choice).map_or(true, |c| !c.position.face_up) => rivalry(&ctx),
            RETURN_FROM_THE_DIFFERENT_DIMENSION => Response::no(),
            // Their Standby Phase: no attack this turn, or all of them into ours.
            THUNDER_OF_RULER if staples::at_stake(&ctx, None) || ctx.opp_attack_potential() >= 3000 || ctx.monsters(ctx.me).is_empty() && ctx.opp_attack_potential() >= 1900 => Response::new(40.0),
            THUNDER_OF_RULER => Response::no(),
            BATTLE_MANIA if ctx.my_best_attack() > ctx.opp_best_attack() => Response::new(40.0),
            BATTLE_MANIA => Response::no(),
            // It costs the damage we would take anyway, and the battle is won.
            PRIDEFUL_ROAR => match battle(&ctx) {
                Some((ours, theirs)) if ours.position.attack && theirs.position.attack && theirs.attack > ours.attack && ctx.my_lp() > theirs.attack - ours.attack => Response::new(80.0),
                _ => Response::no(),
            },
            _ if TURNED_UP.contains(&code) && t.view(choice).map_or(true, |c| !c.position.face_up) => at_the_end(t, code),
            _ => return attack_answer(t, code),
        };
        // A holder leaves the attack it stops in sight: remember which.
        if response.score > 0.0 && HOLDERS.contains(&code) {
            if let Some((attacker, _)) = ctx.incoming_attack() {
                self.held.retain(|(turn, _, _)| *turn == ctx.obs.turn);
                self.held.push((ctx.obs.turn, attacker.at, at));
            }
        }
        Some(response)
    }

    /// A Trap Set in an earlier turn adds its ATK in our attack: they are Set
    /// after the battle, so one that lies there is ready.
    fn attack_trick(&self, ctx: &Ctx, attacker: &CardView) -> i32 {
        ctx.set_backrow(ctx.me).into_iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).filter(|c| !ctx.wasted(*c)).map(|c| boost(ctx, c, attacker)).max().unwrap_or(0)
    }

    /// Shadow Spell on the monster we attack takes 700 ATK from it.
    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        let ready = !ctx.wasted(SHADOW_SPELL) && ctx.set_backrow(ctx.me).iter().any(|c| ctx.is(c, SHADOW_SPELL));
        if !ready || !target.position.face_up || !target.position.attack || !ctx.reaches(target, SHADOW_SPELL, true, false) {
            return None;
        }
        let win = |target: &CardView| matches!(tactics::default_outcome(ctx, attacker, target, 0), Outcome::Win { .. });
        let weaker = CardView { attack: target.attack - 700, ..target.clone() };
        (ctx.threat(target) >= 1500 && !win(target) && win(&weaker)).then_some(Outcome::Win { trick: true })
    }

    /// Mirror Wall is not kept up: 2000 Life Points a turn are its price.
    fn yes_no(&self, t: &Turn) -> Option<bool> {
        (t.decision.subject.map(|c| t.ctx.canonical(c)) == Some(MIRROR_WALL)).then_some(false)
    }

    /// Bark of Dark Ruler: no more than it takes to win the battle.
    fn announce(&self, t: &Turn) -> Option<usize> {
        let ctx = t.ctx;
        if t.decision.kind != DecisionKind::Announce || t.memory.last_activated.map(|c| ctx.canonical(c)) != Some(BARK_OF_DARK_RULER) {
            return None;
        }
        let enough = |amount: u64| turned_by(&ctx, amount as i32).is_some();
        t.choices().filter(|(_, c)| enough(c.description)).min_by_key(|(_, c)| c.description).or_else(|| t.choices().min_by_key(|(_, c)| c.description)).map(|(i, _)| i)
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        if t.decision.kind != DecisionKind::Option {
            return None;
        }
        match t.memory.last_activated.map(|c| t.ctx.canonical(c)) {
            Some(KUNAI_WITH_CHAIN) => {
                let (mode, _) = kunai(t)?;
                let offered = |mode: u64| t.choices().find(|(_, c)| c.description & 0xfffff == mode).map(|(i, _)| i);
                offered(mode).or_else(|| offered(TURNS_ATTACKER)).or_else(|| offered(ARMS_OURS))
            }
            // Spells first, Traps second: what lies Set are mostly Traps.
            Some(ERADICATOR_EPIDEMIC_VIRUS) => Some(if t.ctx.set_backrow(t.ctx.opp).len() >= 2 { 1 } else { 0 }),
            _ => None,
        }
    }
}
