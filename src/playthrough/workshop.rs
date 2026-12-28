//! Try wall patterns through the build page as well as under live
//! boarding, heating, combat and tool rules.

use super::*;

fn hang(run: &mut Run, land: Land, pillar: i32) {
    let kind = Kind::Appliance(land);
    run.kit.unlock(land, 0);
    run.place(kind, Place::new(-1, pillar), kind.make().cost);
}

#[test]
fn the_box_gives_a_wall_pattern_that_can_be_hung_and_filled_from_the_aisle() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    game.put(Vec2::new(1.7, 4.5), FLOOR, true);
    let kind = Kind::Appliance(Land::Works);
    let entry = Entry::Wish(Wish::Build(kind));
    let cost = kind.make().cost;
    assert!(!game.run().entries(Page::Build).contains(&entry));
    let mut run = game.run();
    run.kit.unlock(Land::Works, 0);
    run.scrap = cost.scrap;
    run.wood = cost.wood;
    game.pick(entry);
    assert_eq!(game.player().placing.unwrap().what, What::Plan(kind));
    let here = Place::on_the_wall_near(4.5);
    let wall = here.pos(kind).tile;
    game.shoot(wall);
    assert!(game.player().placing.is_none());
    let thing = game.thing(kind);
    assert_eq!(here, thing.place);
    assert!(thing.place.cells(kind).is_empty());
    assert_eq!(game.run().working_car(Land::Works), None);
    game.work(wall, 1.7);
    game.wait(0.65);
    assert_eq!(game.run().working_car(Land::Works), Some(0));
    assert!(!game.run().entries(Page::Build).contains(&entry));
    let mut run = game.run();
    assert_eq!((run.wood, run.scrap), (0, 0));
    run.stoke(Loot::Wood, 1.);
    assert_eq!(run.scrap, 0);
    run.stoke(Loot::Coal, 1.);
    run.stoke(Loot::Coal, 1.);
    assert_eq!(run.scrap, 1);
    run.expedition = default();
    run.stoke(Loot::Coal, 1.);
    assert_eq!(run.scrap, 2);
}

#[test]
fn the_mittens_warm_one_car_and_need_a_hot_radiator() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    game.put(Vec2::new(2., 6.), FLOOR, true);
    let gain = |game: &mut Game| {
        game.frame();
        let world = game.0.world_mut();
        world.query::<&Exposure>().single(world).unwrap().per_second
    };
    let normal = gain(&mut game);
    assert!(normal > 0.);
    hang(&mut game.run(), Land::Woods, 1);
    let id = game.thing(Kind::Appliance(Land::Woods)).id;
    assert_eq!(gain(&mut game), normal * 1.5);
    game.run().belonging_mut(id).unwrap().is_lifted = true;
    assert_eq!(gain(&mut game), normal);
    let mut run = game.run();
    let rack = run.belonging_mut(id).unwrap();
    rack.is_lifted = false;
    rack.place = Place::new(-1, 5);
    assert_eq!(run.working_car(Land::Woods), None);
    run.cars_open = 2;
    run.heating[1] = true;
    run.ice[1] = 0.;
    assert_eq!(run.working_car(Land::Woods), Some(1));
    assert_eq!(gain(&mut game), normal);
    game.put(Vec2::new(2., 16.), FLOOR, true);
    assert_eq!(gain(&mut game), normal * 1.5);
}

#[test]
fn the_launch_coil_readies_a_dash_on_the_way_out_of_its_own_door() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    hang(&mut game.run(), Land::City, 1);
    for car in [1, 0] {
        game.put(Vec2::new(3.35, car_start(car) + 7.5), FLOOR, true);
        let world = game.0.world_mut();
        world
            .query::<&mut Player>()
            .single_mut(world)
            .unwrap()
            .rests = 1.;
        game.hold_only(&[KeyCode::KeyD, KeyCode::KeyS]);
        game.wait_until(0.5, |game| !game.player().aboard);
        game.hold_only(&[]);
        game.frame();
        assert_eq!(game.player().rests == 0., car == 0);
    }
}

#[test]
fn brine_flows_through_the_boards_in_one_car_and_stays_out_of_the_snow() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    hang(&mut game.run(), Land::Ice, 1);
    for (x, y, aboard) in [(1.5, 5., true), (2., 12., true), (5., 5., false)] {
        let other = new_stranger(Breed::Walker, aboard).stare(12.);
        game.send(other, Vec2::new(x, y), if aboard { FLOOR } else { 0. });
    }
    game.frame();
    let world = game.0.world_mut();
    let mut slow = Vec::new();
    for (s, p) in world.query::<(&Stranger, &Pos)>().iter(world) {
        if s.walk_speed(1.) < 1. {
            slow.push((s.aboard, car_at(p.tile.y)));
        }
    }
    assert_eq!(slow, vec![(true, 0)]);
}

#[test]
fn the_charger_waits_for_a_live_tool_to_finish_and_only_supplies_one_refill() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    hang(&mut game.run(), Land::City, 1);
    hang(&mut game.run(), Land::Institute, 3);
    game.tap(KeyCode::KeyX);
    assert_eq!(game.run().kit.chosen(0), Some(Land::City));
    let ashore = Vec2::new(6.5, 7.5);
    game.put(ashore, 0., false);
    game.tap(KeyCode::KeyC);
    assert_eq!(game.run().expedition.field.active(0), Some(Land::City));
    game.put(Vec2::new(2., 6.), FLOOR, true);
    game.wait(0.2);
    assert!(!game.run().expedition.field.ready(0));
    game.wait(6.);
    assert!(game.run().expedition.field.ready(0));
    game.put(ashore, 0., false);
    game.tap(KeyCode::KeyC);
    game.put(Vec2::new(2., 6.), FLOOR, true);
    game.wait(6.5);
    assert!(!game.run().expedition.field.ready(0));
}

#[test]
fn the_solo_workshop_gives_the_plans_without_filling_any_pillars() {
    let mut game = Game::begin(KeyCode::Digit6);
    game.get_to(Stop::Village, 6.);
    game.wait(0.1);
    game.tap(KeyCode::KeyU);
    assert!(game.player().aboard);
    assert!(!game.run().me.is_out);
    let at = game.place();
    let ground = game.0.world().resource::<Ground>();
    assert!(
        Ground::body_cells(at)
            .into_iter()
            .all(|cell| ground.is_open(cell, true))
    );
    for land in Land::ALL {
        let run = game.run();
        let kind = Kind::Appliance(land);
        let wish = Wish::Build(kind);
        assert!(run.entries(Page::Build).contains(&Entry::Wish(wish)));
        assert!(wish.is_affordable(&run));
        assert!(!run.has_built(kind));
    }
    assert!(game.run().is_heated(1));
    let cars = game.run().cars_open;
    game.tap(KeyCode::KeyU);
    assert_eq!(game.run().cars_open, cars);
}

#[test]
fn the_build_cursor_walks_down_the_names_and_across_all_six_wall_patterns() {
    let mut game = Game::begin(KeyCode::Digit5);
    game.get_to(Stop::Halt, 6.);
    game.wait(0.1);
    game.tap(KeyCode::KeyU);
    game.aim(Vec2::splat(22.));
    game.tap(KeyCode::KeyQ);
    assert_eq!(game.open_page(), Some(MenuKind::Build));
    let entries = game.run().entries(Page::Build);
    let cursor = |game: &Game| game.0.world().resource::<Menu>().cursor;
    let first = entries
        .iter()
        .position(|row| row.group() == crate::goal::Group::Wall)
        .unwrap();
    assert!(first >= 2);
    for index in 0..first {
        assert_eq!(cursor(&game), index);
        game.tap(KeyCode::KeyS);
    }
    for i in 0..6 {
        assert_eq!(cursor(&game), first + i);
        if i < 5 {
            game.tap(KeyCode::KeyD);
        }
    }
    game.tap(KeyCode::KeyW);
    assert_eq!(cursor(&game), first - 1);
    game.tap(KeyCode::KeyS);
    game.tap(KeyCode::Enter);
    let Some(What::Plan(kind)) = game.player().placing.map(|placing| placing.what) else {
        panic!("no blueprint")
    };
    assert_eq!(entries[first], Entry::Wish(Wish::Build(kind)));
}

#[test]
fn the_first_piece_after_hanging_a_plan_goes_in_the_machine_beside_the_shelves() {
    use crate::upgrades::Upgrade;
    let mut game = Game::begin(KeyCode::Digit6);
    game.get_to(Stop::Village, 6.);
    game.wait(0.1);
    game.tap(KeyCode::KeyU);
    let kind = Kind::Appliance(Land::City);
    let cost = kind.make().cost;
    let before = {
        let run = game.run();
        (run.wood, run.scrap)
    };
    let shelf = Upgrade::Shelves.place(1).tile;
    // The pointer is over the drawing of the shelves. The preview
    // snaps about one tile to the nearest post.
    let at = shelf - Vec2::Y * 0.16;
    game.pick(Entry::Wish(Wish::Build(kind)));
    game.shoot(at);
    game.frame();
    assert_eq!(game.target_action(), Some(Action::Plan));
    game.hold(KeyCode::KeyE, 2.);
    game.wait(0.65);
    let run = game.run();
    assert_eq!(run.working_car(Land::City), Some(0));
    assert_eq!(before, (run.wood + cost.wood, run.scrap + cost.scrap));
    assert_eq!(run.level_of(Upgrade::Shelves), 0);
    game.aim(shelf);
    game.frame();
    assert_eq!(
        game.target_action(),
        Some(Action::Upgrade(Upgrade::Shelves))
    );
}
