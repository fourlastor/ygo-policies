//! Normal, Quick-Play and Ritual Spells that many themes share.
//!
//! `leaves` keeps a card from every rule, a theme's own among them, while it
//! would go for nothing.  The cards it may keep, and until when, are the arms
//! of `SpellPilot::use_of` that answer `Use::Wait`.

use super::equips;
use ygo_policies::agent::{value, Outcome, Response, Turn};
use ygo_policies::cards::{attributes, effect_categories as cat, effect_types, races, types};
use ygo_policies::ctx::Ctx;
use ygo_policies::model::{CardRef, CardView, Choice, ChoiceKind, Hint, Location, Member};
use ygo_policies::tactics::{default_outcome, synchro_worth};
use ygo_policies::{lethal, staples, Strategy};

const BACK_TO_SQUARE_ONE: u32 = 47453433;
const BRAIN_CONTROL: u32 = 87910978;
const CREATURE_SWAP: u32 = 31036355;
const DARK_CORE: u32 = 70231910;
const EXPRESSROID: u32 = 984114;
const FOOLISH_BURIAL: u32 = 81439173;
const HAMMER_SHOT: u32 = 26412047;
const HAND_DESTRUCTION: u32 = 74519184;
const AMEBA: u32 = 95174353;
const THE_FIRST_SARCOPHAGUS: u32 = 31076103;
const HIDDEN_ARMORY: u32 = 52105192;
const LIMITER_REMOVAL: u32 = 23171610;
const MIND_CONTROL: u32 = 37520316;
const NOBLEMAN_OF_CROSSOUT: u32 = 71044499;
const OFFERINGS_TO_THE_DOOMED: u32 = 19230407;
const ORDER_TO_CHARGE: u32 = 78986941;
const PSYCHOKINESIS: u32 = 32180819;
const RIRYOKU: u32 = 34016756;
const RUSH_RECKLESSLY: u32 = 70046172;
const SHARE_THE_PAIN: u32 = 56830749;
const SOUL_EXCHANGE: u32 = 68005187;
const SOUL_TAKER: u32 = 81510157;
const STAMPING_DESTRUCTION: u32 = 81385346;
const SWORDS_OF_CONCEALING_LIGHT: u32 = 12923641;
const TRIBUTE_TO_THE_DOOMED: u32 = 79759861;
const WHITE_ELEPHANTS_GIFT: u32 = 18756904;
// Monsters back from our Graveyard to the hand.
const THE_WARRIOR_RETURNING_ALIVE: u32 = 95281259;
const SALVAGE: u32 = 96947648;
const RECURRING_NIGHTMARE: u32 = 81191584;
const DARK_ERUPTION: u32 = 674561;

/// Monsters at work in the Graveyard in a way their scripts do not show, or
/// at once when they get there from anywhere.
const AT_WORK_IN_THE_GRAVEYARD: &[(u32, i32)] = &[
    (15341821, 3200), // Dandylion
    (46668237, 2900), // Green Baboon, Defender of the Forest
    (89252153, 2900), // Elemental HERO Necroshade
    (71181155, 2800), // Phantom Beast Cross-Wing
    (22339232, 2650), // Wightmare
    (40991587, 2650), // The Lady in Wight
    (32274490, 2650), // Skull Servant
];

/// Monsters whose effect in the Graveyard waits for them to come from the
/// field: sent from the Deck they do nothing.
const ONLY_FROM_THE_FIELD: &[u32] = &[
    26202165, // Sangan
    78010363, // Witch of the Black Forest
    85087012, // Card Trooper
    53839837, // Vampire Lord
    85771019, // Darklord Asmodeus
    77135531, // Vanguard of the Dragon
    26185991, // Pinch Hopper
    79080761, // Gigastone Omega
    76614003, // Dark Tinker
    63665875, // Goblin Zombie
    36870345, // Dragunity Aklys
    47754278, // Infernal Dragon
    98884569, // Blue Rose Dragon
    6903857,  // Power Breaker
    70969517, // Phantom Beast Rock-Lizard
    15169262, // Laval Forest Sprite
    42280216, // Oracle of the Sun
    78552773, // Supay
    35618486, // Steelswarm Sting
    25652655, // Changer Synchron
    11159464, // Worm Hope
];

/// The type bit of monsters that cannot be Normal Summoned.
const SPECIAL_SUMMON_ONLY: u32 = 0x2000000;

/// The events under which a script registers a card's own way to be Summoned.
const SUMMON_PROCEDURE: u32 = 32;
const SPECIAL_SUMMON_PROCEDURE: u32 = 34;

/// What to do with a Spell now.
enum Use {
    /// Play it, on these cards.
    Now(Vec<CardRef>),
    /// It would be wasted: nobody plays it at this decision.
    Wait,
}

/// Did a Spell lend us a monster of theirs to Tribute this turn?
fn lent(t: &Turn) -> bool {
    t.memory.activated.iter().any(|c| matches!(t.ctx.canonical(*c), SOUL_EXCHANGE | BRAIN_CONTROL))
}

/// Our attackers, while Main Phase 1 still leads to a battle.
fn attackers(t: &Turn) -> Vec<CardView> {
    let ctx = t.ctx;
    let ahead = ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.attack_locks().is_empty();
    if ahead { lethal::attackers(&ctx) } else { Vec::new() }
}

/// With these monsters of theirs gone, does our battle end the duel?
fn ends_it(t: &Turn, ours: &[CardView], gone: &[CardRef]) -> bool {
    let ctx = t.ctx;
    let seen = ctx.monsters(ctx.opp).iter().all(|c| gone.contains(&c.at) || c.position.face_up || c.known());
    !ours.is_empty() && seen && lethal::blows(&ctx, ours, gone).is_some()
}

/// The monster of theirs worth a card like this one, and one more of ours if
/// it costs that: the one whose going ends the duel, or the greatest threat
/// that battle does not take anyway.
fn prey(t: &Turn, by: u32, destroys: bool, least: i32) -> Option<CardRef> {
    let ctx = t.ctx;
    let face_down_too = matches!(by, TRIBUTE_TO_THE_DOOMED | BACK_TO_SQUARE_ONE | PSYCHOKINESIS);
    let theirs: Vec<&CardView> = ctx
        .monsters(ctx.opp)
        .into_iter()
        .filter(|c| (c.position.face_up || face_down_too) && ctx.reaches(c, by, true, destroys))
        .collect();
    let ours = attackers(t);
    if let Some(c) = theirs.iter().find(|c| ends_it(t, &ours, &[c.at])) {
        return Some(c.at);
    }
    let worst = theirs.into_iter().filter(|c| !staples::battle_takes(t, c)).max_by_key(|c| ctx.threat(c))?;
    (ctx.threat(worst) >= least).then_some(worst.at)
}

fn is_machine(ctx: &Ctx, card: &CardView) -> bool {
    card.position.face_up && ctx.view_data(card).race & races::MACHINE != 0
}

/// Our monsters with every Machine among them doubled.
fn doubled(ctx: &Ctx, ours: &[CardView]) -> Vec<CardView> {
    ours.iter().map(|c| if is_machine(ctx, c) { CardView { attack: 2 * c.attack, ..c.clone() } } else { c.clone() }).collect()
}

/// The "roid", Cyberdark and Dragunity cards.
const ROID: u16 = 0x16;
const CYBERDARK: u16 = 0x4093;
const DRAGUNITY: u16 = 0x29;

/// A card of our hand with nothing to do there: a monster we cannot Tribute
/// Summon, or one with something to do in the Graveyard.
fn idle_in_hand(ctx: &Ctx, card: &CardView) -> bool {
    use ygo_policies::cards::{effect_locations as range, effect_types};
    let data = ctx.view_data(card);
    let effects = card.code.map_or(&[][..], |code| ctx.db.effects(code));
    let from_grave = card.code.map_or(false, |code| AT_WORK_IN_THE_GRAVEYARD.iter().any(|(c, _)| *c == ctx.canonical(code)))
        || effects.iter().any(|e| e.range & range::GRAVEYARD != 0 && e.effect_type & effect_types::ACTION != 0);
    // A way of its own to be Normal or Special Summoned from the hand.
    let own_way = effects.iter().any(|e| matches!(e.event, SUMMON_PROCEDURE | SPECIAL_SUMMON_PROCEDURE));
    data.is_monster() && (from_grave || (!own_way && data.tributes() as usize > ctx.monsters(ctx.me).len()))
}

/// Is this card of our hand better in the Graveyard for another card's sake:
/// a "roid" Expressroid brings back with a second one, a small Dragon that a
/// Cyberdark or a Dragunity of the hand wears?
fn fuel(ctx: &Ctx, card: &CardView) -> bool {
    let roid = |c: &CardView| ctx.view_data(c).is_monster() && ctx.view_data(c).in_set(ROID) && !ctx.is(c, EXPRESSROID);
    let small = |c: &CardView| ctx.view_data(c).race & races::DRAGON != 0 && ctx.view_data(c).level <= 3;
    let wears = |c: &CardView| ctx.view_data(c).is_monster() && !small(c) && (ctx.view_data(c).in_set(CYBERDARK) || ctx.view_data(c).in_set(DRAGUNITY));
    let hand = ctx.hand();
    let buried = |c: &CardView| ctx.view_data(c).is(types::NORMAL) && ctx.view_data(c).race & races::ZOMBIE != 0 && ctx.view_data(c).level <= 2;
    let spirit = || ctx.in_hand(THE_FIRST_SARCOPHAGUS) || ctx.face_up_on_field(ctx.me, THE_FIRST_SARCOPHAGUS);
    (roid(card) && hand.iter().filter(|c| roid(c)).count() >= 2) || (small(card) && hand.iter().any(|c| wears(c))) || (buried(card) && spirit())
}

/// The monster we give away in exchange, and what it is worth to us: one that
/// costs the player who has it is gladly given.
fn gift(pilot: &SpellPilot, ctx: &Ctx) -> Option<(i32, CardRef)> {
    let worth = |c: &CardView| if ctx.is(c, AMEBA) && c.position.face_up { -2000 } else { value(pilot, ctx, None, Some(c)) };
    ctx.monsters(ctx.me).into_iter().map(|c| (worth(c), c.at)).min_by_key(|(worth, _)| *worth)
}

/// The ATK of the best monster these cards hold that could be this turn's
/// Normal Summon.
fn summonable(ctx: &Ctx, cards: &[&CardView]) -> Option<i32> {
    let small = |c: &&&CardView| {
        let data = ctx.view_data(c);
        data.is_monster() && !data.is_extra() && data.tributes() == 0 && data.kind & SPECIAL_SUMMON_ONLY == 0
    };
    cards.iter().filter(small).map(|c| ctx.view_data(c).attack).max()
}

/// What this Spell takes back is wanted now: it brings two for one, or a
/// better monster than the hand holds for a Normal Summon still to be made.
fn takes_back(t: &Turn, code: u32) -> bool {
    let ctx = t.ctx;
    let fits = |c: &&CardView| {
        let data = ctx.view_data(c);
        data.is_monster()
            && match code {
                THE_WARRIOR_RETURNING_ALIVE => data.race & races::WARRIOR != 0,
                SALVAGE => data.attribute & attributes::WATER != 0 && data.attack <= 1500,
                RECURRING_NIGHTMARE => data.attribute & attributes::DARK != 0 && data.defense == 0,
                DARK_ERUPTION => data.attribute & attributes::DARK != 0 && data.attack <= 1500,
                _ => false,
            }
    };
    let back: Vec<&CardView> = ctx.graveyard(ctx.me).into_iter().filter(fits).collect();
    let Some(best) = summonable(&ctx, &back).filter(|_| !ctx.obs.summon_used && !ctx.valley()) else { return false };
    matches!(code, SALVAGE | RECURRING_NIGHTMARE) || summonable(&ctx, &ctx.hand()).map_or(true, |held| best >= held + 300)
}

/// A Spell that only destroys or takes what is on the field, with nothing of
/// theirs there: it could only be turned on us.
fn aimless(t: &Turn, code: u32) -> bool {
    const HITS: u64 = cat::DESTROY | cat::CONTROL;
    const GAINS: u64 = cat::TO_HAND | cat::SUMMON | cat::SPECIAL_SUMMON | cat::TOKEN | cat::DRAW | cat::SEARCH | cat::EQUIP | cat::DAMAGE | cat::RECOVER | cat::FUSION_SUMMON;
    let ctx = t.ctx;
    if !ctx.my_turn() || !ctx.data(code).is_spell() || !ctx.monsters(ctx.opp).is_empty() || !ctx.spell_traps(ctx.opp).is_empty() {
        return false;
    }
    let mut uses = ctx.db.effects(code).iter().filter(|e| e.effect_type & effect_types::ACTIVATE != 0).peekable();
    uses.peek().is_some() && uses.all(|e| e.category & HITS != 0 && e.category & GAINS == 0)
}

/// The battle a window belongs to: the turn, the attacker and its target.
type Battle = (u32, CardRef, Option<CardRef>);

#[derive(Clone, Default)]
pub struct SpellPilot {
    /// The battle we were last asked about, how many windows it had with no
    /// chain on, and the last choice asked about in the latest of them.
    battle: Option<Battle>,
    windows: u32,
    asked: usize,
    /// The turn and the code of the monster of theirs we took for a turn.
    taken: Option<(u32, Option<u32>)>,
}

/// The pilot as a duel starts, under the name the shared layers call it by.
#[allow(non_upper_case_globals)]
pub const Spells: SpellPilot = SpellPilot { battle: None, windows: 0, asked: 0, taken: None };

impl SpellPilot {
    /// Is this window later than the declaration of the attack?  What answers
    /// an attack has been played by then.  (The phase does not tell: a seat
    /// is not told of the Damage Step.)
    fn late(&mut self, t: &Turn, index: usize) -> bool {
        let ctx = t.ctx;
        let Some(attacker) = ctx.battle_attacker().filter(|_| ctx.obs.chain.is_empty()) else { return false };
        let battle = Some((ctx.obs.turn, attacker.at, ctx.battle_target().map(|c| c.at)));
        if self.battle != battle {
            (self.battle, self.windows) = (battle, 1);
        } else if index <= self.asked {
            self.windows += 1;
        }
        self.asked = index;
        self.windows >= 2
    }

    /// What to do with this Spell of ours now; `None`: not for us to say.
    fn use_of(&self, t: &Turn, code: u32) -> Option<Use> {
        let ctx = t.ctx;
        let theirs = ctx.monsters(ctx.opp);
        let on = |target: Option<CardRef>| target.map_or(Use::Wait, |at| Use::Now(vec![at]));
        // Our least monster, and what it is worth to us.
        let least = || ctx.monsters(ctx.me).into_iter().map(|c| (value(self, &ctx, None, Some(c)), c.at)).min_by_key(|(worth, _)| *worth);
        // Another card of our hand, the one we miss least.
        let price = || {
            let hand = ctx.hand().into_iter().filter(|c| !ctx.is(c, code)).map(|c| value(self, &ctx, None, Some(c)));
            hand.min().unwrap_or_else(|| value(self, &ctx, Some(code), None))
        };
        Some(match code {
            // Each costs a card more: for a monster worth the two of them.
            DARK_CORE | BACK_TO_SQUARE_ONE => on(prey(t, code, false, (600 + price()).max(1200))),
            TRIBUTE_TO_THE_DOOMED => on(prey(t, code, true, (900 + price()).max(1500))),
            // Our next draw, 1000 Life Points, and 1000 for them.
            OFFERINGS_TO_THE_DOOMED => on(prey(t, code, true, 1700)),
            PSYCHOKINESIS => on(prey(t, code, true, 1500)),
            SOUL_TAKER => on(prey(t, code, true, 1400)),
            // It takes the strongest attacker of the field, whoever's it is.
            HAMMER_SHOT => {
                let best = |player: u8| ctx.monsters(player).into_iter().filter(|c| c.position.face_up && c.position.attack).map(|c| c.attack).max();
                if best(ctx.opp) > best(ctx.me) && prey(t, code, true, 1400).is_some() { Use::Now(Vec::new()) } else { Use::Wait }
            }
            NOBLEMAN_OF_CROSSOUT => {
                on(theirs.iter().filter(|c| !c.position.face_up && ctx.reaches(c, code, true, false)).max_by_key(|c| ctx.threat(c)).map(|c| c.at))
            }
            // A Normal Monster of ours for the best of theirs.
            ORDER_TO_CHARGE => {
                let ours = ctx.monsters(ctx.me).into_iter().filter(|c| c.position.face_up && ctx.view_data(c).is(types::NORMAL | types::GEMINI) && !ctx.view_data(c).is(types::TOKEN));
                match (ours.map(|c| (value(self, &ctx, None, Some(c)), c.at)).min_by_key(|(worth, _)| *worth), theirs.iter().map(|c| ctx.threat(c)).max()) {
                    (Some((price, at)), Some(prize)) if prize >= price + 300 => Use::Now(vec![at]),
                    _ => Use::Wait,
                }
            }
            // No battle this turn, for one of theirs as our Tribute.
            SOUL_EXCHANGE => on(self.exchanged(t, code)),
            BRAIN_CONTROL => on(self.controlled(t).or_else(|| self.exchanged(t, code)).or_else(|| self.tuned(t, code))),
            // Their attackers lie down for two turns: against stronger ones.
            SWORDS_OF_CONCEALING_LIGHT => {
                let strong = theirs.iter().any(|c| c.position.face_up) && ctx.opp_best_attack() > ctx.my_best_attack();
                if strong { Use::Now(Vec::new()) } else { Use::Wait }
            }
            // They give the one they like least.
            // It leaves their field for ours, and ours is then beaten there.
            CREATURE_SWAP => match (gift(self, &ctx), theirs.iter().map(|c| ctx.threat(c)).min()) {
                (Some((price, at)), Some(prize)) if prize + prize / 2 >= price + 1000 && prize > price => Use::Now(vec![at]),
                _ => Use::Wait,
            },
            SHARE_THE_PAIN => match (least(), theirs.iter().map(|c| ctx.threat(c)).min()) {
                (Some((price, at)), Some(prize)) if prize >= price + 800 => Use::Now(vec![at]),
                _ => Use::Wait,
            },
            MIND_CONTROL => on(self.borrowed(t)),
            // It costs the Normal Summon: for a turn that has none.
            HIDDEN_ARMORY => {
                if t.has(ChoiceKind::NormalSummon) || t.has(ChoiceKind::SetMonster) { Use::Wait } else { Use::Now(Vec::new()) }
            }
            // A card less for two new ones: with two that do nothing in the
            // hand, or where the discard is what the deck is after.
            HAND_DESTRUCTION => {
                let hand = ctx.hand();
                let pays = hand.iter().filter(|c| idle_in_hand(&ctx, c)).count() >= 2 || hand.iter().any(|c| fuel(&ctx, c));
                if pays { Use::Now(Vec::new()) } else { Use::Wait }
            }
            RIRYOKU => self.riryoku(t).map_or(Use::Wait, Use::Now),
            STAMPING_DESTRUCTION if ctx.spell_traps(ctx.opp).is_empty() => Use::Wait,
            WHITE_ELEPHANTS_GIFT => on(self.sent_off(t)),
            LIMITER_REMOVAL => {
                // Doubled, our Machines end the duel through what stands
                // before them.  On an open field the Damage Step is better.
                let ours = attackers(t);
                let ends = !theirs.is_empty() && !ends_it(t, &ours, &[]) && ends_it(t, &doubled(&ctx, &ours), &[]);
                if !ends {
                    return None;
                }
                Use::Now(Vec::new())
            }
            _ => return None,
        })
    }

    /// Our non-Effect monster that gives way to two cards: a Token, or one
    /// that has fought and falls to what stands before it.
    fn sent_off(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        let ahead = ctx.main1() && t.has(ChoiceKind::EnterBattle);
        let theirs = ctx.monsters(ctx.opp);
        let fights = |c: &CardView| ahead && ctx.can_attack(c) && (theirs.is_empty() || theirs.iter().any(|b| matches!(default_outcome(&ctx, c, b, 0), Outcome::Win { .. })));
        let goes = |c: &&CardView| {
            let data = ctx.view_data(c);
            let small = data.is(types::TOKEN) || c.attack < 1000 || c.attack < ctx.opp_best_attack();
            c.position.face_up && (!data.is(types::EFFECT) || data.is(types::GEMINI)) && !data.is_extra() && small && !fights(c)
        };
        ctx.monsters(ctx.me).into_iter().filter(goes).min_by_key(|c| c.attack).map(|c| c.at)
    }

    /// The monster of theirs to Tribute for one of our hand, by a Spell that
    /// lends it to us.
    fn exchanged(&self, t: &Turn, by: u32) -> Option<CardRef> {
        let ctx = t.ctx;
        let ours = ctx.monsters(ctx.me).len();
        let fits = |c: &&CardView| {
            let data = ctx.view_data(c);
            data.is_monster() && data.kind & SPECIAL_SUMMON_ONLY == 0 && (1..=1 + ours as i32).contains(&(data.tributes() as i32)) && data.attack >= 1900
        };
        if ctx.obs.summon_used || !ctx.main1() || lent(t) || !ctx.hand().iter().any(fits) || ends_it(t, &attackers(t), &[]) {
            return None;
        }
        let face_up_only = by != SOUL_EXCHANGE;
        let theirs = ctx.monsters(ctx.opp).into_iter().filter(|c| (c.position.face_up || !face_up_only) && ctx.reaches(c, by, true, false));
        let best = theirs.max_by_key(|c| ctx.threat(c))?;
        (ctx.threat(best) >= 1000).then_some(best.at)
    }

    /// The monster of theirs that fights for us this turn: it ends the duel
    /// with ours, or was all that stood before a good deal of damage.
    fn controlled(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        let ours = attackers(t);
        let ahead = ctx.main1() && t.has(ChoiceKind::EnterBattle) && ctx.attack_locks().is_empty();
        let theirs: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, BRAIN_CONTROL, true, false)).collect();
        let with = |c: &CardView| {
            let at = CardRef { controller: ctx.me, sequence: 100, ..c.at };
            let mut all = ours.clone();
            if c.position.attack {
                all.push(CardView { at, ..c.clone() });
            }
            all
        };
        let ends = theirs.iter().find(|c| ahead && ends_it(t, &with(c), &[c.at]));
        let opens = || {
            let alone = theirs.first().filter(|_| ahead && ctx.monsters(ctx.opp).len() == 1)?;
            (with(alone).iter().map(|c| c.attack).sum::<i32>() >= 2400).then_some(alone)
        };
        ends.or_else(opens).map(|c| c.at)
    }

    /// The monster of theirs to take for a turn: it opens the battle that
    /// ends the duel, or is Synchro Material with one of ours.
    fn borrowed(&self, t: &Turn) -> Option<CardRef> {
        let ctx = t.ctx;
        let ours = attackers(t);
        let theirs: Vec<&CardView> = ctx.monsters(ctx.opp).into_iter().filter(|c| ctx.reaches(c, MIND_CONTROL, true, false)).collect();
        let opens = theirs.iter().find(|c| ends_it(t, &ours, &[c.at]));
        // Or it alone stands before a good deal of damage.
        let alone = || theirs.first().filter(|_| theirs.len() == 1 && ctx.monsters(ctx.opp).len() == 1 && ours.iter().map(|c| c.attack).sum::<i32>() >= 2500);
        opens.map(|c| c.at).or_else(|| self.tuned(t, MIND_CONTROL)).or_else(|| alone().map(|c| c.at))
    }

    /// The monster of theirs that is Synchro Material with one of ours.
    fn tuned(&self, t: &Turn, by: u32) -> Option<CardRef> {
        let ctx = t.ctx;
        let pairs = |c: &CardView| {
            let tuner = ctx.view_data(c).is_tuner();
            ctx.monsters(ctx.me)
                .into_iter()
                .filter(|m| m.position.face_up && ctx.view_data(m).is_tuner() != tuner && !ctx.view_data(m).is(types::TOKEN))
                .any(|m| synchro_worth(self, &ctx, m.level + c.level).is_some())
        };
        let theirs = ctx.monsters(ctx.opp).into_iter().filter(|c| c.position.face_up && ctx.reaches(c, by, true, false) && pairs(c));
        theirs.max_by_key(|c| ctx.threat(c)).map(|c| c.at)
    }

    /// Half their strongest monster's ATK for our attacker: it beats it then,
    /// and ends the duel when nothing else stands there.
    fn riryoku(&self, t: &Turn) -> Option<Vec<CardRef>> {
        let ctx = t.ctx;
        let ours = attackers(t);
        let taker = ours.iter().max_by_key(|c| c.attack)?;
        let theirs = ctx.monsters(ctx.opp);
        let target = theirs.iter().filter(|c| c.position.face_up && ctx.reaches(c, RIRYOKU, true, false)).max_by_key(|c| c.attack)?;
        let half = target.attack / 2;
        let grown = CardView { attack: taker.attack + half, ..taker.clone() };
        let halved = CardView { attack: half, ..(*target).clone() };
        let beats = matches!(default_outcome(&ctx, &grown, &halved, 0), Outcome::Win { trick: false });
        let ends = theirs.len() == 1 && beats && ours.iter().map(|c| c.attack).sum::<i32>() >= ctx.opp_lp();
        let pays = beats && !staples::battle_takes(t, target) && ctx.threat(target) >= 1500;
        (ends || pays).then(|| vec![target.at, taker.at])
    }

    /// Our Machines at twice their ATK, at the last moment before damage.
    fn limiter(&self, t: &Turn) -> Response {
        let ctx = t.ctx;
        let Some(attacker) = ctx.battle_attacker() else { return Response::no() };
        let target = ctx.battle_target();
        if attacker.at.controller == ctx.me {
            // Everything of ours that still attacks an open field, or this
            // attack alone.
            let rest: Vec<CardView> = lethal::attackers(&ctx).into_iter().filter(|c| c.at != attacker.at).collect();
            let open = ctx.monsters(ctx.opp).iter().all(|c| target.map_or(false, |b| b.at == c.at));
            let more = |with: &[CardView]| if open { with.iter().map(|c| c.attack.max(0)).sum::<i32>() } else { 0 };
            let hit = |attack: i32| match target {
                None => attack,
                Some(b) if b.position.attack => attack - b.attack,
                Some(_) => 0,
            };
            let now = hit(attacker.attack) + more(&rest);
            let with = hit(if is_machine(&ctx, attacker) { 2 * attacker.attack } else { attacker.attack }) + more(&doubled(&ctx, &rest));
            return if now < ctx.opp_lp() && with >= ctx.opp_lp() { Response::new(95.0) } else { Response::no() };
        }
        // Our only Machine, about to be lost, takes its attacker with it:
        // doubled it would be gone at the end of the turn as well.
        let machines = ctx.monsters(ctx.me).iter().filter(|c| is_machine(&ctx, c)).count();
        match target {
            Some(ours)
                if is_machine(&ctx, ours)
                    && machines == 1
                    && ours.position.attack
                    && ctx.attack_hurts(attacker, Some(ours))
                    && 2 * ours.attack > attacker.attack
                    && ctx.threat(attacker) >= 1800 =>
            {
                Response::new(58.0)
            }
            _ => Response::no(),
        }
    }

    /// Set, it answers an attack that hurts, or goes before it is destroyed.
    fn offerings(&self, t: &Turn) -> Response {
        let ctx = t.ctx;
        let Some(target) = prey(t, OFFERINGS_TO_THE_DOOMED, true, 1700) else { return Response::no() };
        let attacked = ctx.incoming_attack().map_or(false, |(attacker, ours)| attacker.at == target && ctx.attack_hurts(attacker, ours));
        if attacked { Response::targeting(60.0, vec![target]) } else { Response::no() }
    }

    /// ATK for our monster in a battle it does not win without it, or that
    /// ends the duel.
    fn rush(&self, t: &Turn, more: i32) -> Response {
        let ctx = t.ctx;
        let Some(attacker) = ctx.battle_attacker() else { return Response::no() };
        let (ours, other) = if attacker.at.controller == ctx.me { (Some(attacker), ctx.battle_target()) } else { (ctx.battle_target(), Some(attacker)) };
        let Some(ours) = ours.filter(|c| c.position.face_up) else { return Response::no() };
        let grown = CardView { attack: ours.attack + more, ..ours.clone() };
        let turns_it = match other {
            None => false,
            Some(other) => {
                let wins = |c: &CardView| matches!(default_outcome(&ctx, c, other, 0), Outcome::Win { trick: false });
                (ours.at == attacker.at || ours.position.attack) && !wins(ours) && wins(&grown) && ctx.threat(other) >= 1000
            }
        };
        let hit = match other {
            None => grown.attack,
            Some(other) if other.position.attack => grown.attack - other.attack,
            Some(_) => 0,
        };
        let ends = ours.at == attacker.at && hit >= ctx.opp_lp() && hit - more < ctx.opp_lp();
        if turns_it || ends { Response::targeting(90.0, vec![ours.at]) } else { Response::no() }
    }
}

/// A Spell of ours that can be activated from the hand, or Set on the field.
fn unplayed(t: &Turn, choice: &Choice) -> Option<u32> {
    let at = choice.at()?;
    let played = at.location == Location::SpellTrapZone && t.view(choice).map_or(false, |c| c.position.face_up);
    let ours = matches!(at.location, Location::Hand | Location::SpellTrapZone) && !played;
    (choice.kind == ChoiceKind::Activate && ours).then(|| choice.code().map(|c| t.ctx.canonical(c)))?
}

impl Strategy for SpellPilot {
    fn leaves(&self, t: &Turn, choice: &Choice) -> bool {
        unplayed(t, choice).map_or(false, |code| matches!(self.use_of(t, code), Some(Use::Wait)) || aimless(t, code))
    }

    fn main_phase(&mut self, t: &mut Turn) -> Option<usize> {
        let ctx = t.ctx;
        // The monster lent to us goes at once, before anything else hits it.
        if lent(t) {
            let bought = |c: &Choice| c.kind == ChoiceKind::NormalSummon && c.code().map_or(false, |code| ctx.data(code).tributes() > 0);
            let best = t.choices().filter(|(i, c)| t.fresh(*i) && bought(c)).max_by_key(|(_, c)| c.code().map(|code| ctx.data(code).attack));
            return best.and_then(|(i, _)| t.pick(i));
        }
        // It is for this turn's Normal Summon: before it.
        for code in [SOUL_EXCHANGE, BRAIN_CONTROL] {
            if let (Some(i), Some(target), false) = (t.activate(code), self.exchanged(t, code), ctx.wasted(code)) {
                self.taken = Some((ctx.obs.turn, ctx.card(target).and_then(|c| c.code)));
                return t.pick_targeting(i, vec![target]);
            }
        }
        // What comes back to the hand is this turn's Normal Summon.
        for code in [SALVAGE, RECURRING_NIGHTMARE, THE_WARRIOR_RETURNING_ALIVE, DARK_ERUPTION] {
            if let Some(i) = t.activate(code).filter(|_| !ctx.wasted(code) && takes_back(t, code)) {
                return t.pick(i);
            }
        }
        None
    }

    fn summon_score(&self, t: &Turn, choice: &Choice) -> Option<Option<f64>> {
        let data = t.ctx.data(choice.code()?);
        // The Tribute is theirs this turn: the best body it buys.
        (lent(t) && data.tributes() > 0 && choice.kind == ChoiceKind::NormalSummon).then(|| Some(10_000.0 + data.attack as f64))
    }

    fn main_phase_late(&mut self, t: &mut Turn) -> Option<usize> {
        let plays: Vec<(usize, u32)> = t.choices().filter(|(i, _)| t.fresh(*i)).filter_map(|(i, c)| unplayed(t, c).map(|code| (i, code))).collect();
        for (i, code) in plays {
            if t.ctx.wasted(code) {
                continue;
            }
            if let Some(Use::Now(targets)) = self.use_of(t, code) {
                if matches!(code, BRAIN_CONTROL | MIND_CONTROL) {
                    let ctx = t.ctx;
                    self.taken = targets.first().map(|at| (ctx.obs.turn, ctx.card(*at).and_then(|c| c.code)));
                }
                return t.pick_targeting(i, targets);
            }
        }
        None
    }

    fn set_spell_trap(&self, _: &Turn, code: u32) -> Option<bool> {
        // For our own turn, when the hand has cards to throw away.
        (code == HAND_DESTRUCTION).then_some(false)
    }

    fn attack_trick(&self, ctx: &Ctx, _: &CardView) -> i32 {
        let ready = ctx.in_hand(RUSH_RECKLESSLY) || ctx.count_in(ctx.me, Location::SpellTrapZone, RUSH_RECKLESSLY) > 0;
        if ready && ctx.my_turn() && !ctx.wasted(RUSH_RECKLESSLY) { 700 } else { 0 }
    }

    fn chain(&mut self, t: &Turn, index: usize) -> Option<Response> {
        let code = unplayed(t, t.choice(index))?;
        if code == OFFERINGS_TO_THE_DOOMED {
            return Some(self.offerings(t));
        }
        if !matches!(code, LIMITER_REMOVAL | RUSH_RECKLESSLY) {
            return None;
        }
        if !self.late(t, index) {
            return Some(Response::no());
        }
        Some(if code == LIMITER_REMOVAL { self.limiter(t) } else { self.rush(t, 700) })
    }

    fn select(&self, t: &Turn, member: &Member) -> Option<f64> {
        let ctx = t.ctx;
        let ours = member.at.controller == ctx.me;
        // What is only ours for this turn pays first.
        let borrowed = self.taken.map_or(false, |(turn, code)| turn == ctx.obs.turn && code.is_some() && code == member.code);
        if borrowed && member.at.location == Location::MonsterZone && matches!(t.decision.hint, Hint::Tribute | Hint::Release | Hint::SynchroMaterial | Hint::FusionMaterial) {
            return Some(20_000.0);
        }
        match (ctx.canonical(t.memory.last_activated?), t.decision.hint) {
            // Of the two monsters it is theirs that loses its ATK.
            (RIRYOKU, _) if !ours => Some(ctx.card(member.at)?.attack as f64),
            // What does nothing in the hand goes first.
            (HAND_DESTRUCTION, Hint::ToGraveyard) if ours => {
                let card = ctx.card(member.at)?;
                let idle = if fuel(&ctx, card) { 6000 } else if idle_in_hand(&ctx, card) { 3000 } else { 0 };
                Some((idle - value(self, &ctx, None, Some(card))) as f64)
            }
            (FOOLISH_BURIAL, Hint::ToGraveyard) => {
                let code = ctx.canonical(member.code?);
                if let Some((_, worth)) = AT_WORK_IN_THE_GRAVEYARD.iter().find(|(c, _)| *c == code) {
                    return Some(*worth as f64);
                }
                // With nothing to do there, the best body to bring back.
                ONLY_FROM_THE_FIELD.contains(&code).then(|| 0.1 * ctx.data(code).attack as f64)
            }
            (HIDDEN_ARMORY, Hint::AddToHand) => Some(equips::worth(t, ctx.canonical(member.code?)) as f64),
            _ => None,
        }
    }
}
