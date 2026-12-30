//! Record consecutive frames of real play for checking motion and light.
//! No copied save is needed. See docs/performance.md.

use super::*;
use crate::{
    effects::Banner,
    expedition::kit::LANDS,
    menu::{Menu, MenuKind},
    route_table::{ShownTable, zoom_out},
    run::Fork,
    stops::{BossKind, Land},
    trophies::Trophies,
};

fn advance(game: &mut Game, frames: usize) {
    for _ in 0..frames {
        game.frame();
    }
}

fn book(game: &mut Game) {
    game.0.insert_resource(Trophies::full_album());
    for (i, land) in [
        Land::Works,
        Land::Woods,
        Land::Waste,
        Land::City,
        Land::Ice,
        Land::Institute,
    ]
    .into_iter()
    .enumerate()
    {
        {
            let mut menu = game.0.world_mut().resource_mut::<Menu>();
            menu.open(MenuKind::Album(land));
            menu.cursor = i;
        }
        advance(game, 4);
        take_picture(&mut game.0, format!("album-{i}"));
        game.frame();
    }
}

/// Stands at a stop with these ways ahead, and opens the page of routes on one of them.
fn lay_out_ways(game: &mut Game, been: &[Stop], ways: &[Stop], marked: usize) {
    game.0.world_mut().resource_mut::<Menu>().kind = None;
    advance(game, 2);
    let mut run = game.run();
    run.been = been.to_vec();
    run.trips = been.len() as u32;
    run.hour = 21.0;
    run.journey = Journey::Docked(*been.last().unwrap());
    run.visitors = default();
    let fork = |stop: &Stop| Fork {
        stop: *stop,
        has_a_queue: false,
        pencil: stop.is_siding(),
    };
    run.forks = ways.iter().map(fork).collect();
    let mut menu = game.0.world_mut().resource_mut::<Menu>();
    menu.open(MenuKind::Routes);
    menu.cursor = marked;
    game.wait_until(30., |game| {
        game.0.world().resource::<ShownTable>().is_for_choosing()
    });
    advance(game, 60);
}

/// The table with the ways of a few rounds, the question before the plant, and a ride on it. With
/// `stops` it marks each place once.
fn route_table(game: &mut Game, name: &str) {
    use Stop::*;
    tap(game, KeyCode::Digit2);
    game.wait_until(20., |game| game.is_in_control());
    if name == "stops" {
        for (index, stop) in Stop::ALL.into_iter().enumerate() {
            let here = if stop.land() == Land::City {
                Post
            } else {
                Boulevard
            };
            lay_out_ways(game, &[Halt, here], &[stop], 0);
            take_picture(&mut game.0, format!("stop-{index:02}-{stop:?}"));
            game.frame();
        }
        return;
    }
    let been = [Timber, Lake, Boulevard];
    let scenes: [(&str, &[Stop], &[Stop], usize); 7] = [
        ("a-early", &[Timber], &[Glasshouse, Lake], 0),
        (
            "b-middle",
            &[Lake, Boulevard, Parking],
            &[Caravan, Express, Skyline],
            0,
        ),
        (
            "b2-boss",
            &[Lake, Boulevard, Parking],
            &[Caravan, Express, Skyline],
            2,
        ),
        (
            "c-plant",
            &[Express, DrillCamp, Array],
            &[Ward, Station, Vault],
            1,
        ),
        ("f-works", &[Halt, Yard], &[Signals, Pit, Flooded], 2),
        (
            "g-far",
            &[Caravan, IceShelf],
            &[Halt, Village, Crevasse, Station],
            1,
        ),
        (
            "h-water",
            &[Glasshouse, Lake],
            &[Village, Timber, Breakwater],
            2,
        ),
    ];
    for (name, been, ways, marked) in scenes {
        lay_out_ways(game, been, ways, marked);
        game.run().bosses_beaten = match name {
            "c-plant" => vec![BossKind::Foundry, BossKind::Skyline, BossKind::Observatory],
            _ => Vec::new(),
        };
        advance(game, 2);
        take_picture(&mut game.0, name.into());
        game.frame();
    }
    lay_out_ways(game, &been, &[TowerBlock, Parking, Skyline], 0);
    zoom_out(&mut game.0.world_mut().resource_mut::<ShownTable>());
    advance(game, 40);
    take_picture(&mut game.0, "e-whole".into());
    game.frame();
    lay_out_ways(game, &[Express, DrillCamp, Array], &[Ward, Station], 1);
    tap(game, KeyCode::Enter);
    advance(game, 6);
    take_picture(&mut game.0, "d-question".into());
    game.frame();
    lay_out_ways(game, &been, &[Caravan, Halt], 0);
    // A new level would close the page.
    game.run().me.embers = 0;
    game.run().me.lessons = 0;
    tap(game, KeyCode::Enter);
    for index in 0..8 {
        take_picture(&mut game.0, format!("r-ride-{index}"));
        advance(game, 4);
    }
    lay_out_ways(game, &[Glasshouse, Lake], &[Village, Timber, Breakwater], 2);
    let mut banner = game.0.world_mut().resource_mut::<Banner>();
    banner.warn("The boiler has burst", "Half the fire is gone.");
    advance(game, 20);
    take_picture(&mut game.0, "i-warning".into());
    game.frame();
}

fn tap(game: &mut Game, key: KeyCode) {
    game.keys().press(key);
    game.frame();
    game.keys().release(key);
    game.frame();
}

/// Look for bad framing, lights far from their fixtures and sprites
/// hidden behind walls at the twenty-one stops.
fn streets(game: &mut Game, view: &str) {
    use crate::{expedition::album::STAMPS, tryout::TOUR};
    game.0
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )));
    for (i, stamp) in STAMPS.iter().enumerate() {
        let stop = stamp.stop;
        let (key, _, _) = TOUR
            .into_iter()
            .find(|(_, _, first)| *first != Stop::Station && first.land() == stop.land())
            .unwrap();
        tap(game, key);
        game.get_to(stop, 6.);
        if i == 0 {
            tap(game, KeyCode::KeyO);
        }
        let salvage = view == "salvage";
        if salvage {
            tap(game, KeyCode::KeyI);
            tap(game, KeyCode::KeyI);
        }
        let cases = view == "cases";
        if cases {
            advance(game, 2);
            tap(game, KeyCode::KeyE);
            assert!(game.run().expedition.active, "switch at {stop:?}");
            tap(game, KeyCode::KeyI);
        }
        tap(game, KeyCode::KeyI);
        game.run().hour = if salvage {
            21.8
        } else {
            [15.9, 22., 12., 7.7][i % 4]
        };
        advance(game, 6);
        let prefix = if view == "streets" { "street" } else { view };
        take_picture(&mut game.0, format!("{prefix}-{}", stamp.key));
        game.frame();
        if salvage {
            tap(game, KeyCode::KeyE);
            let world = game.0.world_mut();
            let mut active = world.query::<&crate::expedition::breakables::Released>();
            assert!(active.iter(world).next().is_some(), "reaction in {stop:?}");
            let delay = match stop {
                Stop::Pit | Stop::DrillCamp => 15,
                Stop::ColdStore | Stop::Post | Stop::IceShelf => 0,
                Stop::Yard | Stop::Timber | Stop::Parking => 1,
                Stop::Signals | Stop::Array | Stop::TowerBlock => 5,
                _ => 10,
            };
            advance(game, delay);
            take_picture(&mut game.0, format!("effect-{}", stamp.key));
            game.frame();
        }
        if cases {
            tap(game, KeyCode::KeyE);
            assert!(game.run().expedition.opened, "drawer at {stop:?}");
            advance(game, 7);
            take_picture(&mut game.0, format!("opened-{}", stamp.key));
            game.frame();
        }
    }
}

/// Start one of each of the eleven kinds of shelter. Keep the two
/// pictures in the same light, before and after the red striker catches.
fn workshops(game: &mut Game) {
    use crate::{expedition::shelters::Burner, stops::districts::side_streets};
    use KeyCode::*;
    use Stop::*;
    let mut seen = std::collections::HashSet::new();
    game.0
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )));
    for (key, stop) in [
        (Digit5, Halt),
        (Digit5, ColdStore),
        (Digit5, Yard),
        (Digit6, Village),
        (Digit6, Glasshouse),
        (Digit7, Camp),
        (Digit8, Parking),
        (Digit8, Boulevard),
        (Digit9, IceShelf),
        (Digit0, Laboratory),
    ] {
        tap(game, key);
        game.get_to(stop, 6.);
        if stop == Halt {
            tap(game, KeyO);
        }
        game.run().hour = 21.8;
        for here in side_streets(stop) {
            tap(game, KeyJ);
            let world = game.0.world_mut();
            let mut sites = world.query::<(&Burner, &Pos)>();
            let kind = sites
                .iter(world)
                .find(|(_, at)| at.tile == here)
                .unwrap()
                .0
                .kind;
            if !seen.insert(kind) {
                continue;
            }
            advance(game, 5);
            take_picture(&mut game.0, format!("cold-{kind:?}"));
            game.frame();
            game.aim(here);
            tap(game, KeyF);
            advance(game, 12);
            let world = game.0.world_mut();
            let mut sites = world.query::<(&Burner, &Pos)>();
            assert!(
                sites.iter(world).any(|(b, p)| b.lit && p.tile == here),
                "{kind:?} in {stop:?}"
            );
            take_picture(&mut game.0, format!("hot-{kind:?}"));
            game.frame();
        }
    }
    assert_eq!(seen.len(), 11, "{seen:?}");
}

/// Keep the aperture, projection and position of the traveller fixed when
/// comparing a dark carriage in a storm with the same one under power.
fn coaches(game: &mut Game) {
    use KeyCode::*;
    tap(game, Digit5);
    game.get_to(Stop::Halt, 6.);
    game.win_cars(CARS);
    tap(game, KeyO);
    game.clear_the_deck();
    for (name, lit, hour, storm) in [
        ("storm", false, 21.8, 1.),
        ("warm", true, 21.8, 0.),
        ("day", true, 15.8, 0.),
    ] {
        let mut run = game.run();
        run.heating.fill(true);
        run.weather = storm;
        run.fire = if lit {
            Fire::burning(run.most_fuel())
        } else {
            Fire::dead()
        };
        run.hour = hour;
        game.0.world_mut().resource_mut::<Motion>().storm = storm;
        for car in 0..CARS {
            let at = Vec2::new(5.7, car_start(car) + 7.);
            game.run().tries.overview = Some(at);
            game.put(at, 0., false);
            advance(game, if car == 0 { 20 } else { 7 });
            take_picture(&mut game.0, format!("car-{car}-{name}"));
            game.frame();
        }
    }
    tap(game, KeyO);
    game.keys().press(KeyG);
    advance(game, 6);
    take_picture(&mut game.0, "car-guide".into());
    game.frame();
    game.keys().release(KeyG);
    advance(game, 4);
}

/// Cross both ways with the walking keys held. Leave the lamps and
/// furniture in the frame long enough to inspect the cutaway.
fn boarding(game: &mut Game, stride: usize) {
    use KeyCode::*;
    tap(game, Digit5);
    game.get_to(Stop::Halt, 6.);
    game.win_cars(CARS);
    tap(game, KeyO);
    game.clear_the_deck();
    let at = Vec2::new(5.85, car_start(1) + 7.5);
    let mut run = game.run();
    run.heating.fill(true);
    run.fire = Fire::burning(run.most_fuel());
    run.hour = 21.8;
    run.tries.overview = Some(at);
    game.put(at, 0., false);
    advance(game, 20);
    for frame in 0..96 {
        let x = game.place().x;
        if frame % stride == 0 {
            take_picture(&mut game.0, format!("board-{frame:03}"));
        }
        let keys: &[KeyCode] = match frame {
            10..42 if x > 2.65 => &[KeyA, KeyW],
            52..84 if x < 5.55 => &[KeyS, KeyD],
            _ => &[],
        };
        game.hold_only(keys);
        game.frame();
        if frame == 43 || frame == 85 {
            assert_eq!(game.player().aboard, frame == 43, "at {:?}", game.place());
            assert_eq!(game.player().rests, 0.);
        }
    }
}

/// The lamp crosses the windows in the opening. The same engine should
/// be recognisable much later as it draws alongside the front carriage.
fn passing(game: &mut Game, stride: usize) {
    game.0.world_mut().resource_mut::<Opening>().seen = false;
    game.set_off();
    game.wait_until(2., |g| g.screen() == Screen::Playing);
    for i in 0..250 {
        if i % stride == 0 {
            take_picture(&mut game.0, format!("pass-{i:03}"));
        }
        game.frame();
    }
    assert!(game.is_in_control());
    assert!(!game.run().is_burning());
}

fn boarded(game: &mut Game, stride: usize) {
    use KeyCode::*;
    tap(game, Digit3);
    game.wait_until(20., |g| g.is_in_control());
    game.skip_lessons();
    game.run().rival.is_called = true;
    game.run().hour = 21.7;
    game.wait_until(20., |g| g.run().rival.phase.is_some());
    game.put(Vec2::new(3.2, 1.9), FLOOR, true);
    for i in 0..130 {
        if i % stride == 0 {
            take_picture(&mut game.0, format!("ambush-{i:03}"));
        }
        game.frame();
    }
    assert!(game.run().rival.is_beside());
    // Focus on the landing and the illuminated lever, then come back.
    // The second shot clears the attackers to keep the lever visible.
    game.clear_the_deck();
    game.put(Vec2::new(3.3, 17.4), FLOOR, true);
    advance(game, 15);
    for i in 0..81 {
        if i % stride == 0 {
            take_picture(&mut game.0, format!("jump-{i:03}"));
        }
        match i {
            7 | 54 => game.keys().press(Space),
            9 | 56 => game.keys().release(Space),
            36 => assert!(!game.player().aboard),
            _ => {}
        }
        game.frame();
    }
    assert!(game.player().aboard);
}

fn workshop(game: &mut Game) {
    use KeyCode::*;
    tap(game, Digit6);
    game.get_to(Stop::Village, 6.);
    advance(game, 6);
    game.keys().press(KeyG);
    advance(game, 6);
    take_picture(&mut game.0, "workshop-guide".into());
    game.frame();
    game.keys().release(KeyG);
    tap(game, KeyU);
    advance(game, 8);
    assert!(game.player().aboard);
    tap(game, KeyQ);
    let rows = game.run().entries(Page::Build);
    let index = rows
        .iter()
        .position(|row| *row == Entry::Wish(Wish::Build(Kind::Appliance(Land::Works))))
        .unwrap();
    game.0.world_mut().resource_mut::<Menu>().cursor = index;
    advance(game, 5);
    take_picture(&mut game.0, "workshop-menu".into());
    game.frame();
    tap(game, Escape);
    tap(game, KeyO);
    for (i, land) in LANDS.into_iter().enumerate() {
        let kind = Kind::Appliance(land);
        let place = Place::new(-1, i as i32);
        assert!(crate::furnish::fits(&game.run(), kind, place, None));
        game.run().place(kind, place, kind.make().cost);
    }
    game.run().hour = 22.;
    advance(game, 14);
    take_picture(&mut game.0, "workshop-car".into());
    game.frame();
    game.put(Vec2::new(1.7, 13.5), FLOOR, true);
    advance(game, 12);
    take_picture(&mut game.0, "workshop-infirmary".into());
    game.frame();
}

/// Exercise both sizes of ticket. `marks` is a test tally in a fresh
/// profile. The test binary never reads or writes real legacy files.
fn homecoming(game: &mut Game, name: &str, stride: usize) {
    if name == "marks" {
        tap(game, KeyCode::KeyE);
        if game.open_page() == Some(MenuKind::Lands) {
            tap(game, KeyCode::Enter);
        }
        game.wait_until(15., |game| game.is_in_control());
        let mut run = game.run();
        run.trips = 7;
        run.tally.ember_level = 9;
        run.tally.coal_burnt = 46;
        run.tally.kills = 38;
        run.tally.learned = crate::learn::Perk::ALL[..4].to_vec();
    } else {
        tap(game, KeyCode::Digit4);
        game.get_to(Stop::Station, 6.);
        advance(game, 6);
    }
    game.run().ending = Some(Ending::TookTheCore);
    game.wait_until(5., |game| game.screen() == Screen::Over);
    let reward = game.0.world().resource::<crate::Party>().reward;
    assert_eq!(reward.is_some(), name == "marks");
    if name == "marks" {
        advance(game, 30);
        tap(game, KeyCode::Escape);
    }
    let frames = if name == "marks" { 32 } else { 240 };
    for i in 0..frames {
        if i % stride == 0 {
            take_picture(&mut game.0, format!("{name}-{i:03}"));
        }
        game.frame();
    }
    tap(game, KeyCode::Escape);
    game.wait_until(3., |game| game.screen() == Screen::Title);
}

fn plant(game: &mut Game) {
    use KeyCode::*;
    let picture = |game: &mut Game, name: &str| {
        advance(game, 16);
        take_picture(&mut game.0, format!("plant-{name}"));
        game.frame();
    };
    tap(game, Digit4);
    game.get_to(Stop::Station, 6.);
    tap(game, KeyO);
    picture(game, "platform");
    tap(game, KeyI);
    picture(game, "wheel");
    tap(game, KeyE);
    tap(game, KeyI);
    picture(game, "gate");
    game.keys().press(KeyE);
    advance(game, 35);
    game.keys().release(KeyE);
    game.frame();
    let gate = game.part(Works::Door(Door::Gate));
    game.put(gate - Vec2::Y * 2., 0., false);
    picture(game, "inside");
    tap(game, KeyI);
    picture(game, "cold");
    game.keys().press(KeyE);
    picture(game, "firing");
    advance(game, 23);
    game.keys().release(KeyE);
    picture(game, "power");
    for i in 0..2 {
        tap(game, KeyJ);
        picture(game, &format!("before-{i}"));
        game.keys().press(KeyE);
        advance(game, 23);
        game.keys().release(KeyE);
        picture(game, &format!("running-{i}"));
    }
    assert_eq!(game.run().station.cooling(), 2);
    tap(game, Digit4);
    picture(game, "hall");
}

/// Begin a normal journey, watch the passing train and rekindle the fire.
fn departure(game: &mut Game) {
    use KeyCode::*;
    game.0
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )));
    // Game::whole starts at a repeat visit for most measurements.
    game.0.world_mut().resource_mut::<Opening>().seen = false;
    advance(game, 16);
    tap(game, Enter);
    advance(game, 12);
    take_picture(&mut game.0, "route".into());
    game.frame();
    tap(game, Enter);
    for i in 0..195 {
        if i == 20 {
            assert!(game.0.world().resource::<Opening>().is_on());
        }
        if i == 149 {
            assert!(game.is_in_control());
            game.keys().press(KeyE);
        }
        if i == 170 {
            game.keys().release(KeyE);
        }
        if [3, 20, 45, 68, 99, 124, 145, 158, 173, 194].contains(&i) {
            take_picture(&mut game.0, format!("departure-{i:03}"));
        }
        game.frame();
    }
    assert!(game.run().is_burning());
}

/// Check the route from the train to the new districts.
fn roads(game: &mut Game) {
    use crate::{
        stops::{
            MAP_CORNER,
            districts::{self, LINE},
        },
        tryout::TOUR,
    };
    game.0
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )));
    for (i, (key, _, stop)) in TOUR.into_iter().skip(1).enumerate() {
        tap(game, key);
        game.get_to(stop, 6.);
        if i == 0 {
            tap(game, KeyCode::KeyO);
        }
        game.run().hour = [15.9, 22., 12.][i % 3];
        let join = districts::point(stop, b'}').unwrap().x - 1.5;
        for (area, x) in [("start", 9.), ("join", join), ("end", join + 13.)] {
            let at = Vec2::new(x + 0.5, (MAP_CORNER.y + LINE as i32) as f32 + 0.5);
            game.run().tries.overview = Some(at);
            game.put(at, 0., false);
            advance(game, 8);
            take_picture(&mut game.0, format!("road-{i}-{area}"));
            game.frame();
        }
    }
}

/// The title, and then every map from above with its number.
fn maps(game: &mut Game) {
    use KeyCode::*;
    advance(game, 20);
    take_picture(&mut game.0, "title".into());
    game.frame();
    tap(game, KeyF);
    for (i, stop) in crate::tryout::every_map().into_iter().enumerate() {
        if i > 0 {
            tap(game, KeyE);
        }
        game.get_to(stop, 6.);
        advance(game, 12);
        if i == 0 {
            take_picture(&mut game.0, "close".into());
            game.frame();
        }
        let map = crate::stops::bounds(stop);
        game.put(map.as_rect().center(), 0., false);
        advance(game, 24);
        // So much of the map takes long to draw, so it is only wide for the picture.
        tap(game, KeyR);
        advance(game, 2);
        take_picture(&mut game.0, format!("map-{:02}-{stop:?}", i + 1));
        game.frame();
        tap(game, KeyR);
    }
}

/// Turns the head until it looks at something so high over that tile.
fn look_at(game: &mut Game, tile: Vec2, height: f32) {
    for _ in 0..42 {
        let world = game.0.world_mut();
        let pan = world.resource::<Gaze>().pan_toward(in_space(tile, height));
        world.write_message(pan);
        game.frame();
    }
}

/// Through one's own eyes: the train, every gun at rest, firing and loading, and the landmarks of
/// the twenty-one stops from their control and from the street. `PART=guns` or `PART=stops` takes only those.
fn eyes(game: &mut Game) {
    use crate::{expedition::album::STAMPS, stops::districts::square, tryout::TOUR};
    use KeyCode::*;
    let part = from_env("PART");
    let wants = |name: &str| part.as_deref().is_none_or(|it| it == name);
    game.0
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )));
    let shoot = |game: &mut Game, name: String| {
        take_picture(&mut game.0, name);
        game.frame();
    };
    // Not at a stop of the round below, because its key leads on to the next one.
    tap(game, Digit4);
    game.get_to(Stop::Station, 6.);
    tap(game, KeyO);
    tap(game, KeyV);
    if wants("guns") {
        game.win_cars(CARS);
        game.clear_the_deck();
        for car in 0..CARS {
            game.put(
                Vec2::new(TRAIN_WIDTH * 0.5, car_start(car) + 2.),
                crate::ground::Side::Train.floor(),
                true,
            );
            let ahead = game.place() + Vec2::Y * 6.;
            look_at(game, ahead, 20.);
            shoot(game, format!("car-{car}"));
        }
        for gun in Gun::ALL {
            let mut run = game.run();
            run.me.guns.clear();
            run.me.assign(Item::Gun(gun), 0);
            run.take_gun(gun);
            run.me.hand = 0;
            run.me.rounds = 500;
            advance(game, 20);
            shoot(game, format!("gun-{gun:?}-0-rest"));
            game.buttons().press(MouseButton::Left);
            for i in 1..=4 {
                advance(game, 1);
                shoot(game, format!("gun-{gun:?}-{i}-fires"));
            }
            game.buttons().release(MouseButton::Left);
            advance(game, 6);
            game.keys().press(KeyR);
            game.frame();
            game.keys().release(KeyR);
            for i in 5..=8 {
                advance(game, 5);
                shoot(game, format!("gun-{gun:?}-{i}-loads"));
            }
            advance(game, 30);
        }
    }
    if wants("door") {
        door(game, &shoot);
    }
    if wants("fits") {
        fits(game, &shoot);
    }
    if !wants("stops") {
        return;
    }
    for (i, stamp) in STAMPS.iter().enumerate() {
        let stop = stamp.stop;
        let (key, _, _) = TOUR
            .into_iter()
            .find(|(_, _, first)| *first != Stop::Station && first.land() == stop.land())
            .unwrap();
        tap(game, key);
        game.get_to(stop, 6.);
        game.clear_the_deck();
        game.run().hour = [15.9, 22., 12., 7.7][i % 4];
        for place in ["control", "street"] {
            if place == "street" {
                tap(game, KeyI);
            }
            look_at(game, square(stop).unwrap(), 40.);
            shoot(game, format!("eyes-{}-{place}", stamp.key));
        }
    }
}

/// Walks out of the train and back in, a picture for each frame.
fn door(game: &mut Game, shoot: &impl Fn(&mut Game, String)) {
    use crate::{ground::Side, train::DOOR_Y};
    let frame = Duration::from_secs_f32(1. / 30.);
    advance(game, 60);
    game.clear_the_deck();
    game.put(
        Vec2::new(TRAIN_WIDTH - 1.6, DOOR_Y),
        Side::Train.floor(),
        true,
    );
    for (name, ahead) in [("out", 9.), ("in", -2.)] {
        look_at(game, Vec2::new(ahead, DOOR_Y), 26.);
        game.0
            .insert_resource(TimeUpdateStrategy::ManualDuration(frame));
        game.keys().press(KeyCode::KeyW);
        for i in 0..26 {
            shoot(game, format!("door-{name}-{i:02}"));
        }
        game.keys().release(KeyCode::KeyW);
        advance(game, 20);
        shoot(game, format!("door-{name}-after"));
    }
}

/// Everything that a playtest found out of place: the tallest of the ordinary ones in a doorway, shots in the
/// air and the line around what one can break.
fn fits(game: &mut Game, shoot: &impl Fn(&mut Game, String)) {
    use crate::{
        loot::Rich,
        strangers::{Breed, new_stranger},
    };
    advance(game, 60);
    game.clear_the_deck();
    // `Door::Gate`.
    let gate = crate::stops::MAP_CORNER.as_vec2() + Vec2::new(18.5, 33.5);
    game.put(gate + Vec2::Y * 3.2, 0., false);
    look_at(game, gate, 34.);
    shoot(game, "gate-shut".into());
    for breed in [Breed::Stoker, Breed::Brute, Breed::Stalker] {
        game.send(new_stranger(breed, false).wait(), gate + Vec2::Y * 0.4, 0.);
        look_at(game, gate, 34.);
        shoot(game, format!("gate-{breed:?}"));
        game.clear_the_deck();
    }
    let mut rich = game.0.world_mut().query::<(&Rich, &Pos)>();
    let heaps: Vec<_> = (rich.iter(game.0.world()).take(3))
        .map(|(rich, at)| (rich.kind, at.tile))
        .collect();
    for (i, (kind, at)) in heaps.into_iter().enumerate() {
        for away in [6., 3.6, 1.8] {
            game.put(at + Vec2::Y * away, 0., false);
            look_at(game, at, 9.);
            shoot(game, format!("break-{i}-{kind:?}-{away}"));
        }
    }
    game.put(gate + Vec2::Y * 9., 0., false);
    look_at(game, gate + Vec2::Y * 30., 30.);
    let frame = Duration::from_secs_f32(1. / 60.);
    game.0
        .insert_resource(TimeUpdateStrategy::ManualDuration(frame));
    for gun in [Gun::Longarm, Gun::Nailer, Gun::Scattergun] {
        let mut run = game.run();
        run.me.guns.clear();
        run.me.assign(Item::Gun(gun), 0);
        run.take_gun(gun);
        run.me.hand = 0;
        run.me.rounds = 500;
        advance(game, 90);
        game.buttons().press(MouseButton::Left);
        for i in 0..9 {
            shoot(game, format!("shot-{gun:?}-{i}"));
        }
        game.buttons().release(MouseButton::Left);
    }
}

fn cool_the_plant(game: &mut Game) {
    use KeyCode::*;
    tap(game, Digit4);
    game.get_to(Stop::Station, 6.);
    for _ in 0..2 {
        tap(game, KeyJ);
        game.keys().press(KeyE);
        advance(game, 20);
        game.keys().release(KeyE);
        game.frame();
    }
    assert_eq!(game.run().station.cooling(), 2);
    tap(game, Digit4);
    tap(game, Digit4);
}

/// Look up at the vessel, then follow the crane in first person. Keep
/// playing while a new pose is built to catch missing frames in the clip.
fn helmet(game: &mut Game, stride: usize) {
    use crate::{
        eyes::{Eyes, in_space},
        station::PIT_AT,
        stops::MAP_CORNER,
    };
    use KeyCode::*;
    cool_the_plant(game);
    tap(game, KeyO);
    tap(game, KeyV);
    game.wait_until(40., |g| *g.0.world().resource::<Eyes>() == Eyes::Own);
    let at = MAP_CORNER.as_vec2() + PIT_AT;
    let vessel = at - Vec2::splat(3.5);
    let landing = at + Vec2::new(3.5, -0.5);
    for i in 0..228 {
        let elapsed = ((i as f32 - 56.) / 48.).clamp(0., 1.);
        let wanted = match i {
            0..=50 => in_space(vessel, 98.),
            51..=105 => {
                let along = (1. - elapsed / 0.59).max(0.);
                let up = ((1. - elapsed) / 0.66).min(1.);
                in_space(landing + Vec2::X * (4.5 * along), 33. + 52. * up)
            }
            _ => {
                let world = game.0.world_mut();
                let mut actors = world.query::<(&Stranger, &Pos)>();
                let boss = actors.iter(world).find(|(s, _)| s.is_facility_guardian());
                in_space(boss.map_or(landing, |(_, pos)| pos.tile), 29.)
            }
        };
        let world = game.0.world_mut();
        let pan = world.resource::<Gaze>().pan_toward(wanted);
        world.write_message(pan);
        if i >= 28 && (i - 28) % stride == 0 {
            take_picture(&mut game.0, format!("helmet-{:03}", i - 28));
        }
        match i {
            56 => game.keys().press(KeyE),
            110 => {
                assert!(game.run().carries_the_core());
                game.keys().release(KeyE);
                game.buttons().press(MouseButton::Right);
            }
            112 => {
                game.buttons().release(MouseButton::Right);
                game.keys().press(KeyS);
            }
            130 => game.keys().release(KeyS),
            150 => game.buttons().press(MouseButton::Left),
            200 => game.buttons().release(MouseButton::Left),
            _ => {}
        }
        game.frame();
    }
    assert_eq!(*game.0.world().resource::<Eyes>(), Eyes::Own);
    assert!(!game.run().carries_the_core());
}

/// Take the core, and win with the guns of the tour and both pumps. `EYES=1` sees it through one's own eyes.
fn duel(game: Game, stride: usize) {
    /// Pictures from one thought to the next.
    const EVERY: usize = 2;
    let mut bot = patrol::before_the_custodian(game, 2);
    let has_eyes = from_env("EYES").is_some();
    if has_eyes {
        tap(&mut bot.game, KeyCode::KeyV);
        advance(&mut bot.game, 20);
    }
    let mut mind = patrol::Defence::default();
    for i in 0..EVERY * 1500 {
        if bot.game.run().ending.is_some() {
            break;
        }
        if i % EVERY == 0 {
            mind.think(&mut bot);
        }
        if has_eyes {
            let world = bot.game.0.world_mut();
            let mut foes = world.query::<(&Stranger, &Pos)>();
            let foe = foes.iter(world).find(|(it, _)| it.is_facility_guardian());
            if let Some((_, at)) = foe {
                let pan = in_space(at.tile, at.height + 26.);
                let pan = world.resource::<Gaze>().pan_toward(pan);
                world.write_message(pan);
            }
        }
        if i % stride == 0 {
            take_picture(&mut bot.game.0, format!("duel-{i:04}"));
        }
        bot.game.frame();
    }
    advance(&mut bot.game, 6);
    assert_eq!(bot.game.run().ending, Some(Ending::TookTheCore));
}

fn shoot(name: &str, stride: usize) {
    use KeyCode::*;
    let mut game = Game::whole();
    // Exactly three steps per picture. Lerp and shaders also see 50 ms.
    game.0
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )));
    if name == "duel" {
        duel(game, stride);
        return;
    }
    if matches!(
        name,
        "album"
            | "table"
            | "stops"
            | "streets"
            | "cases"
            | "salvage"
            | "shelters"
            | "coaches"
            | "boarding"
            | "passing"
            | "ambush"
            | "helmet"
            | "workshop"
            | "home"
            | "marks"
            | "plant"
            | "departure"
            | "roads"
            | "maps"
            | "eyes"
    ) {
        match name {
            "album" => book(&mut game),
            "table" | "stops" => route_table(&mut game, name),
            "helmet" => helmet(&mut game, stride),
            "shelters" => workshops(&mut game),
            "coaches" => coaches(&mut game),
            "boarding" => boarding(&mut game, stride),
            "passing" => passing(&mut game, stride),
            "ambush" => boarded(&mut game, stride),
            "home" | "marks" => homecoming(&mut game, name, stride),
            "plant" => plant(&mut game),
            "departure" => departure(&mut game),
            "roads" => roads(&mut game),
            "maps" => maps(&mut game),
            "eyes" => eyes(&mut game),
            "workshop" => workshop(&mut game),
            _ => streets(&mut game, name),
        }
        advance(&mut game, 6);
        return;
    }
    let (key, stop, hour, frames) = match name {
        "herd" => (Digit6, Stop::Village, 15.9, 112),
        "pour" => (Digit5, Stop::Halt, 7.7, 112),
        "wind" => (Digit7, Stop::Camp, 15.9, 112),
        "neon" => (Digit8, Stop::Parking, 22., 112),
        "sub" => (Digit9, Stop::IceShelf, 22., 112),
        "arc" => (Digit0, Stop::Laboratory, 22., 112),
        "saw" => (Digit6, Stop::Village, 15.9, 80),
        "mill" => (Digit6, Stop::Village, 15.9, 80),
        "skater" => (Digit8, Stop::Parking, 22., 105),
        "drill" => (Digit9, Stop::IceShelf, 12., 88),
        "core" => (Digit4, Stop::Station, 12., 158),
        _ => panic!("Unknown tour scene {name}"),
    };
    tap(&mut game, key);
    game.get_to(stop, 6.);
    tap(&mut game, KeyO);
    match name {
        "core" => {
            for _ in 0..4 {
                tap(&mut game, Digit4);
            }
        }
        "saw" => {
            tap(&mut game, KeyB);
            game.get_to(Stop::Sawmill, 6.);
        }
        "mill" | "drill" | "skater" => {
            tap(&mut game, key);
            let second = match name {
                "mill" => Stop::Glasshouse,
                "drill" => Stop::Caravan,
                _ => Stop::Boulevard,
            };
            game.get_to(second, 6.);
            if name != "skater" {
                tap(&mut game, key);
                game.get_to(
                    if name == "mill" {
                        Stop::Timber
                    } else {
                        Stop::DrillCamp
                    },
                    6.,
                );
            }
        }
        _ => tap(&mut game, KeyL),
    }
    game.run().hour = hour;
    advance(&mut game, 18);
    for i in 0..frames {
        if i % stride == 0 {
            take_picture(&mut game.0, format!("{name}-{i:03}"));
        }
        if i == 16 && matches!(name, "skater" | "drill" | "mill" | "core") {
            game.keys().press(KeyE);
        }
        if i == 72 {
            game.keys().release(KeyE);
        }
        game.frame();
    }
    advance(&mut game, 6);
    match name {
        "core" => assert!(game.run().carries_the_core()),
        "skater" | "drill" | "mill" => assert!(game.run().expedition.active),
        _ => {}
    }
}

#[test]
#[ignore = "saves a silent image sequence at 20 fps"]
fn record_tour() {
    let stride: usize = from_env("STRIDE").map_or(1, |s| s.parse().unwrap());
    assert!(stride > 0);
    for name in from_env("SCENES")
        .unwrap_or_else(|| "core".to_string())
        .split(',')
    {
        eprintln!("Recording {name}...");
        shoot(name, stride);
    }
}
