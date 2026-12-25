//! Tokens: small bodies made by one card, and the monsters and effects they are paid to.
//!
//! The makers that forbid other Summons (Stray Lambs; Scapegoat and Fires of Doomsday, which wait face-down) are for a turn
//! that would Summon nothing better, Phantom Skyblaster and Fiend's Sanctuary for the turn itself. What the Tokens become is
//! each list's own: Tributes of a Monarch, two bodies without ATK for Reptilianne Vaskii, three Fiends for Raviel, Synchro
//! Material beside a Tuner, shots of Cannon Soldier, or a gift that Token Feastevil turns into damage. Every payment takes
//! the Token that is worth least, and theirs before ours where the card allows it.
//!
//! A hand of large monsters and no body to pay them with is how these decks lose. Soul Exchange therefore takes any monster
//! of theirs for a Monarch that finds something to take; at the hand limit the large ones go first. Tokens lie down, but for
//! the last blow, and Metal Fiend Token stands: what attacks it hurts them.
use ygo_policies::agent::{value, Response, Strategy, Turn};
use ygo_policies::cards::types;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};

const ALIEN_BRAIN: u32 = 17490535;
const ALLY_OF_JUSTICE_CATASTOR: u32 = 26593852;
const BATTLE_FADER: u32 = 19665973;
const BLAST_SPHERE: u32 = 26302522;
const BRIONAC_DRAGON_OF_THE_ICE_BARRIER: u32 = 50321796;
const CAIUS_THE_SHADOW_MONARCH: u32 = 9748752;
const CANNON_SOLDIER: u32 = 11384280;
const CANNON_SOLDIER_MK_2: u32 = 14702066;
const CLONING: u32 = 86871614;
const CLOUDIAN_SHEEP_CLOUD: u32 = 56597272;
const COSMIC_COMPASS: u32 = 27450400;
const DANDYLION: u32 = 15341821;
const DARK_HIGHLANDER: u32 = 75326861;
const DARK_ROOM_OF_NIGHTMARE: u32 = 85562745;
const DARK_RULER_HA_DES: u32 = 53982768;
const DOPPELWARRIOR: u32 = 53855409;
const DRILL_WARRIOR: u32 = 3429238;
const FIENDS_SANCTUARY: u32 = 24874630;
const FIRES_OF_DOOMSDAY: u32 = 46173679;
const FOOLISH_BURIAL: u32 = 81439173;
const GLOW_UP_BULB: u32 = 67441435;
const JUNK_ARCHER: u32 = 42810973;
const JUNK_DESTROYER: u32 = 74860293;
const JUNK_SYNCHRON: u32 = 63977008;
const JUST_DESSERTS: u32 = 24068492;
const KURAZ_THE_LIGHT_MONARCH: u32 = 57666212;
const LAVA_GOLEM: u32 = 102380;
const METABO_GLOBSTER: u32 = 49808196;
const NIGHTMARE_ARCHFIENDS: u32 = 42956963;
const NITRO_WARRIOR: u32 = 18013090;
const OJAMA_TRIO: u32 = 29843091;
const ONE_FOR_ONE: u32 = 2295440;
const PHANTOM_SKYBLASTER: u32 = 12958919;
const QUICKDRAW_SYNCHRON: u32 = 20932152;
const RAVIEL_LORD_OF_PHANTASMS: u32 = 69890967;
const REFLECT_BOUNDER: u32 = 2851070;
const REPTILIANNE_VASKII: u32 = 16886617;
const ROAD_WARRIOR: u32 = 2322421;
const SANGAN: u32 = 26202165;
const SCAPEGOAT: u32 = 73915051;
const SOLIDARITY: u32 = 86780027;
const SOUL_EXCHANGE: u32 = 68005187;
const SPORE: u32 = 11747708;
const STRAY_LAMBS: u32 = 60764581;
const TOKEN_FEASTEVIL: u32 = 83675475;
const TOKEN_STAMPEDE: u32 = 14342283;
const TOKEN_SUNDAE: u32 = 52971673;
const TRISHULA_DRAGON_OF_THE_ICE_BARRIER: u32 = 52687916;
const TUNING: u32 = 96363153;
const ZABORG_THE_THUNDER_MONARCH: u32 = 51945556;
const GRANMARG_THE_ROCK_MONARCH: u32 = 60229110;
const METAL_FIEND_TOKEN: u32 = 24874631;


#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

const PATIENT: bool = false;
const SAVES_REBORN: bool = false;

fn token(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).is(types::TOKEN)
}

/// A body we give away gladly: a Token, or a monster that has done its work or acts when it goes.
fn spent(ctx: &Ctx, card: &CardView) -> bool {
    token(ctx, card)
        || card.code.is_some_and(|k| matches!(ctx.canonical(k), DANDYLION | SANGAN | BATTLE_FADER | METABO_GLOBSTER | PHANTOM_SKYBLASTER | COSMIC_COMPASS))
        || card.position.face_up && !card.position.attack && card.attack >= 2000 && card.defense < 1000
}

/// Tokens that may be Tributed for this monster: those of Fires of Doomsday only for DARK ones, those of Scapegoat for none.
fn pays(ctx: &Ctx, card: &CardView, code: u32) -> bool {
    let name = card.code.map_or(0, |k| ctx.canonical(k));
    let near = |maker: u32| name > maker && name <= maker + 4;
    let dark = ctx.data(code).attribute == DARK;
    !(near(SCAPEGOAT) || near(METABO_GLOBSTER) || near(CLOUDIAN_SHEEP_CLOUD) || near(FIRES_OF_DOOMSDAY) && !dark)
}

const DARK: u32 = 32;

/// The big monster of the hand that waits for one Tribute.
fn waiting<'a>(ctx: &Ctx<'a>) -> Option<&'a CardView> {
    ctx.hand().into_iter().filter(|c| ctx.view_data(c).tributes() == 1).max_by_key(|c| ctx.view_data(c).attack)
}

fn fodder(ctx: &Ctx, code: u32) -> usize {
    ctx.monsters(ctx.me).into_iter().filter(|c| spent(ctx, c) && pays(ctx, c, code)).count()
}

fn fiend(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).race == FIEND
}

const FIEND: u32 = 8;

/// The makers whose turn allows no other Summon.
fn still(code: u32) -> bool {
    matches!(code, STRAY_LAMBS | SCAPEGOAT | FIRES_OF_DOOMSDAY)
}

/// What the best cards of theirs are worth, as many as Token Sundae would take.
fn sundae(ctx: &Ctx) -> i32 {
    let count = ctx.monsters(ctx.me).iter().filter(|c| token(ctx, c)).count();
    let mut theirs: Vec<i32> = ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).filter(|c| !token(ctx, c)).map(|c| ctx.threat(c)).collect();
    theirs.sort_unstable_by(|a, b| b.cmp(a));
    if theirs.len() < count { 0 } else { theirs.iter().take(count).sum::<i32>() - 500 * count as i32 }
}

fn quiet(ctx: &Ctx) -> bool {
    !ctx.my_turn() && ctx.obs.chain.is_empty()
}

fn feast_ready(ctx: &Ctx) -> bool {
    ctx.spell_traps(ctx.me).iter().any(|c| ctx.is(c, TOKEN_FEASTEVIL)) && !ctx.wasted(TOKEN_FEASTEVIL)
}

/// Whether this Tuner may make that Synchro Monster out of so many others: some ask for a Synchron, for whom Quickdraw
/// Synchron stands in, and he stands in for nothing else.
fn makes(tuner: u32, code: u32, others: u32) -> bool {
    match code {
        JUNK_ARCHER | JUNK_DESTROYER => matches!(tuner, JUNK_SYNCHRON | QUICKDRAW_SYNCHRON),
        NITRO_WARRIOR | DRILL_WARRIOR => tuner == QUICKDRAW_SYNCHRON,
        ROAD_WARRIOR => tuner == QUICKDRAW_SYNCHRON && others >= 2,
        TRISHULA_DRAGON_OF_THE_ICE_BARRIER => tuner != QUICKDRAW_SYNCHRON && others >= 2,
        _ => tuner != QUICKDRAW_SYNCHRON,
    }
}

impl Pilot {
    /// The best Synchro Monster this Tuner would make with our bodies, less what they are worth.
    fn synchro(&self, ctx: &Ctx, tuner: u32) -> Option<i32> {
        let mut bodies: Vec<(u32, i32)> = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.level > 0 && !ctx.view_data(c).is_tuner())
            .map(|c| (c.level, if token(ctx, c) { 100 } else { value(self, ctx, None, Some(c)) / 2 })).collect();
        if tuner == JUNK_SYNCHRON {
            // He brings one along out of the Graveyard.
            let brought = ctx.graveyard(ctx.me).into_iter().map(|c| ctx.view_data(c)).filter(|d| d.is_monster() && !d.is_tuner() && (1..=2).contains(&d.level)).map(|d| d.level).max();
            bodies.extend(brought.map(|level| (level, 0)));
        }
        let level = ctx.data(tuner).level;
        let extra: Vec<u32> = ctx.pile(ctx.me, Location::Extra).into_iter().filter_map(|c| c.code).map(|k| ctx.canonical(k)).filter(|k| ctx.data(*k).is(types::SYNCHRO)).collect();
        (1u32..1 << bodies.len().min(6))
            .filter_map(|set| {
                let used = bodies.iter().enumerate().filter(|(i, _)| set >> i & 1 == 1).map(|(_, b)| *b);
                let (levels, cost) = used.fold((level, 0), |(l, c), (a, b)| (l + a, c + b));
                extra.iter().filter(|k| ctx.data(**k).level == levels && makes(tuner, **k, set.count_ones())).map(|k| value(self, ctx, Some(*k), None) - cost).max()
            })
            .max()
    }

    /// Quickdraw Synchron costs a monster of the hand: one we can spare, and only for the Synchro Summon he is for.
    fn quickdraw(&self, ctx: &Ctx) -> bool {
        let spare = ctx.hand().into_iter().any(|c| ctx.view_data(c).is_monster() && !ctx.is(c, QUICKDRAW_SYNCHRON) || ctx.hand().iter().filter(|c| ctx.is(c, QUICKDRAW_SYNCHRON)).count() > 1);
        spare && self.synchro(ctx, QUICKDRAW_SYNCHRON).is_some_and(|worth| worth >= 1700)
    }

    /// The Summon this turn that Stray Lambs would forbid is worth more than two Lambs.
    fn better_summon(&self, t: &Turn) -> bool {
        let ctx = t.ctx;
        let threat = ctx.opp_best_attack();
        ctx.hand().into_iter().any(|c| {
            let data = ctx.view_data(c);
            let code = c.code.map_or(0, |k| ctx.canonical(k));
            data.is_monster() && match data.tributes() {
                0 => code == PHANTOM_SKYBLASTER || matches!(code, REFLECT_BOUNDER | QUICKDRAW_SYNCHRON) || data.attack >= 1700 && data.attack >= threat,
                1 => fodder(&ctx, code) > 0 || ctx.in_hand(SOUL_EXCHANGE) && !ctx.monsters(ctx.opp).is_empty(),
                _ => false,
            }
        })
    }

    /// Every monster of ours thrown at them one after the other.
    fn volley(&self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let shooters = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && (ctx.is(c, CANNON_SOLDIER) || ctx.is(c, CANNON_SOLDIER_MK_2))).count();
        if shooters == 0 || ctx.effects_drained() {
            return None;
        }
        let i = t.activate_from(CANNON_SOLDIER, Location::MonsterZone).or_else(|| t.activate_from(CANNON_SOLDIER_MK_2, Location::MonsterZone))?;
        let count = ctx.monsters(ctx.me).len() as i32;
        let more = if ctx.face_up_on_field(ctx.me, DARK_ROOM_OF_NIGHTMARE) { 300 } else { 0 };
        let each = 500 + more;
        // The second model throws two at a time, for 1500.
        if ctx.face_up_on_field(ctx.me, CANNON_SOLDIER_MK_2) {
            let pairs = count / 2 * (1500 + more) + if ctx.face_up_on_field(ctx.me, CANNON_SOLDIER) { count % 2 * each } else { 0 };
            if pairs >= ctx.opp_lp() {
                return t.activate_from(CANNON_SOLDIER_MK_2, Location::MonsterZone).or(Some(i)).and_then(|i| t.pick(i));
            }
        }
        let tokens = ctx.monsters(ctx.me).into_iter().filter(|c| token(&ctx, c) && c.attack < 1000).count() as i32;
        let over = !(ctx.main1() && t.has(ChoiceKind::EnterBattle));
        // For the win; or what is left over behind two that stay as walls.
        if count * each >= ctx.opp_lp() || over && tokens >= 3 {
            return t.pick(i);
        }
        None
    }

    /// Their monster for Soul Exchange, when a big one of ours waits for its Tribute: any of theirs where we have no body to
    /// give, else one worth a card. It costs the Battle Phase.
    fn exchange(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        let waits = waiting(&ctx).filter(|c| c.attack >= 1900 || ctx.view_data(c).attack >= 1900).and_then(|c| c.code)?;
        if ctx.obs.summon_used || !ctx.main1() {
            return None;
        }
        let blows: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.attack && ctx.can_attack(c)).map(|c| c.attack).sum();
        let best = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, SOUL_EXCHANGE, true, false)).max_by_key(|c| ctx.threat(c))?;
        // Zaborg behind their only monster would take himself.
        if !ctx.hand().into_iter().any(|c| ctx.view_data(c).tributes() == 1 && c.code.is_some_and(|k| self.arrival(&ctx, ctx.canonical(k), true).is_some())) {
            return None;
        }
        let need = if fodder(&ctx, ctx.canonical(waits)) == 0 { 0 } else { 1500 };
        (blows < 1500 && ctx.threat(best) >= need).then_some(best.at)
    }

    /// What a Monarch takes as he comes; `None` where he would have to take a card of ours that is no Token.
    fn arrival(&self, ctx: &Ctx, code: u32, lent: bool) -> Option<f64> {
        let mut theirs: Vec<i32> = ctx.monsters(ctx.opp).into_iter().map(|c| ctx.threat(c)).collect();
        theirs.sort_unstable();
        if lent {
            theirs.pop();
        }
        let backrow = ctx.spell_traps(ctx.opp).into_iter().map(|c| ctx.threat(c)).max();
        let monsters = theirs.last().copied();
        // One more than the Tribute.
        let spare = ctx.monsters(ctx.me).into_iter().filter(|c| token(ctx, c)).count() > usize::from(!lent);
        let hidden = |player: u8| ctx.monsters(player).into_iter().filter(|c| !c.position.face_up).count() + ctx.set_backrow(player).len();
        match code {
            ZABORG_THE_THUNDER_MONARCH => monsters.map(|m| m as f64 * 0.7).or(spare.then_some(-100.0)),
            CAIUS_THE_SHADOW_MONARCH => monsters.max(backrow).map(|m| m as f64 * 0.7 + 100.0).or(spare.then_some(200.0)),
            GRANMARG_THE_ROCK_MONARCH if hidden(ctx.opp) > 0 => Some(900.0),
            GRANMARG_THE_ROCK_MONARCH => (hidden(ctx.me) == 0).then_some(0.0),
            KURAZ_THE_LIGHT_MONARCH => {
                let best = monsters.max(backrow).unwrap_or(0) as f64;
                Some(300.0 + (best * 0.7).max(if spare { 600.0 } else { 0.0 }))
            }
            _ => Some(0.0),
        }
    }

    /// Two or three for Raviel: Fiends that are worth less than he is.
    fn raviel(&self, ctx: &Ctx) -> bool {
        let mut fiends: Vec<i32> = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && fiend(ctx, c)).map(|c| if token(ctx, c) { 200 } else { value(self, ctx, None, Some(c)) }).collect();
        fiends.sort_unstable();
        fiends.len() >= 3 && fiends.iter().take(3).sum::<i32>() <= 5200
    }

    /// Lava Golem: two monsters of theirs for one that burns them.
    fn golem(&self, ctx: &Ctx) -> bool {
        let mut theirs: Vec<i32> = ctx.monsters(ctx.opp).into_iter().map(|c| ctx.threat(c)).collect();
        theirs.sort_unstable_by(|a, b| b.cmp(a));
        let held = !ctx.monsters(ctx.me).is_empty() || !ctx.set_backrow(ctx.me).is_empty() || ctx.my_lp() > 5000;
        theirs.len() >= 2 && theirs[0] + theirs[1] >= 2800 && held
    }
}

impl Strategy for Pilot {
    fn times(&self, t: &Turn, choice: &Choice) -> bool {
        choice.kind == ChoiceKind::Activate && choice.code().is_some_and(|k| t.ctx.canonical(k) == SOUL_EXCHANGE) && self.exchange(t).is_some()
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let (Some(code), Some(at)) = (choice.code(), choice.at()) else { return false };
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        match ctx.canonical(code) {
            STRAY_LAMBS => ctx.obs.summon_used || [FOOLISH_BURIAL, ONE_FOR_ONE].iter().any(|c| ctx.in_hand(*c)) || self.quickdraw(&ctx) || self.better_summon(t) || ctx.free_monster_zones(ctx.me) < 2,
            // Its Token costs 1000 a turn: it is made to be used at once, or when nothing else stands before an attack.
            FIENDS_SANCTUARY => {
                let hand = |code: u32| ctx.in_hand(code);
                let tribute = !ctx.obs.summon_used && waiting(&ctx).and_then(|c| c.code).is_some_and(|k| fodder(&ctx, ctx.canonical(k)) == 0);
                let crowd = !ctx.obs.summon_used && hand(PHANTOM_SKYBLASTER);
                let raviel = hand(RAVIEL_LORD_OF_PHANTASMS) && ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && fiend(&ctx, c)).count() == 2;
                let bare = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.attack == 0).count();
                let serpent = hand(REPTILIANNE_VASKII) && !ctx.face_up_on_field(ctx.me, REPTILIANNE_VASKII)
                    && bare + ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.attack == 0).count() == 1;
                let tuner = ctx.monsters(ctx.me).into_iter().any(|c| c.position.face_up && ctx.view_data(c).is_tuner())
                    || !ctx.obs.summon_used && ctx.hand().into_iter().any(|c| ctx.view_data(c).is_tuner() && ctx.view_data(c).tributes() == 0);
                let wall = ctx.monsters(ctx.me).is_empty() && ctx.obs.summon_used && !ctx.monsters(ctx.opp).is_empty() && ctx.my_lp() <= 4000;
                // The Token stands in Attack Position: what is dealt to it in battle, they take themselves.
                let shield = ctx.opp_best_attack() >= 1000 && !hand(REPTILIANNE_VASKII) && (ctx.obs.summon_used || waiting(&ctx).is_none());
                !(tribute || crowd || raviel || serpent || tuner || wall || shield)
            }
            TOKEN_SUNDAE => sundae(&ctx) < 1600,
            CANNON_SOLDIER | CANNON_SOLDIER_MK_2 => at.location == Location::MonsterZone && {
                let count = ctx.monsters(ctx.me).len() as i32;
                let tokens = ctx.monsters(ctx.me).into_iter().filter(|c| token(&ctx, c) && c.attack < 1000).count();
                count * if ctx.canonical(code) == CANNON_SOLDIER_MK_2 { 900 } else { 800 } < ctx.opp_lp() && (tokens < 3 || ctx.main1() && t.has(ChoiceKind::EnterBattle))
            },
            SOLIDARITY => {
                let races: Vec<u32> = ctx.graveyard(ctx.me).into_iter().map(|c| ctx.view_data(c)).filter(|d| d.is_monster()).map(|d| d.race).collect();
                races.is_empty() || races.iter().any(|r| *r != races[0])
            }
            GLOW_UP_BULB => at.location == Location::Graveyard && self.synchro(&ctx, GLOW_UP_BULB).is_none_or(|worth| worth < 1800),
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        if ctx.data(code).is(types::TOKEN) {
            return Some(150 + ctx.data(code).attack.max(0));
        }
        Some(match code {
            RAVIEL_LORD_OF_PHANTASMS => 3600,
            REPTILIANNE_VASKII => 3000,
            KURAZ_THE_LIGHT_MONARCH => 2500,
            PHANTOM_SKYBLASTER => 1900,
            STRAY_LAMBS | FIENDS_SANCTUARY => 1300,
            LAVA_GOLEM => 2400,
            METABO_GLOBSTER => 900,
            BLAST_SPHERE => 1700,
            REFLECT_BOUNDER => 1800,
            TRISHULA_DRAGON_OF_THE_ICE_BARRIER => 3300,
            JUNK_DESTROYER => 3000,
            BRIONAC_DRAGON_OF_THE_ICE_BARRIER | NITRO_WARRIOR => 2700,
            DARK_HIGHLANDER => 2600,
            ALLY_OF_JUSTICE_CATASTOR | JUNK_ARCHER | ROAD_WARRIOR => 2500,
            DRILL_WARRIOR => 2400,
            NIGHTMARE_ARCHFIENDS | TOKEN_FEASTEVIL => 1200,
            _ => return None,
        })
    }

    fn patient(&self) -> bool {
        PATIENT
    }
    fn saves_reborn(&self) -> bool {
        SAVES_REBORN
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        for code in [DARK_ROOM_OF_NIGHTMARE, SOLIDARITY] {
            if !ctx.face_up_on_field(ctx.me, code) || code == SOLIDARITY {
                if let Some(i) = t.activate_from(code, Location::Hand) {
                    return t.pick(i);
                }
            }
        }
        if let Some(i) = self.volley(t) {
            return Some(i);
        }
        if t.memory.activated.iter().any(|c| ctx.canonical(*c) == SOUL_EXCHANGE) && !ctx.obs.summon_used {
            // The Tribute is theirs: whoever takes the most besides.
            let bought = |c: &Choice| c.code().filter(|k| c.kind == ChoiceKind::NormalSummon && ctx.data(*k).tributes() > 0);
            let best = t.choices().filter(|(i, _)| t.fresh(*i)).filter_map(|(i, c)| Some((i, self.arrival(&ctx, ctx.canonical(bought(c)?), true)?)))
                .max_by(|a, b| a.1.total_cmp(&b.1)).map(|b| b.0);
            if let Some(i) = best {
                return t.pick(i);
            }
        }
        if let Some(at) = self.exchange(t) {
            if let Some(i) = t.activate(SOUL_EXCHANGE) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        // Dandylion into the Graveyard before anything forbids his Tokens.
        for code in [FOOLISH_BURIAL, TUNING, GLOW_UP_BULB] {
            if let Some(i) = t.activate(code) {
                return t.pick(i);
            }
        }
        if self.quickdraw(&ctx) {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(QUICKDRAW_SYNCHRON), Some(Location::Hand)) {
                return t.pick(i);
            }
        }
        if self.golem(&ctx) {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(LAVA_GOLEM), Some(Location::Hand)) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(TOKEN_SUNDAE) {
            return t.pick(i);
        }
        if self.raviel(&ctx) {
            if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(RAVIEL_LORD_OF_PHANTASMS), Some(Location::Hand)) {
                return t.pick(i);
            }
        }
        // A gift that is destroyed as it arrives: 1100 for each of the three.
        if feast_ready(&ctx) && ctx.monsters(ctx.me).into_iter().any(|c| spent(&ctx, c)) {
            if let Some(i) = t.activate_from(NIGHTMARE_ARCHFIENDS, Location::SpellTrapZone) {
                return t.pick(i);
            }
        }
        for code in [FIENDS_SANCTUARY, STRAY_LAMBS] {
            if let Some(i) = t.activate(code) {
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
        let threat = ctx.opp_best_attack();
        let theirs = ctx.monsters(ctx.opp);
        match code {
            PHANTOM_SKYBLASTER => {
                let brought = (ours.len() + 1).min(ctx.free_monster_zones(ctx.me).saturating_sub(1)) as f64;
                // Alone before a bigger attacker he buys no time: Blast Sphere and Reflect Bounder do.
                let beaten = brought <= 1.0 && threat > 1100;
                Some(if up { (brought > 0.0 && !ctx.effects_drained()).then_some(if beaten { 2100.0 } else { 1900.0 + 700.0 * brought }) } else { None })
            }
            // Attacked face-down he takes the attacker with him and burns its ATK.
            BLAST_SPHERE => Some((!up).then_some(2500.0)),
            REFLECT_BOUNDER if up => Some(Some(2300.0 + if threat > 1700 { 700.0 } else { 0.0 })),
            // 1900 ATK for a Token, and 1500 for every two that are left.
            CANNON_SOLDIER_MK_2 if up => {
                let paid = fodder(&ctx, code) > 0;
                let pairs = ours.len() as i32 / 2 * 1500;
                Some(if pairs >= ctx.opp_lp() { Some(9000.0) } else { (paid && threat < 2000).then_some(2450.0) })
            }
            CANNON_SOLDIER | CANNON_SOLDIER_MK_2 if up => {
                let count = ours.len() as i32 + 1;
                Some(Some(if count * 500 >= ctx.opp_lp() { 9000.0 } else if threat > 1400 { 500.0 } else { 1500.0 + 150.0 * ours.len() as f64 }))
            }
            CANNON_SOLDIER | CANNON_SOLDIER_MK_2 => Some(Some(1300.0)),
            COSMIC_COMPASS => Some(if up { (theirs.len() >= 2).then_some(1400.0 + 500.0 * theirs.len().min(4) as f64) } else { Some(200.0) }),
            // The Tribute of a DARK monster, face-up: three Fiends come for him. He is Summoned in Attack for that, when
            // he may be expected to be there next turn.
            METABO_GLOBSTER => {
                let next = ctx.in_hand(DARK_RULER_HA_DES) || ctx.in_hand(CAIUS_THE_SHADOW_MONARCH);
                Some(if next && theirs.is_empty() { Some(if up { 1800.0 } else { 1200.0 }) } else { (!up).then_some(if next { 1500.0 } else { 300.0 }) })
            }
            KURAZ_THE_LIGHT_MONARCH if up => {
                let least = ours.iter().map(|c| if spent(&ctx, c) { 0 } else { c.attack }).min()?;
                let left = ours.iter().filter(|c| token(&ctx, c)).count().saturating_sub(1).min(2) as f64;
                let best = theirs.iter().map(|c| ctx.threat(c)).max().unwrap_or(0) as f64;
                Some((least < 1500).then_some(2700.0 + 800.0 * left + if left < 2.0 { (best - 900.0).max(0.0) } else { 0.0 } - least as f64 / 2.0))
            }
            DARK_RULER_HA_DES if up => {
                let least = ours.iter().map(|c| if spent(&ctx, c) { 0 } else { c.attack }).min()?;
                let globster = ours.iter().any(|c| ctx.is(c, METABO_GLOBSTER) && c.position.face_up);
                Some((least < 1700).then_some(3100.0 + if globster { 1500.0 } else { 0.0 } - least as f64 / 2.0))
            }
            ZABORG_THE_THUNDER_MONARCH | CAIUS_THE_SHADOW_MONARCH | GRANMARG_THE_ROCK_MONARCH if up => {
                let least = ours.iter().map(|c| if spent(&ctx, c) && pays(&ctx, c, code) { 0 } else { c.attack.max(0) + 300 }).min()?;
                let takes = if ctx.effects_drained() { Some(0.0) } else { self.arrival(&ctx, code, false) };
                Some(takes.filter(|takes| least < 2000 || *takes >= 1500.0).map(|takes| 2700.0 + takes - least as f64 / 2.0))
            }
            LAVA_GOLEM | RAVIEL_LORD_OF_PHANTASMS | REPTILIANNE_VASKII | BATTLE_FADER | QUICKDRAW_SYNCHRON => Some(None),
            // Beside our Tokens a Tuner is a Synchro Monster.
            _ if up && ctx.data(code).is_tuner() && ctx.data(code).tributes() == 0 => {
                let worth = self.synchro(&ctx, code).filter(|worth| *worth >= 1300 && !ctx.effects_drained())?;
                Some(Some(2600.0 + worth as f64 / 2.0))
            }
            _ => None,
        }
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        match ctx.canonical(choice.code()?) {
            RAVIEL_LORD_OF_PHANTASMS => Some(self.raviel(&ctx)),
            LAVA_GOLEM => Some(self.golem(&ctx)),
            QUICKDRAW_SYNCHRON => Some(self.quickdraw(&ctx)),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        // He is there to be attacked, and Blast Sphere as well.
        let ctx = t.ctx;
        !((ctx.is(card, REFLECT_BOUNDER) || ctx.is(card, METAL_FIEND_TOKEN)) && card.position.attack || ctx.is(card, BLAST_SPHERE) && !card.position.face_up)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let tokens = |player: u8| ctx.monsters(player).into_iter().filter(|c| token(&ctx, c)).count() as i32;
        let end = ctx.phase() == Some(Phase::End);
        let down = t.view(choice).is_some_and(|c| !c.position.face_up);
        Some(match code {
            PHANTOM_SKYBLASTER => {
                if ctx.phase() != Some(Phase::Standby) {
                    return Some(Response::new(120.0));
                }
                // It costs the Skyblasters' attacks: nothing where they would not attack.
                let ours = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.code.is_some_and(|k| (PHANTOM_SKYBLASTER..=PHANTOM_SKYBLASTER + 1).contains(&ctx.canonical(k)))).count() as i32;
                if !ctx.monsters(ctx.opp).is_empty() || ours * 300 >= ctx.opp_lp() { Response::new(120.0) } else { Response::no() }
            }
            METABO_GLOBSTER | DANDYLION | RAVIEL_LORD_OF_PHANTASMS | COSMIC_COMPASS | REFLECT_BOUNDER | BLAST_SPHERE => Response::new(120.0),
            KURAZ_THE_LIGHT_MONARCH => {
                let gain = tokens(ctx.me) > 0 || ctx.monsters(ctx.opp).into_iter().chain(ctx.spell_traps(ctx.opp)).any(|c| ctx.threat(c) >= 1200);
                if gain { Response::new(120.0) } else { Response::no() }
            }
            TOKEN_FEASTEVIL => {
                let (theirs, ours) = (tokens(ctx.opp), tokens(ctx.me));
                let archfiends = ctx.monsters(ctx.opp).into_iter().filter(|c| token(&ctx, c) && c.attack >= 2000).count() as i32;
                let burn = (theirs + ours) * 300 + archfiends * 800;
                if burn >= ctx.opp_lp() || theirs >= 2 && theirs > ours { Response::new(200.0) } else { Response::no() }
            }
            NIGHTMARE_ARCHFIENDS => {
                let gift = ctx.monsters(ctx.me).into_iter().any(|c| spent(&ctx, c));
                if feast_ready(&ctx) && gift && (ctx.my_turn() || end) { Response::new(90.0) } else { Response::no() }
            }
            OJAMA_TRIO => {
                let use_for = ctx.in_hand(REPTILIANNE_VASKII) || feast_ready(&ctx) || ctx.monsters(ctx.opp).len() >= 2;
                if quiet(&ctx) && end && use_for { Response::new(60.0) } else { Response::no() }
            }
            ALIEN_BRAIN => match ctx.battle_attacker() {
                Some(a) if a.attack < 1400 => Response::no(),
                _ => Response::new(130.0),
            },
            CLONING => {
                let best = ctx.obs.event_cards.iter().filter_map(|(at, _)| ctx.card(*at)).map(|c| c.attack).max().unwrap_or(ctx.opp_best_attack());
                if best >= 1400 || waiting(&ctx).is_some() { Response::new(80.0) } else { Response::no() }
            }
            // What would be destroyed anyway is thrown.
            CANNON_SOLDIER | CANNON_SOLDIER_MK_2 if at.location == Location::MonsterZone => return None,
            // Our Tokens become fighters, and the first of them to fall each turn stays.
            TOKEN_STAMPEDE if down => {
                let (ours, theirs) = (tokens(ctx.me), tokens(ctx.opp));
                let attacked = ctx.incoming_attack().is_some_and(|(_, target)| target.is_some_and(|c| token(&ctx, c)));
                if ours > theirs && ctx.obs.chain.is_empty() && !ctx.face_up_on_field(ctx.me, TOKEN_STAMPEDE) && (attacked || ours >= 2 && !ctx.my_turn() && end) { Response::new(70.0) } else { Response::no() }
            }
            JUST_DESSERTS if down => {
                let burn = ctx.monsters(ctx.opp).len() as i32 * 500;
                if burn >= ctx.opp_lp() || burn >= 1500 && quiet(&ctx) { Response::new(50.0) } else { Response::no() }
            }
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = t.ctx;
        match t.decision.subject.map(|c| ctx.canonical(c))? {
            // One more Token as long as there is room.
            PHANTOM_SKYBLASTER => Some(true),
            FIENDS_SANCTUARY => Some(upkeep(&ctx)),
            code if code > FIENDS_SANCTUARY && code <= FIENDS_SANCTUARY + 2 => Some(upkeep(&ctx)),
            _ => None,
        }
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let code = ctx.canonical(member.code?);
        let card = ctx.card(member.at);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let ours = member.at.controller == ctx.me;
        let field = member.at.location == Location::MonsterZone;
        match t.decision.hint {
            Hint::Release | Hint::Tribute if field && !ours => Some(8000.0 + ctx.threat(card?) as f64),
            Hint::Release | Hint::Tribute if field => {
                let card = card?;
                let dark = ctx.my_turn() && (ctx.in_hand(DARK_RULER_HA_DES) || ctx.in_hand(CAIUS_THE_SHADOW_MONARCH));
                Some(match code {
                    METABO_GLOBSTER if dark && card.position.face_up && source.is_none_or(|s| s != CANNON_SOLDIER) => 6500.0,
                    DANDYLION => 6200.0,
                    CANNON_SOLDIER | CANNON_SOLDIER_MK_2 => -5000.0,
                    BATTLE_FADER => 5600.0,
                    _ if token(&ctx, card) => 6000.0 - card.attack as f64,
                    SANGAN => 5000.0,
                    // Spent, or as good as beaten where it stands.
                    _ if spent(&ctx, card) => 4000.0 - card.attack as f64 / 2.0,
                    _ => -(value(self, &ctx, Some(code), Some(card)) as f64),
                })
            }
            // Eight in the hand: a big monster too many before what works by itself.
            Hint::Discard if ours && ctx.phase() == Some(Phase::End) && member.at.location == Location::Hand => {
                let big = ctx.hand().into_iter().filter(|c| ctx.view_data(c).tributes() > 0).count();
                let same = ctx.hand().into_iter().filter(|c| ctx.is(c, code)).count();
                Some(match code {
                    DANDYLION => 6000.0,
                    _ if ctx.data(code).tributes() > 0 && ctx.data(code).is_monster() => if big >= 2 { 4000.0 + 500.0 * same as f64 - ctx.data(code).attack as f64 / 10.0 } else { 0.0 },
                    TOKEN_SUNDAE => 3500.0,
                    BATTLE_FADER => -3000.0,
                    _ => 1000.0 - value(self, &ctx, Some(code), None) as f64 / 2.0,
                })
            }
            Hint::Destroy | Hint::Target if source == Some(KURAZ_THE_LIGHT_MONARCH) => {
                let card = card?;
                Some(if ours { if token(&ctx, card) { 1500.0 } else { -4000.0 } } else { ctx.threat(card) as f64 - 900.0 })
            }
            Hint::Destroy | Hint::Target | Hint::Banish if source.is_some_and(|s| matches!(s, ZABORG_THE_THUNDER_MONARCH | CAIUS_THE_SHADOW_MONARCH | GRANMARG_THE_ROCK_MONARCH)) => {
                let card = card?;
                Some(if ours { if token(&ctx, card) { -500.0 } else { -4000.0 } } else { ctx.threat(card) as f64 })
            }
            Hint::ToGraveyard if ours && member.at.location == Location::Deck => match code {
                DANDYLION => Some(6000.0),
                GLOW_UP_BULB => Some(5000.0),
                _ => None,
            },
            Hint::Discard | Hint::ToGraveyard if ours && member.at.location == Location::Hand => match code {
                DANDYLION => Some(6000.0),
                DOPPELWARRIOR => Some(3000.0),
                GLOW_UP_BULB | SPORE => Some(5500.0),
                LAVA_GOLEM | RAVIEL_LORD_OF_PHANTASMS => Some(-500.0),
                _ => None,
            },
            _ => None,
        }
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let data = t.ctx.data(code);
        let ctx = t.ctx;
        if ctx.canonical(code) == METAL_FIEND_TOKEN {
            return Some(Position::FACE_UP_ATTACK);
        }
        let open = ctx.monsters(ctx.opp).is_empty() && ctx.main1() && ctx.my_turn();
        // 500 damage now costs three times that in their turn: only for the last blow.
        let ours: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.can_attack(c)).map(|c| c.attack.max(0)).sum();
        let last = ctx.obs.turn > 1 && ours + 2 * data.attack >= ctx.opp_lp();
        let stampede = ctx.my_turn() && ctx.face_up_on_field(ctx.me, TOKEN_STAMPEDE);
        (data.is(types::TOKEN) && data.attack <= 1000).then_some(if open && last && data.attack > 0 || stampede { Position::FACE_UP_ATTACK } else { Position::FACE_UP_DEFENSE })
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        // Beside Token Stampede every normal Spell that waits lies Set, among the cards they may destroy. The other
        // lists lose by it, or are as they were.
        if ctx.data(code).kind & !types::SPELL == 0 && ctx.list.iter().any(|k| ctx.canonical(*k) == TOKEN_STAMPEDE) {
            return Some(ctx.spell_traps(ctx.me).len() < 4);
        }
        Some(match code {
            STRAY_LAMBS | FIENDS_SANCTUARY | TOKEN_SUNDAE | SOUL_EXCHANGE | SOLIDARITY => false,
            _ if still(code) => true,
            _ => return None,
        })
    }
}

/// 1000 Life Points for a Token: only for a Summon that waits for it.
fn upkeep(ctx: &Ctx) -> bool {
    let paid = waiting(ctx).and_then(|c| c.code).is_some_and(|k| fodder(ctx, ctx.canonical(k)) <= 1);
    let bare = ctx.in_hand(REPTILIANNE_VASKII);
    ctx.my_lp() > 3000 && (paid || bare)
}
