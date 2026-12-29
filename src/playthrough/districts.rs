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
        let book = game.0.world().resource::<crate::trophies::Trophies>();
        assert!(!book.stamped(stop), "the tour must leave the book alone");
        assert!(!Device::Cache.offered(&game.run()));
        assert_eq!(game.run().kit.chosen(0), Some(stop.land()));
        assert!(game.run().expedition.field.ready(0));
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
    game.run().kit.unlock(Land::Institute, 0);
    for outbound in [true, false] {
        let start = approach(&mut game, Device::Tram { outbound });
        if outbound {
            game.tap(KeyCode::KeyC);
            assert_eq!(game.run().expedition.field.active(0), Some(Land::Institute));
        }
        let end = game.fixture(Action::Device(Device::Tram {
            outbound: !outbound,
        }));
        game.work(start, 0.1);
        assert!(game.player().tram.is_some());
        game.tap(KeyCode::KeyC);
        assert!(!game.run().expedition.field.hauling(0));
        game.hold(KeyCode::KeyW, 0.6);
        let mid = game.place();
        assert!(mid.distance(start) > 8. && mid.distance(end) > 8.);
        game.wait(1.2);
        assert_eq!(game.place(), end + Vec2::Y);
        assert!(game.player().tram.is_none());
        assert!(!game.player().aboard);
    }
    game.tap(KeyCode::Digit6);
    game.get_to(Stop::Village, 6.);
    assert_eq!(game.run().expedition.field.active(0), None);
    assert!(game.run().expedition.field.ready(0));
}

#[test]
fn power_speeds_the_return_without_spending_the_surge_cell() {
    let mut game = visit(KeyCode::Digit8, Stop::Parking);
    game.tap(KeyCode::KeyE);
    let start = approach(&mut game, Device::Tram { outbound: false });
    let end = game.fixture(Action::Device(Device::Tram { outbound: true }));
    game.work(start, 0.1);
    game.wait(1.);
    assert!(game.player().tram.is_none());
    assert_eq!(game.place(), end + Vec2::Y);
    assert!(game.run().expedition.field.ready(0));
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
    // A tap too many calls nobody away.
    game.tap(KeyCode::KeyE);
    assert_eq!(game.place(), here);
    game.hold(KeyCode::KeyE, 0.7);
    let home = Vec2::new(5.5, crate::train::DOOR_Y);
    assert!(game.player().tram.is_some());
    game.hold(KeyCode::KeyW, 1.);
    let midway = game.place();
    let world = game.0.world_mut();
    let rider = world
        .query_filtered::<&Pos, With<Player>>()
        .single(world)
        .unwrap();
    assert!(rider.height > 80., "rider at {rider:?}");
    assert!(midway.distance(here) > 5. && midway.distance(home) > 5.);
    game.wait(1.4);
    assert!(game.player().tram.is_none());
    assert_eq!(game.place(), home);
    assert!(!game.player().aboard);
}

#[test]
fn the_kiln_warns_then_burns_once_per_cycle_and_the_valve_stops_it() {
    let mut game = visit(KeyCode::Digit5, Stop::Halt);
    // Start at the top of a cycle with the other guard posts empty. A hit
    // from a waking guard would knock us off the grate before the blast.
    game.run().expedition = default();
    game.run().tries.is_unhurt = false;
    let mark = point(Stop::Halt, b':').unwrap();
    game.put(mark, 0., false);
    let burns = |game: &mut Game| game.run().me.tolls[crate::run::Toll::Boiler as usize];
    let before = burns(&mut game);
    game.wait(2.5);
    assert_eq!(burns(&mut game), before);
    game.wait(2.1);
    assert_eq!(burns(&mut game), before + 10.);
    let at = approach(&mut game, Device::Control);
    game.work(at, 0.2);
    assert!(game.run().expedition.active);
    game.put(mark, 0., false);
    game.wait(5.);
    assert_eq!(burns(&mut game), before + 10.);
}

fn guard(game: &mut Game) -> Option<(Entity, Vec2)> {
    let world = game.0.world_mut();
    let mut found = world.query_filtered::<(Entity, &Pos), With<crate::expedition::watch::Guard>>();
    found.iter(world).next().map(|(id, at)| (id, at.tile))
}

fn aim(game: &mut Game, id: Entity) -> Option<crate::bosses::Omen> {
    use crate::bosses::{AimedBy, Omen};
    let world = game.0.world_mut();
    world
        .query::<(&AimedBy, &Omen)>()
        .iter(world)
        .find_map(|(who, what)| (who.0 == id).then_some(*what))
}

/// Use the unobstructed section of the service road, well away from the
/// square's terrain. This still goes through the actual sentry wake-up system.
fn approach_guard(symbol: u8) -> (Game, Entity) {
    let mut game = visit(KeyCode::Digit5, Stop::Halt);
    game.run().expedition = default();
    let post = Vec2::new(22.5, 22.5);
    game.put(post - Vec2::X * 12., 0., false);
    crate::expedition::watch::post(&mut game.run(), symbol, post);
    game.wait(0.25);
    assert!(guard(&mut game).is_none());
    game.put(post - Vec2::X * 4., 0., false);
    game.frame();
    let (id, at) = guard(&mut game).unwrap();
    assert!(at.distance(post) < 0.2);
    game.wait_until(3., |game| aim(game, id).is_some());
    let warning = aim(&mut game, id).unwrap();
    assert!(warning.left > 0.85);
    assert!(
        warning
            .reach
            .holds(guard(&mut game).unwrap().1, game.place())
    );
    (game, id)
}

#[test]
fn the_ballista_commits_to_a_lane_then_opens_its_armour() {
    let (mut game, id) = approach_guard(b'^');
    let knock = |game: &mut Game| {
        let mut unit = game.0.world_mut().get_mut::<Stranger>(id).unwrap();
        let before = unit.health();
        unit.hurt(8., Vec2::ZERO, false, Some(0));
        before - unit.health()
    };
    assert!((knock(&mut game) - 4.4).abs() < 0.01);
    let aside = game.place() + Vec2::Y;
    game.put(aside, 0., false);
    game.run().tries.is_unhurt = false;
    let before = game.run().me.tolls[Toll::Strangers as usize];
    game.wait(1.46);
    assert_eq!(game.run().me.tolls[Toll::Strangers as usize], before);
    assert!((knock(&mut game) - 13.2).abs() < 0.01);
}

#[test]
fn the_skimmer_flies_past_its_target_and_does_not_turn_mid_dive() {
    let (mut game, id) = approach_guard(b'~');
    let from = guard(&mut game).unwrap().1;
    let target = game.place();
    let aim_at = (target - from).normalize();
    game.put(target + Vec2::Y, 0., false);
    game.wait(1.35);
    let end = guard(&mut game).unwrap().1;
    assert!((end - target).dot(aim_at) > 0.5, "{from} {target} {end}");
    assert!((end - from).perp_dot(aim_at).abs() < 0.2);
    assert!(aim(&mut game, id).is_none());
}

#[test]
fn a_hit_interrupts_the_mender_and_its_repair_cycle() {
    for interrupt in [false, true] {
        let (mut game, id) = approach_guard(b'$');
        let from = guard(&mut game).unwrap().1;
        assert!(
            !aim(&mut game, id)
                .unwrap()
                .reach
                .holds(from, from + Vec2::X)
        );
        let mut patient = new_stranger(Breed::Ballista, false).hunt_at_once();
        patient.set_health(10.);
        game.send(patient, from + Vec2::X * 3., 0.);
        let mut walker = new_stranger(Breed::Walker, false).hunt_at_once();
        walker.set_health(10.);
        game.send(walker, from + Vec2::X * 2., 0.);
        if interrupt {
            game.0.world_mut().get_mut::<Stranger>(id).unwrap().hurt(
                1.,
                Vec2::ZERO,
                false,
                Some(0),
            );
            game.frame();
            assert!(aim(&mut game, id).is_none());
        }
        game.wait(1.52);
        let world = game.0.world_mut();
        let walker = world
            .query::<&Stranger>()
            .iter(world)
            .find(|unit| unit.breed == Breed::Walker)
            .unwrap();
        assert_eq!(walker.health(), 10.);
        let patient = world
            .query::<&Stranger>()
            .iter(world)
            .find(|unit| unit.breed == Breed::Ballista)
            .unwrap();
        let recovered = patient.health() - 10.;
        assert!(
            (recovered - if interrupt { 0. } else { 7.04 }).abs() < 0.01,
            "healed by {recovered}"
        );
    }
}

#[test]
fn the_survey_light_follows_you_to_the_next_stop() {
    let mut game = visit(KeyCode::Digit6, Stop::Village);
    game.tap(KeyCode::KeyN);
    assert!((15.8..16.2).contains(&game.run().hour));
    game.tap(KeyCode::KeyN);
    assert!((22. ..22.3).contains(&game.run().hour));
    game.tap(KeyCode::Digit8);
    game.get_to(Stop::Parking, 6.);
    assert!((22. ..22.4).contains(&game.run().hour));
    game.tap(KeyCode::KeyN);
    game.tap(KeyCode::KeyN);
    assert!((12. ..12.3).contains(&game.run().hour));
}

#[test]
fn a_walker_waits_at_the_village_door_until_the_visitor_steps_forward() {
    let mut game = visit(KeyCode::Digit6, Stop::Village);
    game.tap(KeyCode::KeyI);
    let here = game.place();
    let there = here + Vec2::Y * 2.;
    assert!(game.0.world().resource::<Ground>().is_clear(here, there));
    game.send(new_stranger(Breed::Walker, false).hunt_at_once(), there, 0.);
    game.tap(KeyCode::KeyO);
    game.tap(KeyCode::KeyN);
    game.wait(2.5);
    assert_eq!(game.strangers_outside(), vec![(there, true)]);
    game.tap(KeyCode::KeyW);
    game.wait(0.35);
    assert!(game.run().tries.overview.is_none());
    assert!(game.strangers_outside()[0].0.distance(there) > 0.15);
}

#[test]
fn the_numbered_tour_waits_for_a_first_step_and_can_hide_the_hud() {
    let mut game = Game::begin(KeyCode::Digit0);
    game.get_to(Stop::Laboratory, 6.);
    game.wait(1.);
    assert!(game.run().tries.overview.is_some());
    assert!(guard(&mut game).is_none());
    game.tap(KeyCode::KeyK);
    assert_eq!(game.run().kit.chosen(0), Some(Land::Institute));
    game.tap(KeyCode::KeyC);
    assert_eq!(game.run().expedition.field.active(0), Some(Land::Institute));
    game.tap(KeyCode::KeyK);
    assert!(game.run().expedition.field.ready(0));
    game.tap(KeyCode::KeyO);
    assert!(game.run().tries.photograph);
    game.tap(KeyCode::KeyO);
    assert!(!game.run().tries.photograph);
    game.tap(KeyCode::KeyE);
    game.wait(0.1);
    assert!(game.run().tries.overview.is_none());
    assert!(guard(&mut game).is_some());
}

fn on_service_road(land: Land) -> (Game, Vec2) {
    let mut game = visit(KeyCode::Digit5, Stop::Halt);
    game.run().expedition = default();
    let at = Vec2::new(14.5, 22.5);
    game.put(at, 0., false);
    game.run().kit.unlock(land, 0);
    game.frame();
    (game, at)
}

#[test]
fn the_tools_travel_but_the_single_charge_is_per_stop() {
    let (mut game, _) = on_service_road(Land::Woods);
    assert!(!game.run().kit.unlock(Land::Woods, 0));
    assert!(game.run().kit.unlock(Land::Ice, 0));
    game.tap(KeyCode::KeyX);
    assert_eq!(game.run().kit.chosen(0), Some(Land::Woods));
    game.run().me.warmth -= 40.;
    let before = game.run().me.warmth;
    game.tap(KeyCode::KeyC);
    game.wait(1.);
    assert!(game.run().me.warmth > before + 2.);
    assert!(!game.run().expedition.field.ready(0));
    game.tap(KeyCode::KeyX);
    game.tap(KeyCode::KeyC);
    assert_eq!(game.run().expedition.field.active(0), Some(Land::Woods));

    game.tap(KeyCode::Digit6);
    game.get_to(Stop::Village, 6.);
    assert_eq!(game.run().expedition.field.active(0), None);
    assert!(game.run().expedition.field.ready(0));
    game.tap(KeyCode::KeyX);
    assert_eq!(game.run().kit.chosen(0), Some(Land::Ice));
    game.tap(KeyCode::KeyC);
    assert_eq!(game.run().expedition.field.active(0), Some(Land::Ice));
}

#[test]
fn the_steam_ram_pushes_threats_in_front_but_spares_the_flanks() {
    for (offset, hurt) in [
        (Vec2::X * 3., true),
        (Vec2::X * -2., false),
        (Vec2::X * 7., false),
    ] {
        let (mut game, at) = on_service_road(Land::Works);
        let walker = game.stand_there(Breed::Walker, at + offset, false);
        game.aim(at + Vec2::X * 4.);
        game.tap(KeyCode::KeyC);
        assert_eq!(game.is_hurt(walker), hurt, "{offset}");
        assert!(!game.run().expedition.field.ready(0));
    }
}

#[test]
fn the_grapnel_stays_on_its_side_of_the_train_and_reels_in_over_time() {
    let (mut game, from) = on_service_road(Land::Waste);
    let at = Vec2::new(4.5, from.y);
    game.put(at, 0., false);
    game.aim(at - Vec2::X * 4.);
    game.tap(KeyCode::KeyC);
    assert!(game.run().expedition.field.ready(0));
    game.put(from, 0., false);
    game.aim(from + Vec2::X * 8.);
    game.tap(KeyCode::KeyC);
    assert!(!game.run().expedition.field.ready(0));
    game.wait(0.15);
    assert!((1.5..4.5).contains(&game.place().distance(from)));
    game.wait(0.4);
    assert!(game.place().distance(from + Vec2::X * 7.) < 0.1);
    assert_eq!(game.run().expedition.field.active(0), None);
}

#[test]
fn a_capacitor_recovers_a_spent_dash_and_accelerates_the_next() {
    let (mut game, from) = on_service_road(Land::City);
    game.aim(from + Vec2::X * 5.);
    game.tap(KeyCode::Space);
    game.wait(0.18);
    assert!(game.player().rests > 0.3);
    game.tap(KeyCode::KeyC);
    assert_eq!(game.player().rests, 0.);
    game.tap(KeyCode::Space);
    assert!(game.player().rests > 0.);
    game.wait(0.3);
    assert_eq!(game.player().rests, 0.);
}

#[test]
fn the_rescue_line_fits_around_a_one_tile_elbow() {
    let (mut game, anchor) = on_service_road(Land::Institute);
    // A narrow L with both ends close to the walls.
    let mut ground = game.0.world_mut().resource_mut::<Ground>();
    for x in -1..=4 {
        for y in -1..=4 {
            let cell = anchor.as_ivec2() + IVec2::new(x, y);
            ground.unblock(cell);
            if !(0..=3).contains(&x) || !(0..=3).contains(&y) || (x != 3 && y != 0) {
                ground.outside_blocked.insert(cell);
            }
        }
    }
    let anchor = anchor - Vec2::splat(0.22);
    let away = anchor + Vec2::splat(3.44);
    game.put(anchor, 0., false);
    game.tap(KeyCode::KeyC);
    game.put(away, 0., false);
    game.frame();
    let world = game.0.world_mut();
    let mut cable = world.query::<(&crate::expedition::kit::Cable, &Pos)>();
    assert!(cable.iter(world).next().is_some());
    for (length, pos) in cable.iter(world) {
        assert!(world.resource::<Ground>().can_walk_to(
            pos.tile - length.0 * 0.5,
            pos.tile + length.0 * 0.5,
            false
        ));
    }
    let mut before = game.place();
    game.keys().press(KeyCode::KeyC);
    for _ in 0..60 {
        game.frame();
        let after = game.place();
        let ground = game.0.world().resource::<Ground>();
        assert!(
            ground.can_walk_to(before, after, false),
            "{before} to {after}"
        );
        assert!(before.distance(after) < 0.5);
        before = after;
    }
    game.keys().release(KeyCode::KeyC);
    assert_eq!(game.place(), anchor);
    assert_eq!(game.run().expedition.field.active(0), None);
}

#[test]
fn the_beacon_is_single_use_and_only_works_ashore() {
    let (mut game, from) = on_service_road(Land::Institute);
    game.tap(KeyCode::KeyC);
    assert_eq!(game.run().expedition.field.active(0), Some(Land::Institute));
    let away = from + Vec2::X * 5.;
    let inside = Vec2::new(2.5, 7.5);
    game.put(inside, FLOOR, true);
    game.tap(KeyCode::KeyC);
    assert_eq!(game.place(), inside);
    game.put(away, 0., false);
    game.tap(KeyCode::KeyC);
    assert!((0.1..2.).contains(&game.place().distance(away)));
    assert!(game.run().expedition.field.hauling(0));
    game.walk_towards(Vec2::X);
    game.tap(KeyCode::Space);
    assert!(!game.player().is_dashing());
    assert!(game.place().distance(from) < 4.);
    game.hold_only(&[]);
    game.wait(0.5);
    assert_eq!(game.place(), from);
    assert_eq!(game.run().expedition.field.active(0), None);
    game.tap(KeyCode::KeyC);
    assert_eq!(game.run().expedition.field.active(0), None);
}

#[test]
fn the_two_workshops_warm_up_when_a_flare_hits_either_side() {
    use crate::{cold::Warms, expedition::shelters::Burner, stops::districts::side_streets};
    let mut game = visit(KeyCode::Digit5, Stop::Halt);
    let initial = game.run().me.embers;
    let sites = side_streets(Stop::Halt);
    assert_eq!(sites.len(), 2);
    for (i, &here) in sites.iter().enumerate() {
        game.tap(KeyCode::KeyJ);
        assert!(game.place().distance(here) <= 3.1);
        let side = if i == 0 { Vec2::Y } else { Vec2::NEG_Y };
        game.put(here + side * 2., 0., false);
        game.aim(here);
        game.tap(KeyCode::KeyF);
        game.wait(0.8);
        let world = game.0.world_mut();
        let mut fires = world.query::<(&Burner, &Pos, Option<&Warms>)>();
        let (burner, _, warm) = fires
            .iter(world)
            .find(|(_, at, _)| at.tile == here)
            .unwrap();
        assert!(burner.lit, "{:?}", burner.kind);
        assert!(warm.is_some());
        assert_eq!(game.run().me.embers, initial + i as u32 + 1);
    }
    game.tap(KeyCode::KeyF);
    game.wait(0.8);
    assert_eq!(game.run().me.embers, initial + 2);
    game.wait(crate::flare::BURNS_FOR + 0.2);
    let world = game.0.world_mut();
    let mut fires = world.query_filtered::<&Burner, With<Warms>>();
    assert_eq!(fires.iter(world).count(), 2);
    game.tap(KeyCode::KeyJ);
    assert!(game.place().distance(point(Stop::Halt, b'!').unwrap()) < 1.2);
}

#[test]
fn the_lux_projector_plays_one_film_and_leaves_with_the_stop() {
    use crate::expedition::searchlight::Projection;
    fn films(game: &mut Game) -> usize {
        let world = game.0.world_mut();
        world.query::<&Projection>().iter(world).count()
    }
    let mut game = visit(KeyCode::Digit8, Stop::Parking);
    game.tap(KeyCode::Digit8);
    game.get_to(Stop::Boulevard, 6.);
    assert_eq!(films(&mut game), 0);
    let at = approach(&mut game, Device::Control);
    game.work(at, 0.12);
    game.work(at, 0.12);
    assert_eq!(films(&mut game), 1);
    game.tap(KeyCode::Digit8);
    game.get_to(Stop::TowerBlock, 6.);
    assert_eq!(films(&mut game), 0);
}

#[test]
fn the_mooring_light_warms_the_crew_after_the_mast_comes_on() {
    let mut game = visit(KeyCode::Digit7, Stop::Camp);
    game.tap(KeyCode::Digit7);
    game.get_to(Stop::Post, 6.);
    let at = approach(&mut game, Device::Control);
    game.work(at, 0.12);
    assert!(game.run().expedition.active);
    game.clear_the_deck();
    let centre = point(Stop::Post, b'&').unwrap();
    // In the first fraction of a turn it passes east of the mast.
    let middle = centre + Vec2::new(8.7, 1.4);
    game.put(middle, 0., false);
    game.run().me.warmth = 30.;
    game.wait(0.13);
    assert!(game.run().me.warmth > 30.5);
}

#[test]
fn the_ballista_commits_to_a_lure_but_forgets_a_film_that_has_ended() {
    for duration in [0.2, 1.8] {
        let (mut game, here) = on_service_road(Land::City);
        let post = here + Vec2::X * 4.;
        let image = post + Vec2::X * 3.;
        crate::expedition::watch::post(&mut game.run(), b'^', post);
        game.frame();
        let (id, _) = guard(&mut game).unwrap();
        game.0
            .world_mut()
            .get_mut::<Stranger>(id)
            .unwrap()
            .call_to(image, duration);
        game.wait_until(2., |game| aim(game, id).is_some());
        // The picture can disappear during the warning, never turning it
        // back towards the crew at the other end of the road.
        game.wait(0.55);
        let shot = aim(&mut game, id).unwrap().reach;
        assert_eq!(shot.holds(post, image), duration > 1.);
        assert_eq!(shot.holds(post, here), duration < 1.);
    }
}

#[test]
fn the_frost_trap_slows_a_skimmer_before_it_launches() {
    let approach = |frozen| {
        let (mut game, here) = on_service_road(Land::Ice);
        let post = here + Vec2::X * 7.8;
        crate::expedition::watch::post(&mut game.run(), b'~', post);
        game.aim(post);
        game.frame();
        if frozen {
            game.tap(KeyCode::KeyC);
            assert!(!game.run().expedition.field.ready(0));
        }
        let (_, before) = guard(&mut game).unwrap();
        game.wait(0.25);
        before.distance(guard(&mut game).unwrap().1)
    };
    let normal = approach(false);
    let slowed = approach(true);
    assert!(
        normal > 0.9 && (normal * 0.5 - slowed).abs() < 0.05,
        "{normal} {slowed}"
    );
}

#[test]
fn the_rail_approach_brings_the_passenger_back_to_the_same_control() {
    let mut game = visit(KeyCode::Digit6, Stop::Village);
    game.tap(KeyCode::KeyL);
    game.wait(0.35);
    assert!(matches!(
        game.run().journey,
        Journey::Leg {
            to: Stop::Village,
            ..
        }
    ));
    assert!(game.player().aboard);
    assert!(!game.run().me.is_out);
    let world = game.0.world_mut();
    let mut moving = world.query_filtered::<&Pos, With<crate::scenery::wayside::Moving>>();
    let herd = moving
        .iter(world)
        .filter(|at| at.tile.y.abs() < 21.)
        .count();
    assert_eq!(herd, 3);
    game.get_to(Stop::Village, 32.);
    game.wait(0.2);
    assert!(!game.player().aboard);
    assert!(game.run().me.is_out);
    assert!(game.run().tries.overview.is_some());
    assert!(game.place().distance(point(Stop::Village, b'!').unwrap()) < 1.2);
}

#[test]
fn the_freight_line_has_one_trip_per_stop_and_waits_for_a_complete_press() {
    let mut game = visit(KeyCode::Digit6, Stop::Village);
    let at = approach(&mut game, Device::Freight);
    game.run().me.bag.clear();
    game.hold(KeyCode::KeyE, 1.);
    assert!(game.run().expedition.freight.available(0));
    let before = game.run().wood;
    game.run().me.bag.extend([Loot::Wood, Loot::Wood]);
    game.hold(KeyCode::KeyE, 0.35);
    game.hold(KeyCode::KeyE, 0.35);
    assert_eq!(game.run().me.bag.len(), 2);
    game.hold(KeyCode::KeyE, 0.75);
    assert!(game.run().me.bag.is_empty());
    assert_eq!(game.run().wood, before);
    assert!(!game.run().expedition.freight.available(0));
    game.run().me.bag.push(Loot::Wood);
    game.aim(at);
    game.hold(KeyCode::KeyE, 0.8);
    game.wait(4.);
    assert_eq!(game.run().wood, before + 2);
    assert_eq!(game.run().me.bag, [Loot::Wood]);
    game.tap(KeyCode::Digit5);
    game.get_to(Stop::Halt, 6.);
    assert!(game.run().expedition.freight.available(0));
    game.tap(KeyCode::KeyY);
    assert_eq!(game.run().me.bag, [Loot::Wood]);
    game.hold(KeyCode::KeyE, 0.8);
    assert!(game.run().me.bag.is_empty());
    game.run().depart(Stop::Post);
    assert_eq!(game.run().wood, before + 3);
    game.wait(5.);
    assert_eq!(game.run().wood, before + 3);
}

#[test]
fn the_freight_desks_are_on_the_road_and_can_be_loaded_without_aim() {
    use crate::stops::MAP_CORNER;
    for (key, _, stop) in crate::tryout::TOUR.into_iter().skip(1) {
        let mut game = visit(key, stop);
        game.run().me.bag.clear();
        game.tap(KeyCode::KeyY);
        let at = point(stop, b'}').unwrap();
        assert_eq!(game.place(), at + Vec2::Y);
        assert_eq!(
            game.place().y,
            (MAP_CORNER.y + crate::stops::districts::LINE as i32) as f32 + 0.5
        );
        assert_eq!(game.target_action(), Some(Action::Device(Device::Freight)));
        assert_eq!(game.run().me.bag.len(), 3);
        game.hold(KeyCode::KeyE, 0.8);
        assert!(game.run().me.bag.is_empty(), "{stop:?}");
        assert!(!game.run().expedition.freight.available(0));
    }
}

#[test]
fn a_flare_can_be_laid_at_your_boots_to_warm_you_on_the_walk_home() {
    let mut game = visit(KeyCode::Digit6, Stop::Village);
    game.run().tries.is_unhurt = false;
    game.run().me.warmth = 25.;
    let me = game.place();
    let flares = game.run().me.flares;
    game.aim(me);
    game.tap(KeyCode::KeyF);
    game.wait(2.);
    assert_eq!(game.run().me.flares, flares - 1);
    let world = game.0.world_mut();
    let mut lights = world.query_filtered::<&Pos, With<BurningFlare>>();
    assert!(lights.iter(world).any(|p| p.tile.distance(me) < 0.01));
    assert!(game.run().me.warmth > 27.);
}

#[test]
fn the_solo_tour_can_start_each_of_the_forty_two_workshops_with_a_flare() {
    use crate::{
        expedition::{
            album::STAMPS,
            shelters::{Burner, Working},
        },
        stops::districts::side_streets,
        tryout::TOUR,
    };
    let mut game = Game::begin(KeyCode::Digit4);
    game.get_to(Stop::Station, 6.);
    let mut visits = 0;
    for stamp in STAMPS {
        let stop = stamp.stop;
        let (key, _, _) = TOUR
            .into_iter()
            .skip(1)
            .find(|(_, _, first)| first.land() == stop.land())
            .unwrap();
        game.tap(key);
        game.get_to(stop, 6.);
        game.wait(0.13);
        for (i, site) in side_streets(stop).into_iter().enumerate() {
            game.tap(KeyCode::KeyJ);
            assert!(game.place().distance(site) <= 3.1, "{stop:?} site {i}");
            game.aim(site);
            game.tap(KeyCode::KeyF);
            game.wait(0.87);
            let world = game.0.world_mut();
            let mut burners = world.query::<(&Burner, &Pos)>();
            assert!(
                burners.iter(world).any(|(b, p)| b.lit && p.tile == site),
                "{stop:?} site {i}"
            );
            let mut parts = world.query::<&Working>();
            assert_eq!(parts.iter(world).count(), i + 1, "{stop:?} site {i}");
            visits += 1;
        }
    }
    assert_eq!(visits, 42);
}
