//! Exercise the real use key, ride and shared stop state, including travelling
//! straight to another district without going back to the title.

use super::*;
use crate::{
    expedition::{Device, Supply},
    stops::districts::point,
};

fn visit(key: KeyCode, stop: Stop) -> Game {
    let mut game = Game::begin(key);
    game.get_to(stop, 6.);
    game.wait(0.15);
    game.clear_the_deck();
    assert!(game.run().tries.is_used);
    assert!(!game.player().aboard);
    assert!(game.run().expedition.discovered);
    assert!(game.place().distance(point(stop, b'!').unwrap()) < 1.2);
    game
}

fn approach(game: &mut Game, device: Device) -> Vec2 {
    let at = game.fixture(Action::Device(device));
    let ground = game.0.world().resource::<Ground>();
    let open = [Vec2::Y, Vec2::X, Vec2::NEG_Y, Vec2::NEG_X]
        .into_iter()
        .map(|step| at + step)
        .find(|tile| ground.is_open(tile.floor().as_ivec2(), false))
        .unwrap();
    game.put(open, 0., false);
    game.aim(at);
    game.frame();
    at
}

#[test]
fn the_six_expeditions_all_have_a_working_control_and_a_single_reward() {
    for (key, stop) in [
        (KeyCode::Digit5, Stop::Halt),
        (KeyCode::Digit6, Stop::Village),
        (KeyCode::Digit7, Stop::Camp),
        (KeyCode::Digit8, Stop::Parking),
        (KeyCode::Digit9, Stop::IceShelf),
        (KeyCode::Digit0, Stop::Laboratory),
    ] {
        let mut game = visit(key, stop);
        let at = approach(&mut game, Device::Cache);
        game.work(at, 0.12);
        assert!(!game.run().expedition.opened);
        let at = approach(&mut game, Device::Control);
        game.work(at, 0.12);
        assert!(game.run().expedition.active, "{stop:?}");
        let at = approach(&mut game, Device::Cache);
        game.work(at, 0.12);
        assert!(game.run().expedition.opened, "{stop:?}");
        assert!(!Device::Cache.offered(&game.run()));
        game.wait(0.45);
        assert_eq!(game.run().me.embers, 3, "{stop:?}");
        game.tap(KeyCode::KeyE);
        game.wait(0.45);
        assert_eq!(game.run().me.embers, 3, "{stop:?}");
    }
}

#[test]
fn the_shuttle_takes_its_rider_both_ways_even_with_the_keys_held() {
    let mut game = visit(KeyCode::Digit8, Stop::Parking);
    for outbound in [true, false] {
        let start = approach(&mut game, Device::Tram { outbound });
        let end = game.fixture(Action::Device(Device::Tram {
            outbound: !outbound,
        }));
        game.work(start, 0.1);
        assert!(game.player().tram.is_some());
        game.hold(KeyCode::KeyW, 0.6);
        let mid = game.place();
        assert!(mid.distance(start) > 8. && mid.distance(end) > 8.);
        game.wait(1.2);
        assert_eq!(game.place(), end + Vec2::Y);
        assert!(game.player().tram.is_none());
        assert!(!game.player().aboard);
    }
}

#[test]
fn the_airship_drops_its_cargo_and_the_drill_opens_the_ice() {
    let mut game = visit(KeyCode::Digit7, Stop::Camp);
    game.tap(KeyCode::KeyE);
    let overhead = |game: &mut Game| {
        let world = game.0.world_mut();
        world.query::<&Supply>().iter(world).count()
    };
    assert_eq!(overhead(&mut game), 1);
    game.wait(4.);
    assert_eq!(overhead(&mut game), 0);
    game.tap(KeyCode::Digit9);
    game.get_to(Stop::IceShelf, 6.);
    game.wait(0.2);
    game.clear_the_deck();
    assert!(!game.run().expedition.active);
    let ice = point(Stop::IceShelf, b'+').unwrap().floor().as_ivec2();
    let closed = |game: &Game| game.0.world().resource::<Ground>().cover.contains(&ice);
    assert!(closed(&game));
    game.tap(KeyCode::KeyE);
    assert!(!closed(&game));
    assert!(game.0.world().resource::<Ground>().is_open(ice, false));
}

#[test]
fn the_institute_switch_reverses_the_field_then_calls_you_home() {
    let mut game = visit(KeyCode::Digit0, Stop::Laboratory);
    let here = game.place();
    let mark = point(Stop::Laboratory, b':').unwrap();
    let speed = |game: &mut Game| {
        let player = game.player();
        crate::expedition::pace(&game.run(), &player, mark)
    };
    assert!(speed(&mut game) < 0.5);
    game.tap(KeyCode::KeyE);
    assert_eq!(game.place(), here);
    assert_eq!(speed(&mut game), 1.);
    game.tap(KeyCode::KeyE);
    assert_eq!(game.place(), Vec2::new(5.5, crate::train::DOOR_Y));
    assert!(!game.player().aboard);
}

#[test]
fn the_kiln_warns_then_burns_once_per_cycle_and_the_valve_stops_it() {
    let mut game = visit(KeyCode::Digit5, Stop::Halt);
    game.run().tries.is_unhurt = false;
    let mark = point(Stop::Halt, b':').unwrap();
    game.put(mark, 0., false);
    let burns = |game: &mut Game| game.run().me.tolls[crate::run::Toll::Boiler as usize];
    let before = burns(&mut game);
    game.wait(2.5);
    assert_eq!(burns(&mut game), before);
    game.wait(2.);
    assert_eq!(burns(&mut game), before + 10.);
    let at = approach(&mut game, Device::Control);
    game.work(at, 0.2);
    assert!(game.run().expedition.active);
    game.put(mark, 0., false);
    game.wait(5.);
    assert_eq!(burns(&mut game), before + 10.);
}
