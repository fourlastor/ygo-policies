//! Playing with no hand: Infernity cards, and the big monsters who come alone.
//!
//! Every turn has the same end: nothing left in the hand. So each decision
//! first asks what is stuck there ([`stuck`]): Spells and Traps are Set,
//! monsters nobody can Summon pay the costs, are sent off by Infernity
//! Launcher or Dark Grepher, or go to the Graveyard for Montage Dragon, whose
//! ATK they make. With the hand empty the engine runs: Launcher, Mirage and
//! Necromancer bring back Archfiend, who searches the next piece
//! ([`fetched`]), and Destroyer, who burns. Where the deck has no engine the
//! last card of the hand is Swift Gaia, who needs no Tribute then, or
//! Mechanical Hound by The Trojan Horse or Mausoleum of the Emperor. The walls
//! (Guardian, Cyber Archfiend, Mercury) are Set, not Summoned to be hit.
//! What this does not say is left to the hand-made Infernity deck's pilot.
use ygo_policies::agent::{Response, Strategy, Turn};
use ygo_policies::cards::attributes;
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::{Layer, Layers};
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use crate::common::battle::wall;

const ARCHFIEND: u32 = 99177923;
const DESTROYER: u32 = 98954375;
const NECROMANCER: u32 = 56209279;
const MIRAGE: u32 = 86197239;
const BEETLE: u32 = 49080532;
const AVENGER: u32 = 85475641;
const BEAST: u32 = 7264861;
const DWARF: u32 = 25171661;
const GUARDIAN: u32 = 51566770;
const RANDOMIZER: u32 = 13582837;
const CYBER_ARCHFIEND: u32 = 59907935;
const FLASH_ASSAILANT: u32 = 96890582;
const MERCURY: u32 = 38730226;
const SWIFT_GAIA: u32 = 16589042;
const HOUND: u32 = 22512237;
const TROJAN: u32 = 38479725;
const MONTAGE: u32 = 23303072;
const GREPHER: u32 = 14536035;
const PATROL: u32 = 13521194;
const DOOM_DRAGON: u32 = 72896720;

const LAUNCHER: u32 = 66957584;
const ZERO_MAX: u32 = 30562585;
const MAUSOLEUM: u32 = 80921533;
const FOOLISH_BURIAL: u32 = 81439173;
const LIGHTNING_VORTEX: u32 = 69162969;
const BREAK: u32 = 51717541;
const FORCE: u32 = 18712704;
const INFERNO: u32 = 14550855;
const REFLECTOR: u32 = 15313433;
const PHANTOM_HAND: u32 = 40555959;
const FULL_SALVO: u32 = 70865988;
const DESTRUCTIVE_DRAW: u32 = 77859858;
const ROPE_OF_LIFE: u32 = 93382620;
const RAIGEKI_BREAK: u32 = 4178474;
const WIND_BLAST: u32 = 63356631;

const SET_INFERNITY: u16 = 0xb;

fn name(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn infernity(ctx: &Ctx, card: &CardView) -> bool {
    let data = ctx.view_data(card);
    data.is_monster() && data.in_set(SET_INFERNITY)
}

/// Infernity monsters of the Graveyard that can be brought back.
fn buried(ctx: &Ctx) -> Vec<u32> {
    ctx.graveyard(ctx.me).into_iter().filter(|c| infernity(ctx, c) && !ctx.is(c, MIRAGE)).map(|c| name(ctx, c)).collect()
}

fn hand_monsters(ctx: &Ctx) -> Vec<u32> {
    ctx.hand().into_iter().filter(|c| ctx.view_data(c).is_monster()).map(|c| name(ctx, c)).collect()
}

/// Room for Spells and Traps in our zones (a Field Spell needs none).
fn spell_room(ctx: &Ctx) -> usize {
    5usize.saturating_sub(ctx.spell_traps(ctx.me).iter().filter(|c| !ctx.is(c, MAUSOLEUM)).count())
}

/// The monsters that stay in the hand when this turn's Normal Summon is made
/// and everything else is Set.
fn stuck(ctx: &Ctx) -> usize {
    hand_monsters(ctx).len().saturating_sub(usize::from(!ctx.obs.summon_used))
}

/// What the Graveyard gains, or the hand is rid of, when this monster is
/// thrown away; the best goes first.
fn thrown(ctx: &Ctx, code: u32) -> f64 {
    let lies = buried(ctx).contains(&code);
    let twice = hand_monsters(ctx).iter().filter(|c| **c == code).count() >= 2;
    let data = ctx.data(code);
    match code {
        AVENGER => 900.0,
        DESTROYER => if lies { 500.0 } else { 850.0 },
        MONTAGE => if hand_monsters(ctx).len() >= 4 { -900.0 } else { 700.0 },
        SWIFT_GAIA | HOUND => if twice { 750.0 } else { 300.0 },
        NECROMANCER => if lies { 100.0 } else { 300.0 },
        ARCHFIEND => if lies { 100.0 } else { 350.0 },
        PATROL => 400.0,
        BEAST | GUARDIAN => 50.0,
        MERCURY | CYBER_ARCHFIEND => 0.0,
        BEETLE => -100.0,
        MIRAGE => if buried(ctx).len() >= 2 { -900.0 } else { -300.0 },
        _ if data.is_monster() => -(data.attack as f64) * 0.4,
        LAUNCHER => -1500.0,
        PHANTOM_HAND | REFLECTOR => 200.0,
        ZERO_MAX | FULL_SALVO => 0.0,
        _ => -(ygo_policies::staples::value(code).unwrap_or(900) as f64) * 0.5,
    }
}

/// What Archfiend should fetch: a card that leaves the hand again this turn
/// and keeps the turn going.
fn fetched(ctx: &Ctx, code: u32) -> f64 {
    let lying = buried(ctx);
    let summon = !ctx.obs.summon_used;
    let room = ctx.free_monster_zones(ctx.me);
    let up = |code: u32| ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, code));
    let theirs = !ctx.monsters(ctx.opp).is_empty() || !ctx.spell_traps(ctx.opp).is_empty();
    match code {
        LAUNCHER if room >= 2 && lying.len() >= 2 => 6000.0,
        LAUNCHER if lying.len() >= 1 => 4300.0,
        LAUNCHER => 2600.0,
        MIRAGE if summon && lying.len() >= 2 => 5500.0,
        BEETLE if summon && up(DESTROYER) => 5000.0,
        NECROMANCER if summon && !lying.is_empty() && room >= 2 => 4500.0,
        BEETLE if summon => 3900.0,
        BREAK if theirs && !ctx.graveyard(ctx.me).is_empty() => 3600.0,
        DESTROYER if summon && ctx.monsters(ctx.me).iter().any(|c| c.attack <= 1200 && !ctx.is(c, NECROMANCER)) => 3300.0,
        FORCE => 3000.0,
        BREAK => 2900.0,
        ARCHFIEND if summon => 2800.0,
        BEAST | RANDOMIZER if summon => 2500.0,
        INFERNO => 2300.0,
        GUARDIAN if summon => 2000.0,
        _ if ctx.data(code).is_monster() => if summon { 1000.0 } else { 100.0 },
        _ => 900.0,
    }
}

/// Montage Dragon: the three monsters of the hand he is made of, and his ATK.
fn montage(ctx: &Ctx) -> Option<(i32, Vec<CardRef>)> {
    let mut hand: Vec<(f64, u32, CardRef)> = ctx
        .hand()
        .into_iter()
        .filter(|c| ctx.view_data(c).is_monster())
        .map(|c| (name(ctx, c), ctx.view_data(c).level, c.at))
        .map(|(code, level, at)| {
            // Mirage is the last card of the hand; the rest by their Level.
            let kept = match code { MIRAGE => 1200.0, NECROMANCER if ctx.obs.summon_used => 0.0, NECROMANCER => 350.0, _ => 0.0 };
            (300.0 * level as f64 - kept, level, at)
        })
        .collect();
    let himself = ctx.hand().into_iter().find(|c| ctx.is(c, MONTAGE)).map(|c| c.at)?;
    hand.retain(|c| c.2 != himself);
    if hand.len() < 3 {
        return None;
    }
    hand.sort_by(|a, b| b.0.total_cmp(&a.0));
    hand.truncate(3);
    Some((300 * hand.iter().map(|c| c.1 as i32).sum::<i32>(), hand.iter().map(|c| c.2).collect()))
}

#[derive(Clone, Default)]
pub struct Pilot {
    /// What Montage Dragon is being made of.
    sent: Vec<CardRef>,
}

pub fn pilot() -> Box<dyn Layer> {
    Box::new(Layers(vec![Box::<Pilot>::default(), Box::<ygo_policies::decks::infernity::Infernity>::default()]))
}

impl Pilot {
    fn their_end(ctx: &Ctx) -> bool {
        !ctx.my_turn() && ctx.phase() == Some(Phase::End)
    }

    fn doomed(t: &Turn, at: CardRef) -> bool {
        t.ctx.obs.chain.last().map_or(false, |link| link.controller == t.ctx.opp && link.targets.contains(&at))
    }

    /// ZERO-MAX: whom it brings back, and what of theirs falls with it.
    fn zero_max(ctx: &Ctx) -> Option<CardRef> {
        let best = ctx.graveyard(ctx.me).into_iter().filter(|c| infernity(ctx, c) && !ctx.is(c, MIRAGE)).max_by_key(|c| ctx.view_data(c).attack)?;
        let attack = ctx.view_data(best).attack;
        let falls = |p: u8| ctx.monsters(p).into_iter().filter(|c| c.position.face_up && c.attack < attack).map(|c| ctx.threat(c).max(c.attack)).sum::<i32>();
        let ours: i32 = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && c.attack < attack).map(|c| c.attack.max(300)).sum();
        let bare = ctx.monsters(ctx.me).is_empty() && wall(ctx) >= 1500;
        (attack >= 1600 && (falls(ctx.opp) >= ours + 900 || bare)).then_some(best.at)
    }

    fn grepher_pays(ctx: &Ctx) -> bool {
        let least = if stuck(ctx) > 0 { -200.0 } else { 300.0 };
        ctx.hand().into_iter().any(|c| ctx.view_data(c).attribute & attributes::DARK != 0 && ctx.view_data(c).is_monster() && thrown(ctx, name(ctx, c)) >= least)
    }

    /// Something of ours works only with an empty hand, and waits for it.
    fn engine_waits(ctx: &Ctx) -> bool {
        let lying = buried(ctx).len();
        let up = |code: u32| ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, code)) || ctx.spell_traps(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, code));
        up(LAUNCHER) && lying >= 2 || up(MIRAGE) && lying >= 2 || up(NECROMANCER) && lying >= 1 || up(DOOM_DRAGON) && !ctx.monsters(ctx.opp).is_empty()
    }

    /// The payment for Raigeki Break and the like: what is stuck first.
    fn cheap(ctx: &Ctx) -> bool {
        ctx.hand().into_iter().any(|c| thrown(ctx, name(ctx, c)) > -300.0)
    }
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = &t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        match (choice.kind, code) {
            (ChoiceKind::Activate, ZERO_MAX) => Self::zero_max(ctx).is_none(),
            (ChoiceKind::SpecialSummon, MONTAGE) => {
                let Some((attack, _)) = montage(ctx) else { return true };
                // Three cards for a body: a big one, that hits or stands.
                !(attack >= 2400 && attack > wall(ctx) || attack >= 3600) || ctx.obs.turn == 1 && attack < 3000
            }
            // Mirage is not thrown away over two monsters that wait for her.
            (ChoiceKind::Activate, GREPHER) if choice.at().map_or(false, |at| at.location == Location::MonsterZone) => !Self::grepher_pays(ctx),
            // Not while a card lies in the hand that they would lose with it.
            (ChoiceKind::NormalSummon, HOUND | SWIFT_GAIA) => ctx.face_up_on_field(ctx.me, MAUSOLEUM) && ctx.my_lp() > 3500 && ctx.monsters(ctx.me).len() >= 2 && ctx.hand_size(ctx.me) > 1,
            _ => false,
        }
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            DESTROYER => 2300,
            HOUND => 2800,
            SWIFT_GAIA => 2300,
            MONTAGE => 1500,
            CYBER_ARCHFIEND | GUARDIAN => 1500,
            MERCURY => 1200,
            RANDOMIZER => 1300,
            BEAST => 1700,
            DWARF => 900,
            FLASH_ASSAILANT => (2000 - 400 * stuck(ctx) as i32).max(600),
            BREAK => 1700,
            FORCE => 1500,
            ZERO_MAX => 1500,
            PHANTOM_HAND | INFERNO => 1100,
            ROPE_OF_LIFE => 900,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        self.sent.clear();
        let monsters = hand_monsters(&ctx);
        let summon = !ctx.obs.summon_used;
        // The Emperor's grave: the giant stands without a Tribute.
        if summon {
            if let Some(i) = t.activate(MAUSOLEUM) {
                let from_hand = t.choice(i).at().map_or(false, |at| at.location == Location::Hand);
                let hound = monsters.contains(&HOUND);
                let gaia = monsters.contains(&SWIFT_GAIA) && monsters.len() >= 2;
                let assailant = monsters.contains(&FLASH_ASSAILANT) && monsters.len() == 2;
                let trojan = ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, TROJAN));
                if from_hand {
                    if !ctx.face_up_on_field(ctx.me, MAUSOLEUM) && (hound || gaia) {
                        return t.pick(i);
                    }
                } else if ctx.my_lp() > 3000 && ctx.free_monster_zones(ctx.me) > 0 && (hound && !(trojan && t.find(ChoiceKind::NormalSummon, Some(HOUND), None).is_some()) || gaia && !assailant) {
                    return t.pick(i);
                }
            }
        }
        // Montage Dragon while the three are still there; the last card of
        // the hand is Summoned after him.
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(MONTAGE), Some(Location::Hand)) {
            if let Some((_, cards)) = montage(&ctx) {
                self.sent = cards;
                return t.pick(i);
            }
        }
        // Destroyer to the Graveyard, Grepher to the field: both are gains.
        if let Some(i) = t.find(ChoiceKind::SpecialSummon, Some(GREPHER), Some(Location::Hand)) {
            return t.pick(i);
        }
        if let Some(i) = t.activate_from(GREPHER, Location::MonsterZone) {
            if Self::grepher_pays(&ctx) {
                return t.pick(i);
            }
        }
        // A hand that cannot be emptied goes away for the turn.
        if let Some(i) = t.activate(PHANTOM_HAND) {
            let stays = stuck(&ctx) >= 1 || ctx.hand_size(ctx.me) as usize > monsters.len() + spell_room(&ctx);
            if stays && Self::engine_waits(&ctx) && ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && infernity(&ctx, c)) {
                return t.pick(i);
            }
        }
        // Turned down by their card, or Set for want of better: up again
        // where it wins its battle, or trades one of many.
        let many = ctx.monsters(ctx.me).len() > ctx.monsters(ctx.opp).len() + 1;
        let theirs = wall(&ctx);
        let up = t.find_where(|c| {
            c.kind == ChoiceKind::ChangePosition
                && t.view(c).map_or(false, |v| (!v.position.face_up || !v.position.attack) && matches!(name(&ctx, v), DESTROYER | ARCHFIEND | BEAST | GREPHER | FLASH_ASSAILANT | TROJAN) && (ctx.view_data(v).attack > theirs || many && ctx.view_data(v).attack == theirs))
        });
        if let Some(i) = up.filter(|_| ctx.main1() && t.has(ChoiceKind::EnterBattle)) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(ZERO_MAX) {
            if let Some(at) = Self::zero_max(&ctx).filter(|_| !ygo_policies::tactics::lethal_on_board(t)) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        None
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // Every Spell and Trap leaves the hand, before the battle too: ATK,
        // effects and the last Summon wait for the empty hand.
        let gaia = !ctx.obs.summon_used && hand_monsters(&ctx) == [SWIFT_GAIA];
        let counts = gaia || ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && matches!(name(&ctx, c), FLASH_ASSAILANT | BEAST | DWARF | DESTROYER | GUARDIAN | NECROMANCER | MIRAGE | RANDOMIZER | BEETLE | DOOM_DRAGON | HOUND)) || ctx.face_up_on_field(ctx.me, LAUNCHER);
        if counts && spell_room(&ctx) > 0 {
            if let Some(i) = t.find_where(|c| c.kind == ChoiceKind::SetSpellTrap && c.code().map_or(false, |k| ctx.canonical(k) != MAUSOLEUM)) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = &t.ctx;
        let code = ctx.canonical(choice.code()?);
        let normal = choice.kind == ChoiceKind::NormalSummon;
        let monsters = hand_monsters(ctx);
        let theirs = wall(ctx);
        let open = ctx.monsters(ctx.opp).is_empty();
        let left = monsters.len().saturating_sub(1);
        let lying = buried(ctx).len();
        let spent = |least: i32| ctx.monsters(ctx.me).iter().filter(|c| c.attack.max(if c.position.attack { 0 } else { c.defense / 2 }) + least < ctx.data(code).attack).count();
        Some(match code {
            SWIFT_GAIA if normal && ctx.hand_size(ctx.me) == 1 => Some(3000.0),
            // Two Tributes only from what no longer does anything.
            SWIFT_GAIA => if normal && spent(1000) >= 2 && theirs >= ctx.my_best_attack() { Some(1500.0) } else { None },
            HOUND if normal => {
                let trojan = ctx.monsters(ctx.me).iter().any(|c| ctx.is(c, TROJAN));
                if trojan || spent(1500) >= 2 { Some(3200.0) } else { None }
            }
            HOUND => None,
            TROJAN if normal => {
                let brings = monsters.contains(&HOUND);
                if open || theirs < 1600 || brings { Some(if brings { 2300.0 } else { 1650.0 }) } else { Some(900.0) }
            }
            TROJAN => Some(if theirs > 1600 { 1000.0 } else { 100.0 }),
            FLASH_ASSAILANT if normal => {
                let attack = 2000 - 400 * left as i32;
                if attack >= 1200 && (open || attack >= theirs) { Some(1000.0 + attack as f64 / 1.5) } else if left == 0 { Some(1200.0) } else { None }
            }
            FLASH_ASSAILANT => if theirs >= 1200 { Some(if left <= 1 { 1100.0 } else { 300.0 }) } else { None },
            // Walls: they are Set, and stand when they are attacked.
            GUARDIAN if normal => if open && ctx.obs.turn > 1 || theirs < 1200 { Some(1300.0) } else { None },
            GUARDIAN => Some(1350.0),
            CYBER_ARCHFIEND if normal => if open && left == 0 && ctx.obs.turn > 1 { Some(1000.0) } else { None },
            CYBER_ARCHFIEND => Some(if left == 0 { 1600.0 } else { 700.0 }),
            MERCURY if normal => None,
            MERCURY => Some(if left == 0 { 1250.0 } else { 900.0 }),
            RANDOMIZER if normal => if left == 0 { Some(1700.0) } else { None },
            RANDOMIZER => Some(150.0),
            DESTROYER if normal => {
                // Over a body that has done its work.
                let ready = ctx.monsters(ctx.me).iter().any(|c| c.attack <= 1200 && !(ctx.is(c, NECROMANCER) && lying > 0 && left == 0) || c.attack < ctx.opp_best_attack() && c.attack < 1900);
                if ready && 2300 >= theirs { Some(2450.0) } else { None }
            }
            DESTROYER => None,
            BEAST if normal => if open || theirs < 1600 { Some(1750.0) } else { None },
            BEAST => Some(500.0),
            // A card nobody can leave in the hand: up for a wall we beat, else Set.
            DWARF if normal => if ctx.monsters(ctx.opp).iter().any(|c| !c.position.attack && ctx.my_best_attack() > ctx.battle_stat(c) + 400) { Some(1700.0) } else { None },
            DWARF => Some(250.0),
            GREPHER | ARCHFIEND | PATROL if !normal && theirs > ctx.data(code).attack => Some(120.0),
            _ => return None,
        })
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = &t.ctx;
        let theirs = ctx.opp_best_attack();
        match ctx.canonical(code) {
            NECROMANCER | GUARDIAN | MERCURY | CYBER_ARCHFIEND if theirs > 0 || !ctx.main1() => Some(Position::FACE_UP_DEFENSE),
            BEETLE | AVENGER | MIRAGE | RANDOMIZER if theirs > 0 || !ctx.main1() => Some(Position::FACE_UP_DEFENSE),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = &t.ctx;
        // Face-down walls wait for the attack.
        !(matches!(name(ctx, card), MERCURY | CYBER_ARCHFIEND) && !card.position.face_up && !ctx.monsters(ctx.opp).is_empty())
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = &t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let at = choice.at()?;
        let up = ctx.card(at).map_or(false, |c| c.position.face_up);
        Some(match code {
            PHANTOM_HAND if up => {
                // At our own End Phase it saves Cyber Archfiend; else the plan uses it.
                let archfiend = ctx.monsters(ctx.me).iter().any(|c| c.position.face_up && ctx.is(c, CYBER_ARCHFIEND));
                if ctx.my_turn() && ctx.hand_size(ctx.me) > 0 && (archfiend && ctx.phase() == Some(Phase::End) || ctx.obs.chain.is_empty() && !ctx.main1() && ctx.phase() != Some(Phase::Draw) && Self::engine_waits(ctx) && stuck(ctx) > 0 && ctx.obs.summon_used) { Response::new(70.0) } else { Response::no() }
            }
            PHANTOM_HAND => if Self::their_end(ctx) { Response::new(40.0) } else { Response::no() },
            INFERNO => {
                // What is stuck goes, and as many of the Deck's best with it.
                let good = ctx.hand().into_iter().filter(|c| thrown(ctx, name(ctx, c)) > 0.0).count();
                let junk = ctx.hand().into_iter().filter(|c| thrown(ctx, name(ctx, c)) > -500.0).count();
                let need = buried(ctx).len() < 2;
                if good >= 1 && (ctx.my_turn() || Self::their_end(ctx)) || junk >= 1 && need && Self::their_end(ctx) || junk >= 1 && Self::doomed(t, at) { Response::new(85.0) } else { Response::no() }
            }
            ROPE_OF_LIFE => {
                let lost: f64 = ctx.hand().into_iter().map(|c| -thrown(ctx, name(ctx, c))).sum();
                let back = ctx.obs.event_cards.iter().filter(|(r, _)| r.controller == ctx.me).filter_map(|(_, c)| *c).map(|c| ctx.data(c).attack).max().unwrap_or(1500);
                if back >= 1500 && lost < 900.0 { Response::new(90.0) } else { Response::no() }
            }
            REFLECTOR => Response::new(85.0),
            FULL_SALVO => {
                let fuel = hand_monsters(ctx).into_iter().filter(|c| ctx.data(*c).in_set(SET_INFERNITY) && *c != MIRAGE).count();
                let burn = 200 * ctx.hand_size(ctx.me) as i32;
                if burn >= ctx.opp_lp() || (Self::their_end(ctx) || Self::doomed(t, at)) && fuel >= 1 && ctx.hand_size(ctx.me) as usize == hand_monsters(ctx).len() { Response::new(70.0) } else { Response::no() }
            }
            DESTRUCTIVE_DRAW => if up { Response::new(120.0) } else if Self::their_end(ctx) && ctx.hand_size(ctx.me) == 0 && ctx.my_lp() >= 5500 { Response::new(60.0) } else { Response::no() },
            RAIGEKI_BREAK | WIND_BLAST if !Self::cheap(ctx) && ctx.hand_size(ctx.me) <= 1 => Response::no(),
            CYBER_ARCHFIEND | MERCURY | RANDOMIZER => Response::new(120.0),
            DESTROYER => Response::new(120.0),
            _ => return None,
        })
    }

    fn option(&self, t: &Turn) -> Option<usize> {
        let ctx = &t.ctx;
        // Mausoleum of the Emperor: the giants need two Tributes.
        let two = t.choices().find(|(_, c)| c.description == ((MAUSOLEUM as u64) << 20) + 2).map(|(i, _)| i);
        two.filter(|_| hand_monsters(ctx).iter().any(|c| matches!(*c, HOUND | SWIFT_GAIA)))
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = &t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = member.code.map(|c| ctx.canonical(c))?;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let hint = t.decision.hint;
        let theirs = ctx.opp_best_attack();
        if member.at.location == Location::Hand && !self.sent.is_empty() && matches!(hint, Hint::Discard | Hint::ToGraveyard) {
            return Some(if self.sent.contains(&member.at) { 5000.0 } else { -100.0 });
        }
        match (source, member.at.location) {
            (Some(ARCHFIEND), Location::Deck) => Some(fetched(ctx, code)),
            (Some(MAUSOLEUM), Location::Hand) if hint != Hint::Discard => Some(match code { HOUND => 5000.0, SWIFT_GAIA => 4000.0, _ => 100.0 }),
            (Some(INFERNO | GREPHER | FOOLISH_BURIAL), Location::Deck) => {
                let lies = buried(ctx).contains(&code);
                Some(match code {
                    ARCHFIEND => if lies { 900.0 } else { 3000.0 },
                    DESTROYER => if lies { 800.0 } else { 2900.0 },
                    AVENGER => if lies { 300.0 } else { 2600.0 },
                    NECROMANCER => if lies { 700.0 } else { 2300.0 },
                    PATROL if source != Some(INFERNO) => 1500.0,
                    BEAST | GUARDIAN => 1000.0,
                    MIRAGE => 10.0,
                    _ => 100.0,
                })
            }
            // The payment is a card that is stuck, or one the engine wants there.
            (_, Location::Hand) if matches!(hint, Hint::Discard | Hint::ToGraveyard) => Some(thrown(ctx, code)),
            // Infernity Break: a spent card, not a monster.
            (Some(BREAK), Location::Graveyard) => Some(match code {
                _ if !ctx.data(code).is_monster() => 2000.0,
                MIRAGE => 1500.0,
                BEETLE => 1000.0,
                AVENGER => 300.0,
                NECROMANCER => 600.0,
                ARCHFIEND | DESTROYER => 100.0,
                _ => 500.0,
            }),
            // Who comes back: Archfiend searches, Destroyer hits.
            (Some(LAUNCHER | MIRAGE | NECROMANCER | FORCE), Location::Graveyard) => {
                let picked = |k: u32| t.decision.selected.iter().any(|at| ctx.card(*at).map_or(false, |c| ctx.is(c, k)));
                Some(match code {
                    ARCHFIEND if picked(ARCHFIEND) => 1900.0,
                    ARCHFIEND => 4000.0,
                    DESTROYER => 3500.0,
                    NECROMANCER => if source == Some(LAUNCHER) && !ctx.face_up_on_field(ctx.me, NECROMANCER) && buried(ctx).len() >= 3 { 3700.0 } else { 1500.0 },
                    BEETLE => if ctx.monsters(ctx.me).iter().any(|c| matches!(name(ctx, c), DESTROYER | ARCHFIEND)) || picked(DESTROYER) || picked(ARCHFIEND) { 3000.0 } else { 1200.0 },
                    BEAST => 1700.0,
                    GUARDIAN => if theirs > 1800 { 2000.0 } else { 1300.0 },
                    AVENGER => 400.0,
                    _ => ctx.data(code).attack as f64,
                })
            }
            (Some(PATROL), Location::Hand) => Some(match code {
                MIRAGE if buried(ctx).len() >= 2 => 2600.0,
                ARCHFIEND => 2400.0,
                NECROMANCER if !buried(ctx).is_empty() => 2100.0,
                _ => ctx.data(code).attack as f64 / 2.0,
            }),
            _ => None,
        }
    }

    fn set_spell_trap(&self, t: &Turn, code: u32) -> Option<bool> {
        let ctx = &t.ctx;
        Some(match ctx.canonical(code) {
            MAUSOLEUM => false,
            LAUNCHER | PHANTOM_HAND => true,
            // Paid with a card of the hand: there is one while it is there itself.
            LIGHTNING_VORTEX => true,
            _ => spell_room(ctx) > 0,
        })
    }
}
