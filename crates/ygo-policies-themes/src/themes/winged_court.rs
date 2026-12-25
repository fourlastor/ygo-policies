//! The `winged-court` theme: small Fairies let big things happen.
//!
//! What the pilot does. The big Fairies come by what costs no Normal Summon:
//! Valhalla while the field is empty, Court of Justice once a Level 1 Fairy
//! stands, Athena's exchange, four Fairies in the Graveyard for Kristya; the
//! Normal Summon brings the Level 1 Fairy that Court asks for, or a Tribute
//! Summon paid with Gellenduo and what has done its work
//! ([`Pilot::tribute`]). Athena comes before the others, Kristya last.
//! The Flute waits for whoever needs it: Court, a Tribute, a Synchro Summon,
//! Transcendent Wings in their Battle Phase, or an attack that Winged Kuriboh
//! stops. Kuriboh with Multiply and Detonate is a card of theirs for each
//! Token ([`Pilot::bombs`]). Kuriboh himself is thrown away for a big attack.
//!
//! Below it stands the Synchro pilot of [`chaos`], whose Tuners and DARK
//! monsters two of the lists play.
use ygo_policies::agent::{Outcome, Response, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Position};
use ygo_policies::{staples, Strategy};
use crate::common::battle::before_battle;
use crate::common::chaos::{self, stays, Step};
use crate::common::copies::{count, left, met};

const AGIDO: u32 = 16135253;
const ATHENA: u32 = 48964966;
const BATTLE_MANIA: u32 = 31245780;
const BERSERKER_CRUSH: u32 = 15471265;
const COURT: u32 = 24449083;
const CREATURE_SWAP: u32 = 31036355;
const DANDYLION: u32 = 15341821;
const DETONATE: u32 = 89086566;
const ENRISE: u32 = 11458071;
const FLUTE: u32 = 20065322;
const FREYA: u32 = 12398280;
const GELLENDUO: u32 = 11662742;
const GIANT_GERM: u32 = 95178994;
const HECATRICE: u32 = 74968065;
const HONEST: u32 = 37742478;
const HYSTERIC_FAIRY: u32 = 21297224;
const INVICIL: u32 = 74841885;
const KRISTYA: u32 = 59509952;
const KURIBOH: u32 = 40640057;
const LIMIT_REVERSE: u32 = 27551;
const MARSHMALLON: u32 = 31305911;
const MUDORA: u32 = 82108372;
const MULTIPLY: u32 = 40703222;
const NECRO_GARDNA: u32 = 4906301;
const NORLERAS: u32 = 48453776;
const NOVA_SUMMONER: u32 = 48783998;
const OHKA: u32 = 69303178;
const ONE_FOR_ONE: u32 = 2295440;
const PLAGUESPREADER: u32 = 33420078;
const SHINING_ANGEL: u32 = 95956346;
const TETHYS: u32 = 87148330;
const TRANSCENDENT_WINGS: u32 = 25573054;
const TUALATIN: u32 = 27769400;
const VALHALLA: u32 = 1353770;
const WATAPON: u32 = 87774234;
const WINGED_KURIBOH: u32 = 57116033;
const WINGED_LV10: u32 = 98585345;
const WINGED_LV9: u32 = 33776734;
const ZOLGA: u32 = 16268841;

fn fairy(ctx: &Ctx, code: u32) -> bool {
    ctx.data(code).is_monster() && ctx.data(code).race & races::FAIRY != 0
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn stands(ctx: &Ctx, code: u32) -> bool {
    ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && ctx.is(c, code))
}

/// A Continuous Spell of ours that is at work.
fn open(ctx: &Ctx, code: u32) -> bool {
    ctx.spell_traps(ctx.me).into_iter().any(|c| c.position.face_up && ctx.is(c, code))
}

fn is_set(ctx: &Ctx, code: u32) -> bool {
    ctx.spell_traps(ctx.me).into_iter().any(|c| !c.position.face_up && ctx.is(c, code))
}

/// A Level 1 Fairy that Court of Justice sees.
fn small(ctx: &Ctx) -> bool {
    ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && c.level == 1 && fairy(ctx, code_of(ctx, c)))
}

fn buried(ctx: &Ctx) -> usize {
    ctx.graveyard(ctx.me).into_iter().filter(|c| fairy(ctx, code_of(ctx, c))).count()
}

/// Kristya stands: nobody Special Summons.
fn closed(ctx: &Ctx) -> bool {
    [ctx.me, ctx.opp].iter().any(|p| ctx.monsters(*p).into_iter().any(|c| c.position.face_up && !c.negated && ctx.is(c, KRISTYA)))
}

/// What a Fairy does once it stands there, in ATK.
fn arrives(ctx: &Ctx, code: u32) -> f64 {
    let others = ctx.hand().into_iter().filter(|c| fairy(ctx, code_of(ctx, c)) && !ctx.is(c, code)).count() as f64;
    match code {
        KRISTYA => 3500.0,
        // 600 for each that follows her, and one exchange a turn.
        ATHENA => 3300.0 + 150.0 * others.min(4.0),
        TETHYS => 2900.0,
        TUALATIN => 2900.0,
        OHKA => 2500.0,
        WINGED_LV9 => {
            let spells = ctx.graveyard(ctx.opp).into_iter().filter(|c| ctx.view_data(c).is_spell()).count() as f64;
            500.0 * spells
        }
        MUDORA => 1500.0 + 200.0 * buried(ctx) as f64,
        GELLENDUO => 2000.0,
        HECATRICE => if open(ctx, VALHALLA) { 1500.0 } else { 1000.0 },
        HONEST => 0.0,
        WINGED_LV10 | INVICIL | ENRISE | NORLERAS => 0.0,
        _ => ctx.data(code).attack as f64,
    }
}

/// The best Fairy of the hand that Court or Valhalla may bring.
fn waiting(ctx: &Ctx, but: Option<u32>) -> f64 {
    ctx.hand().into_iter().map(|c| code_of(ctx, c)).filter(|c| fairy(ctx, *c) && Some(*c) != but).map(|c| arrives(ctx, c)).fold(0.0, f64::max)
}

/// Their monsters that Winged Kuriboh LV10 would take, and what it costs them.
fn wrath(ctx: &Ctx) -> (usize, i32) {
    let struck: Vec<i32> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.attack).map(|c| ctx.view_data(c).attack.max(0)).collect();
    (struck.len(), struck.iter().sum())
}

fn worth_wings(ctx: &Ctx) -> bool {
    let (struck, damage) = wrath(ctx);
    let best = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.attack).map(|c| ctx.threat(c)).max().unwrap_or(0);
    damage >= ctx.opp_lp() || struck >= 2 && damage >= 2400 || best >= 2200 || struck > 0 && ctx.opp_attack_potential() >= ctx.my_lp()
}

/// The pieces for Transcendent Wings in their turn, two cards to pay among them.
fn winged(ctx: &Ctx, now: bool) -> bool {
    let has = |code: u32| is_set(ctx, code) || !now && ctx.in_hand(code);
    let kuriboh = ctx.monsters(ctx.me).into_iter().any(|c| ctx.is(c, WINGED_KURIBOH))
        || has(FLUTE) && left(ctx, WINGED_KURIBOH, 2) > 0
        || has(LIMIT_REVERSE) && count(ctx, Location::Graveyard, WINGED_KURIBOH) > 0;
    has(TRANSCENDENT_WINGS) && kuriboh && left(ctx, WINGED_LV10, 2) + count(ctx, Location::Hand, WINGED_LV10) > 0
}

fn direct(ctx: &Ctx, least: i32) -> bool {
    ctx.incoming_attack().map_or(false, |(a, target)| target.is_none() && (a.attack >= least || a.attack >= ctx.my_lp() || ctx.opp_attack_potential() >= ctx.my_lp()))
}

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<chaos::Pilot>::default()]))
}

impl Pilot {
    /// What Kuriboh, Multiply and Detonate destroy together now, less what
    /// they cost, and the card that comes next.
    fn bombs(t: &Turn) -> Option<(f64, u32)> {
        let ctx = t.ctx;
        t.activate(DETONATE).is_some().then_some(())
            .or_else(|| (is_set(&ctx, DETONATE) || ctx.in_hand(DETONATE)).then_some(()))?;
        let fuses = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && (ctx.is(c, KURIBOH) || ctx.view_data(c).is(types::TOKEN) && ctx.view_data(c).race & races::FIEND != 0 && c.level == 1)).count();
        let kuriboh = stands(&ctx, KURIBOH);
        let zones = ctx.free_monster_zones(ctx.me);
        let mut prey: Vec<i32> = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, DETONATE, false, true)).map(|c| ctx.sweep_worth(c)).collect();
        prey.extend(ctx.spell_traps(ctx.opp).into_iter().filter(|c| ctx.reaches(c, DETONATE, false, true)).map(|_| 700));
        prey.sort_unstable_by(|a, b| b.cmp(a));
        let takes = |n: usize| prey.iter().take(n).sum::<i32>() as f64;
        let mut best: Option<(f64, u32)> = None;
        let mut offer = |gain: f64, next: u32| {
            if best.map_or(true, |(g, _)| gain > g) {
                best = Some((gain, next));
            }
        };
        if fuses > 0 && t.activate(DETONATE).is_some() {
            offer(takes(fuses) - 500.0, DETONATE);
        }
        if kuriboh && t.activate(MULTIPLY).is_some() {
            offer(takes(fuses + zones) - 900.0, MULTIPLY);
        }
        if !kuriboh && zones > 0 && t.activate(FLUTE).is_some() && left(&ctx, KURIBOH, 3) > 0 {
            offer(takes(1) - 1000.0, FLUTE);
            if t.activate(MULTIPLY).is_some() || ctx.in_hand(MULTIPLY) || is_set(&ctx, MULTIPLY) {
                offer(takes(zones) - 1500.0, FLUTE);
            }
        }
        best
    }

    /// The Tribute Summon of this Fairy: what it brings less what is given
    /// for it. Gellenduo is both Tributes.
    fn tribute(t: &Turn, code: u32) -> Option<f64> {
        let ctx = t.ctx;
        let needs = ctx.data(code).tributes() as usize;
        let ahead = before_battle(t);
        let light = ctx.data(code).attribute & attributes::LIGHT != 0;
        let mut prices: Vec<f64> = ctx.monsters(ctx.me).into_iter().filter(|c| !ctx.is(c, ATHENA) && !ctx.is(c, KRISTYA)).map(|c| Self::price(&ctx, c, ahead)).collect();
        prices.sort_by(f64::total_cmp);
        let mut cost = (prices.len() >= needs).then(|| prices.iter().take(needs).sum::<f64>());
        if light {
            if let Some(double) = ctx.monsters(ctx.me).into_iter().find(|c| ctx.is(c, GELLENDUO)) {
                let one = Self::price(&ctx, double, ahead);
                cost = Some(cost.map_or(one, |c| c.min(one)));
            }
        }
        let worth = match code {
            INVICIL => 2500.0,
            _ => arrives(&ctx, code),
        };
        cost.map(|cost| worth - cost)
    }

    /// What one of ours is worth as a Tribute or in an exchange.
    fn price(ctx: &Ctx, card: &CardView, ahead: bool) -> f64 {
        let code = code_of(ctx, card);
        match code {
            WINGED_KURIBOH | WATAPON => 150.0,
            FREYA => 500.0,
            GELLENDUO => 500.0,
            ZOLGA => stays(ctx, card, ahead) - 400.0,
            // One of the big ones stays where it is.
            _ if ctx.view_data(card).level >= 5 => ctx.view_data(card).attack as f64 + 600.0,
            _ => stays(ctx, card, ahead),
        }
    }

    /// Whom Athena brings back, and for whom.
    fn exchange(ctx: &Ctx, ahead: bool) -> Option<f64> {
        let sent = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && !ctx.is(c, ATHENA) && fairy(ctx, code_of(ctx, c))).map(|c| if ahead { c.attack.max(0) } else { c.attack.max(0) / 4 }).min()? as f64;
        let back = ctx.graveyard(ctx.me).into_iter().map(|c| code_of(ctx, c)).filter(|c| fairy(ctx, *c) && *c != ATHENA).map(|c| arrives(ctx, c)).fold(0.0, f64::max);
        Some(back.max(sent) - sent)
    }

    /// Why The Flute is played now, in our own turn.
    fn flutes(t: &Turn) -> bool {
        let ctx = t.ctx;
        if closed(&ctx) || ctx.free_monster_zones(ctx.me) == 0 {
            return false;
        }
        if Self::bombs(t).map_or(false, |(gain, next)| gain >= 1000.0 && next == FLUTE) {
            return true;
        }
        let wings = count(&ctx, Location::Hand, TRANSCENDENT_WINGS) + usize::from(is_set(&ctx, TRANSCENDENT_WINGS)) > 0;
        let winged = left(&ctx, WINGED_KURIBOH, 3) > 0;
        // Court asks for a Level 1 Fairy.
        if winged && !small(&ctx) && t.activate_from(COURT, Location::SpellTrapZone).is_none() && open(&ctx, COURT) && !t.memory.activated.contains(&COURT) && waiting(&ctx, None) >= 1400.0 {
            return true;
        }
        // Elsewhere he is the wall of the next turn, a Tribute or Court's Level 1 Fairy.
        let saved = met(&ctx, &[TRANSCENDENT_WINGS, MULTIPLY, DETONATE, WINGED_LV10]);
        let empties = t.activate_from(VALHALLA, Location::SpellTrapZone).is_some() || t.activate_from(VALHALLA, Location::Hand).is_some();
        if winged && !saved && !empties && !ctx.monsters(ctx.me).into_iter().any(|c| ctx.is(c, WINGED_KURIBOH)) {
            return true;
        }
        // One Tribute is missing.
        if winged && !wings && !ctx.obs.summon_used {
            let ours = ctx.monsters(ctx.me).len();
            let missing = |c: u32| ctx.data(c).tributes() as usize == ours + 1 && matches!(c, ATHENA | KRISTYA | TETHYS | INVICIL | TUALATIN);
            if ctx.hand().into_iter().any(|c| missing(code_of(&ctx, c))) && ctx.monsters(ctx.me).into_iter().all(|c| Self::price(&ctx, c, before_battle(t)) < 700.0) {
                return true;
            }
        }
        let has_extra = !ctx.pile(ctx.me, Location::Extra).is_empty();
        has_extra && chaos::Pilot::default().plan(t).map_or(false, |p| matches!(p.steps.first(), Some(Step::Flute(_))))
    }

    /// The sweep of Sky Scourge Norleras: every card on the field and in both hands.
    fn sweeps(ctx: &Ctx) -> bool {
        let side = |p: u8| ctx.monsters(p).len() + ctx.spell_traps(p).len() + ctx.hand_size(p) as usize;
        let theirs = side(ctx.opp) as i32;
        let ours = side(ctx.me) as i32;
        let board = ctx.field_strength(ctx.opp) - ctx.field_strength(ctx.me);
        ctx.my_lp() > 1000 && (theirs - ours >= 2 && board >= 0 || board >= 3000)
    }

    fn throws(ctx: &Ctx, code: u32) -> Option<f64> {
        let lie = buried(ctx);
        let spare = |code: u32| open(ctx, code) || count(ctx, Location::Hand, code) > 1;
        Some(match code {
            WINGED_LV10 => if count(ctx, Location::Hand, WINGED_LV10) > 1 || left(ctx, WINGED_LV10, 2) > 0 { 40.0 } else { 700.0 },
            VALHALLA | COURT if spare(code) => 50.0,
            DANDYLION => 60.0,
            PLAGUESPREADER | NECRO_GARDNA => 150.0,
            KURIBOH => 200.0,
            WINGED_KURIBOH => 300.0,
            KRISTYA | ATHENA => 2500.0,
            HONEST => 1500.0,
            _ if fairy(ctx, code) && lie == 3 && ctx.in_hand(KRISTYA) => 100.0,
            _ => return None,
        })
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        let from = choice.at().map(|at| at.location);
        if code == HYSTERIC_FAIRY {
            return true;
        }
        if !ctx.my_turn() {
            return false;
        }
        if !t.planning() {
            return matches!(code, FLUTE | MULTIPLY | DETONATE | TRANSCENDENT_WINGS | ONE_FOR_ONE);
        }
        match code {
            FLUTE => !Self::flutes(t),
            TRANSCENDENT_WINGS | BERSERKER_CRUSH => true,
            VALHALLA | COURT if from == Some(Location::Hand) => open(&ctx, code),
            VALHALLA | COURT => closed(&ctx),
            MULTIPLY => {
                let bombs = Self::bombs(t).map_or(false, |(gain, next)| gain >= 700.0 && next == MULTIPLY);
                !bombs && !(!ctx.pile(ctx.me, Location::Extra).is_empty() && chaos::Pilot::default().plan(t).map_or(false, |p| p.steps.first() == Some(&Step::Multiply)))
            }
            DETONATE => !Self::bombs(t).map_or(false, |(gain, next)| gain >= 500.0 && next == DETONATE),
            NORLERAS => !Self::sweeps(&ctx),
            ENRISE => choice.at().and_then(|at| ctx.card(at)).map_or(true, |c| chaos::sorcery(t, c).is_none()),
            // Only when Valhalla is missing and brings somebody.
            HECATRICE if from == Some(Location::Hand) => open(&ctx, VALHALLA) || ctx.in_hand(VALHALLA) || waiting(&ctx, Some(HECATRICE)) < 1400.0,
            ONE_FOR_ONE => !(open(&ctx, COURT) && !small(&ctx) && waiting(&ctx, None) >= 2000.0),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            ATHENA => 2900,
            KRISTYA => 3100,
            VALHALLA | COURT => if open(ctx, code) || count(ctx, Location::Hand, code) > 1 { 100 } else { 1900 },
            WINGED_LV10 => 100,
            WINGED_KURIBOH => 500,
            KURIBOH => 400,
            FLUTE => 1500,
            TRANSCENDENT_WINGS => 1500,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        if t.decision.kind != DecisionKind::Idle {
            return None;
        }
        let ctx = t.ctx;
        let ahead = before_battle(t);
        if let Some(i) = t.activate_from(HECATRICE, Location::Hand) {
            if ctx.monsters(ctx.me).is_empty() {
                return t.pick(i);
            }
        }
        // While the field is empty.
        if let Some(i) = t.activate_from(VALHALLA, Location::Hand) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(VALHALLA, Location::SpellTrapZone) {
            if waiting(&ctx, None) >= 1000.0 {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(COURT, Location::Hand) {
            if waiting(&ctx, None) > 0.0 || ctx.hand_size(ctx.me) > 3 {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(COURT, Location::SpellTrapZone) {
            // Kristya comes when nobody else has to.
            if waiting(&ctx, None) >= 1000.0 {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(ATHENA, Location::MonsterZone) {
            let gain = Self::exchange(&ctx, ahead);
            if gain.map_or(false, |g| g >= 300.0 || !ahead || ctx.opp_lp() <= 600) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(ONE_FOR_ONE) {
            return t.pick(i);
        }
        for code in [ENRISE] {
            if let Some(i) = t.activate_from(code, Location::MonsterZone) {
                let target = t.choice(i).at().and_then(|at| ctx.card(at)).and_then(|c| chaos::sorcery(t, c));
                if let Some(at) = target {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        if let Some(i) = t.activate_from(NORLERAS, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some((gain, next)) = Self::bombs(t) {
            if gain >= 1000.0 || gain >= 500.0 && next != FLUTE {
                if let Some(i) = t.activate(next) {
                    return t.pick(i);
                }
            }
        }
        // The planned Synchro Summon goes on below; here Court and a Tribute.
        if let Some(i) = t.activate(FLUTE) {
            let planned = !ctx.pile(ctx.me, Location::Extra).is_empty() && chaos::Pilot::default().plan(t).is_some();
            if !planned {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let ours = ctx.monsters(ctx.me);
        let theirs = ctx.monsters(ctx.opp);
        let threat = ctx.opp_best_attack();
        let ahead = before_battle(t);
        let more = ours.iter().any(|c| c.position.face_up && fairy(&ctx, code_of(&ctx, c)));
        // Court of Justice brings a Fairy beside the Level 1 one.
        let court = (open(&ctx, COURT) || ctx.in_hand(COURT)) && !small(&ctx) && !closed(&ctx) && waiting(&ctx, Some(code)) >= 1400.0;
        Some(match code {
            WINGED_KURIBOH | WATAPON | FREYA if up && court => Some(3000.0 + if code == FREYA { 100.0 } else { 0.0 }),
            FREYA => (up && more).then_some(1500.0),
            WINGED_KURIBOH => (!up && !ours.iter().any(|c| c.attack >= 1500)).then_some(900.0),
            WATAPON | KURIBOH => (!up && ours.is_empty() && threat >= 1500 && ctx.hand_size(ctx.me) <= 1).then_some(100.0),
            WINGED_LV9 | WINGED_LV10 => None,
            OHKA if up => {
                let strikes = ahead && (theirs.is_empty() || theirs.iter().any(|c| ctx.battle_stat(c) < 2400));
                let kept = stands(&ctx, ATHENA) && !closed(&ctx);
                if kept || strikes { Some(if kept { 2600.0 } else { 1900.0 }) } else { None }
            }
            OHKA => None,
            ATHENA | KRISTYA | TETHYS | TUALATIN | INVICIL if up => Self::tribute(t, code).filter(|g| *g >= 900.0).map(|g| 1500.0 + g),
            ATHENA | KRISTYA | TETHYS | TUALATIN | INVICIL => None,
            // No battle destroys him; damage to us does.
            GELLENDUO => if up { (threat < 1700 || theirs.is_empty()).then_some(2000.0) } else { (threat >= 1700).then_some(1900.0) },
            HECATRICE if !open(&ctx, VALHALLA) && !ctx.in_hand(VALHALLA) && left(&ctx, VALHALLA, 3) > 0 => ours.is_empty().then_some(if up { 500.0 } else { 600.0 }),
            MUDORA => {
                let attack = 1500 + 200 * buried(&ctx) as i32;
                if up { (attack >= threat || theirs.is_empty()).then_some(attack as f64 + 100.0) } else { Some(1600.0) }
            }
            HYSTERIC_FAIRY | ZOLGA if up => (threat <= ctx.data(code).attack || theirs.is_empty()).then_some(ctx.data(code).attack as f64),
            SHINING_ANGEL | NOVA_SUMMONER | AGIDO => {
                let strikes = ahead && (theirs.is_empty() || theirs.iter().any(|c| ctx.battle_stat(c) < 1400));
                if up { strikes.then_some(1650.0) } else { Some(1550.0) }
            }
            MARSHMALLON => (!up).then_some(1700.0),
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(choice.code()?) {
            // Nothing else comes after him this turn.
            KRISTYA => {
                let court = open(&ctx, COURT) && !t.memory.activated.contains(&COURT) && !ctx.obs.summon_used && waiting(&ctx, Some(KRISTYA)) >= 2000.0
                    && ctx.hand().into_iter().any(|c| matches!(code_of(&ctx, c), WINGED_KURIBOH | WATAPON | FREYA));
                Some(!court)
            }
            NORLERAS => Some(Self::sweeps(&ctx)),
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let attacks = before_battle(t) || ctx.my_turn() && ctx.phase().is_some_and(|p| p.is_battle());
        match ctx.canonical(code) {
            WINGED_KURIBOH | WATAPON | FREYA | KURIBOH | WINGED_LV10 => Some(if attacks && ctx.monsters(ctx.opp).is_empty() { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE }),
            GELLENDUO => Some(if attacks && ctx.opp_best_attack() < 1700 { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE }),
            WINGED_LV9 | KRISTYA => Some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        // It lives by falling: the next one comes from the Deck.
        let floats = [SHINING_ANGEL, NOVA_SUMMONER].iter().any(|c| ctx.is(attacker, *c));
        if floats && target.position.attack && target.position.face_up {
            let dear = target.attack - attacker.attack;
            return (dear > 0 && dear <= 800 && ctx.my_lp() > 4000 && ctx.deck_size(ctx.me) > 5).then_some(Outcome::Trade);
        }
        None
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let from = choice.at()?.location;
        let battle = !ctx.my_turn() && ctx.phase().is_some_and(|p| p.is_battle());
        Some(match code {
            WATAPON | TETHYS | KRISTYA | TUALATIN | HONEST if from != Location::Hand || code == WATAPON || code == TUALATIN => match code {
                HONEST => return None,
                _ => Response::new(125.0),
            },
            WINGED_LV10 => {
                let (struck, damage) = wrath(&ctx);
                Response::new(if battle && struck > 0 && (damage >= 1000 || ctx.incoming_attack().is_some()) { 180.0 } else { 0.0 })
            }
            TRANSCENDENT_WINGS => {
                let pays = battle && worth_wings(&ctx);
                Response::new(if pays { 97.0 } else { 0.0 })
            }
            FLUTE if !ctx.my_turn() => {
                let wings = battle && is_set(&ctx, TRANSCENDENT_WINGS) && ctx.hand_size(ctx.me) >= 2 && !ctx.monsters(ctx.me).into_iter().any(|c| ctx.is(c, WINGED_KURIBOH)) && worth_wings(&ctx);
                let falling = staples::before_it_goes(&ctx, code, choice.at()?).is_some();
                let shield = direct(&ctx, 1000) && !(is_set(&ctx, TRANSCENDENT_WINGS) && ctx.my_lp() > ctx.opp_attack_potential());
                Response::new(if closed(&ctx) && !falling { 0.0 } else if wings { 96.0 } else if shield || falling { 72.0 } else { 0.0 })
            }
            FLUTE => Response::no(),
            LIMIT_REVERSE if battle && is_set(&ctx, TRANSCENDENT_WINGS) && ctx.hand_size(ctx.me) >= 2 && !is_set(&ctx, FLUTE) && worth_wings(&ctx) && !closed(&ctx) => {
                let back = ctx.graveyard(ctx.me).into_iter().find(|c| ctx.is(c, WINGED_KURIBOH))?;
                if ctx.monsters(ctx.me).into_iter().any(|c| ctx.is(c, WINGED_KURIBOH)) { Response::no() } else { Response::targeting(95.0, vec![back.at]) }
            }
            BATTLE_MANIA if winged(&ctx, true) && ctx.hand_size(ctx.me) >= 2 => Response::new(100.0),
            BERSERKER_CRUSH => {
                let Some(ours) = (match (ctx.battle_attacker(), ctx.battle_target()) {
                    (Some(a), Some(b)) => Some(if a.at.controller == ctx.me { (a, b) } else { (b, a) }),
                    _ => None,
                }) else { return Some(Response::no()) };
                let best = ctx.graveyard(ctx.me).into_iter().map(|c| ctx.view_data(c).attack).max().unwrap_or(0);
                let wins = ctx.is(ours.0, WINGED_KURIBOH) && ours.0.position.face_up && best > ctx.battle_stat(ours.1) && ours.1.at.controller == ctx.opp;
                if wins { Response::targeting(93.0, vec![ours.0.at]) } else { Response::no() }
            }
            // Thrown away against a big attack: a Fiend for the Graveyard, too.
            KURIBOH if from == Location::Hand => {
                let hit = ctx.incoming_attack().map_or(0, |(a, target)| target.map_or(a.attack, |b| if b.position.attack { a.attack - b.attack } else { 0 }));
                let wanted = count(&ctx, Location::Hand, ENRISE) + count(&ctx, Location::Hand, NORLERAS) > 0;
                Response::new(if hit >= ctx.my_lp() || hit >= 1500 || wanted && hit >= 800 { 85.0 } else { 0.0 })
            }
            MULTIPLY if !ctx.my_turn() => {
                let walls = battle && ctx.incoming_attack().is_some() && (ctx.opp_attack_potential() >= 3000 || ctx.opp_attack_potential() >= ctx.my_lp());
                Response::new(if walls && !closed(&ctx) { 74.0 } else { 0.0 })
            }
            DETONATE if !ctx.my_turn() => {
                let gain = Self::bombs(t).filter(|(_, next)| *next == DETONATE).map_or(0.0, |(gain, _)| gain);
                Response::new(if battle && ctx.incoming_attack().is_some() && gain >= 800.0 { 84.0 } else { 0.0 })
            }
            MULTIPLY | DETONATE => Response::no(),
            WINGED_LV9 => Response::new(if arrives(&ctx, WINGED_LV9) >= 1000.0 { 80.0 } else { 0.0 }),
            _ => return None,
        })
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        // To the field, not into the hand, the second of The Flute's ways.
        if t.memory.last_activated.map(|c| t.ctx.canonical(c)) != Some(FLUTE) {
            return None;
        }
        t.choices().last().map(|(i, _)| i)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let place = member.at.location;
        let hint = t.decision.hint;
        let attack = ctx.data(code).attack.max(0) as f64;
        let ahead = before_battle(t);
        match source {
            Some(FLUTE) if place == Location::Deck => {
                let bombs = ctx.my_turn() && (ctx.in_hand(DETONATE) || is_set(&ctx, DETONATE)) && !open(&ctx, COURT);
                let planned = ctx.my_turn() && !ctx.pile(ctx.me, Location::Extra).is_empty() && !ctx.monsters(ctx.me).is_empty();
                let walls = !ctx.my_turn() && is_set(&ctx, MULTIPLY) && !is_set(&ctx, TRANSCENDENT_WINGS);
                return Some(if code == KURIBOH && (bombs || planned || walls) || code == WINGED_KURIBOH && !(bombs || planned || walls) { 9000.0 } else { 100.0 });
            }
            Some(VALHALLA | COURT) if place == Location::Hand => {
                let alone = !(open(&ctx, COURT) && source == Some(VALHALLA)) && !ctx.in_hand(ATHENA);
                return Some(arrives(&ctx, code) + if code == KRISTYA && alone { 500.0 } else { 0.0 });
            }
            Some(ATHENA) if place == Location::MonsterZone => {
                let card = ctx.card(member.at)?;
                return Some(-(card.attack.max(0) as f64) - if card.at.controller == ctx.me && ctx.is(card, KRISTYA) { 5000.0 } else { 0.0 });
            }
            Some(ATHENA) if place == Location::Graveyard => return Some(arrives(&ctx, code)),
            Some(KRISTYA) if place == Location::Graveyard => return Some(match code {
                ATHENA => 5000.0,
                GELLENDUO => 4000.0,
                KRISTYA => 4500.0,
                HONEST => 3500.0,
                _ => attack,
            }),
            Some(TRANSCENDENT_WINGS) if place == Location::Hand && hint == Hint::SpecialSummon => return Some(500.0),
            Some(NOVA_SUMMONER | SHINING_ANGEL) if place == Location::Deck => {
                let more = !ctx.my_turn() && ctx.monsters(ctx.opp).iter().any(|c| c.position.attack && c.battles == 0 && ctx.obs.battle_attacker != Some(c.at));
                let strikes = ctx.my_turn() && ctx.monsters(ctx.opp).is_empty();
                return Some(match code {
                    // Shining Angel brings him in Attack Position only.
                    WINGED_KURIBOH if more && source == Some(NOVA_SUMMONER) && ctx.opp_attack_potential() >= 3000 => 9000.0,
                    MARSHMALLON if more => 8500.0,
                    NOVA_SUMMONER | SHINING_ANGEL if more => 8000.0 + if Some(code) == source { 0.0 } else { 100.0 },
                    HONEST if !more => 7000.0,
                    WINGED_KURIBOH if ctx.in_hand(ATHENA) || ctx.in_hand(KRISTYA) || ctx.in_hand(INVICIL) => 5000.0,
                    _ if strikes => attack,
                    MARSHMALLON => 4000.0,
                    _ => attack,
                });
            }
            Some(AGIDO) if place == Location::Graveyard => return Some(arrives(&ctx, code)),
            Some(ONE_FOR_ONE) if place == Location::Deck => return Some(match code {
                FREYA => 3000.0,
                WINGED_KURIBOH => 2500.0,
                _ => 1000.0,
            }),
            Some(BERSERKER_CRUSH) if place == Location::Graveyard => return Some(attack),
            Some(CREATURE_SWAP) if place == Location::MonsterZone => {
                let card = ctx.card(member.at)?;
                let gift = match code {
                    WINGED_KURIBOH | SHINING_ANGEL | NOVA_SUMMONER | GIANT_GERM | AGIDO => 700.0,
                    _ => 0.0,
                };
                return Some(3000.0 - stays(&ctx, card, false) + gift);
            }
            _ => {}
        }
        match hint {
            Hint::Discard => Self::throws(&ctx, code).map(|price| 2000.0 - price),
            Hint::ToGraveyard if place == Location::Hand => Self::throws(&ctx, code).map(|price| 2000.0 - price),
            Hint::Tribute | Hint::Release if place == Location::MonsterZone && matches!(source, Some(TRANSCENDENT_WINGS)) => None,
            Hint::Tribute if place == Location::MonsterZone => {
                let card = ctx.card(member.at)?;
                // Over a Fiend, Invicil negates their Traps.
                let fiend = ctx.in_hand(INVICIL) && !ctx.set_backrow(ctx.opp).is_empty() && ctx.view_data(card).race & races::FIEND != 0;
                Some(3000.0 - Self::price(&ctx, card, ahead) + if fiend { 500.0 } else { 0.0 })
            }
            _ => None,
        }
    }

    fn continue_optional_selection(&self, _t: &Turn) -> bool {
        false
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let subject = t.decision.subject.map(|c| t.ctx.canonical(c))?;
        matches!(subject, WATAPON | TETHYS | TUALATIN | KRISTYA | NOVA_SUMMONER | SHINING_ANGEL | AGIDO).then_some(true)
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        // Two cards of the hand pay for Transcendent Wings.
        let pays = winged(&ctx, false) && ctx.hand_size(ctx.me) <= 3;
        match code {
            FLUTE | TRANSCENDENT_WINGS => Some(true),
            MULTIPLY | DETONATE => Some(!pays),
            VALHALLA | COURT | ONE_FOR_ONE => Some(false),
            _ if pays && ctx.data(code).is_trap() && ctx.hand_size(ctx.me) <= 2 => Some(false),
            _ => None,
        }
    }
}
