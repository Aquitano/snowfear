//! Exercise the real switches, pressure plates, train approach and guardian clock.

use super::*;
use crate::{
    bosses::{self, Bout},
    ground::within_reach,
    stops::MAP_CORNER,
    view::Glow,
};

fn plant() -> Game {
    let mut game = Game::at_a_hard_stop(Stop::Station);
    game.run().tries.is_unhurt = true;
    game
}

fn shut(game: &mut Game, door: Door) -> bool {
    let at = game.part(Works::Door(door));
    !game
        .0
        .world()
        .resource::<Ground>()
        .is_open(at.floor().as_ivec2(), false)
}

fn start_turbine(game: &mut Game) {
    game.run().me.bag = vec![Loot::Coal; 4];
    game.work_in_there(Works::Engine, Vec2::Y * 1.5, 2.);
    assert!(game.run().me.bag.is_empty());
}

#[test]
fn the_plant_has_two_routes_and_every_piece_of_the_route_is_reachable() {
    let mut game = plant();
    let platform = OUTSIDE_THE_DOOR.floor().as_ivec2();
    let reached = |game: &Game, except: Option<Door>| {
        let ground = game.0.world().resource::<Ground>();
        within_reach(platform, |cell| {
            let at = cell.as_vec2() + 0.5;
            if except.is_some_and(|door| at.distance(door.nearest(at)) < 0.1) {
                return false;
            }
            ground.is_open(cell, false) || ground.doors.contains_key(&cell)
        })
    };
    let loose = reached(&game, None);
    for part in [
        Works::Wheel,
        Works::Engine,
        Works::Pump(0),
        Works::Pump(1),
        Works::Core,
    ] {
        let at = game.part(part);
        assert!(
            loose
                .iter()
                .any(|cell| (cell.as_vec2() + 0.5).distance(at) < 2.),
            "{part:?}"
        );
    }
    for door in Door::ALL {
        let middle = game.part(Works::Door(door));
        let ground = game.0.world().resource::<Ground>();
        let passage = loose.iter().filter(|cell| {
            let at = cell.as_vec2() + 0.5;
            at.distance(middle) < 1.1 && ground.doors.contains_key(*cell)
        });
        assert_eq!(passage.count(), 3, "{door:?}");
    }
    let service = (game.part(Works::Core) + Vec2::Y * 1.6).floor().as_ivec2();
    for sealed in [Door::Hall, Door::Gallery] {
        assert!(
            reached(&game, Some(sealed)).contains(&service),
            "{sealed:?} sealed"
        );
    }
    // With no wheel and no pumps, the egress and main gate really are barriers.
    let ground = game.0.world().resource::<Ground>();
    let outside = within_reach(platform, |cell| ground.is_open(cell, false));
    assert!(!outside.contains(&(MAP_CORNER + IVec2::new(18, 30))));
    assert!(game.strangers_outside().iter().all(|(_, open)| *open));
}

#[test]
fn a_visitor_south_of_the_plant_walks_around_the_sealed_gate_to_board() {
    let mut game = plant();
    game.clear_the_deck();
    game.put(Vec2::new(2., 2.4), FLOOR, true);
    // In a late visit the whole wave could gather here, trying to take
    // a shortcut through the turbine room and a locked emergency exit.
    let mut visitor = new_stranger(Breed::Walker, false);
    visitor.come_in();
    let gate = game.part(Works::Door(Door::Gate));
    game.send(visitor, gate + Vec2::new(1., 1.), 0.);
    game.wait_until(25., |game| !game.strangers_aboard().is_empty());
    assert!(shut(&mut game, Door::Gate));
    assert!(shut(&mut game, Door::Escape));
}

#[test]
fn a_rushing_player_opens_the_three_wide_door_and_can_bar_it_behind_them() {
    let mut game = plant();
    let door = Works::Door(Door::Corridor);
    let at = game.part(door) + Vec2::Y;
    game.put(at - Vec2::X * 2.3, 0., false);
    game.walk_towards(Vec2::X);
    game.tap(KeyCode::Space);
    game.wait(0.65);
    game.hold_only(&[]);
    assert!(!shut(&mut game, Door::Corridor));
    assert!(game.place().x > at.x + 0.5);
    // Standing on the outermost tile prevents the entire leaf from closing.
    game.put(at, 0., false);
    game.click(at);
    assert!(!shut(&mut game, Door::Corridor));
    let beside = at + Vec2::X * 1.3;
    game.put(beside, 0., false);
    game.player().dazed = 0.13;
    game.click(at);
    assert!(shut(&mut game, Door::Corridor));
    let ground = game.0.world().resource::<Ground>();
    assert_eq!(
        ground.doors[&at.floor().as_ivec2()],
        crate::ground::Latch::Shut
    );
    game.walk_towards(Vec2::NEG_X);
    game.wait(0.65);
    assert!(shut(&mut game, Door::Corridor));
    assert!(game.place().x > at.x);
}

#[test]
fn the_beacon_waits_until_the_gate_is_open_again() {
    let mut game = plant();
    game.clear_the_deck();
    game.run().kit.unlock(Land::Institute, 0);
    game.work_in_there(Works::Wheel, Vec2::X * 1.2, 0.12);
    game.work_in_there(Works::Door(Door::Gate), Vec2::Y * 2., 1.8);
    let gate = game.part(Works::Door(Door::Gate));
    let outside = game.place();
    game.tap(KeyCode::KeyC);
    let inside = gate - Vec2::Y * 1.5;
    game.put(inside, 0., false);
    game.click(gate);
    assert!(shut(&mut game, Door::Gate));
    game.tap(KeyCode::KeyC);
    assert_eq!(game.place(), inside);
    assert_eq!(game.run().expedition.field.active(0), Some(Land::Institute));
    game.click(gate);
    game.tap(KeyCode::KeyC);
    assert!(game.place().y > inside.y && game.place().y < outside.y);
    game.wait(0.4);
    assert_eq!(game.place(), outside);
    assert_eq!(game.run().expedition.field.active(0), None);
}

#[test]
fn a_friend_can_stop_a_rescue_line_by_closing_the_gate() {
    let mut game = Game::with_so_many(2);
    game.tap(KeyCode::Digit2);
    game.wait_until(2., Game::is_in_control);
    for seat in [1, 0] {
        game.sit(seat);
        game.skip_lessons();
    }
    game.arrive_late(Stop::Station);
    game.clear_the_deck();
    game.run().tries.is_unhurt = true;
    game.run().kit.unlock(Land::Institute, 1);
    game.work_in_there(Works::Wheel, Vec2::X * 1.2, 0.12);
    game.work_in_there(Works::Door(Door::Gate), Vec2::Y * 2., 1.8);
    let gate = game.part(Works::Door(Door::Gate));
    let guard = game.place();
    game.tap(KeyCode::KeyC);
    game.sit(1);
    let anchor = guard + Vec2::X;
    game.put(anchor, 0., false);
    game.tap(KeyCode::KeyC);
    game.put(gate - Vec2::Y * 4., 0., false);
    game.tap(KeyCode::KeyC);
    assert!(game.run().expedition.field.hauling(1));

    game.sit(0);
    game.click(gate);
    assert!(shut(&mut game, Door::Gate));
    assert_eq!(game.place(), guard);
    game.sit(1);
    let stopped = game.place();
    game.wait(0.5);
    assert!(stopped.y < gate.y);
    assert_eq!(game.place(), stopped);
    assert!(!game.run().expedition.field.hauling(1));
    game.sit(0);
    game.click(gate);
    game.sit(1);
    game.tap(KeyCode::KeyC);
    // E must not shut the gate as the winch pulls its owner into reach.
    game.click(gate);
    assert!(!shut(&mut game, Door::Gate));
    game.wait(0.6);
    assert_eq!(game.place(), anchor);
    assert_eq!(game.run().expedition.field.active(1), None);
    assert_eq!(game.run().expedition.field.active(0), Some(Land::Institute));

    game.sit(0);
    game.put(gate - Vec2::Y * 4., 0., false);
    game.tap(KeyCode::KeyC);
    assert!(game.run().expedition.field.hauling(0));
    let fallen = game.place();
    game.run().fall(Ending::Killed);
    game.wait(0.5);
    assert_eq!(game.place(), fallen);
    assert!(!game.run().expedition.field.hauling(0));
}

#[test]
fn coolant_is_optional_and_controls_the_west_exit_and_radiation() {
    let mut game = plant();
    game.work_in_there(Works::Pump(0), Vec2::X, 1.);
    assert_eq!(game.run().station.cooling(), 0);
    assert!(shut(&mut game, Door::Escape));
    start_turbine(&mut game);
    let pit = game.part(Works::Core);
    for pumps in 0..=2 {
        if pumps > 0 {
            game.run().tries.is_unhurt = true;
            game.work_in_there(Works::Pump(pumps - 1), Vec2::X, 1.);
            assert!(!shut(&mut game, Door::Escape));
        }
        assert_eq!(game.run().station.cooling(), pumps);
        game.run().tries.is_unhurt = false;
        game.run().me.dose = 0.;
        game.put(pit + Vec2::Y * 1.6, 0., false);
        game.wait(1.);
        let expected = 8. * (1. - 0.35 * pumps as f32);
        assert!((game.run().me.dose - expected).abs() < 0.3);
    }
}

/// Where the guardian is in its fight, and how much of its health is left.
fn fight(game: &mut Game) -> (Bout, f32) {
    let world = game.0.world_mut();
    let mut fights = world.query::<(&Stranger, &Bout)>();
    let (foe, bout) = fights
        .iter(world)
        .find(|(it, _)| it.is_facility_guardian())
        .unwrap();
    let bout = Bout {
        aim: bout.aim,
        ..*bout
    };
    (bout, foe.health_share())
}

#[test]
fn any_edge_of_the_cradle_can_be_used_without_aiming() {
    let mut game = plant();
    game.clear_the_deck();
    start_turbine(&mut game);
    let at = game.part(Works::Core);
    for edge in [Vec2::Y, Vec2::X, Vec2::NEG_Y, Vec2::NEG_X] {
        game.put(at + edge * 1.6 + edge.perp() * 0.5, 0., false);
        game.frame();
        let world = game.0.world_mut();
        let target = world.query::<&Target>().single(world).unwrap();
        assert_eq!(target.action, Some(Action::Works(Works::Core)), "{edge}");
    }
}

/// Somebody who stands before a tank and steps aside opens it, and running pumps keep it open for longer.
#[test]
fn a_wall_behind_whoever_it_rams_opens_the_custodian() {
    let mut opens = Vec::new();
    for pumps in [0, 2] {
        let mut game = plant();
        game.clear_the_deck();
        start_turbine(&mut game);
        for pump in 0..pumps {
            game.work_in_there(Works::Pump(pump), Vec2::X, 1.);
        }
        game.work_in_there(Works::Core, Vec2::Y * 1.6, 2.7);
        assert!(!game.run().tries.is_unhurt, "it is a real fight");
        // Beside the cradle, with the vessel behind.
        let stands = game.part(Works::Core) + Vec2::new(-1.5, 1.7);
        let mut open: f32 = 0.;
        for _ in 0..600 {
            game.put(stands, 0., false);
            let mut run = game.run();
            run.me.warmth = run.max_warmth();
            game.wait(0.1);
            let (bout, _) = fight(&mut game);
            if bosses::is_open(&bout) {
                open = open.max(bout.clock);
            } else if open > 0. {
                break;
            }
        }
        opens.push(open);
    }
    assert!(opens[0] > 1.5 && opens[1] > opens[0] + 1., "{opens:?}");
}

#[test]
fn a_shot_breaks_a_rod_in_the_floor_before_it_burns_out() {
    use crate::bosses::HotRod;
    let mut game = Game::begin(KeyCode::Digit4);
    game.get_to(Stop::Station, 6.);
    for _ in 0..4 {
        game.tap(KeyCode::Digit4);
    }
    let here = game.place();
    let rod = here + Vec2::new(0., 3.);
    game.0.world_mut().spawn((
        HotRod::new(12.),
        HotRod::heat(),
        Pos::at(rod, 0.),
        Glow::new(Vec3::ONE, 1., 1.),
    ));
    game.aim(rod);
    game.press(MouseButton::Left, 0.1);
    game.wait(0.3);
    let world = game.0.world_mut();
    assert_eq!(world.query::<&HotRod>().iter(world).count(), 0);
}

#[test]
fn the_solo_tour_starts_at_the_plant_and_never_awards_progress() {
    let mut game = Game::begin(KeyCode::Digit4);
    game.get_to(Stop::Station, 6.);
    // Chaining the entire tour used to raise the difficulty until extra
    // sleepers stood at the skip destination, waking the whole chamber.
    use Stop::*;
    for (key, stops) in [
        (KeyCode::Digit5, &[Halt, ColdStore, Yard, Signals, Pit][..]),
        (KeyCode::Digit6, &[Village, Glasshouse, Timber, Lake][..]),
        (KeyCode::Digit7, &[Camp, Post, Express][..]),
        (KeyCode::Digit8, &[Parking, Boulevard, TowerBlock][..]),
        (KeyCode::Digit9, &[IceShelf, Caravan, DrillCamp][..]),
        (KeyCode::Digit0, &[Laboratory, Array, Ward][..]),
    ] {
        for &stop in stops {
            game.tap(key);
            game.get_to(stop, 6.);
            game.wait(0.12);
            assert_eq!(game.run().trips, 0);
            assert!(game.run().intruder.is_none());
            assert!(game.run().tries.overview.is_some());
            game.tap(KeyCode::KeyE);
            assert!(game.run().expedition.active, "switch in {stop:?}");
            let (path, _) = crate::stops::fronts::entrance(stop).unwrap();
            game.tap(KeyCode::KeyI);
            assert!(game.place().distance(path) < 0.1, "street in {stop:?}");
            let world = game.0.world_mut();
            let mut lights = world.query_filtered::<&Pos, With<crate::stops::fronts::Porch>>();
            assert_eq!(lights.iter(world).count(), 1, "{stop:?}");
            game.tap(KeyCode::KeyI);
            let case = crate::stops::districts::point(stop, b'?').unwrap();
            let by = game.place() - case;
            assert!(by.length() < 1.85, "case in {stop:?}");
            assert!((by.x - by.y).abs() >= 1.7, "shelf in {stop:?} {by:?}");
            assert!(!game.run().expedition.opened);
            game.tap(KeyCode::KeyE);
            assert!(game.run().expedition.opened, "drawer in {stop:?}");
            let from = game.place();
            let ground = game.0.world().resource::<Ground>();
            let desk = crate::stops::districts::point(stop, b'}').unwrap() + Vec2::Y;
            let door = Vec2::new(5.5, crate::train::DOOR_Y);
            let route = crate::hud::chart::home_route(ground, stop, from, true).unwrap();
            assert!(route.contains(&desk), "missing office in {stop:?}");
            assert_eq!(route.last(), Some(&door), "train in {stop:?}");
            let direct = crate::hud::chart::home_route(ground, stop, from, false).unwrap();
            assert_eq!(direct.last(), Some(&door), "spent ticket in {stop:?}");
            let reachable = crate::ground::within_reach(door.floor().as_ivec2(), |cell| {
                ground.is_open(cell, false)
            });
            for x in -1..=1 {
                for y in -1..=1 {
                    let approach = case + Vec2::new(x as f32, y as f32);
                    if reachable.contains(&approach.floor().as_ivec2()) {
                        let route = crate::hud::chart::home_route(ground, stop, approach, true);
                        assert!(
                            route.is_some_and(|path| path.contains(&desk)),
                            "approach {approach:?} at {stop:?}"
                        );
                    }
                }
            }

            // The same swing must work even with no mouse or aim input.
            game.tap(KeyCode::KeyI);
            let here = game.place();
            let kind = RichKind::Salvage(stop);
            let gear = game.rich(kind);
            let item = gear
                .iter()
                .find(|pos| pos.distance(here) < 1.4)
                .unwrap_or_else(|| panic!("no equipment next to {here:?} in {stop:?}"));
            game.tap(KeyCode::KeyE);
            assert!(!game.rich(kind).contains(item), "strike in {stop:?}");
            let world = game.0.world_mut();
            assert!(
                world
                    .resource::<Ground>()
                    .is_open(item.floor().as_ivec2(), false),
                "{stop:?}"
            );
            let mut active = world.query::<&crate::expedition::breakables::Released>();
            assert!(active.iter(world).next().is_some(), "reaction in {stop:?}");
        }
    }
    game.tap(KeyCode::Digit4);
    game.get_to(Stop::Station, 6.);
    assert!(game.run().tries.is_unhurt && game.run().tries.is_used);
    for _ in 0..4 {
        game.tap(KeyCode::Digit4);
        let at = game.place();
        assert!(
            game.0
                .world()
                .resource::<Ground>()
                .is_open(at.floor().as_ivec2(), false)
        );
    }
    assert!(game.place().distance(game.part(Works::Core)) < 2.);
    game.run().kit.unlock(Land::Institute, 0);
    game.tap(KeyCode::KeyC);
    assert!(!game.run().expedition.field.hauling(0));
    assert_eq!(game.run().expedition.field.active(0), Some(Land::Institute));
    // The test jump skips the patrol but retains the extraction and the fight.
    game.wait(5.);
    assert_eq!(game.awake(), 0);
    game.hold(KeyCode::KeyE, 2.8);
    assert!(fight(&mut game).1 > 0.);
    assert!(!game.run().tries.is_unhurt, "it is a real fight");
    game.run().tries.is_unhurt = true;
    assert!(game.run().carries_the_core());
    let cradle = game.place();
    game.tap(KeyCode::KeyI);
    game.tap(KeyCode::KeyJ);
    assert!(game.place().distance(cradle) < 0.3);
    game.tap(KeyCode::KeyC);
    assert_eq!(game.run().expedition.field.active(0), Some(Land::Institute));
}

#[test]
fn the_plant_tour_stops_short_of_each_control_and_preserves_every_switch() {
    use KeyCode::*;
    let mut game = Game::begin(Digit4);
    game.get_to(Stop::Station, 6.);
    for (key, part, seconds) in [
        (KeyI, Works::Wheel, 0.1),
        (KeyI, Works::Door(Door::Gate), 1.8),
        (KeyI, Works::Engine, 2.),
        (KeyJ, Works::Pump(0), 1.),
        (KeyJ, Works::Pump(1), 1.),
    ] {
        game.tap(key);
        let at = game.part(part);
        assert!(
            game.place().distance(at) < crate::interact::REACH,
            "{part:?}"
        );
        assert_eq!(
            game.run().station.objective(),
            Some(if matches!(part, Works::Pump(_)) {
                Works::Core
            } else {
                part
            })
        );
        game.hold(KeyE, seconds);
        match part {
            Works::Pump(i) => assert_eq!(game.run().station.cooling(), i + 1),
            _ => assert_ne!(game.run().station.objective(), Some(part)),
        }
    }
    assert!(game.run().me.bag.is_empty());
    assert_eq!(game.run().station.cooling(), 2);
    assert!(!shut(&mut game, Door::Escape));
    game.tap(KeyI);
    game.tap(KeyI);
    game.tap(KeyI);
    assert_eq!(game.run().station.cooling(), 2);
    assert!(game.run().me.bag.is_empty());
    game.tap(Digit4);
    game.tap(Digit4);
    assert!(game.place().distance(game.part(Works::Core)) < 2.);
}

#[test]
fn the_intake_can_be_the_first_thing_you_visit() {
    use KeyCode::*;
    let mut game = Game::begin(Digit4);
    game.get_to(Stop::Station, 6.);
    game.tap(KeyJ);
    game.tap(KeyJ);
    game.hold(KeyE, 1.);
    assert_eq!(game.run().station.cooling(), 1);
    assert!(!shut(&mut game, Door::Store));
    assert!(!shut(&mut game, Door::Escape));
    assert!(shut(&mut game, Door::Gallery));
}

#[test]
fn picking_up_the_case_stops_a_dash_or_grapnel_mid_step() {
    for key in [KeyCode::Space, KeyCode::KeyC] {
        let mut game = plant();
        game.clear_the_deck();
        game.run().kit.unlock(Land::Waste, 0);
        start_turbine(&mut game);
        game.work_in_there(Works::Core, Vec2::Y * 1.6, 2.7);
        let ahead = game.place() + Vec2::Y * 5.;
        game.aim(ahead);
        game.wait(0.2);
        game.press(MouseButton::Right, 0.08);
        game.tap(key);
        assert!(game.player().is_dashing() || game.run().expedition.field.active(0).is_some());
        let at = game.place();
        game.tap(KeyCode::KeyE);
        assert!(game.run().carries_the_core());
        assert_eq!(game.place(), at, "{key:?}");
        assert!(!game.player().is_dashing());
        assert_eq!(game.run().expedition.field.active(0), None);
    }
}

#[test]
fn either_mouse_button_sets_down_the_core_and_the_next_click_can_fire() {
    let mut game = Game::begin(KeyCode::Digit4);
    game.get_to(Stop::Station, 6.);
    for _ in 0..4 {
        game.tap(KeyCode::Digit4);
    }
    game.hold(KeyCode::KeyE, 2.7);
    assert!(game.run().carries_the_core());
    let loaded = game.run().me.gun().unwrap().loaded;
    for button in [MouseButton::Right, MouseButton::Left] {
        game.wait(0.2);
        game.press(button, 0.22);
        assert!(!game.run().carries_the_core(), "{button:?} leaves the case");
        assert_eq!(game.run().me.gun().unwrap().loaded, loaded);
        if button == MouseButton::Right {
            let at = game.part(Works::Case);
            game.work(at, 0.12);
            assert!(
                game.run().carries_the_core(),
                "an ally or the same player can pick it back up"
            );
        }
    }
    game.press(MouseButton::Left, 0.08);
    assert_eq!(game.run().me.gun().unwrap().loaded, loaded - 1);
}

#[test]
fn whoever_is_stuck_gets_clearer_hints_until_they_get_on() {
    use crate::hints::Hint;
    let mut game = plant();
    let wheel = game.part(Works::Wheel);
    game.put(wheel + Vec2::new(4.0, 0.0), 0.0, false);
    game.wait(30.0);
    assert_eq!(game.run().hint(), Hint::World);
    game.wait(10.0);
    assert_eq!(game.run().hint(), Hint::DrawsTheEye);
    game.wait(60.0);
    assert_eq!(game.run().hint(), Hint::Line);
    assert_eq!(crate::goal::marked(&game.run(), false), None);
    game.run().station.let_the_wheel_be_found();
    game.frame();
    game.frame();
    assert_eq!(game.run().hint(), Hint::World);
}

/// At the route table with the plant among the ways, and the key that marks it.
fn before_the_plant() -> (Game, usize, KeyCode) {
    let mut game = Game::at_the_halt();
    let mut run = game.run();
    run.trips = 8;
    run.fire = Fire::burning(90.0);
    run.deal_forks();
    let last = run.forks.iter().position(|it| it.stop == Stop::Station);
    let last = last.expect("it lies ahead by now");
    let table = game.fixture(Action::RouteTable);
    game.put(Vec2::new(2.6, 1.6), FLOOR, true);
    game.click(table);
    assert_eq!(game.open_page(), Some(MenuKind::Routes));
    game.wait(1.0);
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
    ];
    (game, last, digits[last])
}

/// A mouse on its way to an answer crosses the other places.
#[test]
fn while_the_page_asks_only_its_answers_and_the_plant_can_be_clicked() {
    use crate::{
        hud::{pointer::Presses, routes::Over},
        route_table::{self, ShownTable},
    };
    let (mut game, last, digit) = before_the_plant();
    route_table::set_up(&mut game.0);
    game.wait_until(20.0, |game| {
        game.0.world().resource::<ShownTable>().is_for_choosing()
    });
    game.wait(0.1);
    let spots = |game: &mut Game| {
        let world = game.0.world_mut();
        let mut all = world.query::<(&Over, &Node)>();
        let shown = all
            .iter(world)
            .filter(|(_, it)| it.display != Display::None);
        let mut spots: Vec<usize> = shown
            .filter_map(|(over, _)| match over {
                Over::Spot(index) => Some(*index),
                _ => None,
            })
            .collect();
        spots.sort_unstable();
        spots
    };
    let ways = game.run().forks.len();
    assert!(ways > 1);
    assert_eq!(spots(&mut game), Vec::from_iter(0..ways));
    game.tap(digit);
    game.wait(0.1);
    assert_eq!(spots(&mut game), [last]);

    let world = game.0.world_mut();
    let mut questions = world.query::<(Entity, &Over, &Node)>();
    let question = questions
        .iter(world)
        .find(|(_, over, node)| **over == Over::Question && node.display != Display::None);
    let question = question.expect("it asks").0;
    let mut answers = world.query::<(Entity, &Presses)>();
    let mut parents = world.query::<&ChildOf>();
    let parents = parents.query(world);
    let of_it = |it: &(Entity, &Presses)| parents.iter_ancestors(it.0).any(|it| it == question);
    let keys: Vec<_> = answers.iter(world).filter(of_it).map(|it| it.1.0).collect();
    assert!(keys.contains(&Some(KeyCode::KeyE)) && keys.contains(&Some(KeyCode::Escape)));
}

#[test]
fn the_way_to_the_plant_is_asked_for_twice_and_has_no_way_back() {
    let (mut game, _, digit) = before_the_plant();
    let table = game.fixture(Action::RouteTable);
    game.tap(digit);
    assert!(game.run().is_docked(), "the first time only asks");
    game.wait(0.5);
    game.tap(digit);
    assert_eq!(game.open_page(), None);
    game.run().journey = Journey::leg(Stop::Station, 12.0);
    game.wait_until(30.0, |game| game.run().is_docked());
    assert!(!game.run().can_drive_off());
    game.put(Vec2::new(2.6, 1.6), FLOOR, true);
    game.click(table);
    assert_eq!(game.open_page(), None, "no other way leads on");
}

#[test]
fn the_turbine_takes_the_coal_of_the_train_when_the_bag_is_empty() {
    let mut game = plant();
    game.run().me.bag.clear();
    game.run().coal = 9;
    game.work_in_there(Works::Engine, Vec2::Y * 1.5, 2.5);
    assert_eq!(game.run().coal, 5);
}
