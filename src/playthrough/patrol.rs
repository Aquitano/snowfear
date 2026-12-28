//! Run the long route from the first fire with the ordinary supplies.
//! The walker can see the same rooms as the map. All travel and work use input.

use super::*;
use crate::{stops::districts::point, train::DOOR_Y};

fn arrive(land: Land, seed: u64) -> Bot {
    let mut game = Game::at_the_title();
    game.0.insert_resource(read_creatures());
    game.run().rng = fastrand::Rng::with_seed(seed);
    game.tap(KeyCode::Enter);
    let list = MenuKind::Lands.choices();
    let n = list
        .iter()
        .position(|it| *it == Choice::Land(land))
        .unwrap();
    for _ in 0..n {
        game.tap(KeyCode::ArrowDown);
    }
    game.tap(KeyCode::Enter);
    game.wait_until(20., Game::is_in_control);
    assert_eq!(game.run().start, Some(land));
    assert!(!game.run().tries.is_used);
    let stove = game.run().stove().tile;
    game.work(stove, 1.5);
    game.get_to(land.first_stop(), 60.);
    Bot::sitting_at(game, false)
}

fn walk_out(land: Land, seed: u64) -> bool {
    let mut bot = arrive(land, seed);
    let stop = land.first_stop();
    let pier = point(stop, b'}').unwrap() + Vec2::Y;
    let control = point(stop, b'!').unwrap();
    let case = point(stop, b'?').unwrap();
    let door = Vec2::new(TRAIN_WIDTH, DOOR_Y + 0.2);
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Leg {
        Leave,
        Office,
        Switch,
        Supplies,
        Back,
        Board,
        Home,
    }
    use Leg::*;
    let mut leg = Leave;
    let mut next = 0;
    let mut fight_until = None;
    let mut flare = None;
    for tick in 0..720 {
        bot.let_go();
        let at = bot.game.place();
        let aboard = bot.game.player().aboard;
        let old = leg;
        leg = match leg {
            Leave if !aboard => Office,
            Office if at.distance(pier) < 1.3 => Switch,
            Switch if bot.game.run().expedition.active => Supplies,
            Supplies if bot.game.run().expedition.opened => Back,
            Back if at.distance(pier) < 1.3 => Board,
            Board if aboard => Home,
            _ => leg,
        };
        let target = match leg {
            Leave => door - Vec2::X * 0.55,
            Office | Back => pier,
            Switch => control,
            Supplies => case,
            Board | Home => door + Vec2::X,
        };
        let over = bot.game.run().ending.is_some();
        if old != leg || over || tick == 719 {
            let run = bot.game.run();
            println!(
                "{land:?} seed {seed}  {:.1}s  {leg:?}  ({:.1}, {:.1})  warmth {:.0}  {:?}",
                tick as f32 * THINKS,
                at.x,
                at.y,
                run.me.warmth,
                run.ending
            );
        }
        if leg == Home || over {
            return leg == Home && !over;
        }
        if bot.game.open_page().is_some() {
            bot.game.tap(KeyCode::Enter);
            continue;
        }
        if let Some((fire, until)) = flare
            && tick < until
            && bot.game.run().warmth_share() < 55.
        {
            // Fight off anybody who braves the light. Get back beside the
            // flare if a hit knocked us away.
            if let Some((foe, strikes)) = bot.foe().filter(|(foe, _)| foe.distance(at) < 1.8) {
                bot.fight(foe, strikes);
            } else if at.distance(fire) > 1. {
                bot.walk_to(fire);
            }
            bot.game.wait(THINKS);
            continue;
        }
        flare = None;
        let take_a_break = matches!(leg, Back | Board)
            && at.distance(door) > 10.
            && bot.game.player().dazed == 0.
            && bot.game.run().warmth_share() < 35.
            && bot.game.run().me.flares > 0;
        if take_a_break {
            let flares = bot.game.run().me.flares;
            bot.game.aim(at);
            bot.game.keys().press(KeyCode::KeyF);
            bot.game.wait(THINKS);
            if bot.game.run().me.flares < flares {
                flare = Some((at, tick + 130));
            }
            continue;
        } else if matches!(leg, Switch | Supplies) && target.distance(at) < 1.66 && tick >= next {
            bot.game.aim(target);
            bot.game.keys().press(KeyCode::KeyE);
            next = tick + 3;
        } else if matches!(leg, Leave | Board) && at.distance(door) < 1.26 {
            bot.walk(if leg == Leave { Vec2::X } else { Vec2::NEG_X });
        } else if let Some((foe, strikes)) = bot.foe().filter(|(foe, _)| foe.distance(at) < 3.2)
            && (strikes || tick < *fight_until.get_or_insert(tick + 15))
        {
            bot.fight(foe, strikes);
        } else {
            // Don't get into a long fight on the way home.
            if fight_until.is_some_and(|end| tick >= end + 15) {
                fight_until = None;
            }
            bot.walk_to(target);
        }
        bot.game.wait(THINKS);
    }
    false
}

#[test]
#[ignore = "Check the long road and ordinary supplies at each starting point"]
fn walking_the_first_district() {
    let mut missed = vec![];
    let seeds = std::env::var("STARTS")
        .ok()
        .and_then(|it| it.parse::<u64>().ok())
        .unwrap_or(1)
        .max(1);
    let trials = 7..7u64.saturating_add(seeds);
    // Keep the walk where a hunter knocked us away from the flare in
    // the short check as well as the longer balance run.
    if !trials.contains(&12) && !walk_out(Land::Ice, 12) {
        missed.push((Land::Ice, 12));
    }
    for seed in trials {
        for land in Land::ALL {
            if !walk_out(land, seed) {
                missed.push((land, seed));
            }
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
fn facing_the_custodian() {
    use KeyCode::*;
    let mut game = Game::at_the_title();
    game.run().rng.seed(7);
    game.tap(Digit4);
    game.get_to(Stop::Station, 6.);
    for _ in 0..2 {
        game.tap(KeyJ);
        game.hold(KeyE, 1.);
    }
    assert_eq!(game.run().station.cooling(), 2);
    game.tap(Digit4);
    game.tap(Digit4);
    assert!(game.place().distance(game.part(Works::Core)) < 2.);
    game.run().tries.is_unhurt = false;
    game.hold(KeyE, 2.7);
    assert!(game.run().carries_the_core());
    game.press(MouseButton::Right, 0.08);
    assert!(!game.run().carries_the_core());
    let mut trial = Defence::new(game.place());
    let mut bot = Bot::sitting_at(game, false);
    for _ in 0..330 {
        if bot.game.run().ending.is_some() {
            break;
        }
        trial.think(&mut bot);
        bot.game.wait(THINKS);
    }
    assert_eq!(bot.game.run().ending, Some(Ending::TookTheCore));
}

/// The headless test and the recording make the same decisions every
/// tenth of a second, whatever the frame rate.
pub(super) struct Defence {
    base: Vec2,
    stand: Vec2,
    decisions: usize,
}

impl Defence {
    pub(super) fn new(base: Vec2) -> Self {
        Self {
            base,
            stand: base,
            decisions: 0,
        }
    }

    pub(super) fn think(&mut self, bot: &mut Bot) {
        bot.let_go();
        let world = bot.game.0.world_mut();
        let mut foes = world.query::<(&Stranger, &Pos, &crate::bosses::Bout)>();
        let Some((_, pos, bout)) = foes
            .iter(world)
            .find(|(foe, _, _)| foe.is_facility_guardian())
        else {
            return;
        };
        let at = pos.tile;
        // Step across the marked rail. Give the second pressure ring room
        // near the south wall. Run back to the cradle as the rods descend.
        let target = match crate::bosses::status(bout).0 {
            "RAILS" => {
                self.stand = self.base + Vec2::new(1.7, 2.4);
                self.stand
            }
            "PRESSURE" => {
                self.stand = self.base + Vec2::new(-1.7, 5.2);
                self.stand
            }
            "RODS" => self.base,
            _ => self.stand,
        };
        // One flare beside the cradle. Renew it before the rods fall.
        if self.decisions == 0 || self.decisions == 125 {
            bot.game.aim(self.base + Vec2::Y * 2.);
            bot.game.keys().press(KeyCode::KeyF);
        } else {
            bot.game.aim(at);
            bot.game.buttons().press(MouseButton::Left);
        }
        self.decisions += 1;
        if target.distance(bot.game.place()) > 0.42 {
            bot.walk_to(target);
        }
    }
}
