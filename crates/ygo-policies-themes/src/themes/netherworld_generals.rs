//! Fiends of Level 6 to 8, and the ways to have them out without two Tributes.
//!
//! Each turn asks one question first: which general can come, and what does he
//! cost ([`price`])? Double Coston and Dark Effigy are two Tributes, tokens
//! and spent bodies cost next to nothing, Ancient Rules, Mausoleum of the
//! Emperor, Dark Necrofear and the Traps that Summon from the hand cost no
//! monster at all. While nothing of theirs beats a Level 4 of ours a second
//! body is Summoned instead; as soon as something does, the general comes.
//! Around that: Imprisoned Queen Archfiend is put into the Graveyard and
//! Pandemonium on the field, so that a Level 4 has 1000 more each turn; The
//! Puppet Magic of Dark Ruler counts Levels ([`puppets`]); Metalmorph turns
//! Zoa into Metalzoa; Veil of Darkness fills the Graveyard for Necrofear.
use ygo_policies::agent::{Outcome, Response, Strategy, Turn};
use ygo_policies::cards::{attributes, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::tactics;
use crate::common::battle::wall;

const LAMP: u32 = 54912977;
const LA_JINN: u32 = 97590747;
const GENERAL: u32 = 48675364;
const INTERCEPTOR: u32 = 14430063;
const SOLDIER: u32 = 49881766;
const MAD_ARCHFIEND: u32 = 94664694;
const KNIGHT: u32 = 28985331;
const BELIAL: u32 = 33655493;
const CAIUS: u32 = 9748752;
const EFFIGY: u32 = 81755371;
const JEROID: u32 = 90980792;
const NECROFEAR: u32 = 31829185;
const HADES: u32 = 53982768;
const DARKNESS_DESTROYER: u32 = 93709215;
const COSTON: u32 = 44436472;
const GERM: u32 = 95178994;
const ORC: u32 = 73698349;
const GARZETT: u32 = 47942531;
const QUEEN: u32 = 52248570;
const HAMMER: u32 = 17185260;
const LEGENDARY: u32 = 99747800;
const METALZOA: u32 = 50705071;
const TOMATO: u32 = 83011277;
const NEWDORIA: u32 = 4335645;
const NIGHT_ASSAILANT: u32 = 16226786;
const SKYBLASTER: u32 = 12958919;
const PROMETHEUS: u32 = 82213171;
const PUPPET_KING: u32 = 3167573;
const PUPPET_MASTER: u32 = 41442341;
const SANGAN: u32 = 26202165;
const CRETIN: u32 = 58551308;
const PATROL: u32 = 13521194;
const SKULL: u32 = 70781052;
const TWISTER: u32 = 91250514;
const ZOA: u32 = 24311372;

const ANCIENT_RULES: u32 = 10667321;
const MAUSOLEUM: u32 = 80921533;
const PLASMA_ZONE: u32 = 18161786;
const PANDEMONIUM: u32 = 94585852;
const SUMMONERS_ART: u32 = 79816536;
const PUPPET_MAGIC: u32 = 40703393;
const FOOLISH_BURIAL: u32 = 81439173;
const VEIL: u32 = 90434926;
const HERO_EMERGES: u32 = 21597117;
const RIVAL: u32 = 5728014;
const ROAR: u32 = 56246017;
const ESCAPE: u32 = 31550470;
const HIDDEN_SOLDIERS: u32 = 2047519;
const METALMORPH: u32 = 68540058;
const REGRETFUL: u32 = 79544790;
const ENKINDLING: u32 = 84136000;

const GENERALS: &[u32] = &[BELIAL, ZOA, SKULL, HADES, HAMMER, CAIUS, DARKNESS_DESTROYER, GARZETT, QUEEN, LEGENDARY, PUPPET_MASTER, TWISTER];

fn name(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn hand(ctx: &Ctx) -> Vec<u32> {
    ctx.hand().into_iter().map(|c| name(ctx, c)).collect()
}

fn dark(ctx: &Ctx, card: &CardView) -> bool {
    let data = ctx.view_data(card);
    data.is_monster() && data.attribute & attributes::DARK != 0
}

fn fiend(ctx: &Ctx, card: &CardView) -> bool {
    let data = ctx.view_data(card);
    data.is_monster() && data.race & races::FIEND != 0
}

fn buried(ctx: &Ctx, code: u32) -> bool {
    ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, code))
}

fn up(ctx: &Ctx, code: u32) -> bool {
    ctx.monsters(ctx.me).into_iter().chain(ctx.spell_traps(ctx.me)).any(|c| c.position.face_up && ctx.is(c, code))
}

fn lies(ctx: &Ctx, code: u32) -> bool {
    ctx.set_backrow(ctx.me).iter().any(|c| ctx.is(c, code))
}

/// The queen's 1000 ATK: she lies in the Graveyard and Pandemonium is near.
fn pandemonium_near(ctx: &Ctx) -> bool {
    up(ctx, PANDEMONIUM) || ctx.in_hand(PANDEMONIUM) || ctx.in_hand(GENERAL)
}

/// What we lose with a body of ours that is Tributed or banished.
fn body(ctx: &Ctx, card: &CardView) -> f64 {
    let attack = card.attack as f64;
    match name(ctx, card) {
        _ if ctx.view_data(card).is(types::TOKEN) => 100.0,
        TWISTER => -900.0,
        SANGAN => -200.0,
        CRETIN if card.position.face_up => if ctx.graveyard(ctx.me).iter().any(|c| fiend(ctx, c) && ctx.view_data(c).attack >= 2200) { -600.0 } else { 200.0 },
        LAMP | NIGHT_ASSAILANT => 300.0,
        KNIGHT | JEROID | GERM | NEWDORIA | SKYBLASTER => 500.0,
        TOMATO | INTERCEPTOR => 600.0,
        ORC if !card.position.attack => 500.0,
        COSTON | EFFIGY => 1000.0,
        _ if ctx.view_data(card).level >= 5 => attack * 1.2,
        _ => attack * 0.65,
    }
}

/// The Tributes this monster would take, and what we lose with them.
fn price(ctx: &Ctx, code: u32) -> Option<(f64, Vec<CardRef>)> {
    let data = ctx.data(code);
    let mut ours: Vec<(f64, &CardView)> = ctx.monsters(ctx.me).into_iter().map(|c| (body(ctx, c), c)).collect();
    if code == GARZETT {
        // He has twice the ATK of one who falls for him.
        let best = ours.iter().max_by_key(|(_, c)| ctx.view_data(c).attack)?;
        return Some((best.0, vec![best.1.at]));
    }
    ours.sort_by(|a, b| a.0.total_cmp(&b.0));
    if data.tributes() < 2 {
        return ours.first().map(|(cost, c)| (*cost, vec![c.at]));
    }
    let double = |c: &CardView| match name(ctx, c) {
        COSTON => data.attribute & attributes::DARK != 0,
        EFFIGY => matches!(code, ZOA | SKULL),
        _ => false,
    };
    let alone = ours.iter().find(|(_, c)| double(c)).map(|(cost, c)| (*cost, vec![c.at]));
    let two = (ours.len() >= 2).then(|| (ours[0].0 + ours[1].0, vec![ours[0].1.at, ours[1].1.at]));
    match (alone, two) {
        (Some(a), Some(b)) => Some(if a.0 <= b.0 { a } else { b }),
        (a, b) => a.or(b),
    }
}

/// What a general does for us once he stands.
fn worth(ctx: &Ctx, code: u32) -> Option<f64> {
    let theirs = ctx.monsters(ctx.opp);
    let mut fallen: Vec<i32> = ctx.graveyard(ctx.me).into_iter().filter(|c| fiend(ctx, c) && !matches!(name(ctx, c), HADES | NECROFEAR | GENERAL)).map(|c| ctx.view_data(c).attack).collect();
    fallen.sort_by_key(|attack| -attack);
    Some(match code {
        BELIAL => 3200.0,
        ZOA => 2700.0 + if lies(ctx, METALMORPH) { 400.0 } else { 0.0 },
        SKULL => 2500.0,
        HADES => 2500.0,
        HAMMER => 2400.0 + if theirs.len() >= 2 { 300.0 } else { 0.0 },
        CAIUS => {
            let taken = theirs.iter().copied().chain(ctx.spell_traps(ctx.opp)).filter(|c| ctx.reaches(c, CAIUS, true, false)).map(|c| ctx.threat(c)).max().unwrap_or(0);
            2200.0 + taken as f64
        }
        DARKNESS_DESTROYER => 2300.0 + if theirs.iter().filter(|c| ctx.battle_stat(c) < 2300).count() >= 1 { 900.0 } else { 300.0 },
        GARZETT => ctx.monsters(ctx.me).into_iter().map(|c| ctx.view_data(c).attack * 2).max()? as f64,
        QUEEN => if up(ctx, PANDEMONIUM) { 2600.0 } else { 1900.0 },
        LEGENDARY => if up(ctx, BELIAL) || wall(ctx) < 1500 { 2100.0 } else { 900.0 },
        // Two of them for one Tribute, though they do not attack this turn.
        PUPPET_MASTER => if fallen.len() >= 2 && fallen[0] + fallen[1] >= 4000 && ctx.my_lp() > 3000 && ctx.free_monster_zones(ctx.me) >= 1 { (fallen[0] + fallen[1]) as f64 * 0.8 } else { return None },
        TWISTER => 1500.0,
        _ => return None,
    })
}

/// The Puppet Magic of Dark Ruler: the Fiend of the Graveyard, and monsters of
/// ours whose Levels make up his to the last one.
fn puppets(ctx: &Ctx) -> Option<(CardRef, Vec<CardRef>)> {
    let ours: Vec<&CardView> = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.level > 0).collect();
    let theirs = wall(ctx);
    let before = ctx.my_best_attack();
    let mut best: Option<(f64, CardRef, Vec<CardRef>)> = None;
    for lord in ctx.graveyard(ctx.me).into_iter().filter(|c| fiend(ctx, c) && !matches!(name(ctx, c), HADES | NECROFEAR | METALZOA | DARKNESS_DESTROYER)) {
        let data = ctx.view_data(lord);
        for set in 1u32..1 << ours.len() {
            let picked: Vec<&CardView> = ours.iter().enumerate().filter(|(i, _)| set >> i & 1 == 1).map(|(_, c)| *c).collect();
            if picked.iter().map(|c| c.level).sum::<u32>() != data.level {
                continue;
            }
            let cost: f64 = picked.iter().map(|c| body(ctx, c)).sum();
            let breaks = theirs >= before && data.attack > theirs;
            let gain = data.attack as f64 + if breaks { 900.0 } else { 0.0 } - cost - 500.0;
            if gain > 300.0 && best.as_ref().map_or(true, |b| gain > b.0) {
                best = Some((gain, lord.at, picked.iter().map(|c| c.at).collect()));
            }
        }
    }
    best.map(|(_, lord, given)| (lord, given))
}

/// A Rival Appears!: their monster, and the ATK of ours that comes for it.
fn rival(ctx: &Ctx) -> Option<(CardRef, i32)> {
    let hand = ctx.hand();
    let comes = |level: u32| hand.iter().map(|c| ctx.view_data(c)).filter(|d| d.is_monster() && d.level == level).map(|d| d.attack).max();
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).filter_map(|c| comes(c.level).map(|attack| (c.at, attack))).max_by_key(|c| c.1)
}

#[derive(Clone, Default)]
pub struct Pilot {
    /// Banished for The Puppet Magic of Dark Ruler.
    given: Vec<CardRef>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

impl Pilot {
    fn their_end(ctx: &Ctx) -> bool {
        !ctx.my_turn() && ctx.phase() == Some(Phase::End)
    }

    /// The card Veil of Darkness has just seen drawn.
    fn drawn(ctx: &Ctx) -> Option<u32> {
        ctx.obs.event_cards.iter().find(|(at, code)| at.controller == ctx.me && code.is_some()).and_then(|(_, code)| code.map(|c| ctx.canonical(c)))
    }

    fn keeps(ctx: &Ctx, code: u32) -> bool {
        let bodies = ctx.hand().into_iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).tributes() == 0).count();
        match code {
            NECROFEAR => ctx.hand().iter().filter(|c| ctx.is(c, NECROFEAR)).count() == 1,
            ORC => bodies <= 2,
            BELIAL => false,
            _ => bodies <= 1,
        }
    }

    /// Archfiend's Roar: the strongest Archfiend of the Graveyard.
    fn called(ctx: &Ctx) -> Option<(CardRef, i32)> {
        ctx.graveyard(ctx.me).into_iter().filter(|c| matches!(name(ctx, c), QUEEN | GENERAL | SOLDIER | INTERCEPTOR | MAD_ARCHFIEND | SKULL)).map(|c| (c.at, ctx.view_data(c).attack)).max_by_key(|c| c.1)
    }

    /// Prometheus strikes once, for the game.
    fn last_blow(ctx: &Ctx) -> bool {
        let shadows = ctx.graveyard(ctx.me).into_iter().filter(|c| dark(ctx, c)).count() as i32;
        let ours: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
        ctx.main1() && ctx.obs.turn > 1 && ctx.monsters(ctx.opp).is_empty() && ours + 1200 + 400 * shadows >= ctx.opp_lp()
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        match (choice.kind, code) {
            (ChoiceKind::Activate, PUPPET_MAGIC) => puppets(ctx).is_none(),
            (ChoiceKind::Activate, PLASMA_ZONE) => {
                let sum = |p: u8| ctx.monsters(p).into_iter().filter(|c| c.position.face_up && dark(ctx, c)).count();
                up(ctx, PLASMA_ZONE) || sum(ctx.opp) > sum(ctx.me)
            }
            _ => false,
        }
    }

    fn value(&self, _: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            METALZOA => 3000,
            BELIAL => 2900,
            NECROFEAR => 2700,
            ZOA => 2650,
            CAIUS => 2600,
            SKULL | HADES => 2500,
            HAMMER | DARKNESS_DESTROYER => 2400,
            QUEEN => 2300,
            GARZETT => 1600,
            ORC => 2100,
            PUPPET_KING => 1700,
            KNIGHT => 1900,
            COSTON => 1800,
            SKYBLASTER => 1700,
            JEROID => 1500,
            LAMP | PROMETHEUS | TWISTER | LEGENDARY => 1200,
            CRETIN | NIGHT_ASSAILANT => 1300,
            PUPPET_MASTER => 1300,
            SUMMONERS_ART | ANCIENT_RULES => 2200,
            MAUSOLEUM => 1400,
            HERO_EMERGES | RIVAL | ROAR | REGRETFUL | ESCAPE => 1400,
            PUPPET_MAGIC | METALMORPH | ENKINDLING => 1200,
            VEIL => 1700,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        self.given.clear();
        let holds = hand(&ctx);
        if !up(&ctx, VEIL) {
            if let Some(i) = t.activate(VEIL) {
                return t.pick(i);
            }
        }
        // Pandemonium first: the General that would be Summoned needs it.
        if let Some(i) = t.activate_from(GENERAL, Location::Hand) {
            if !up(&ctx, PANDEMONIUM) && !ctx.in_hand(PANDEMONIUM) {
                return t.pick(i);
            }
        }
        if !up(&ctx, PANDEMONIUM) {
            if let Some(i) = t.activate(PANDEMONIUM) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(SUMMONERS_ART) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(ANCIENT_RULES) {
            return t.pick(i);
        }
        if !buried(&ctx, QUEEN) && pandemonium_near(&ctx) {
            if let Some(i) = t.activate(FOOLISH_BURIAL) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate_from(LAMP, Location::MonsterZone) {
            if holds.contains(&LA_JINN) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(NECROFEAR), Some(Location::Hand)) {
            return t.pick(i);
        }
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(METALZOA), None) {
            return t.pick(i);
        }
        // Zoa in Metalmorph is Metalzoa, straight from the Deck.
        if let Some(i) = t.activate(METALMORPH) {
            let gone = holds.contains(&METALZOA) || buried(&ctx, METALZOA) || up(&ctx, METALZOA) || ctx.banished(ctx.me).iter().any(|c| ctx.is(c, METALZOA));
            if let Some(zoa) = ctx.monsters(ctx.me).into_iter().find(|c| ctx.is(c, ZOA) && c.position.face_up).filter(|_| !gone) {
                return t.pick_targeting(i, vec![zoa.at]);
            }
        }
        if let Some(i) = t.activate(RIVAL) {
            if let Some((at, attack)) = rival(&ctx) {
                if attack >= 1800 {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        if let Some(i) = t.activate(PUPPET_MAGIC) {
            if let Some((lord, given)) = puppets(&ctx) {
                self.given = given;
                return t.pick_targeting(i, vec![lord]);
            }
        }
        // She attacks once for 2600, and Pandemonium replaces her.
        if let Some(i) = t.activate(ROAR) {
            let theirs = ctx.monsters(ctx.opp);
            if let Some((at, attack)) = Self::called(&ctx).filter(|_| ctx.main1() && ctx.obs.turn > 1) {
                let hits = theirs.is_empty() || theirs.iter().any(|c| ctx.battle_stat(c) < attack && ctx.battle_stat(c) >= ctx.my_best_attack().min(1500));
                if hits && attack >= 1800 && ctx.my_lp() > 1000 {
                    return t.pick_targeting(i, vec![at]);
                }
            }
        }
        // The Emperor's grave asks for Life Points, not for Tributes.
        if !ctx.obs.summon_used {
            if let Some(i) = t.activate(MAUSOLEUM) {
                let from_hand = t.choice(i).at().map_or(false, |at| at.location == Location::Hand);
                let general = holds.iter().copied().filter(|c| Self::entombed(&ctx, *c)).max_by_key(|c| ctx.data(*c).attack);
                if from_hand && !up(&ctx, MAUSOLEUM) && general.is_some() {
                    return t.pick(i);
                }
                if let Some(code) = general.filter(|_| !from_hand && ctx.free_monster_zones(ctx.me) > 0) {
                    let cheap = price(&ctx, code).map_or(false, |(cost, _)| cost <= 300.0);
                    if !cheap && (ctx.my_best_attack() < 2200 || wall(&ctx) >= ctx.my_best_attack()) {
                        return t.pick(i);
                    }
                }
            }
        }
        if let Some(i) = t.activate(PLASMA_ZONE) {
            return t.pick(i);
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        let normal = choice.kind == ChoiceKind::NormalSummon;
        let theirs = wall(ctx);
        let best = ctx.my_best_attack();
        let holds = hand(ctx);
        let waits = holds.iter().any(|c| *c != code && GENERALS.contains(c) && ctx.data(*c).tributes() > 0);
        if GENERALS.contains(&code) {
            if !normal {
                return Some(None);
            }
            let (Some(worth), Some((cost, _))) = (worth(ctx, code), price(ctx, code)) else { return Some(None) };
            let attack = if code == GARZETT { worth as i32 } else { ctx.data(code).attack };
            let breaks = theirs >= best && (attack > theirs || code == CAIUS);
            let score = worth - cost + if breaks { 1300.0 } else { 0.0 } - if attack <= theirs && !matches!(code, CAIUS | TWISTER | PUPPET_MASTER) { 900.0 } else { 0.0 };
            return Some((score > 600.0).then_some(score));
        }
        let data = ctx.data(code);
        let hit = data.attack as f64 - if theirs > data.attack { (theirs - data.attack) as f64 * 1.5 } else { 0.0 };
        let helped = if waits { 400.0 } else { 0.0 };
        Some(match code {
            GENERAL if normal => up(ctx, PANDEMONIUM).then_some(hit + 100.0),
            GENERAL => None,
            ORC | MAD_ARCHFIEND if normal => Some(hit + if best < 1500 { 100.0 } else { 0.0 }),
            ORC => (theirs > 2200).then_some(300.0),
            COSTON if normal => Some(hit + helped),
            COSTON => (theirs > 1700).then_some(900.0 + helped),
            EFFIGY if normal => Some(hit + if holds.iter().any(|c| matches!(*c, ZOA | SKULL)) { 500.0 } else { 0.0 }),
            LAMP if normal => Some(if holds.contains(&LA_JINN) && ctx.free_monster_zones(ctx.me) >= 2 { 2700.0 } else { 300.0 }),
            LAMP => Some(700.0),
            KNIGHT if normal => Some(if !buried(ctx, QUEEN) && pandemonium_near(ctx) { 2600.0 } else { hit.max(1500.0) }),
            SKYBLASTER if normal => {
                let bodies = ctx.free_monster_zones(ctx.me).min(ctx.monsters(ctx.me).len() + 2) as f64 - 1.0;
                Some(1100.0 + 450.0 * bodies + helped)
            }
            JEROID if normal => {
                let after = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).map(|c| ctx.battle_stat(c)).max();
                Some(match after {
                    None => 300.0,
                    Some(top) if top >= best && top - 800 < best.max(1200) => 2400.0,
                    Some(_) => 1500.0,
                })
            }
            PROMETHEUS if normal => if Self::last_blow(ctx) { Some(9000.0) } else if ctx.monsters(ctx.opp).is_empty() && buried(ctx, GERM) { Some(1000.0) } else { Some(300.0) },
            PATROL if normal => Some(hit),
            CRETIN | NIGHT_ASSAILANT if normal => None,
            CRETIN => Some(900.0 + if ctx.graveyard(ctx.me).iter().any(|c| fiend(ctx, c) && ctx.view_data(c).attack >= 2200) { 1000.0 } else { 0.0 }),
            NIGHT_ASSAILANT => Some(if ctx.monsters(ctx.opp).is_empty() { 900.0 } else { 1600.0 }),
            PUPPET_KING | METALZOA | NECROFEAR => None,
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        matches!(t.ctx.canonical(choice.code()?), NECROFEAR | METALZOA).then_some(true)
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = &t.ctx;
        let theirs = ctx.opp_best_attack();
        match ctx.canonical(code) {
            NECROFEAR if theirs >= 2200 => Some(Position::FACE_UP_DEFENSE),
            ORC => Some(Position::FACE_UP_ATTACK),
            // Behind Belial nobody else can be attacked.
            PUPPET_MASTER | TWISTER | GARZETT | CRETIN | SKYBLASTER => Some(Position::FACE_UP_DEFENSE).filter(|_| theirs > 0 || !ctx.my_turn()),
            COSTON | LA_JINN | KNIGHT | JEROID | INTERCEPTOR if !ctx.my_turn() && theirs > ctx.data(code).attack => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    /// Metalmorph lends 300, and half of what it hits.
    fn attack_outcome(&self, ctx: &Ctx, attacker: &CardView, target: &CardView) -> Option<Outcome> {
        if ctx.wasted(METALMORPH) || !lies(ctx, METALMORPH) || !target.position.face_up {
            return None;
        }
        let win = |ours: &CardView| matches!(tactics::default_outcome(ctx, ours, target, 0), Outcome::Win { .. });
        let stronger = CardView { attack: attacker.attack + 300 + target.attack / 2, ..attacker.clone() };
        (ctx.threat(target) >= 1700 && !win(attacker) && win(&stronger)).then_some(Outcome::Win { trick: true })
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = &t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let attack = ctx.incoming_attack();
        let struck = attack.map_or(0, |(c, _)| c.attack);
        let doomed = choice.at().map_or(false, |at| ctx.obs.chain.last().map_or(false, |link| link.controller == ctx.opp && link.targets.contains(&at)));
        Some(match code {
            HERO_EMERGES => {
                let hand = ctx.hand();
                let come = hand.iter().filter(|c| ctx.view_data(c).is_monster() && !matches!(name(ctx, c), NECROFEAR | METALZOA | DARKNESS_DESTROYER)).count();
                if attack.is_some() && come > 0 && come * 5 >= hand.len() * 3 { Response::new(75.0) } else { Response::no() }
            }
            // Tribute for our turn, or a 2200 in theirs.
            HIDDEN_SOLDIERS => if ctx.free_monster_zones(ctx.me) > 0 { Response::new(76.0) } else { Response::no() },
            RIVAL => match rival(ctx) {
                Some((at, comes)) if comes >= 1500 && (Self::their_end(ctx) || doomed || attack.is_some() && comes > struck) => Response::targeting(74.0, vec![at]),
                _ => Response::no(),
            },
            ROAR => match Self::called(ctx) {
                Some((at, comes)) if !ctx.my_turn() && ctx.my_lp() > 500 && attack.map_or(false, |(_, target)| target.is_none() && (comes > struck || struck >= ctx.my_lp())) || doomed => Response::targeting(70.0, vec![at]),
                _ => Response::no(),
            },
            REGRETFUL => {
                // A Tribute for our own turn, or a small one that falls twice.
                let who = ctx.obs.event_cards.iter().filter(|(at, _)| at.controller == ctx.me).filter_map(|(_, c)| *c).map(|c| ctx.canonical(c)).next();
                let again = who.map_or(false, |c| matches!(c, TOMATO | GERM | NEWDORIA | SANGAN | COSTON | BELIAL | NECROFEAR) || ctx.data(c).defense >= 1500);
                let general = hand(ctx).iter().any(|c| GENERALS.contains(c));
                if !ctx.my_turn() && (again || general || ctx.monsters(ctx.me).is_empty()) { Response::new(78.0) } else { Response::no() }
            }
            ENKINDLING => {
                let best = |p: u8| ctx.graveyard(p).into_iter().filter(|c| ctx.view_data(c).is_monster() && !ctx.view_data(c).is_extra() && !matches!(name(ctx, c), HADES | NECROFEAR | METALZOA)).map(|c| (ctx.view_data(c).attack.max(ctx.view_data(c).defense), c.at)).max_by_key(|c| c.0);
                match (best(ctx.me), best(ctx.opp)) {
                    (Some((ours, at)), Some((theirs, _))) if ours + 200 >= theirs => Response::targeting(72.0, vec![at]),
                    _ => Response::no(),
                }
            }
            ESCAPE => {
                let back = ctx.banished(ctx.me).into_iter().filter(|c| dark(ctx, c) && !matches!(name(ctx, c), NECROFEAR | METALZOA)).max_by_key(|c| ctx.view_data(c).attack);
                match back {
                    Some(c) if ctx.view_data(c).attack >= 1700 && (Self::their_end(ctx) || doomed || ctx.my_turn() && ctx.main1() && ctx.obs.chain.is_empty()) => Response::targeting(66.0, vec![c.at]),
                    _ => Response::no(),
                }
            }
            METALMORPH => match (ctx.battle_attacker(), ctx.battle_target()) {
                (Some(ours), Some(target)) if ours.at.controller == ctx.me && ours.attack <= ctx.battle_stat(target) && ours.attack + 300 + target.attack / 2 > ctx.battle_stat(target) => Response::targeting(80.0, vec![ours.at]),
                (Some(their), Some(ours)) if ours.at.controller == ctx.me && ours.position.attack && ours.attack <= their.attack && ours.attack + 300 > their.attack => Response::targeting(80.0, vec![ours.at]),
                _ => Response::no(),
            },
            VEIL => match Self::drawn(ctx) {
                Some(code) if Self::keeps(ctx, code) || ctx.deck_size(ctx.me) <= 10 => Response::no(),
                _ => Response::new(120.0),
            },
            // Three hundred for each, where they would not attack anyway.
            SKYBLASTER if ctx.phase() == Some(Phase::Standby) => if wall(ctx) >= 1100 { Response::new(110.0) } else { Response::no() },
            PUPPET_MASTER => if ctx.my_lp() > 2500 { Response::new(120.0) } else { Response::no() },
            SKYBLASTER | PUPPET_KING | QUEEN | HAMMER | JEROID | KNIGHT | TWISTER | CRETIN | NIGHT_ASSAILANT | NECROFEAR | PROMETHEUS | PANDEMONIUM => Response::new(120.0),
            _ => return None,
        })
    }

    fn allow_repeated_chain(&self, t: &Turn, index: usize) -> bool {
        matches!(t.choice(index).code().map(|c| t.ctx.canonical(c)), Some(VEIL | GERM | TOMATO | NEWDORIA))
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        let ctx = &t.ctx;
        match t.decision.subject.or(t.memory.last_activated).map(|c| ctx.canonical(c)) {
            Some(VEIL) => Some(ctx.deck_size(ctx.me) > 8),
            Some(PUPPET_KING | SKYBLASTER | PANDEMONIUM) => Some(true),
            _ => None,
        }
    }

    fn announce(&self, t: &Turn) -> Option<usize> {
        // As many tokens as there is room for.
        let blaster = t.decision.kind == DecisionKind::Announce && t.memory.last_activated.map(|c| t.ctx.canonical(c)) == Some(SKYBLASTER);
        t.choices().filter(|_| blaster).max_by_key(|(_, c)| c.description).map(|(i, _)| i)
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = &t.ctx;
        let asked = |n: u64| t.choices().find(|(_, c)| c.description == ((MAUSOLEUM as u64) << 20) + n).map(|(i, _)| i);
        let best = hand(ctx).into_iter().filter(|c| Self::entombed(ctx, *c)).max_by_key(|c| ctx.data(*c).attack)?;
        asked(ctx.data(best).tributes() as u64)
    }

    fn continue_optional_selection(&self, t: &Turn) -> bool {
        let ctx = &t.ctx;
        match t.memory.last_activated.map(|c| ctx.canonical(c)) {
            Some(PROMETHEUS) => Self::last_blow(ctx) || ctx.monsters(ctx.opp).is_empty() && t.decision.selected.len() < 20 && {
                let ours: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| ctx.can_attack(c)).map(|c| c.attack).sum();
                ours + 400 * t.decision.selected.len() as i32 + 400 <= ctx.opp_lp()
            } && ctx.graveyard(ctx.me).iter().filter(|c| dark(ctx, c)).count() as i32 * 400 + 1200 >= ctx.opp_lp(),
            Some(VEIL) => true,
            _ => false,
        }
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = &t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = member.code.map(|c| ctx.canonical(c))?;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let hint = t.decision.hint;
        let holds = hand(ctx);
        match (hint, member.at.location) {
            _ if !self.given.is_empty() && hint == Hint::Banish => Some(if self.given.contains(&member.at) { 5000.0 } else { -5000.0 }),
            // The fallen that Necrofear, or Prometheus, takes with them.
            (Hint::Banish, Location::Graveyard) => Some(match code {
                BELIAL | QUEEN | ZOA | SKULL => -3000.0,
                NECROFEAR => -2500.0,
                HAMMER | CAIUS | HADES => -2000.0,
                PATROL => -1200.0,
                ORC | COSTON | GARZETT => -900.0,
                _ => -300.0,
            }),
            (Hint::Banish, Location::MonsterZone) if source == Some(PROMETHEUS) => Some(-9000.0),
            (Hint::Tribute | Hint::Release, Location::MonsterZone) => {
                let general = t.decision.subject.map(|c| ctx.canonical(c));
                let card = ctx.card(member.at)?;
                if let Some((_, given)) = general.filter(|c| GENERALS.contains(c)).and_then(|c| price(ctx, c)) {
                    return Some(if given.contains(&member.at) { 5000.0 } else { -body(ctx, card) - 3000.0 });
                }
                Some(-body(ctx, card))
            }
            (Hint::ToGraveyard, Location::Deck) if matches!(source, Some(KNIGHT | FOOLISH_BURIAL)) => Some(match code {
                QUEEN if !buried(ctx, QUEEN) => 6000.0,
                BELIAL if !buried(ctx, BELIAL) => 4500.0,
                PATROL if holds.iter().any(|c| ctx.data(*c).race & races::FIEND != 0 && ctx.data(*c).is_monster() && ctx.data(*c).attack <= 2000) => 3000.0,
                CRETIN | NIGHT_ASSAILANT => 700.0,
                _ => return None,
            }),
            (Hint::AddToHand, Location::Deck) => Some(match (source, code) {
                (Some(SUMMONERS_ART), ZOA) => if !holds.contains(&ZOA) && (holds.contains(&ANCIENT_RULES) || up(ctx, COSTON) || up(ctx, EFFIGY)) { 4000.0 } else { 2000.0 },
                (Some(SUMMONERS_ART), SKULL) => 3000.0,
                (Some(PANDEMONIUM), GENERAL) => if up(ctx, PANDEMONIUM) { 2150.0 } else { 1500.0 },
                (Some(PANDEMONIUM), SOLDIER) => 2000.0,
                (Some(SANGAN), KNIGHT) if !buried(ctx, QUEEN) => 3500.0,
                (Some(SANGAN), PUPPET_MASTER) if worth(ctx, PUPPET_MASTER).is_some() => 4000.0,
                (Some(SANGAN), GARZETT) if !holds.contains(&GARZETT) && (up(ctx, ORC) || holds.contains(&ORC) || up(ctx, COSTON)) => 3000.0,
                (Some(SANGAN), SKYBLASTER) => 2300.0,
                (Some(SANGAN), TOMATO) => 1900.0,
                _ => return None,
            }),
            (Hint::SpecialSummon, Location::Deck) if source == Some(TOMATO) => Some(match code {
                KNIGHT if !buried(ctx, QUEEN) => 3000.0,
                JEROID if ctx.opp_best_attack() >= 1500 => 2600.0,
                NEWDORIA => 2300.0,
                GERM => 2200.0,
                SANGAN => 2100.0,
                TOMATO => 1900.0,
                KNIGHT => 1800.0,
                _ => return None,
            }),
            (Hint::SpecialSummon | Hint::Target, Location::Graveyard) => Some(match code {
                BELIAL => 3500.0,
                QUEEN if source == Some(PUPPET_MASTER) => 3000.0,
                ZOA => 3300.0,
                GARZETT | PUPPET_MASTER | TWISTER | LEGENDARY => 100.0,
                CAIUS | HAMMER | SKULL => ctx.data(code).attack as f64,
                _ => return None,
            }),
            (Hint::SpecialSummon, Location::Hand) => Some(match (source, code) {
                (Some(HIDDEN_SOLDIERS), COSTON) if holds.iter().any(|c| GENERALS.contains(c)) => 3000.0,
                (Some(HIDDEN_SOLDIERS), ORC) => 2500.0,
                _ => ctx.data(code).attack as f64,
            }),
            // Mausoleum of the Emperor.
            (Hint::Summon, Location::Hand) => Some(worth(ctx, code).unwrap_or(0.0)),
            // The queen's 1000 go to the one that attacks.
            (_, Location::MonsterZone) if source == Some(QUEEN) || ctx.obs.chain.last().map_or(false, |l| ctx.canonical(l.code) == QUEEN) => {
                let card = ctx.card(member.at)?;
                Some(card.attack as f64 + if card.position.attack || !ctx.is(card, ORC) { 2000.0 } else { 0.0 })
            }
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = &t.ctx;
        let hero = lies(ctx, HERO_EMERGES) || ctx.in_hand(HERO_EMERGES);
        match ctx.canonical(code) {
            MAUSOLEUM | PANDEMONIUM | PLASMA_ZONE => Some(false),
            // He draws a card of the hand at random: it shall be a monster.
            _ if hero => Some(true),
            _ => None,
        }
    }
}

impl Pilot {
    /// A general that Mausoleum of the Emperor may bring at this many LP.
    fn entombed(ctx: &Ctx, code: u32) -> bool {
        matches!(code, BELIAL | ZOA | SKULL | HADES | HAMMER | LEGENDARY | QUEEN) && ctx.my_lp() - 1000 * ctx.data(code).tributes() as i32 >= 2000
    }
}
