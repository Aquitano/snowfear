//! What somebody builds onto the train itself, paid with the keys, and what it is good for.

use super::*;
use crate::sound::{Cue, CueAt};
use crate::upgrades::{LEVELS, Upgrade};

impl Game {
    /// As if this had been built long ago.
    fn upgrade(&mut self, upgrade: Upgrade, level: u8) {
        self.run().upgrade_level[upgrade as usize] = level;
        self.wait(0.1);
    }

    /// Stands where the pieces for this level go in, with the pointer on it.
    fn stand_before(&mut self, upgrade: Upgrade, level: u8) {
        let at = upgrade.place(level).tile;
        match upgrade {
            Upgrade::Wheels => self.put(at + Vec2::new(0.7, 0.3), 0.0, false),
            _ => self.put(Vec2::new(1.5, at.y), FLOOR, true),
        }
        self.aim(at);
        self.frame();
    }
}

#[test]
fn each_upgrade_is_paid_with_the_key_and_the_key_stops_with_it() {
    let mut game = Game::at_the_halt();
    game.win_cars(2);
    game.run().tries.is_unhurt = true;
    for upgrade in Upgrade::ALL {
        for level in 1..=LEVELS {
            game.clear_the_deck();
            // The next drawing comes a moment after the last bang.
            game.wait(4.5);
            game.skip_lessons();
            let next = game.run().next_level(upgrade).unwrap();
            let (cost, _) = game.run().project(next).unwrap();
            let mut run = game.run();
            run.fire.fuel = 50.0;
            // More than it takes, so that nothing but the last piece ends it.
            (run.wood, run.scrap) = (cost.wood + 30, cost.scrap + 30);
            game.stand_before(upgrade, level);
            assert_eq!(game.target_action(), Some(Action::Upgrade(upgrade)));
            game.keys().press(KeyCode::KeyE);
            game.wait_until(20.0, |game| {
                game.skip_lessons();
                game.run().level_of(upgrade) == level
            });
            game.wait(6.0);
            game.keys().release(KeyCode::KeyE);
            game.frame();
            let run = game.run();
            assert_eq!((run.wood, run.scrap), (30, 30), "{upgrade:?} {level}");
            // What it throws off falls where the one who built it can take it.
            let world = game.0.world_mut();
            let mut drops = world.query::<&crate::loot::Drop>();
            let is_left = drops.iter(world).any(|it| it.loot == Loot::Ember);
            assert!(upgrade != Upgrade::Wheels || !is_left, "level {level}");
        }
        assert_eq!(game.run().next_level(upgrade), None);
        game.wait(4.5);
        let world = game.0.world_mut();
        let mut places = world.query::<&Action>();
        assert!(places.iter(world).all(|it| *it != Action::Upgrade(upgrade)));
    }
}

#[test]
fn better_wheels_make_a_ride_at_full_steam_shorter_and_no_other() {
    let ride = |notch: Notch, level: u8| {
        let mut game = Game::at_the_halt();
        game.upgrade(Upgrade::Wheels, level);
        let mut run = game.run();
        run.trips = 0;
        run.fire = Fire::burning(200.0);
        run.fire.notch = notch;
        run.depart(Stop::Post);
        let mut frames = 0;
        while !game.run().is_docked() {
            game.run().fire.pressure = 0.0;
            game.run().fire.fuel = 50.0;
            game.frame();
            frames += 1;
        }
        frames as f32 * FRAME
    };
    let [slow, faster, fastest] = [0, 1, 2].map(|level| ride(Notch::Full, level));
    assert!(
        slow > faster + 0.5 && faster > fastest + 0.5,
        "{slow} {faster} {fastest}"
    );
    let [before, after] = [0, 2].map(|level| ride(Notch::Normal, level));
    assert_eq!(before, after);
}

/// Seconds that somebody at a window takes to get in.
fn climbs_in_after(level: u8) -> f32 {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    game.upgrade(Upgrade::Armour, level);
    game.run().visitors.near = Near::AtTheWindows;
    game.put(Vec2::new(2.0, 2.4), FLOOR, true);
    let patience = game.run().knocks_until_it_breaks();
    let world = game.0.world_mut();
    let creatures = read_creatures();
    let face = Face::climbs(Breed::Walker, WINDOWS[2], false, patience);
    spawn_face(&mut world.commands(), &Art::blank(), &creatures, face);
    world.flush();
    let mut sounds = Vec::new();
    let mut frames = 0;
    while game.strangers_aboard().is_empty() {
        game.run().visitors.near = Near::AtTheWindows;
        game.frame();
        frames += 1;
        let cues = game.0.world().resource::<Messages<CueAt>>();
        for cue in cues.iter_current_update_messages() {
            if cue.tile == Vec2::new(0.0, WINDOWS[2])
                && matches!(
                    cue.cue,
                    Cue::Knocks | Cue::ScrapesGlass | Cue::FrameRattles | Cue::GlassBreaks
                )
            {
                sounds.push((cue.cue, frames));
            }
        }
        assert!(frames < 60 * 20, "it never gets in");
    }
    let mut expected = vec![Cue::Knocks; patience as usize - 1];
    expected.insert(1, Cue::ScrapesGlass);
    expected.extend([Cue::FrameRattles, Cue::GlassBreaks]);
    assert_eq!(
        sounds.iter().map(|&(cue, _)| cue).collect::<Vec<_>>(),
        expected
    );
    let (_, rattle) = sounds[sounds.len() - 2];
    assert!((frames - rattle) as f32 * FRAME >= 0.7);
    frames as f32 * FRAME
}

#[test]
fn bars_hold_a_window_for_some_blows_longer() {
    let [bare, barred] = [0, 1].map(climbs_in_after);
    assert!(
        (5.0..6.5).contains(&bare) && barred > bare + 2.0,
        "{bare} {barred}"
    );
}

#[test]
fn a_found_thing_stands_on_a_shelf_and_leaves_the_floor_free() {
    let mut game = Game::at_the_halt();
    game.put(Vec2::new(1.5, 4.5), FLOOR, true);
    let on_the_wall = Vec2::new(-1.1, WINDOWS[1] - 1.5);
    let puts = |game: &mut Game, kind: Kind| {
        game.run().unpacked = vec![kind];
        game.pick(Entry::Found(kind));
        game.click(on_the_wall);
        assert!(game.player().placing.is_none());
        game.thing(kind)
    };
    let boots = puts(&mut game, Kind::Boots);
    assert!(!boots.place.is_on_a_shelf(), "there is none yet");
    game.upgrade(Upgrade::Shelves, 1);
    let cactus = puts(&mut game, Kind::Cactus);
    assert!(cactus.place.is_on_a_shelf());
    let floor = Vec2::new(0.5, cactus.tile().y).floor().as_ivec2();
    let ground = game.0.world().resource::<Ground>();
    assert!(ground.is_open(floor, true), "somebody can stand under it");
    // One board holds one thing, and the next one is not far.
    let radio = puts(&mut game, Kind::Radio);
    assert!(radio.place.is_on_a_shelf() && radio.place != cactus.place);
    // It comes down again like anything else.
    game.aim(cactus.tile());
    game.frame();
    game.tap(KeyCode::KeyQ);
    assert!(game.thing(Kind::Cactus).is_lifted);
    game.click(Vec2::new(2.5, 4.5));
    assert!(!game.thing(Kind::Cactus).place.is_on_a_shelf());
}

#[test]
fn an_open_window_is_shut_before_its_drawing_takes_anything() {
    let mut game = Game::later_on();
    let drawn = [Upgrade::Armour, Upgrade::Shelves].map(|it| it.place(1).tile.y);
    let mut seen = Vec::new();
    // The wind picks any window, and 40 tries missed one of the two now and then.
    for _ in 0..400 {
        let mut run = game.run();
        (run.wood, run.scrap, run.fire.fuel) = (30, 30, 50.0);
        run.tries.wants_window = true;
        game.wait_until(2.0, |game| game.run().is_draughty);
        let window = game.fixture(Action::Window);
        if !drawn.contains(&window.y) {
            game.run().is_draughty = false;
            game.wait(0.1);
            continue;
        }
        seen.push(window.y);
        game.put(Vec2::new(1.3, window.y), FLOOR, true);
        game.work(window, 1.5);
        let run = game.run();
        assert!(!run.is_draughty);
        assert_eq!((run.wood, run.scrap), (30, 30));
        if drawn.iter().all(|it| seen.contains(it)) {
            return;
        }
    }
    panic!("the wind never came to both: {seen:?}");
}
