//! The best Synchro Summon of a set of monsters, by what the Synchro Monster
//! would do on this field less what its materials are worth where they stand.
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::model::{CardRef, CardView, Location};
use super::battle::wall;
use super::cards::{ARMORY_ARM, BLACK_ROSE, CATASTOR, LIGHTNING_TRICORN, LOKI, NATURIA_BARKION, NATURIA_BEAST, NATURIA_LANDOISE, NATURIA_LEODRAKE, ODIN, STARDUST, THOR, VOLTIC_BICORN};

const ARCANITE: u32 = 31924889;
const BLACK_BRUTDRAGO: u32 = 96029574;
const BRIONAC: u32 = 50321796;
const COLOSSAL: u32 = 23693634;
const DOOMKAISER: u32 = 6021033;
const HA_DES: u32 = 5309481;
const MIST_WURM: u32 = 27315304;
const PLAGUESPREADER: u32 = 33420078;
const SCRAP_DRAGON: u32 = 76774528;
const TEMPEST_MAGICIAN: u32 = 63101919;
const TRISHULA: u32 = 52687916;
const SET_NORDIC_ALFAR: u16 = 0xa042;
const SET_NORDIC_ASCENDANT: u16 = 0x3042;
const SET_NORDIC_BEAST: u16 = 0x6042;

/// A monster that may be Synchro Material: where it lies (nowhere, if it is
/// still to come), and what we lose with it.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub at: Option<CardRef>,
    pub code: u32,
    pub level: u32,
    pub tuner: bool,
    pub cost: f64,
}

impl Body {
    /// A monster still to be Summoned.
    pub fn new(ctx: &Ctx, code: u32, cost: f64) -> Self {
        let data = ctx.data(code);
        Body { at: None, code, level: data.level, tuner: data.is_tuner(), cost }
    }
}

/// A Synchro Summon we could make: the monster, its materials, and what the
/// whole exchange is worth, in ATK.
#[derive(Clone, Debug)]
pub struct Synchro {
    pub code: u32,
    pub materials: Vec<Body>,
    pub worth: f64,
}

impl Synchro {
    /// Is the monster that lies there one of the materials?
    pub fn uses(&self, at: CardRef) -> bool {
        self.materials.iter().any(|b| b.at == Some(at))
    }
}

/// May this monster be a material of that Synchro Monster?
fn fits(ctx: &Ctx, synchro: u32, body: &Body) -> bool {
    let data = ctx.data(body.code);
    let race = |r: u32| data.race & r != 0;
    match synchro {
        NATURIA_BEAST | NATURIA_BARKION | NATURIA_LANDOISE | NATURIA_LEODRAKE => data.attribute & attributes::EARTH != 0,
        ARCANITE | TEMPEST_MAGICIAN => body.tuner || race(races::SPELLCASTER),
        LIGHTNING_TRICORN => body.tuner || race(races::BEAST),
        VOLTIC_BICORN => !body.tuner || race(races::BEAST),
        DOOMKAISER | HA_DES => if body.tuner { body.code == PLAGUESPREADER } else { race(races::ZOMBIE) },
        BLACK_BRUTDRAGO => body.tuner || data.is(types::GEMINI),
        THOR => !body.tuner || data.in_set(SET_NORDIC_BEAST),
        LOKI => !body.tuner || data.in_set(SET_NORDIC_ALFAR),
        ODIN => !body.tuner || data.in_set(SET_NORDIC_ASCENDANT),
        _ => true,
    }
}

/// How many monsters besides the Tuner it asks for at least.
fn others(synchro: u32) -> usize {
    match synchro {
        TRISHULA | MIST_WURM | THOR | LOKI | ODIN => 2,
        _ => 1,
    }
}

/// What a monster of ours is worth where it stands, in ATK: much while it can
/// still attack something, little once what stands opposite is bigger.
pub fn body_cost(ctx: &Ctx, card: &CardView) -> f64 {
    let data = ctx.view_data(card);
    let attack = card.attack.max(0) as f64;
    if data.is(types::SYNCHRO) {
        return 1200.0 + attack;
    }
    if data.is(types::TOKEN) {
        return 100.0;
    }
    if !card.position.face_up || !card.position.attack {
        return 200.0 + 0.1 * data.attack.max(0) as f64;
    }
    if ctx.monsters(ctx.opp).is_empty() && ctx.main1() && ctx.can_attack(card) {
        0.8 * attack
    } else if card.attack > ctx.opp_best_attack() {
        0.6 * attack
    } else {
        0.3 * attack
    }
}

/// Our face-up monsters as Synchro Material.
pub fn bodies(ctx: &Ctx) -> Vec<Body> {
    ctx.monsters(ctx.me)
        .into_iter()
        .filter(|c| c.position.face_up)
        .filter_map(|c| {
            let code = ctx.canonical(c.code?);
            let data = ctx.data(code);
            let level = if c.level > 0 { c.level } else { data.level };
            (level > 0).then_some(Body { at: Some(c.at), code, level, tuner: data.is_tuner(), cost: body_cost(ctx, c) })
        })
        .collect()
}

/// The best Synchro Summon these monsters make: `ask` says which sets of
/// them count, `value` what the Synchro Monster is worth to us (`None`: not
/// this one).
pub fn best_synchro(ctx: &Ctx, pool: &[Body], ask: &dyn Fn(&[Body]) -> bool, value: &dyn Fn(u32, &[Body]) -> Option<f64>) -> Option<Synchro> {
    let mut extra: Vec<u32> = ctx.pile(ctx.me, Location::Extra).iter().filter_map(|c| c.code).map(|c| ctx.canonical(c)).filter(|c| ctx.data(*c).is(types::SYNCHRO)).collect();
    extra.sort_unstable();
    extra.dedup();
    let pool = &pool[..pool.len().min(9)];
    let mut best: Option<Synchro> = None;
    for mask in 1u32..1 << pool.len() {
        let chosen: Vec<Body> = pool.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1).map(|(_, b)| *b).collect();
        if chosen.len() < 2 || chosen.iter().filter(|b| b.tuner).count() != 1 || !ask(&chosen) {
            continue;
        }
        let level: u32 = chosen.iter().map(|b| b.level).sum();
        for &code in &extra {
            if ctx.data(code).level != level || chosen.len() - 1 < others(code) || !chosen.iter().all(|b| fits(ctx, code, b)) {
                continue;
            }
            let Some(value) = value(code, &chosen) else { continue };
            let worth = value - chosen.iter().map(|b| b.cost).sum::<f64>();
            if best.as_ref().map_or(true, |b| worth > b.worth) {
                best = Some(Synchro { code, materials: chosen.clone(), worth });
            }
        }
    }
    best
}

/// What a Synchro Monster would do on this field, in ATK.
pub fn synchro_value(ctx: &Ctx, code: u32, used: &[Body]) -> f64 {
    let gone = |c: &CardView| used.iter().any(|b| b.at == Some(c.at));
    let theirs = ctx.monsters(ctx.opp);
    let up = || theirs.iter().filter(|c| c.position.face_up);
    let monsters = theirs.len() as f64;
    let backrow = ctx.spell_traps(ctx.opp).len() as f64;
    let set = ctx.set_backrow(ctx.opp).len() as f64;
    let cards = monsters + backrow;
    let best = wall(ctx) as f64;
    let hand = ctx.hand_size(ctx.opp) as f64;
    let attack = ctx.data(code).attack as f64;
    let threat = theirs.iter().map(|c| ctx.threat(c)).max().unwrap_or(0) as f64;
    let kept: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| !gone(c)).collect();
    let spells = ctx.hand().iter().filter(|c| ctx.view_data(c).is_spell()).count() as f64;
    let warriors = [ctx.me, ctx.opp].iter().flat_map(|p| ctx.graveyard(*p)).filter(|c| ctx.view_data(c).race & races::WARRIOR != 0).count() as f64;
    let mut removes = false;
    let (attack, extra) = match code {
        ARMORY_ARM => (if kept.iter().any(|c| c.position.face_up) { 1400.0 } else { 600.0 }, 0.0),
        NATURIA_BEAST => (attack, if ctx.deck_size(ctx.me) > 14 { 300.0 + 120.0 * hand.min(4.0) } else { 0.0 }),
        NATURIA_BARKION => (attack, 150.0 + 200.0 * set.min(3.0)),
        NATURIA_LANDOISE => (attack, 250.0 * spells.min(2.0)),
        CATASTOR => {
            removes = up().any(|c| c.attack as f64 == threat || ctx.battle_stat(c) as f64 == best) && !up().any(|c| ctx.view_data(c).attribute & attributes::DARK != 0 && c.attack >= 2200);
            (attack, if removes && best >= 1800.0 { 700.0 } else { 250.0 })
        }
        BLACK_ROSE => {
            let ours = kept.iter().map(|c| 300.0 + c.attack.max(0) as f64).sum::<f64>() + 500.0 * ctx.spell_traps(ctx.me).len() as f64;
            let all = theirs.iter().map(|c| ctx.sweep_worth(c) as f64).sum::<f64>() + 600.0 * backrow;
            return (attack + if attack > best { 500.0 } else { -300.0 }).max(0.9 * all - ours);
        }
        BRIONAC => {
            let spare = (ctx.hand_size(ctx.me) as f64).min(cards);
            removes = spare >= 1.0 && monsters > 0.0;
            (attack, 200.0 * spare)
        }
        SCRAP_DRAGON => {
            let spare = kept.iter().any(|c| c.attack < 1500) || !ctx.spell_traps(ctx.me).is_empty();
            removes = spare && monsters > 0.0;
            (attack, if spare && cards > 0.0 { 700.0 } else { 100.0 })
        }
        STARDUST => (attack, 350.0),
        COLOSSAL => (attack + 100.0 * warriors, 300.0),
        TRISHULA => {
            removes = monsters > 0.0;
            (attack, if hand > 0.0 { 700.0 } else { 0.0 } + if cards > 0.0 { 700.0 } else { 0.0 })
        }
        MIST_WURM => {
            removes = monsters > 0.0;
            (attack, 600.0 * cards.min(3.0))
        }
        ARCANITE => {
            removes = monsters > 0.0;
            (2400.0, 350.0 * cards.min(2.0))
        }
        THOR => (attack, 600.0),
        LOKI => (attack, 500.0),
        ODIN => (attack, 300.0),
        LIGHTNING_TRICORN | BLACK_BRUTDRAGO => (attack, 200.0),
        TEMPEST_MAGICIAN => (attack, 200.0),
        DOOMKAISER => {
            let raised = ctx.graveyard(ctx.opp).iter().map(|c| ctx.view_data(c)).filter(|d| d.race & races::ZOMBIE != 0).map(|d| d.attack).max().unwrap_or(0) as f64;
            (attack, 0.7 * raised)
        }
        _ => (attack, 0.0),
    };
    attack + extra + if attack > best || removes { 500.0 } else { -300.0 }
}
