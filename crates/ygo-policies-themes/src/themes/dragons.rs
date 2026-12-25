//! The `dragons` theme: large Dragons that never pay their own Tributes.
//!
//! King Dragun, The Flute of Summoning Dragon beside Lord of D., Ancient Rules, Black Dragon's Chick and Red-Eyes Darkness
//! Metal Dragon put them down for nothing; Masked Dragon brings the piece that is missing. Future Fusion fills the
//! Graveyard and Dragon's Mirror makes Five-Headed Dragon out of what lies there, the smallest first. The White Stone of
//! Legend is discarded for cards and turns into Blue-Eyes White Dragon, who is discarded for cards again or summoned.
//! Majestic Dragon waits in the hand until a Level 8 Synchro Monster and a monster of Level 1 are there with him.
//! Inferno Fire Blast takes the place of an attack that might not go through.
use ygo_policies::agent::{value, Hostile, Response, Strategy, Turn};
use ygo_policies::cards::{races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::layers::Layer;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, DecisionKind, Hint, Location, Member, Phase, Position};
use ygo_policies::{staples, tactics};

const LORD: u32 = 17985575;
const RAGNAROK: u32 = 62113340;
const HEX: u32 = 52101615;
const SWAMP: u32 = 79109599;
const DRAGUN: u32 = 13756293;
const FLUTE: u32 = 43973174;
const MIRROR: u32 = 71490127;
const POLYMERIZATION: u32 = 24094653;
const FUTURE_FUSION: u32 = 77565204;
const FIVE_HEADED: u32 = 99267150;
const MASKED: u32 = 39191307;
const TIGER: u32 = 10097168;
const WHITE_HORNED: u32 = 73891874;
const STRONG_WIND: u32 = 23770284;
const TYRANT: u32 = 94568601;
const DARK_HORUS: u32 = 66214679;
const DARKBLAZE: u32 = 39343610;
const METAL: u32 = 88264978;
const TOTEM: u32 = 564541;
const INFERNAL: u32 = 47754278;
const DECOY: u32 = 2732323;
const EXPLODER: u32 = 20586572;
const RED_EYES: u32 = 74677422;
const CHICK: u32 = 36262024;
const WYVERN: u32 = 67300516;
const DARKNESS: u32 = 96561011;
const METEOR: u32 = 64271667;
const FIRE_BLAST: u32 = 52684508;
const ARTS: u32 = 79816536;
const RULES: u32 = 10667321;
const METALMORPH: u32 = 68540058;
const SKULL_DRAGON: u32 = 11901678;
const METEOR_BLACK: u32 = 90660762;
const BLUE_EYES: u32 = 89631139;
const ULTIMATE: u32 = 23995346;
const STONE: u32 = 79814787;
const TRI_HORNED: u32 = 39111158;
const TRADE_IN: u32 = 38120068;
const CONSONANCE: u32 = 39701395;
const REJUVENATION: u32 = 27770341;
const BURST_STREAM: u32 = 17655904;
const TACTICS: u32 = 72549351;
const VANGUARD: u32 = 77135531;
const MAJESTIC: u32 = 21159309;
const MAJESTIC_STAR: u32 = 7841112;
const MAJESTIC_RED: u32 = 67030233;
const STARDUST: u32 = 44508094;
const ARCHFIEND: u32 = 70902743;
const DEBRIS: u32 = 14943837;
const DELTA: u32 = 57568840;
const MAGNA: u32 = 36750412;
const XIAOLONG: u32 = 68543408;
const GUARD: u32 = 21615956;
const DANDYLION: u32 = 15341821;
const LAVA: u32 = 41741922;
const BLUE_ROSE: u32 = 98884569;
const BURST_BREATH: u32 = 80163754;
const FOOLISH: u32 = 81439173;
const SYNCHRO_MATERIAL: u32 = 14507213;
const URGENT_TUNING: u32 = 94634433;
const BLACK_ROSE: u32 = 73580471;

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

fn dragon(ctx: &Ctx, card: &CardView) -> bool {
    ctx.view_data(card).race & races::DRAGON != 0
}

/// The Dragons in this pile, strongest first.
fn dragons<'a>(ctx: &Ctx<'a>, pile: Vec<&'a CardView>) -> Vec<&'a CardView> {
    let mut v: Vec<_> = pile.into_iter().filter(|c| dragon(ctx, c) && ctx.view_data(c).is_monster()).collect();
    v.sort_by_key(|c| -ctx.view_data(c).attack);
    v
}

impl Pilot {
    fn tuned(&self, ctx: &Ctx, tuner: u32) -> i32 {
        tactics::synchro_with_tuner(self, ctx, tuner).unwrap_or(0)
    }

    /// A Level 8 Synchro Monster that Majestic Dragon goes with, and a monster of Level 1 for the third.
    fn majestic(&self, ctx: &Ctx) -> bool {
        let field = ours(ctx);
        field.iter().any(|c| matches!(code(ctx, c), STARDUST | ARCHFIEND)) && field.iter().any(|c| c.level == 1 && !ctx.view_data(c).is_tuner())
    }

    /// Their monster that makes the best Synchro Monster with a Tuner of ours.
    fn with_theirs(&self, ctx: &Ctx) -> Option<CardRef> {
        let tuners: Vec<u32> = ours(ctx).iter().filter(|c| ctx.view_data(c).is_tuner() && c.level > 0 && code(ctx, c) != MAJESTIC).map(|c| c.level).collect();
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
        field.iter().filter(|c| ctx.view_data(c).is_tuner() && c.level > 0 && code(&ctx, c) != MAJESTIC).any(|a| {
            field.iter().filter(|b| !ctx.view_data(b).is_tuner() && b.level > 0).any(|b| {
                let made = tactics::synchro_worth(self, &ctx, a.level + b.level).unwrap_or(0);
                made >= 2000 && if ctx.my_turn() { !ctx.can_attack(a) && !ctx.can_attack(b) } else { going(a) || going(b) }
            })
        })
    }

    /// Dragons that Red-Eyes Darkness Metal Dragon could bring at once.
    fn metal_brings(&self, ctx: &Ctx) -> i32 {
        ctx.hand().into_iter().chain(ctx.graveyard(ctx.me)).filter(|c| dragon(ctx, c) && !matches!(code(ctx, c), METAL | FIVE_HEADED | DARKNESS | TYRANT)).map(|c| ctx.view_data(c).attack).max().unwrap_or(0)
    }

    /// What a card is worth in the hand; costs are paid with the least.
    fn keep(&self, ctx: &Ctx, k: u32) -> i32 {
        let several = ctx.count_in(ctx.me, Location::Hand, k) > 1;
        let brought = ctx.in_hand(RULES) || ctx.in_hand(CHICK) || ctx.face_up_on_field(ctx.me, DRAGUN) || ctx.face_up_on_field(ctx.me, METAL);
        match k {
            STONE => 50,
            GUARD => 500,
            DANDYLION => 100,
            XIAOLONG => 300,
            TOTEM => 700,
            WYVERN => 900,
            MAJESTIC => if several { 400 } else { 1500 },
            BLUE_EYES | TRI_HORNED | RED_EYES => if several || !brought { 900 } else { 2700 },
            METEOR => 500,
            DARKBLAZE => 800,
            METAL => 3000,
            DARK_HORUS | TYRANT => 1100,
            LORD if ctx.in_hand(FLUTE) || ctx.in_hand(POLYMERIZATION) => 2200,
            SWAMP => 1000,
            _ => 0,
        }
    }

    fn play(&self, t: &Turn, c: &Choice) -> Option<Option<Play>> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        let from = c.at().map(|a| a.location);
        let field = from == Some(Location::MonsterZone);
        let theirs = ctx.opp_best_attack();
        let attacks = ctx.main1() && t.has(ChoiceKind::EnterBattle);
        let monsters = ctx.monsters(ctx.opp);
        let hand: Vec<_> = dragons(&ctx, ctx.hand());
        let level_eight = ctx.hand().iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).level == 8).count();
        Some(match k {
            CONSONANCE => Some((99.0, vec![])),
            TRADE_IN => (level_eight >= 2 || !ctx.in_hand(RULES) || ctx.in_hand(METAL)).then(|| (98.0, vec![])),
            FUTURE_FUSION => Some((97.5, vec![])),
            MIRROR => Some((97.0, vec![])),
            DRAGUN if field => hand.first().map(|c| (96.0, vec![c.at])),
            METAL if field => {
                let best = ctx.hand().into_iter().chain(ctx.graveyard(ctx.me)).filter(|c| dragon(&ctx, c) && ctx.view_data(c).is_monster() && code(&ctx, c) != METAL)
                    .max_by_key(|c| ctx.view_data(c).attack * if code(&ctx, c) == DARKBLAZE && c.at.location == Location::Graveyard { 2 } else { 1 } + if c.at.location == Location::Hand && ctx.view_data(c).tributes() > 0 { 400 } else { 0 });
                best.map(|c| (95.5, vec![c.at]))
            }
            FLUTE => (hand.iter().any(|c| ctx.view_data(c).tributes() > 0) || hand.len() >= 2).then(|| (95.0, vec![])),
            RULES => Some((94.0, vec![])),
            CHICK if field => Some((93.5, vec![])),
            ARTS => Some((93.0, vec![])),
            SWAMP if from == Some(Location::Hand) => {
                // With a Polymerization there he is himself one of the two.
                let halves = [LORD, RAGNAROK, HEX].iter().filter(|h| ctx.in_hand(**h) || ctx.face_up_on_field(ctx.me, **h)).count();
                (!ctx.in_hand(POLYMERIZATION) && halves >= 2).then(|| (96.5, vec![]))
            }
            POLYMERIZATION => Some((92.0, vec![])),
            FOOLISH => Some((91.0, vec![])),
            HEX if field => Some((90.0, vec![])),
            FIRE_BLAST => {
                let there = ours(&ctx).into_iter().filter(|c| code(&ctx, c) == RED_EYES).max_by_key(|c| c.attack);
                there.and_then(|r| {
                    // The attack is worth as much and leaves the card in the hand; but he seldom lives to a second turn,
                    // so any Set card that could stop him is reason enough to burn.
                    let guarded = ctx.spell_traps(ctx.opp).iter().any(|c| !c.position.face_up);
                    let through = attacks && ctx.can_attack(r) && !guarded && (monsters.is_empty() || monsters.iter().any(|m| m.known() && ctx.battle_stat(m) < r.attack));
                    (ctx.opp_lp() <= 2400 || !through).then(|| (if ctx.opp_lp() <= 2400 { 99.5 } else { 35.0 }, vec![r.at]))
                })
            }
            BURST_STREAM => {
                let gain: i32 = monsters.iter().map(|m| ctx.threat(m)).sum();
                (monsters.len() >= 2 && gain >= 3000 || theirs >= 3000).then(|| (89.0, vec![]))
            }
            TACTICS => {
                let mut bodies: Vec<_> = ctx.monsters(ctx.me).into_iter().filter(|c| dragon(&ctx, c)).collect();
                bodies.sort_by_key(|c| c.attack);
                let cheap = bodies.len() >= 2 && bodies[0].attack + bodies[1].attack <= 3500 && (theirs >= ctx.my_best_attack() || !attacks || bodies[1].attack <= 1500);
                cheap.then(|| (60.0, bodies.iter().take(2).map(|c| c.at).collect()))
            }
            VANGUARD if field => ctx.hand().into_iter().find(|c| code(&ctx, c) == STONE || ctx.in_hand(MIRROR) && matches!(code(&ctx, c), DARKBLAZE | METEOR)).map(|c| (88.0, vec![c.at])),
            REJUVENATION => {
                let spent = [CONSONANCE, TRADE_IN].iter().map(|k| t.memory.activated.iter().filter(|a| *a == k).count()).sum::<usize>() + t.memory.activated.contains(&TACTICS) as usize * 2;
                (spent >= 2 || spent == 1 && ctx.hand().len() >= 5).then(|| (30.0, vec![]))
            }
            DELTA if field => {
                let target = ours(&ctx).into_iter().filter(|c| Some(c.at) != ctx_at(t, k) && !ctx.view_data(c).is_tuner() && c.level > 0).filter_map(|c| {
                    let now = tactics::synchro_worth(self, &ctx, c.level + 3).unwrap_or(0);
                    let then = tactics::synchro_worth(self, &ctx, c.level + 4).unwrap_or(0);
                    (then > now + 100).then_some((then - now, c.at))
                }).max_by_key(|x| x.0);
                target.map(|(_, at)| (70.0, vec![at]))
            }
            SYNCHRO_MATERIAL => {
                // Their monster and a Tuner of ours make one Synchro Monster: two for one, for a turn without a battle.
                let late = !(ctx.main1() && t.has(ChoiceKind::EnterBattle)) || ctx.opp_best_attack() > ctx.my_best_attack();
                self.with_theirs(&ctx).filter(|_| late).map(|at| (58.0, vec![at]))
            }
            LAVA if field => {
                let small = |pile: Vec<&CardView>| dragons(&ctx, pile).iter().any(|c| ctx.view_data(c).level <= 3);
                (small(ctx.hand()) && small(ctx.graveyard(ctx.me)) && (theirs >= 1200 || ctx.in_hand(MAJESTIC))).then(|| (55.0, vec![]))
            }
            MAJESTIC_STAR | MAJESTIC_RED if field => monsters.into_iter().filter(|m| m.position.face_up && !m.negated && ctx.view_data(m).is(types::EFFECT) && ctx.reaches(m, k, true, false)).max_by_key(|m| m.attack).map(|m| (65.0, vec![m.at])),
            _ => return None,
        })
    }

    fn body(&self, t: &Turn, k: u32) -> Option<f64> {
        let ctx = t.ctx;
        let data = ctx.data(k);
        let threat = ctx.opp_best_attack();
        let open = ctx.monsters(ctx.opp).is_empty();
        let tunes = if data.is_tuner() { self.tuned(&ctx, data.level) } else {
            ours(&ctx).iter().filter(|c| ctx.view_data(c).is_tuner() && c.level > 0 && code(&ctx, c) != MAJESTIC).filter_map(|c| tactics::synchro_worth(self, &ctx, c.level + data.level)).max().unwrap_or(0)
        };
        let tuned = if tunes > 0 { 1200.0 + tunes as f64 * 0.3 } else { 0.0 };
        let stands = open || data.attack > threat;
        let fighter = if stands || data.attack >= 1600 { data.attack as f64 + if data.attack >= 1600 { 1500.0 } else { 300.0 } } else { 200.0 };
        let hand = dragons(&ctx, ctx.hand());
        let large = hand.iter().any(|c| ctx.view_data(c).tributes() > 0);
        let field = ours(&ctx);
        let bones = dragons(&ctx, ctx.graveyard(ctx.me));
        let made = |a: u32| field.iter().any(|c| code(&ctx, c) == a);
        Some(match k {
            MAJESTIC => return self.majestic(&ctx).then_some(7000.0),
            // The Flute wants him on the field, and something to call.
            LORD if ctx.in_hand(FLUTE) && large => 6500.0,
            LORD if ctx.in_hand(FLUTE) && hand.len() >= 2 => 5000.0,
            LORD | RAGNAROK if made(HEX) => 5600.0,
            HEX if field.iter().any(|c| matches!(code(&ctx, c), LORD | RAGNAROK | RED_EYES)) => 5700.0,
            HEX => 1900.0,
            LORD | RAGNAROK if ctx.in_hand(POLYMERIZATION) => return None,
            LORD => 900.0,
            CHICK if ctx.in_hand(RED_EYES) => 6000.0,
            CHICK => return None,
            DEBRIS => {
                let back = ctx.graveyard(ctx.me).into_iter().filter(|c| ctx.view_data(c).is_monster() && ctx.view_data(c).attack <= 500).filter_map(|c| tactics::synchro_worth(self, &ctx, ctx.view_data(c).level + 4)).max();
                if let Some(w) = back { 4200.0 + w as f64 * 0.4 } else if tunes > 0 { tuned + 800.0 } else { return None }
            }
            MASKED => 3200.0 + if ctx.obs.turn == 1 { 300.0 } else { 0.0 },
            DECOY if bones.iter().any(|c| ctx.view_data(c).level >= 7) && !open => 3300.0,
            TOTEM if hand.iter().any(|c| ctx.view_data(c).tributes() == 2) && ctx.monsters(ctx.me).is_empty() => 1500.0,
            STONE if tunes > 0 => tuned + 900.0,
            STONE | TOTEM | DECOY | XIAOLONG | GUARD | DANDYLION if tunes == 0 => return None,
            EXPLODER if threat >= 2000 => 2500.0,
            _ => tuned + fighter,
        })
    }

    /// Whom Masked Dragon brings from the Deck.
    fn recruit(&self, t: &Turn, k: u32) -> f64 {
        let ctx = t.ctx;
        let threat = ctx.opp_best_attack();
        let data = ctx.data(k);
        let mine = ctx.my_turn();
        let more = !mine && ctx.monsters(ctx.opp).iter().filter(|m| m.position.attack).count() >= 2;
        let made = if data.is_tuner() { self.tuned(&ctx, data.level) } else { 0 };
        let bones = dragons(&ctx, ctx.graveyard(ctx.me));
        data.attack as f64 + if data.attack > threat { 900.0 } else { 0.0 } + if made > 0 { 700.0 + made as f64 * 0.3 } else { 0.0 } + match k {
            CHICK if ctx.in_hand(RED_EYES) => 4000.0,
            RAGNAROK if ctx.in_hand(HEX) || ctx.face_up_on_field(ctx.me, HEX) => 3000.0,
            MASKED if more => 2200.0,
            MASKED => 700.0,
            EXPLODER if !mine && threat >= 2000 => 2400.0,
            DECOY if !mine && bones.iter().any(|c| ctx.view_data(c).level >= 7) => 3200.0,
            DEBRIS | DELTA | MAGNA => 600.0,
            MAJESTIC => -3000.0,
            _ => 0.0,
        }
    }

    /// The Dragons that a fusion out of the Graveyard banishes: the small ones, and never what fights.
    fn fuel(&self, ctx: &Ctx, m: &Member, k: u32) -> f64 {
        let attack = ctx.data(k).attack as f64;
        match m.at.location {
            Location::MonsterZone => match ctx.card(m.at) {
                Some(v) if v.position.face_up && ctx.can_attack(v) => -4000.0 - attack,
                _ => -1500.0 - attack,
            },
            // From the Deck go those who come back out of the Graveyard, or whom another brings back.
            Location::Deck => match k {
                DARKBLAZE => 2600.0,
                TOTEM => 2500.0,
                DARK_HORUS => 2400.0,
                WYVERN => 2200.0,
                RED_EYES | STONE => 2100.0,
                INFERNAL => 1800.0,
                STRONG_WIND | TIGER => 1500.0,
                MASKED | TYRANT => -500.0,
                METAL => -2000.0,
                _ => 300.0,
            },
            _ => match k {
                // He stands up with twice his ATK when he is brought back.
                DARKBLAZE => -800.0,
                TOTEM => 200.0,
                METAL => -900.0,
                LORD | RAGNAROK | RED_EYES | METEOR => 100.0,
                WYVERN if ctx.count_in(ctx.me, Location::Graveyard, RED_EYES) > 0 => -1200.0,
                _ => 1000.0 - attack / 4.0,
            },
        }
    }
}

fn ctx_at(t: &Turn, k: u32) -> Option<CardRef> {
    ours(&t.ctx).into_iter().find(|c| code(&t.ctx, c) == k).map(|c| c.at)
}

impl Strategy for Pilot {
    fn leaves(&self, t: &Turn, c: &Choice) -> bool {
        let ctx = t.ctx;
        let own = matches!(t.decision.kind, DecisionKind::Idle) || matches!(t.decision.kind, DecisionKind::Chain { triggers: false, .. }) && ctx.my_turn() && ctx.obs.chain.is_empty() && matches!(ctx.phase(), Some(Phase::Main1 | Phase::Main2));
        own && c.kind == ChoiceKind::Activate && matches!(self.play(t, c), Some(None))
    }

    fn value(&self, _: &Ctx, k: u32) -> Option<i32> {
        Some(match k {
            FIVE_HEADED => 5000,
            ULTIMATE => 4600,
            DRAGUN => 3300,
            METAL => 3600,
            SKULL_DRAGON => 3200,
            METEOR_BLACK => 3500,
            MAJESTIC_STAR | MAJESTIC_RED => 4400,
            _ => return None,
        })
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let best = t.choices().filter(|(i, c)| c.kind == ChoiceKind::Activate && t.fresh(*i)).filter_map(|(i, c)| self.play(t, c).flatten().map(|(w, at)| (w, i, at))).filter(|(w, ..)| *w >= 50.0).max_by(|a, b| a.0.total_cmp(&b.0));
        let (_, i, at) = best?;
        t.pick_targeting(i, at)
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let best = t.choices().filter(|(i, c)| c.kind == ChoiceKind::Activate && t.fresh(*i)).filter_map(|(i, c)| self.play(t, c).flatten().map(|(w, at)| (w, i, at))).max_by(|a, b| a.0.total_cmp(&b.0));
        let (_, i, at) = best?;
        t.pick_targeting(i, at)
    }

    fn summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        let data = ctx.data(k);
        let threat = ctx.opp_best_attack();
        let totem = ours(&ctx).iter().any(|c| code(&ctx, c) == TOTEM);
        if data.tributes() > 0 {
            // King Dragun, the Flute and the others bring them for nothing: the turn's summon is for a small one.
            let free = c.kind == ChoiceKind::NormalSummon && ctx.face_up_on_field(ctx.me, DRAGUN) && !t.memory.activated.contains(&DRAGUN);
            if free || matches!(k, DARKBLAZE) {
                return Some(None);
            }
            if c.kind == ChoiceKind::NormalSummon && data.race & races::DRAGON != 0 && data.tributes() == 2 && totem {
                return Some(Some(6300.0 + data.attack as f64 / 10.0));
            }
            if c.kind == ChoiceKind::NormalSummon && k == TIGER {
                let set = ctx.spell_traps(ctx.opp).iter().filter(|c| !c.position.face_up).count().min(2) as f64;
                let one = ctx.monsters(ctx.me).into_iter().filter(|c| dragon(&ctx, c) && !ctx.view_data(c).is_extra()).map(|c| c.attack).min();
                return Some(one.filter(|o| *o <= 1500 || set >= 2.0).map(|o| 4100.0 + 700.0 * set - o as f64 * 0.7));
            }
            return None;
        }
        if c.kind == ChoiceKind::NormalSummon {
            return Some(self.body(t, k));
        }
        Some(match k {
            STONE => Some(if threat > 0 { 1500.0 } else { 700.0 }),
            HEX => Some(1900.0),
            LORD | RAGNAROK if ctx.in_hand(POLYMERIZATION) => None,
            MAJESTIC | CHICK | MASKED | DEBRIS | DELTA | MAGNA | WYVERN => if ctx.monsters(ctx.me).is_empty() && ctx.my_lp() <= threat + 1500 { Some(400.0) } else { None },
            GUARD => Some(2000.0),
            TOTEM => Some(500.0),
            DANDYLION if threat > 0 => Some(2200.0),
            XIAOLONG => Some(1200.0),
            _ if data.attack >= 1600 => None,
            _ if threat > data.attack => Some(data.defense as f64 + 200.0),
            _ => return None,
        })
    }

    fn brings(&self, _: &Ctx, k: u32) -> bool {
        matches!(k, DEBRIS | CHICK)
    }

    fn special_summon(&self, t: &Turn, c: &Choice) -> Option<bool> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        Some(match k {
            METAL => {
                // He comes to bring another the same turn, for a Dragon that has done its work or is small.
                let cost = ours(&ctx).into_iter().filter(|c| dragon(&ctx, c) && !matches!(code(&ctx, c), METAL | FIVE_HEADED)).map(|c| if ctx.can_attack(c) { c.attack } else { c.attack / 2 }).min();
                // Alone he is still 2800, when nothing else of ours stands up to theirs.
                let needed = ctx.opp_best_attack() >= ctx.my_best_attack() && ctx.opp_best_attack() < 2800;
                cost.is_some_and(|w| w < 2400) && (self.metal_brings(&ctx) >= 1400 || needed)
            }
            DARKNESS => ctx.graveyard(ctx.me).iter().filter(|c| dragon(&ctx, c)).count() >= 2,
            _ => return None,
        })
    }

    fn extra_summon_score(&self, t: &Turn, c: &Choice) -> Option<Option<f64>> {
        let ctx = t.ctx;
        let k = ctx.canonical(c.code()?);
        if t.memory.activated.contains(&SYNCHRO_MATERIAL) {
            return Some(Some(7000.0 + value(self, &ctx, Some(k), None) as f64));
        }
        match k {
            // The Level was raised for this one, or the rest of the rite waits for it.
            STARDUST | ARCHFIEND => {
                let returns = k == STARDUST && ctx.count_in(ctx.me, Location::Graveyard, XIAOLONG) > 0;
                (returns || ctx.in_hand(MAJESTIC) || t.memory.activated.contains(&DELTA)).then_some(Some(if returns { 6500.0 } else { 6000.0 }))
            }
            BLACK_ROSE => Some((ctx.field_strength(ctx.opp) > ctx.field_strength(ctx.me) + 1500).then_some(3500.0)),
            MAJESTIC_STAR | MAJESTIC_RED => Some(Some(9000.0)),
            _ => None,
        }
    }

    fn chain(&mut self, t: &Turn, i: usize) -> Option<Response> {
        let ctx = t.ctx;
        let c = t.choice(i);
        let k = ctx.canonical(c.code()?);
        let trigger = matches!(t.decision.kind, DecisionKind::Chain { triggers: true, .. });
        Some(match k {
            MASKED | STONE | DECOY | TIGER | WHITE_HORNED | DARK_HORUS | DEBRIS | XIAOLONG | BLUE_ROSE | VANGUARD | DANDYLION | TOTEM | FUTURE_FUSION | STRONG_WIND | WYVERN | DARKBLAZE | EXPLODER if trigger => Response::new(130.0),
            MAJESTIC_STAR if !trigger => match t.hostile_top() {
                Hostile::Link(link) => {
                    let swept = ctx.monsters(ctx.opp).len() + ctx.spell_traps(ctx.opp).len();
                    let hurt = ctx.monsters(ctx.me).iter().chain(ctx.spell_traps(ctx.me).iter()).any(|c| staples::doomed(&ctx, link, c.at));
                    if hurt || swept >= 2 { Response::new(92.0) } else { Response::no() }
                }
                _ => Response::no(),
            },
            URGENT_TUNING => if self.urgent(t) { Response::new(87.0) } else { Response::no() },
            METALMORPH => {
                // 300 for a defender; an attacker takes half of what he attacks besides.
                match (ctx.battle_attacker(), ctx.battle_target()) {
                    (Some(a), Some(d)) if d.at.controller == ctx.me && d.position.attack && d.attack <= a.attack && d.attack + 300 > a.attack => Response::targeting(84.0, vec![d.at]),
                    (Some(a), Some(d)) if a.at.controller == ctx.me && d.position.face_up && a.attack <= ctx.battle_stat(d) && a.attack + 300 + d.attack / 2 > ctx.battle_stat(d) => Response::targeting(84.0, vec![a.at]),
                    _ => Response::no(),
                }
            }
            BURST_BREATH => {
                // The Dragon about to fall takes with him whatever has less DEF than his ATK.
                let gone = match t.hostile_top() {
                    Hostile::Link(link) => ours(&ctx).into_iter().find(|c| dragon(&ctx, c) && staples::doomed(&ctx, link, c.at)),
                    _ => None,
                }.or(ctx.incoming_attack().and_then(|(a, d)| d.filter(|d| d.position.face_up && dragon(&ctx, d) && ctx.battle_stat(d) <= a.attack)));
                let gain = |s: &CardView| {
                    let theirs: i32 = ctx.monsters(ctx.opp).iter().filter(|m| m.position.face_up && m.defense <= s.attack).map(|m| ctx.threat(m)).sum();
                    let own: i32 = ours(&ctx).iter().filter(|m| m.at != s.at && m.defense <= s.attack).map(|m| m.attack).sum();
                    theirs - own
                };
                let (cost, best) = match gone {
                    Some(g) => (0, Some(g)),
                    None => { let b = ours(&ctx).into_iter().filter(|c| dragon(&ctx, c)).max_by_key(|c| gain(c) - c.attack); (b.map_or(0, |b| b.attack), b) }
                };
                best.filter(|b| gain(b) - cost >= if gone.is_some() { 1000 } else { 1800 }).map(|b| Response::targeting(82.0, vec![b.at])).unwrap_or_else(Response::no)
            }
            DRAGUN | METAL | HEX | CHICK | DELTA | LAVA | VANGUARD if !trigger => Response::no(),
            _ => return None,
        })
    }

    fn select(&self, t: &Turn, m: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let hint = t.decision.hint;
        let k = ctx.canonical(m.code?);
        let source = t.memory.last_activated.map(|c| ctx.canonical(c));
        if m.at.controller != ctx.me {
            return (hint == Hint::SynchroMaterial).then_some(20000.0);
        }
        let data = ctx.data(k);
        if hint == Hint::FusionMaterial || hint == Hint::Banish && source == Some(MIRROR) {
            return Some(self.fuel(&ctx, m, k));
        }
        if hint == Hint::SpecialSummon {
            return match m.at.location {
                Location::Deck if data.level <= 4 => Some(self.recruit(t, k)),
                Location::Hand | Location::Graveyard => {
                    let brought = matches!(source, Some(DRAGUN | METAL | FLUTE | RULES));
                    brought.then(|| data.attack as f64 + if data.tributes() > 0 { 500.0 } else { 0.0 } + if k == METAL && self.metal_brings(&ctx) >= 1400 { 1500.0 } else { 0.0 } + if data.is(types::NORMAL) { 50.0 } else { 0.0 })
                }
                _ => None,
            };
        }
        if hint == Hint::AddToHand && source == Some(ARTS) {
            let there = ctx.in_hand(RED_EYES);
            return Some(data.attack as f64 + if k == RED_EYES && !there { 3000.0 } else { 0.0 });
        }
        if hint == Hint::ToGraveyard && m.at.location == Location::Deck {
            let red = ctx.count_in(ctx.me, Location::Graveyard, RED_EYES) > 0;
            return Some(match k {
                DANDYLION => 6000.0,
                WYVERN if red => 5500.0,
                RED_EYES if ctx.count_in(ctx.me, Location::Graveyard, WYVERN) > 0 => 5600.0,
                STONE => 5000.0,
                XIAOLONG => 3500.0,
                TOTEM => 3400.0,
                RED_EYES | BLUE_EYES => 3000.0,
                TYRANT => 500.0,
                _ if data.race & races::DRAGON != 0 => data.attack as f64,
                _ => return None,
            });
        }
        if matches!(hint, Hint::Discard | Hint::ToGraveyard) && m.at.location == Location::Hand {
            let keep = self.keep(&ctx, k);
            return (keep > 0).then(|| -(keep as f64));
        }
        if hint == Hint::Tribute && k == TOTEM {
            return Some(3000.0);
        }
        if matches!(hint, Hint::Banish | Hint::Release | Hint::Tribute) && m.at.location == Location::MonsterZone {
            let v = ctx.card(m.at)?;
            // One that has attacked, or lies in Defense Position after it, is spent.
            let spent = if ctx.can_attack(v) { v.attack } else { v.attack / 2 };
            return Some(-(spent as f64) - if matches!(k, METAL | FIVE_HEADED | DRAGUN | MAJESTIC_STAR) { 4000.0 } else { 0.0 });
        }
        if matches!(hint, Hint::Equip | Hint::Target) && source == Some(METALMORPH) {
            return Some(v_attack(&ctx, m) + if k == RED_EYES { 3000.0 } else { 0.0 });
        }
        if hint == Hint::SynchroMaterial {
            return Some(-(value(self, &ctx, Some(k), None) as f64) - if data.is(types::SYNCHRO) && !matches!(k, STARDUST | ARCHFIEND) { 1500.0 } else { 0.0 });
        }
        None
    }

    fn attack_trick(&self, ctx: &Ctx, _: &CardView) -> i32 {
        // Metalmorph: 300, and half the ATK of what is attacked.
        if ctx.spell_traps(ctx.me).iter().any(|c| !c.position.face_up && ctx.is(c, METALMORPH)) { 1000 } else { 0 }
    }

    fn allow_reposition(&self, t: &Turn, card: &CardView) -> bool {
        !(matches!(code(&t.ctx, card), MASKED | DECOY) && card.position.attack && card.position.face_up)
    }

    fn position(&self, t: &Turn, k: u32) -> Option<Position> {
        let ctx = t.ctx;
        let small = matches!(ctx.canonical(k), GUARD | XIAOLONG | TOTEM | STONE | MAJESTIC | DANDYLION | HEX);
        (small && !ctx.monsters(ctx.opp).is_empty()).then_some(Position::FACE_UP_DEFENSE)
    }
}

fn v_attack(ctx: &Ctx, m: &Member) -> f64 {
    ctx.card(m.at).map_or(0.0, |v| v.attack as f64)
}
