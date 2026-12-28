//! Record consecutive frames of real play for checking motion and light.
//! No copied save is needed. See docs/performance.md.

use super::*;
use crate::{
    menu::{Menu, MenuKind},
    stops::Land,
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

fn tap(game: &mut Game, key: KeyCode) {
    game.keys().press(key);
    game.frame();
    game.keys().release(key);
    game.frame();
}

/// Take the same walk up to the twenty-one front doors, to catch bad
/// framing, lights far from their fixtures and sprites hidden behind walls.
fn streets(game: &mut Game) {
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
        tap(game, KeyCode::KeyI);
        game.run().hour = [15.9, 22., 12., 7.7][i % 4];
        advance(game, 6);
        take_picture(&mut game.0, format!("street-{}", stamp.key));
        game.frame();
    }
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
        .position(|row| *row == Entry::Wish(Wish::Build(Kind::Appliance(Land::City))))
        .unwrap();
    game.0.world_mut().resource_mut::<Menu>().cursor = index;
    advance(game, 5);
    take_picture(&mut game.0, "workshop-menu".into());
    game.frame();
    tap(game, Escape);
    tap(game, KeyO);
    for (i, land) in [
        Land::City,
        Land::Works,
        Land::Woods,
        Land::Ice,
        Land::Waste,
        Land::Institute,
    ]
    .into_iter()
    .enumerate()
    {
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
    let frames = if name == "marks" { 32 } else { 195 };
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
    let wheel = game.part(Works::Wheel);
    game.put(wheel + Vec2::Y * 1.25, 0., false);
    picture(game, "wheel");
    let gate = game.part(Works::Door(Door::Gate));
    game.put(gate + Vec2::Y * 2.7, 0., false);
    picture(game, "gate");
    tap(game, Digit4);
    picture(game, "inside");
    let engine = game.part(Works::Engine);
    game.put(engine + Vec2::Y * 1.5, 0., false);
    game.run().me.bag.extend([Loot::Coal; 4]);
    picture(game, "cold");
    game.aim(engine);
    game.keys().press(KeyE);
    picture(game, "firing");
    advance(game, 23);
    game.keys().release(KeyE);
    picture(game, "power");
    for i in 0..2 {
        let pump = game.part(Works::Pump(i));
        game.put(pump + Vec2::Y * 1.5, 0., false);
        picture(game, &format!("before-{i}"));
        game.aim(pump);
        game.keys().press(KeyE);
        advance(game, 23);
        game.keys().release(KeyE);
        picture(game, &format!("running-{i}"));
    }
    assert_eq!(game.run().station.cooling(), 2);
    tap(game, Digit4);
    picture(game, "hall");
}

fn shoot(name: &str, stride: usize) {
    use KeyCode::*;
    let mut game = Game::whole();
    // Exactly three steps per picture. Lerp and shaders also see 50 ms.
    game.0
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            50,
        )));
    if matches!(
        name,
        "album" | "streets" | "workshop" | "home" | "marks" | "plant"
    ) {
        match name {
            "album" => book(&mut game),
            "home" | "marks" => homecoming(&mut game, name, stride),
            "plant" => plant(&mut game),
            "workshop" => workshop(&mut game),
            _ => streets(&mut game),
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
