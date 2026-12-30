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

/// At the core of the plant with the gear of the tour and so many pumps running, and the case put down.
pub(super) fn before_the_custodian(mut game: Game, pumps: usize) -> Bot {
    use KeyCode::*;
    game.tap(Digit4);
    game.get_to(Stop::Station, 6.);
    for _ in 0..pumps {
        game.tap(KeyJ);
        game.hold(KeyE, 1.);
    }
    for _ in 0..4 {
        if game.place().distance(game.part(Works::Core)) > 2. {
            game.tap(Digit4);
        }
    }
    game.hold(KeyE, 2.7);
    assert!(game.run().carries_the_core());
    game.press(MouseButton::Right, 0.08);
    assert!(!game.run().carries_the_core());
    Bot::sitting_at(game, false)
}

/// What a fight was like for whoever fought it.
#[derive(Default, Debug)]
pub(super) struct Tale {
    /// Seconds in each of its phases, and in which it stood open.
    phases: [f32; 3],
    open: f32,
    /// The longest time in which it neither moved nor stood open.
    stood: f32,
    /// Warmth that whoever sits first has lost.
    harm: f32,
}

/// Fights with everybody who plays until it is over, or for so many seconds.
fn fight_it(bot: &mut Bot, seconds: f32, is_steady: bool) -> Tale {
    let mut tale = Tale::default();
    let players = bot.game.run().players();
    let mut minds = vec![Defence::default(); players];
    let (mut was_at, mut stands) = (Vec2::ZERO, 0.);
    for _ in 0..(seconds / THINKS) as usize {
        if bot.game.run().ending.is_some() {
            break;
        }
        let world = bot.game.0.world_mut();
        let mut foes = world.query::<(&Stranger, &Pos, &crate::bosses::Bout)>();
        let guardian = foes
            .iter(world)
            .find(|(foe, ..)| foe.is_facility_guardian());
        if let Some((_, at, bout)) = guardian {
            tale.phases[usize::from(bout.phase)] += THINKS;
            let is_open = crate::bosses::is_open(bout);
            tale.open += if is_open { THINKS } else { 0. };
            let moves = is_open || at.tile.distance(was_at) > 0.02 || at.height > 0.;
            stands = if moves { 0. } else { stands + THINKS };
            tale.stood = tale.stood.max(stands);
            was_at = at.tile;
        }
        for (who, mind) in minds.iter_mut().enumerate() {
            bot.game.sit(who);
            if bot.game.run().me.fallen.is_none() {
                mind.think(bot);
            }
        }
        bot.game.sit(0);
        if is_steady {
            // Neither full nor empty, so that every loss counts.
            let mut run = bot.game.run();
            run.for_each(|run| run.me.warmth = run.max_warmth() * 0.7);
        }
        let before = bot.game.run().me.warmth;
        bot.game.wait(THINKS);
        tale.harm += (before - bot.game.run().me.warmth).max(0.);
    }
    tale
}

/// Somebody who watches the floor and knows what it means wins it, with a gun from a bench.
#[test]
fn facing_the_custodian() {
    let mut game = Game::at_the_title();
    game.run().rng.seed(7);
    let mut bot = before_the_custodian(game, 2);
    let tale = fight_it(&mut bot, 240., false);
    println!("{tale:?}");
    assert_eq!(bot.game.run().ending, Some(Ending::TookTheCore));
    assert!(tale.phases.iter().all(|it| *it > 8.), "{tale:?}");
    // It pauses for up to five seconds in some fights, and never for good.
    assert!(tale.stood < 8.0, "{tale:?}");
    assert!(tale.open > 2., "nothing ever stopped it: {tale:?}");
}

/// `PLAYERS`, `PUMPS` and `STARTS` say who fights it and from which seed on, and `GUN=nailer` with what.
/// Nobody falls, so that the harm can be compared. The ones who stand around the core are there with `CROWD=1`.
#[test]
#[ignore = "only prints how long the last fight takes and what it costs"]
fn weighing_the_custodian() {
    let given = |name: &str| std::env::var(name).ok();
    let number = |name: &str, or: usize| given(name).and_then(|it| it.parse().ok()).unwrap_or(or);
    let (players, pumps, seed) = (
        number("PLAYERS", 1),
        number("PUMPS", 0),
        number("STARTS", 1),
    );
    let gun = match given("GUN").as_deref() {
        Some("nailer") => Gun::Nailer,
        Some("scattergun") => Gun::Scattergun,
        Some("organ") => Gun::Organ,
        _ => Gun::Longarm,
    };
    let mut game = Game::with_so_many(players);
    game.0.insert_resource(read_creatures());
    game.set_off();
    game.wait_until(20., Game::is_in_control);
    game.arrive_late(Stop::Station);
    game.run().rng.seed(seed as u64);
    if given("CROWD").is_none() {
        game.clear_the_deck();
    }
    game.run().for_each(|run| {
        run.take_gun(gun);
        (run.me.rounds, run.me.lessons) = (400, 0);
    });
    game.run().me.bag = vec![Loot::Coal; 4];
    game.work_in_there(Works::Engine, Vec2::Y * 1.5, 2.);
    for pump in 0..pumps {
        game.work_in_there(Works::Pump(pump), Vec2::X, 1.);
    }
    let core = game.part(Works::Core);
    for who in (0..players).rev() {
        game.sit(who);
        game.put(core + Vec2::new(who as f32 - 1.5, 1.7), 0., false);
    }
    game.work(core, 2.7);
    assert!(game.run().carries_the_core());
    game.press(MouseButton::Right, 0.08);
    let mut bot = Bot::sitting_at(game, false);
    let whole = {
        let world = bot.game.0.world_mut();
        let mut foes = world.query::<&Stranger>();
        let foe = foes.iter(world).find(|it| it.is_facility_guardian());
        foe.unwrap().health()
    };
    let tale = fight_it(&mut bot, 300., true);
    let ending = bot.game.run().ending;
    let seconds: f32 = tale.phases.iter().sum();
    println!(
        "players {players} pumps {pumps} {gun:?} seed {seed}: {whole:.0} health {seconds:.0} s, {tale:.1?} {ending:?}"
    );
}

/// Dodges like somebody who has seen it a few times: it looks at the marks on the floor a moment after
/// they have come up, walks out of them, and dashes when it is late. The headless test and the recording
/// make the same decisions every tenth of a second, whatever the frame rate.
#[derive(Clone, Default)]
pub(super) struct Defence {
    way: Vec2,
}

impl Defence {
    pub(super) fn think(&mut self, bot: &mut Bot) {
        use crate::bosses::{
            Bout, HotRod, Omen, Reach,
            signals::{Countdown, Signal},
        };
        const SEES_AFTER: f32 = 0.45;
        bot.let_go();
        let here = bot.game.place();
        let speed = bot.game.run().walking_speed();
        let world = bot.game.0.world_mut();
        let mut foes = world.query::<(&Stranger, &Pos, Option<&Bout>)>();
        let mut omens = world.query::<(&Omen, &Pos, &Signal, &Countdown)>();
        let mut rods = world.query_filtered::<&Pos, With<HotRod>>();
        let ground = world.resource::<Ground>();
        let foes: Vec<_> = foes
            .iter(world)
            .filter(|(foe, ..)| foe.is_hunting() && !foe.aboard)
            .map(|(foe, at, bout)| (foe.is_facility_guardian(), *at, foe.facing, bout))
            .collect();
        let Some((_, boss, facing, bout)) = foes.iter().find(|it| it.0).copied() else {
            return;
        };
        let rams = bout.is_some_and(crate::bosses::rams);
        let rods: Vec<Vec2> = rods.iter(world).map(|at| at.tile).collect();
        let middle = crate::station::in_the_hall(Vec2::new(47., 15.));
        // How bad it is to go that way.
        let mut danger = |way: Vec2| {
            let after = |seconds: f32| ground.slide(here, way * speed * seconds, false);
            let mut bad = 0.;
            for (omen, at, signal, countdown) in omens.iter(world) {
                if countdown.0 - omen.left < SEES_AFTER || *signal == Signal::Heat {
                    continue;
                }
                let meets = |seconds: f32| {
                    let to = after(seconds);
                    let wide = match omen.reach {
                        Reach::Circle(far) => Reach::Circle(far + 0.3),
                        Reach::Ring(near, far) => Reach::Ring(near - 0.3, far + 0.3),
                        Reach::Lane { along, half } => Reach::Lane {
                            along,
                            half: half + 0.4,
                        },
                    };
                    let falls = matches!(signal, Signal::Plunger | Signal::Hammer);
                    wide.holds(at.tile, to) && (falls || ground.is_clear(at.tile, to))
                };
                let hits = match signal {
                    Signal::Beam if omen.left <= 0. => meets(0.15) || meets(0.35),
                    _ => meets(omen.left.min(1.)),
                };
                bad += if hits { 10. } else { 0. };
            }
            let next = after(0.35);
            if rams {
                let away = next - boss.tile;
                let is_ahead = away.dot(facing) > -1.;
                bad += if is_ahead && away.perp_dot(facing).abs() < 1.8 {
                    12.
                } else {
                    0.
                };
            }
            bad += rods.iter().filter(|at| at.distance(next) < 1.7).count() as f32 * 3.;
            let far = next.distance(boss.tile);
            bad += (3.2 - far).max(0.) * 2.5 + (far - 6.).max(0.) * 0.35;
            bad += if ground.is_clear(next, boss.tile) {
                0.
            } else {
                1.2
            };
            // Not into a corner.
            bad += (next.distance(middle) - 7.).max(0.) * 0.5;
            let room = after(0.8).distance(here) / (speed * 0.8);
            bad + (1. - room) * way.length() * 1.5 - way.dot(self.way) * 0.25
        };
        let ways = (0..8).map(|turn| Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_4));
        let ways: Vec<(Vec2, f32)> = std::iter::once(Vec2::ZERO)
            .chain(ways)
            .map(|way| (way, danger(way)))
            .collect();
        let (way, bad) = ways
            .iter()
            .copied()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        self.way = way;
        let near = foes.iter().filter(|it| !it.0).map(|it| it.1.tile);
        let near = near.min_by(|a, b| a.distance(here).total_cmp(&b.distance(here)));
        let near = near.filter(|at| at.distance(here) < 4. && ground.is_clear(here, *at));
        bot.game.aim(near.unwrap_or(boss.tile));
        bot.walk(way);
        // Nobody aims while they save themselves.
        if bad >= 10. {
            bot.game.keys().press(KeyCode::Space);
        } else if ways[0].1 < 10. {
            bot.game.buttons().press(MouseButton::Left);
        }
    }
}
