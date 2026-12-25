//! Beasts: 1800 to 2000 ATK without a Tribute, and Green Baboon, who comes
//! from the hand or the Graveyard whenever a face-up Beast of ours is
//! destroyed by an effect.
//!
//! What the deck wants: the biggest Level 4 first, a Baboon in the Graveyard
//! early (he is the first discard and the first burial), and then our own
//! destruction: Playful Possum, Dark Hole, the End Phase of Wild Nature's
//! Release or of Rescue Cat each bring him back for 1000. Rescue Cat is a
//! Tuner and a partner from the Deck: they attack an open field first and
//! become a Synchro Monster in Main Phase 2. Beast Striker discards King of
//! the Beasts, brings Moja, and Moja is the King's Tribute. The Earth -
//! Hex-Sealed Fusion waits in the hand until a Fusion's other half stands.
//! The laws (Rivalry of Warlords, Kaiser Colosseum, Burden of the Mighty) go
//! up as soon as they hurt only the other side.
use ygo_policies::agent::{Hostile, Response, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member, Phase, Position};
use ygo_policies::Strategy;

const GORILLA: u32 = 39168895;
const GREEN_BABOON: u32 = 46668237;
const YELLOW_BABOON: u32 = 65303664;
const POSSUM: u32 = 69529567;
const MOMONGA: u32 = 22567609;
const AIRBELLUM: u32 = 90508760;
const HAMSTER: u32 = 5220687;
const GIANT_RAT: u32 = 97017120;
const CAT: u32 = 14878871;
const MONK: u32 = 423585;
const FAMILIAR: u32 = 22318971;
const MINE_MOLE: u32 = 94079037;
const CHAIN_DOG: u32 = 96930127;
const SEA_KOALA: u32 = 87685879;
const WOMBAT: u32 = 9637706;
const BIG_KOALA: u32 = 42129512;
const KANGAROO: u32 = 78613627;
const TREE_OTTER: u32 = 71759912;
const TROJAN: u32 = 38479725;
const HEX: u32 = 88696724;
const OZ: u32 = 27134689;
const KOALO: u32 = 7243511;
const STRIKER: u32 = 21362970;
const MOJA: u32 = 94878265;
const KING: u32 = 67757079;
const WANGHU: u32 = 83986578;
const NATURE: u32 = 61166988;
const DARK_HOLE: u32 = 53129443;
const TORRENTIAL: u32 = 53582587;
const MICHIZURE: u32 = 37580756;
const SOUL_ROPE: u32 = 37383714;
const FOREST: u32 = 78082039;
const MARCH: u32 = 1689516;
const BURDEN: u32 = 44947065;
const SWAP: u32 = 31036355;
const HORN_UNICORN: u32 = 64047146;
const COLOSSEUM: u32 = 35059553;
const RIVALRY: u32 = 90846359;
const SUMMON_LIMIT: u32 = 23516703;
const OPPRESSION: u32 = 93016201;
const ROYAL_COMMAND: u32 = 33950246;
const FUTURE_FUSION: u32 = 77565204;
const POLYMERIZATION: u32 = 24094653;
const ANCIENT_RULES: u32 = 10667321;
const SUMMONERS_ART: u32 = 79816536;
const NATURIA_BEAST: u32 = 33198837;
const GOYO: u32 = 7391448;
const UNICORN: u32 = 77506119;
const BICORN: u32 = 13995824;
const TRICORN: u32 = 49389523;
const BARKION: u32 = 2956282;
const BRIONAC: u32 = 50321796;
const TRISHULA: u32 = 52687916;
const BLACK_ROSE: u32 = 73580471;
const LANDOISE: u32 = 43932460;

#[derive(Clone, Default)]
pub struct Pilot;

pub fn pilot() -> Box<dyn Layer> {
    Box::<Pilot>::default()
}

fn code_of(ctx: &Ctx, card: &CardView) -> u32 {
    card.code.map_or(0, |c| ctx.canonical(c))
}

fn beast(ctx: &Ctx, card: &CardView) -> bool {
    card.known() && ctx.view_data(card).race & races::BEAST != 0
}

fn face_up<'a>(ctx: &Ctx<'a>) -> Vec<&'a CardView> {
    ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up).collect()
}

fn in_grave(ctx: &Ctx, code: u32) -> bool {
    ctx.graveyard(ctx.me).iter().any(|c| ctx.is(c, code))
}

/// A Green Baboon waits for the next Beast that is destroyed, and we can pay.
fn baboon(ctx: &Ctx) -> bool {
    ctx.my_lp() > 1500 && (ctx.in_hand(GREEN_BABOON) || in_grave(ctx, GREEN_BABOON)) && ctx.free_monster_zones(ctx.me) > 0
}

fn best_foe(ctx: &Ctx) -> i32 {
    ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up).map(|c| ctx.battle_stat(c)).max().unwrap_or(0)
}

/// The King comes for a Moja: he is in the hand or below, and not yet here.
fn king_waits(ctx: &Ctx) -> bool {
    !ctx.face_up_on_field(ctx.me, KING) && (ctx.in_hand(KING) || in_grave(ctx, KING))
}

/// The Fusion the Hex makes with this monster of the field.
fn hexes_into(ctx: &Ctx, code: u32) -> Option<u32> {
    let fusion = match code {
        BIG_KOALA | KANGAROO => OZ,
        SEA_KOALA | TREE_OTTER => KOALO,
        _ => return None,
    };
    ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, fusion)).then_some(fusion)
}

/// What one of ours is worth as a price: the least goes first.
fn price(ctx: &Ctx, code: u32, on_field: bool) -> f64 {
    let copies = ctx.hand().iter().filter(|c| ctx.is(c, code)).count();
    let spare = if !on_field && copies >= 2 { 400.0 } else { 0.0 };
    let base = match code {
        GREEN_BABOON if !on_field => if in_grave(ctx, GREEN_BABOON) { 300.0 } else { -500.0 },
        KING if !on_field => {
            let engine = ctx.in_hand(STRIKER) || ctx.face_up_on_field(ctx.me, STRIKER) || ctx.in_hand(MOJA) || ctx.face_up_on_field(ctx.me, MOJA);
            if engine && !in_grave(ctx, KING) { -600.0 } else { 100.0 }
        }
        YELLOW_BABOON if !on_field => 400.0,
        MOMONGA | POSSUM => 700.0,
        MOJA => if king_waits(ctx) { 2000.0 } else { 100.0 },
        HAMSTER => 900.0,
        BIG_KOALA if !on_field => 1500.0,
        CHAIN_DOG if !on_field => 300.0,
        AIRBELLUM => 1300.0,
        CAT => 4000.0,
        _ => {
            let data = ctx.data(code);
            if data.is_monster() { data.attack.max(data.defense) as f64 } else { 1500.0 }
        }
    };
    base - spare
}

/// The opponent stands with monsters of two Types: one Type has to go.
fn two_types(ctx: &Ctx) -> bool {
    let mut kinds: Vec<u32> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && c.known()).map(|c| ctx.view_data(c).race).collect();
    kinds.sort_unstable();
    kinds.dedup();
    kinds.len() >= 2
}

fn all_beasts(ctx: &Ctx) -> bool {
    face_up(ctx).iter().all(|c| beast(ctx, c))
}

/// The engine asks once more whether to attack when their field has changed
/// under the attack (its question 30): on only where there is something left
/// to win.
fn goes_on(t: &Turn) -> Option<bool> {
    if !t.choices().any(|(_, c)| c.description == 30) {
        return None;
    }
    let ctx = t.ctx;
    let attacker = ctx.battle_attacker()?;
    let foes = ctx.monsters(ctx.opp);
    let beats = |c: &&CardView| if c.position.face_up { matches!(ygo_policies::tactics::default_outcome(&ctx, attacker, c, 0), ygo_policies::agent::Outcome::Win { .. }) } else { attacker.attack >= 1500 };
    Some(foes.is_empty() || foes.iter().any(beats))
}

impl Pilot {
    /// Wild Nature's Release: the last points, or a Beast whose end calls a
    /// Baboon and who beats what stands in the way.
    fn release(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        if !ctx.main1() || !t.has(ChoiceKind::EnterBattle) {
            return None;
        }
        let fighters: Vec<&CardView> = face_up(&ctx).into_iter().filter(|c| ctx.can_attack(c) && ctx.view_data(c).race & (races::BEAST | races::BEAST_WARRIOR) != 0).collect();
        let total: i32 = fighters.iter().map(|c| c.attack.max(0)).sum();
        if ctx.monsters(ctx.opp).is_empty() {
            // The one who falls for it calls the Baboon.
            let calls = |c: &CardView| baboon(&ctx) && beast(&ctx, c) && c.attack <= 2000 && c.defense >= 1000;
            return fighters.iter().filter(|c| total + c.defense >= ctx.opp_lp() || calls(c)).min_by_key(|c| (!calls(c), c.attack)).map(|c| c.at);
        }
        let foe = best_foe(&ctx);
        let free = |c: &CardView| baboon(&ctx) && beast(&ctx, c) && c.attack <= 2000;
        fighters
            .into_iter()
            .filter(|c| c.attack <= foe && c.attack + c.defense > foe && foe >= 1800 && (free(c) || foe >= 2200 && c.attack <= 2000))
            .min_by_key(|c| (!free(c), c.attack + c.defense))
            .map(|c| c.at)
    }
}

impl Strategy for Pilot {
    fn patient(&self) -> bool {
        true
    }
    fn flips_for_synchro(&self) -> bool {
        true
    }

    fn value(&self, ctx: &Ctx, code: u32) -> Option<i32> {
        Some(match code {
            CAT => 4000,
            GREEN_BABOON => 1500,
            KING => 1400,
            MOJA => 400,
            YELLOW_BABOON => 900,
            GORILLA => 2100,
            MOMONGA | POSSUM => 800,
            OZ => 4400,
            KOALO => 3000,
            NATURIA_BEAST => 3400,
            GOYO => 3500,
            TRISHULA => 3900,
            HEX if !ctx.effects_drained() => 1900,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        let own = face_up(&ctx);
        let foes = ctx.monsters(ctx.opp);
        // Rescue Cat first of all: two from the Deck.
        if let Some(i) = t.activate_from(CAT, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(MONK) {
            return t.pick(i);
        }
        // The Fusion Monsters: the Hex with what stands, or from the hand.
        if let Some(i) = t.activate_from(HEX, Location::MonsterZone) {
            return t.pick(i);
        }
        if let Some(i) = t.activate(KOALO) {
            let target = foes.iter().filter(|c| ctx.targetable(c, false)).max_by_key(|c| ctx.threat(c));
            let cheap = ctx.hand().into_iter().filter(|c| beast(&ctx, c)).map(|c| price(&ctx, code_of(&ctx, c), false)).fold(f64::MAX, f64::min);
            if let Some(card) = target.filter(|c| ctx.threat(c) as f64 > cheap + 200.0) {
                return t.pick_targeting(i, vec![card.at]);
            }
        }
        if !ctx.face_up_on_field(ctx.me, FUTURE_FUSION) {
            if let Some(i) = t.activate(FUTURE_FUSION) {
                return t.pick(i);
            }
        }
        if ctx.in_hand(ANCIENT_RULES) && !ctx.in_hand(BIG_KOALA) || ctx.in_hand(POLYMERIZATION) || ctx.face_up_on_field(ctx.me, TROJAN) {
            if let Some(i) = t.activate(SUMMONERS_ART) {
                return t.pick(i);
            }
        }
        if let Some(i) = t.activate(ANCIENT_RULES) {
            return t.pick(i);
        }
        // The Fusion from the hand; a Hex stands for the half that is missing.
        let have = |code: u32| ctx.hand().iter().filter(|c| ctx.is(c, code)).count() + own.iter().filter(|c| ctx.is(c, code)).count();
        let half = |a: u32, b: u32| (have(a).min(1) + have(b).min(1) + have(HEX)) >= 2;
        let oz = half(BIG_KOALA, KANGAROO);
        let small = half(SEA_KOALA, TREE_OTTER) && ctx.my_best_attack() < 2800;
        if (oz || small) && ctx.free_monster_zones(ctx.me) > 0 {
            if let Some(i) = t.activate(POLYMERIZATION) {
                return t.pick(i);
            }
        }
        // Striker discards the King (or what wants to be below) for Moja, and
        // Moja goes for the King.
        if let Some(i) = t.activate(KING) {
            return t.pick(i);
        }
        if king_waits(&ctx) && !ctx.face_up_on_field(ctx.me, MOJA) {
            if let Some(i) = t.activate(STRIKER) {
                return t.pick(i);
            }
        }
        for code in [BURDEN, FOREST] {
            let useful = code != FOREST || ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).is_monster()).count() >= 2;
            if useful && !ctx.face_up_on_field(ctx.me, code) {
                if let Some(i) = t.activate(code) {
                    return t.pick(i);
                }
            }
        }
        // He may not have more monsters than we do.
        if !own.is_empty() && foes.len() <= own.len() && !ctx.face_up_on_field(ctx.me, COLOSSEUM) {
            if let Some(i) = t.activate(COLOSSEUM) {
                return t.pick(i);
            }
        }
        // Our own destruction calls the Baboon.
        let beasts_up = own.iter().filter(|c| beast(&ctx, c)).count();
        if baboon(&ctx) {
            if let Some(i) = t.activate_from(POSSUM, Location::MonsterZone) {
                return t.pick(i);
            }
            let theirs: i32 = foes.iter().map(|c| ctx.threat(c)).sum();
            let ours: i32 = own.iter().map(|c| c.attack.max(0)).sum();
            if beasts_up > 0 && !foes.is_empty() && theirs + 1000 >= ours {
                if let Some(i) = t.activate(DARK_HOLE) {
                    return t.pick(i);
                }
            }
        }
        // Give away the small one for their only big one.
        if let Some(i) = t.activate(SWAP) {
            let least = ctx.monsters(ctx.me).into_iter().map(|c| (c.attack.max(0), c.at)).min_by_key(|(a, _)| *a);
            let theirs = foes.iter().filter(|c| c.position.face_up).map(|c| c.attack).min().unwrap_or(0);
            if least.is_some_and(|(a, _)| a <= 1400 && theirs >= a + 700) && foes.iter().all(|c| c.position.face_up) {
                return t.pick_targeting(i, vec![least?.1]);
            }
        }
        if let Some(at) = self.release(t) {
            if let Some(i) = t.activate(NATURE) {
                return t.pick_targeting(i, vec![at]);
            }
        }
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) {
            let fighters: Vec<&CardView> = own.iter().copied().filter(|c| ctx.can_attack(c)).collect();
            let more = 200 * beasts_up as i32;
            let total: i32 = fighters.iter().map(|c| c.attack.max(0)).sum();
            let best = fighters.iter().map(|c| c.attack).max().unwrap_or(0);
            let foe = best_foe(&ctx);
            let wins = foes.is_empty() && total + more * fighters.len() as i32 >= ctx.opp_lp();
            if beasts_up >= 2 && (wins || best <= foe && best + more > foe && foe >= 1800) {
                if let Some(i) = t.activate(MARCH) {
                    return t.pick(i);
                }
            }
            if let Some(i) = t.activate(HORN_UNICORN) {
                if let Some(c) = fighters.iter().max_by_key(|c| c.attack).filter(|c| c.attack <= foe && c.attack + 700 > foe) {
                    return t.pick_targeting(i, vec![c.at]);
                }
            }
        }
        // Sea Koala and Tree Otter before the attack.
        if ctx.main1() && t.has(ChoiceKind::EnterBattle) {
            if let Some(i) = t.activate(SEA_KOALA) {
                let best = ctx.my_best_attack();
                if let Some(c) = foes.iter().filter(|c| c.position.face_up && c.position.attack && c.attack > 0).max_by_key(|c| c.attack) {
                    if best > 0 {
                        return t.pick_targeting(i, vec![c.at]);
                    }
                }
            }
        }
        None
    }

    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        let ctx = t.ctx;
        let Some(code) = choice.code().map(|c| ctx.canonical(c)) else { return false };
        if choice.kind != ChoiceKind::Activate {
            return false;
        }
        let from = choice.at().map(|at| at.location);
        match code {
            NATURE => self.release(t).is_none(),
            POSSUM if from == Some(Location::MonsterZone) => !baboon(&ctx),
            STRIKER => !king_waits(&ctx),
            KOALO => false,
            HORN_UNICORN => {
                let foe = best_foe(&ctx);
                let best = ctx.my_best_attack();
                from == Some(Location::Hand) && !(best <= foe && best + 700 > foe)
            }
            FOREST => from == Some(Location::Hand) && ctx.graveyard(ctx.me).iter().filter(|c| ctx.view_data(c).is_monster()).count() < 2,
            COLOSSEUM => face_up(&ctx).is_empty() || ctx.monsters(ctx.opp).len() > face_up(&ctx).len(),
            _ => false,
        }
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let up = choice.kind == ChoiceKind::NormalSummon;
        let threat = ctx.opp_best_attack();
        let foes = ctx.monsters(ctx.opp);
        let own = face_up(&ctx);
        let tiger = ctx.face_up_on_field(ctx.me, WANGHU) && !ctx.effects_drained();
        let small = matches!(code, MOMONGA | GIANT_RAT | SEA_KOALA | MOJA | CAT);
        if up && tiger && small {
            return Some(None);
        }
        let tuner = |level: u32| own.iter().any(|c| ctx.view_data(c).is_tuner() && c.level == level);
        let level = |level: u32| own.iter().any(|c| !ctx.view_data(c).is_tuner() && !ctx.view_data(c).is_extra() && c.level == level && beast(&ctx, c));
        Some(match (up, code) {
            (true, CAT) if !ctx.effects_drained() => Some(9000.0),
            (false, CAT) => None,
            (true, MONK) => (!ctx.effects_drained() && ctx.hand().iter().any(|c| ctx.view_data(c).is_spell())).then_some(7000.0),
            (true, HEX) => own.iter().any(|c| hexes_into(&ctx, code_of(&ctx, c)).is_some()).then_some(8000.0),
            // He waits for his other half, but not while we are open.
            (false, HEX) => (ctx.monsters(ctx.me).is_empty() && !foes.is_empty()).then_some(900.0),
            (true, KANGAROO) => return if foes.is_empty() && ctx.obs.turn > 1 { None } else { Some(None) },
            (false, KANGAROO) => Some(if ctx.in_hand(HEX) { 2600.0 } else { 1500.0 }),
            (true, MOJA) if king_waits(&ctx) => Some(5000.0),
            (_, MOJA) => (!up && ctx.monsters(ctx.me).is_empty() && !foes.is_empty()).then_some(100.0),
            (true, STRIKER) => Some(if king_waits(&ctx) { 5200.0 } else { 2200.0 }),
            (true, POSSUM) => (baboon(&ctx) && foes.iter().any(|c| c.position.face_up && c.attack > 800)).then_some(4800.0),
            (true, AIRBELLUM) if level(2) => Some(4600.0),
            (true, AIRBELLUM) if level(4) && (2000..2500).contains(&threat) => Some(4000.0),
            (true, MOMONGA | SEA_KOALA) if tuner(3) => Some(4500.0),
            (true, MOMONGA) => (foes.is_empty() && own.is_empty() && ctx.obs.turn > 1).then_some(500.0),
            (false, MOMONGA) => Some(1000.0),
            (true, GORILLA) => Some(2700.0),
            (true, TROJAN) => Some(if ctx.in_hand(BIG_KOALA) { 2650.0 } else { 1700.0 }),
            (true, WANGHU) => Some(if threat <= 1700 { 2450.0 } else { 1500.0 }),
            (_, BIG_KOALA) => {
                // One Trojan Horse is both Tributes.
                if !up { None } else if own.iter().any(|c| ctx.is(c, TROJAN)) { Some(4300.0) } else { return None }
            }
            (true, GREEN_BABOON | YELLOW_BABOON | KING) => {
                let cost: i32 = {
                    let mut own: Vec<i32> = ctx.monsters(ctx.me).iter().map(|c| c.attack.max(c.defense)).collect();
                    own.sort_unstable();
                    own.iter().take(2).sum()
                };
                (threat >= 2000 && cost <= 2400).then_some(1200.0)
            }
            (false, GREEN_BABOON | YELLOW_BABOON | KING) => None,
            _ => return None,
        })
    }

    fn special_summon(&self, t: &Turn, choice: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        // Two from the Deck attack first where nothing stands in the way.
        if choice.at().is_some_and(|at| at.location == Location::Extra) && ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.monsters(ctx.opp).is_empty() && code != TRISHULA {
            let ready = face_up(&ctx).iter().filter(|c| ctx.can_attack(c) && c.attack >= 500).count();
            if ready >= 2 {
                return Some(false);
            }
        }
        None
    }

    fn extra_summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let code = ctx.canonical(choice.code()?);
        let foe = best_foe(&ctx);
        let set = ctx.set_backrow(ctx.opp).len();
        Some(Some(match code {
            NATURIA_BEAST => if ctx.face_up_on_field(ctx.me, NATURIA_BEAST) { 2200.0 } else { 3600.0 - if foe > 2200 { 700.0 } else { 0.0 } },
            GOYO => 3400.0 + if foe >= 1700 && foe < 2800 { 500.0 } else { 0.0 },
            BARKION => 3000.0 + 250.0 * set.min(3) as f64,
            BRIONAC => 2700.0,
            UNICORN => 2800.0,
            TRISHULA => if ctx.monsters(ctx.opp).is_empty() && set == 0 { 2900.0 } else { 4600.0 },
            TRICORN => 2900.0,
            LANDOISE => 2500.0,
            BICORN => {
                let ours = ctx.my_best_attack();
                if foe >= 2500 || ours > foe && !ctx.monsters(ctx.opp).is_empty() || ctx.monsters(ctx.opp).is_empty() && ctx.main1() { return Some(None) }
                2600.0
            }
            BLACK_ROSE => {
                let theirs = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
                let ours = (ctx.monsters(ctx.me).len() + ctx.spell_traps(ctx.me).len()).saturating_sub(2);
                let calls = baboon(&ctx) as usize;
                if theirs >= 3 && theirs + calls >= ours + 2 { 4200.0 } else { return Some(None) }
            }
            _ => return None,
        }))
    }

    fn position(&self, t: &Turn, code: u32) -> Option<Position> {
        let ctx = t.ctx;
        let code = ctx.canonical(code);
        match code {
            GORILLA => Some(Position::FACE_UP_ATTACK),
            GREEN_BABOON | KING | OZ => (ctx.opp_best_attack() <= 2600 || ctx.my_turn() && ctx.main1()).then_some(Position::FACE_UP_ATTACK),
            _ => None,
        }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        let ctx = t.ctx;
        // Small ones under the Tiger's eyes stay face-down; Gorilla dies in
        // Defense Position.
        let small = matches!(code_of(&ctx, card), MOMONGA | GIANT_RAT | SEA_KOALA | MOJA);
        !(small && !card.position.face_up && ctx.face_up_on_field(ctx.me, WANGHU)) && !(ctx.is(card, GORILLA) && card.position.face_up && card.position.attack)
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let ctx = t.ctx;
        let choice = t.choice(index);
        let code = ctx.canonical(choice.code()?);
        let theirs = !ctx.my_turn();
        let foes = ctx.monsters(ctx.opp);
        let own = face_up(&ctx);
        let best = foes.iter().copied().filter(|c| ctx.targetable(c, true)).max_by_key(|c| ctx.threat(c));
        Some(match code {
            GREEN_BABOON => {
                if ctx.my_lp() > 1500 || ctx.monsters(ctx.me).is_empty() { Response::new(130.0) } else { Response::no() }
            }
            YELLOW_BABOON => Response::new(125.0),
            SOUL_ROPE => if ctx.my_lp() > 2000 { Response::new(120.0) } else { Response::no() },
            POSSUM => Response::new(115.0),
            MICHIZURE => match best {
                Some(card) if ctx.threat(card) >= 1300 => Response::targeting(118.0, vec![card.at]),
                _ => Response::no(),
            },
            TORRENTIAL => {
                // With a Baboon waiting it clears one side only.
                let hit: i32 = foes.iter().map(|c| ctx.sweep_worth(c)).sum();
                if baboon(&ctx) && own.iter().any(|c| beast(&ctx, c)) && own.iter().map(|c| c.attack).max().unwrap_or(0) <= 2000 && hit >= 1700 { Response::new(70.0) } else { return None }
            }
            RIVALRY => {
                if t.own_top() || !all_beasts(&ctx) { Response::no() }
                else if two_types(&ctx) { Response::new(80.0) }
                else if theirs && !own.is_empty() && matches!(ctx.phase(), Some(Phase::Draw | Phase::Standby)) { Response::new(40.0) }
                else { Response::no() }
            }
            SUMMON_LIMIT | ROYAL_COMMAND | OPPRESSION if choice.at().is_some_and(|at| ctx.card(at).is_some_and(|c| !c.position.face_up)) => {
                let good = theirs && matches!(ctx.phase(), Some(Phase::Draw | Phase::Standby)) && !t.own_top();
                let dear = code == OPPRESSION && (ctx.my_lp() < 2400 || own.is_empty());
                if good && !dear && !ctx.face_up_on_field(ctx.me, code) { Response::new(42.0) } else { Response::no() }
            }
            OPPRESSION => {
                let hostile = matches!(t.hostile_top(), Hostile::Link(_)) || ctx.obs.event_cards.iter().any(|(at, _)| at.controller == ctx.opp);
                let worth = ctx.obs.event_cards.iter().filter_map(|(at, _)| ctx.card(*at)).map(|c| ctx.threat(c)).max().unwrap_or(2000);
                if hostile && theirs && worth >= 1500 && ctx.my_lp() > 1600 { Response::new(85.0) } else { Response::no() }
            }
            MARCH if theirs => Response::no(),
            _ => return None,
        })
    }

    fn yes_no(&self, t: &Turn) -> Option<bool> {
        if let Some(on) = goes_on(t) {
            return Some(on);
        }
        matches!(t.decision.subject.map(|c| t.ctx.canonical(c)), Some(GREEN_BABOON | YELLOW_BABOON | MOMONGA | POSSUM | HAMSTER | GIANT_RAT)).then_some(true)
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        if member.at.controller != ctx.me {
            return None;
        }
        let code = ctx.canonical(member.code?);
        let data = ctx.data(code);
        let on_field = member.at.location == Location::MonsterZone;
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        let extra = |code: u32| ctx.pile(ctx.me, Location::Extra).iter().any(|c| ctx.is(c, code));
        match t.decision.hint {
            Hint::SpecialSummon | Hint::AddToHand if source == Some(CAT) => {
                // One Tuner, and the partner that makes what is needed.
                // Two are picked by their own scores, so only the first copy of
                // the Tuner may count: two Tuners make nothing.
                let first = t
                    .choices()
                    .flat_map(|(_, c)| c.card.iter().chain(c.members.iter()))
                    .filter(|m| m.code.is_some_and(|c| ctx.canonical(c) == code))
                    .map(|m| m.at.sequence)
                    .min();
                let has_tuner = !t.decision.selected.is_empty() || first != Some(member.at.sequence);
                let foe = best_foe(&ctx);
                let six = (extra(GOYO) || extra(BRIONAC)) && (foe >= 2100 || foes_open(&ctx) && ctx.main1() || !extra(NATURIA_BEAST));
                Some(match code {
                    AIRBELLUM => if has_tuner { 10.0 } else { 5000.0 },
                    FAMILIAR => if has_tuner { 5.0 } else { 1000.0 },
                    WOMBAT => if six { 3100.0 } else { 1500.0 },
                    MINE_MOLE => if six { 3000.0 } else { 1400.0 },
                    MOMONGA => 2500.0,
                    SEA_KOALA => 2450.0,
                    _ => 500.0 + data.attack as f64 / 10.0,
                })
            }
            Hint::SpecialSummon | Hint::AddToHand | Hint::Set if data.is_monster() => {
                let tuner_up = face_up(&ctx).iter().any(|c| ctx.is(c, AIRBELLUM));
                Some(match code {
                    CAT => 6000.0,
                    HEX if face_up(&ctx).iter().any(|c| hexes_into(&ctx, code_of(&ctx, c)).is_some()) => 5000.0,
                    HEX => 1500.0,
                    GORILLA => 3000.0,
                    AIRBELLUM if !tuner_up && face_up(&ctx).iter().any(|c| c.level == 2) => 3400.0,
                    MOMONGA if tuner_up => 3300.0,
                    MOJA if king_waits(&ctx) => 3200.0,
                    STRIKER if king_waits(&ctx) => 3100.0,
                    KING => 2900.0,
                    GREEN_BABOON if member.at.location != Location::Deck => 2600.0,
                    BIG_KOALA => 2700.0,
                    KANGAROO => 1600.0,
                    _ => data.attack as f64,
                })
            }
            // Below, a Baboon and a King are where they want to be.
            Hint::ToGraveyard if member.at.location == Location::Deck => Some(match code {
                GREEN_BABOON if !in_grave(&ctx, GREEN_BABOON) => 5000.0,
                KING if !in_grave(&ctx, KING) => 4000.0,
                _ => data.attack as f64 / 10.0,
            }),
            Hint::Discard | Hint::Release | Hint::Tribute | Hint::ToGraveyard | Hint::SynchroMaterial => {
                if data.is_monster() { Some(-price(&ctx, code, on_field)) } else { None }
            }
            Hint::Banish if member.at.location == Location::Graveyard => Some(match code {
                GREEN_BABOON | KING => -3000.0,
                CHAIN_DOG => -1500.0,
                _ => -(data.attack as f64) / 10.0,
            }),
            Hint::Confirm if data.is(types::FUSION) => Some(if code == OZ { 4200.0 } else { 2800.0 }),
            _ => None,
        }
    }
}

fn foes_open(ctx: &Ctx) -> bool {
    ctx.monsters(ctx.opp).is_empty()
}
