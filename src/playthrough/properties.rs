//! Rules that must hold for many combinations of supplies, skills and keys.

use super::*;
use crate::{
    feed::{Flying, Lands},
    learn::Perk,
    menu::ROWS,
    run::SLOTS,
    stops::{Land, boss_kind},
    wardrobe::Skin,
};
use proptest::{collection::vec, prelude::*, sample::select};

const SUPPLIES: [Loot; 3] = [Loot::Coal, Loot::Wood, Loot::Scrap];

proptest! {
    #[test]
    fn venting_cannot_make_fuel_or_put_the_fire_out(
        ticks in prop_oneof![0..=60u16, 0..=6600u16],
    ) {
        let mut run = Run::new(1, Legacy::default());
        run.finish_recipe(Recipe::Stove);
        let before = f32::from(ticks) * FRAME;
        run.fire = Fire::burning(before);
        run.fire.pressure = 0.8;
        run.vent();
        prop_assert_eq!(run.fire.pressure, 0.0);
        prop_assert_eq!(run.is_burning(), before > 0.0);
        prop_assert!(run.fire.fuel <= before, "{} became {}", before, run.fire.fuel);
    }

    #[test]
    fn rearranging_slots_never_leaves_an_empty_hand(
        moves in vec((prop::option::of(select(&Gun::ALL)), 0..SLOTS), 1..25),
    ) {
        let mut run = Run::new(1, Legacy::default());
        for (gun, slot) in moves {
            let item = if let Some(gun) = gun {
                run.take_gun(gun);
                Item::Gun(gun)
            } else {
                Item::Bar
            };
            run.me.assign(item, slot);
            prop_assert_eq!(run.me.slots[slot], Some(item));
            prop_assert!(run.me.item().is_some(), "slot {} of {:?}", run.me.hand, run.me.slots);
            let slotted = run.me.slots.iter().flatten();
            prop_assert_eq!(slotted.filter(|other| **other == item).count(), 1);
        }
    }

    #[test]
    fn a_reload_belongs_to_the_gun_that_started_it(
        gun in select(&Gun::ALL),
        moving in prop::option::of(select(&Gun::ALL)),
        slot in 0..SLOTS,
    ) {
        let mut run = Run::new(1, Legacy::default());
        if let Some(other) = moving {
            run.take_gun(other);
        }
        run.take_gun(gun);
        run.me.held_mut(gun).unwrap().loaded = 0;
        run.me.rounds = 12;
        run.me.loading = 0.5;
        run.me.assign(moving.map_or(Item::Bar, Item::Gun), slot);
        let same = run.me.item() == Some(Item::Gun(gun));
        prop_assert_eq!(run.me.loading, if same { 0.5 } else { 0.0 });
    }

    #[test]
    fn spending_empties_the_bag_before_the_stores(
        bag in vec(select(&SUPPLIES), 0..=10),
        stores in 0..10u32,
        piece in select(&SUPPLIES),
        attempts in 0..=22u32,
    ) {
        let mut run = Run::new(1, Legacy::default());
        *run.stock(piece).unwrap() = stores;
        let untouched: Vec<_> = bag.iter().copied().filter(|item| *item != piece).collect();
        run.me.bag = bag;
        let carried = run.me.bag.iter().filter(|item| **item == piece).count() as u32;
        let taken = (0..attempts).filter(|_| run.use_up(piece)).count() as u32;
        prop_assert_eq!(taken, attempts.min(stores + carried));
        prop_assert_eq!(run.stored(piece), stores - taken.saturating_sub(carried));
        prop_assert_eq!(run.holds(piece), stores + carried - taken);
        run.me.bag.retain(|item| *item != piece);
        prop_assert_eq!(run.me.bag, untouched);
    }

    #[test]
    fn a_run_stays_in_a_land_for_a_while_and_then_leads_to_two_others(
        seed in any::<u64>(),
        start in select(&Land::ALL),
        choices in vec((0..4usize, any::<bool>()), 14..24),
    ) {
        let mut run = Run::new(seed, Legacy::default());
        run.begin_in(start);
        let mut seen: Vec<Stop> = Vec::new();
        let mut here = start.first_stop();
        // Ordinary stops of this land in a row.
        let mut stayed = 0;
        for (choice, wins) in choices {
            run.depart(here);
            run.journey = Journey::Docked(here);
            let is_elsewhere = seen.last().is_some_and(|last| last.land() != here.land());
            stayed = if is_elsewhere { 0 } else { stayed } + usize::from(!here.is_siding());
            seen.push(here);
            if let Some(kind) = boss_kind(here).filter(|_| wins) {
                run.bosses_beaten.push(kind);
            }
            run.deal_forks();
            prop_assert!(run.forks.len() <= ROWS);
            prop_assert!(run.forks.iter().all(|fork| fork.stop != here));
            // The station is an extra choice with its own rules.
            let ways: Vec<_> = run.forks.iter()
                .filter(|fork| !fork.pencil && fork.stop != Stop::Station)
                .map(|fork| fork.stop)
                .collect();
            let is_new = |stop: &Stop| !seen.contains(stop);
            let new_here = Stop::ROUTE.into_iter()
                .filter(|stop| *stop != Stop::Station && stop.land() == here.land() && is_new(stop))
                .count();
            if new_here > 0 && stayed < 3 && !here.is_siding() {
                prop_assert_eq!(ways.len(), new_here.min(2));
                prop_assert!(ways.iter().all(|stop| stop.land() == here.land() && is_new(stop)));
            } else {
                prop_assert_eq!(ways.len(), 2);
                prop_assert!(ways.iter().all(|stop| stop.land() != here.land()));
                prop_assert_ne!(ways[0].land(), ways[1].land());
                let unseen = |land: &Land| seen.iter().all(|stop| stop.land() != *land);
                let new_lands = Land::ALL.iter().filter(|land| unseen(land)).count();
                let offered = ways.iter().filter(|stop| unseen(&stop.land())).count();
                prop_assert_eq!(offered, new_lands.min(2));
            }
            // One boss at a time, from the second stop of a land on, and none that has fallen.
            let mut of_the_land: Vec<Stop> = seen.iter().copied()
                .filter(|stop| stop.land() == here.land() && !stop.is_siding())
                .collect();
            of_the_land.sort_by_key(|stop| *stop as u8);
            of_the_land.dedup();
            let is_left = Stop::ALL.into_iter().any(|stop| {
                stop != here && stop.land() == here.land()
                    && boss_kind(stop).is_some_and(|kind| !run.bosses_beaten.contains(&kind))
            });
            let bosses: Vec<_> = run.forks.iter().filter(|fork| fork.pencil).collect();
            prop_assert_eq!(bosses.len(), usize::from(of_the_land.len() >= 2 && is_left));
            for boss in bosses {
                prop_assert_eq!(boss.stop.land(), here.land());
                let kind = boss_kind(boss.stop).unwrap();
                prop_assert!(!run.bosses_beaten.contains(&kind));
            }
            let roads: Vec<_> = run.forks.iter()
                .map(|fork| fork.stop)
                .filter(|stop| *stop != Stop::Station)
                .collect();
            here = roads[choice % roads.len()];
        }
    }
}

/// The title takes the seed and the outfits from the clock, so both are fixed here.
fn round(players: usize) -> Game {
    let mut game = Game::with_so_many(players);
    let mut run = game.run();
    run.rng.seed(7);
    run.driver = Skin::Drifter;
    run.seat(std::array::from_fn(|who| {
        (who < players).then_some(Skin::ALL[who])
    }));
    game.tap(KeyCode::Digit2);
    game.wait_until(2.0, |game| game.is_in_control());
    for seat in 0..players {
        game.sit(seat);
        game.skip_lessons();
    }
    game.sit(0);
    game
}

// These cases run whole frames, with hands, stores and pieces in the air.
proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn throwing_together_is_the_same_as_throwing_one_by_one(
        crew in vec((0..=2usize, vec(select(&SUPPLIES), 0..=4)), 2..=SEATS),
        fuel in 0..=50u8,
        coal in 0..=4u32,
        wood in 0..=4u32,
    ) {
        let mut game = round(crew.len());
        let stove = game.run().stove().tile;
        let mut one_by_one = Run::new(1, Legacy::default());
        one_by_one.fire = Fire::burning(f32::from(fuel));
        (one_by_one.coal, one_by_one.wood) = (coal, wood);
        game.run().fire = one_by_one.fire.clone();
        (game.run().coal, game.run().wood) = (coal, wood);
        let mut bags = Vec::new();
        for (seat, (skill, bag)) in crew.into_iter().enumerate() {
            one_by_one.me.perks = vec![Perk::Stoker; skill];
            one_by_one.me.bag = bag;
            game.sit(seat);
            game.run().me.perks = one_by_one.me.perks.clone();
            game.run().me.bag = one_by_one.me.bag.clone();
            game.put(Vec2::new(1.5, 1.8), FLOOR, true);
            game.aim(stove);
            game.keys().press(KeyCode::KeyE);
            if one_by_one.can_stoke()
                && let Some(kind) = [Loot::Coal, Loot::Wood].into_iter().find(|kind| one_by_one.use_up(*kind))
            {
                one_by_one.stoke(kind, one_by_one.fuel_from(kind));
            }
            bags.push(std::mem::take(&mut one_by_one.me.bag));
        }
        game.frame();
        for (seat, bag) in bags.into_iter().enumerate() {
            game.sit(seat);
            game.keys().release(KeyCode::KeyE);
            prop_assert_eq!(&game.run().me.bag, &bag, "seat {}", seat);
        }
        // It burns a little as the pieces fly.
        game.wait(0.25);
        let run = game.run();
        prop_assert_eq!((run.coal, run.wood), (one_by_one.coal, one_by_one.wood));
        prop_assert!((run.fire.fuel - one_by_one.fire.fuel).abs() < 0.5);
        prop_assert_eq!(run.tally.coal_burnt, one_by_one.tally.coal_burnt);
    }
}

#[test]
fn changing_the_plan_returns_even_the_piece_in_midair() {
    for old in [Recipe::Scattergun, Recipe::Drum] {
        for supplies in [(0, 1), (1, 0)] {
            for wait in 0..=3 {
                let mut game = round(1);
                game.win_cars(3);
                let mut run = game.run();
                run.lay_out(old);
                (run.wood, run.scrap) = supplies;
                game.stand_at(Kind::Stand);
                game.hold(KeyCode::KeyE, FRAME);
                let run = game.run();
                assert_eq!((run.wood, run.scrap), (0, 0));
                for _ in 0..wait {
                    game.frame();
                }
                // With the only piece in the air, the next press opens the page.
                game.hold(KeyCode::KeyE, FRAME);
                let next = Recipe::Barrel;
                game.take_row(Page::Station(Kind::Stand), Entry::Wish(Wish::Make(next)));
                game.wait(0.3);
                let run = game.run();
                let job = run.job(Kind::Stand).unwrap();
                assert_eq!((job.recipe, job.paid), (next, Cost::default()));
                assert_eq!((run.wood, run.scrap), supplies, "{old:?}, {wait} frames");
            }
        }
    }
}

#[test]
fn a_coal_keeps_its_heat_when_the_stoker_leaves() {
    let mut game = round(2);
    game.run().fire = Fire::burning(5.0);
    game.sit(1);
    game.run().me.perks = vec![Perk::Stoker; 2];
    let stove = game.run().stove().tile;
    let expected = 5.0 + game.run().fuel_in_a_coal();
    let before = game.run().coal;
    game.put(Vec2::new(1.5, 1.8), FLOOR, true);
    game.aim(stove);
    game.hold(KeyCode::KeyE, FRAME);
    assert_eq!(game.run().coal, before - 1);
    game.sit(0);
    crate::see_off(game.0.world_mut(), 1);
    game.wait(0.25);
    let run = game.run();
    assert_eq!(run.tally.coal_burnt, 1);
    assert!(
        (run.fire.fuel - expected).abs() < 0.5,
        "expected {expected}, got {}",
        run.fire.fuel
    );
}

#[test]
fn finishing_one_plan_cannot_make_its_replacement_for_free() {
    let mut game = round(2);
    let bench = game.stand_at(Kind::Workbench);
    game.click(bench);
    // The first player is still looking at the page when the second puts the last piece into theirs.
    game.sit(1);
    let mut run = game.run();
    run.lay_out(Recipe::Edge);
    let job = run.me.job_mut(Kind::Workbench).as_mut().unwrap();
    job.paid = job.recipe.cost();
    job.paid.wood -= 1;
    let bench = game.stand_at(Kind::Workbench);
    game.click(bench);
    game.wait_until(0.5, |game| {
        !game.0.world().resource::<crate::feed::Done>().0.is_empty()
    });
    game.sit(0);
    let flares = |game: &mut Game| game.run().people().map(|person| person.flares).sum::<u32>();
    let before = flares(&mut game);
    game.take_row(
        Page::Station(Kind::Workbench),
        Entry::Wish(Wish::Make(Recipe::Flares)),
    );
    game.wait(1.0);
    assert_eq!(
        flares(&mut game),
        before,
        "the flares cost pieces of their own"
    );
    let job = game.run().job(Kind::Workbench).unwrap();
    assert_eq!(job.recipe, Recipe::Flares);
    assert_eq!(job.paid, Cost::default());
}

#[test]
fn the_last_seat_can_still_throw_after_the_middle_one_leaves() {
    let mut game = round(3);
    crate::see_off(game.0.world_mut(), 1);
    game.run().fire = Fire::burning(5.0);
    game.sit(2);
    let stove = game.run().stove().tile;
    game.put(Vec2::new(1.5, 1.8), FLOOR, true);
    game.aim(stove);
    game.hold(KeyCode::KeyE, FRAME);
    game.wait(0.25);
    assert_eq!(game.run().tally.coal_burnt, 1);
}

#[test]
fn two_coals_from_the_same_place_burn_the_same_on_both_computers() {
    // The entities come out of a query in the order of their spawning here.
    let after_landing = |throwers: [usize; 2]| {
        let mut game = round(2);
        // A partly burnt coal leaves a fraction that shows in which order the two were added.
        game.run().fire = Fire::burning((0..423).fold(15.0, |fuel, _| fuel - FRAME));
        let from = Pos::at(Vec2::new(1.5, 1.8), FLOOR);
        let to = Pos::at(game.run().stove().tile, FLOOR);
        let world = game.0.world_mut();
        for who in throwers {
            let fuel = [15.0, 27.0][who];
            let flying = Flying {
                loot: Loot::Coal,
                from,
                to,
                at: 1.0,
                seconds: 1.0,
                lands: Lands::InTheFire { fuel },
                pitch: 0.0,
                heat: 0.0,
                by: Some(who),
            };
            world.spawn((from, flying));
        }
        world.run_system_cached(crate::feed::fly).unwrap();
        game.run().fire.fuel
    };
    assert_eq!(after_landing([0, 1]), after_landing([1, 0]));
}

/// This one stands at a bench and throws in what it takes for this, from here on.
fn begin_to_make(game: &mut Game, who: usize, recipe: Recipe) {
    game.sit(who);
    game.run().lay_out(recipe);
    game.stand_at(recipe.bench());
    game.keys().press(KeyCode::KeyE);
}

/// So that only the last piece is missing.
fn nearly_pay(game: &mut Game, who: usize) {
    game.sit(who);
    let jobs = &mut game.run().me.jobs;
    let job = jobs.iter_mut().flatten().next().unwrap();
    job.paid = job.recipe.cost();
    job.paid.scrap -= 1;
}

#[test]
fn a_gun_is_only_for_whoever_makes_it_and_the_crew_pays_once() {
    let gun = Recipe::Scattergun;
    let mut game = round(2);
    game.win_cars(3);
    let cost = gun.cost();
    let mut run = game.run();
    (run.wood, run.scrap) = (cost.wood, cost.scrap + 3);
    let rounds = run.people().map(|it| it.rounds).collect::<Vec<_>>();
    // The other one stands at the same bench with the key down and has nothing laid out there.
    game.sit(0);
    game.stand_at(Kind::Stand);
    game.keys().press(KeyCode::KeyE);
    begin_to_make(&mut game, 1, gun);
    game.wait(5.0);
    let run = game.run();
    let has = |who| run.person(who).unwrap().has_made(gun);
    assert_eq!([0, 1].map(has), [false, true]);
    let guns = &run.person(1).unwrap().guns;
    assert_eq!(
        guns.iter().filter(|it| it.gun == Gun::Scattergun).count(),
        1
    );
    assert_eq!((run.wood, run.scrap), (0, 3));
    assert_eq!(run.person(0).unwrap().rounds, rounds[0]);
    assert!(run.person(1).unwrap().rounds > rounds[1]);
}

/// There is enough for one gun, and both of them throw it into their own.
#[test]
fn two_at_the_same_bench_never_pay_for_each_other() {
    let gun = Recipe::Scattergun;
    let mut game = round(2);
    game.win_cars(3);
    let cost = gun.cost();
    (game.run().wood, game.run().scrap) = (cost.wood, cost.scrap);
    (0..2).for_each(|who| begin_to_make(&mut game, who, gun));
    game.wait(5.0);
    let run = game.run();
    assert_eq!((run.wood, run.scrap), (0, 0));
    let paid = [0, 1].map(|who| run.person(who).unwrap().job(Kind::Stand).unwrap().paid);
    assert_eq!(paid[0].wood + paid[1].wood, cost.wood);
    assert_eq!(paid[0].scrap + paid[1].scrap, cost.scrap);
    // One of them gives way, and the other one can finish.
    game.sit(0);
    game.keys().release(KeyCode::KeyE);
    game.run().lay_out(Recipe::Drum);
    game.wait(5.0);
    let run = game.run();
    let has = |who| run.person(who).unwrap().has_made(gun);
    assert_eq!([0, 1].map(has), [false, true]);
    assert_eq!((run.wood, run.scrap), (0, 0));
}

#[test]
fn whoever_leaves_at_the_bench_leaves_the_pieces_and_no_gun() {
    let gun = Recipe::Scattergun;
    let cost = gun.cost();
    let mut seen = [false; 2];
    // The last piece flies, everything holds still, and the gun jumps into the hands.
    for frames in [1, 6, 12, 15, 25, 38, 60] {
        let mut game = round(2);
        game.win_cars(3);
        (game.run().wood, game.run().scrap) = (0, 1);
        game.sit(0);
        game.stand_at(Kind::Stand);
        let before = game.run().me.rounds;
        begin_to_make(&mut game, 1, gun);
        nearly_pay(&mut game, 1);
        (0..frames).for_each(|_| game.frame());
        let had_it = game.run().person(1).unwrap().has_made(gun);
        seen[usize::from(had_it)] = true;
        game.sit(0);
        crate::see_off(game.0.world_mut(), 1);
        game.wait(1.0);
        let run = game.run();
        let left = if had_it {
            (0, 0)
        } else {
            (cost.wood, cost.scrap)
        };
        assert_eq!((run.wood, run.scrap), left, "after {frames} frames");
        assert!(!run.has_made(gun), "after {frames} frames");
        assert_eq!(run.me.rounds, before);
    }
    assert_eq!(seen, [true; 2]);
}

#[test]
fn two_boilers_at_once_cost_the_crew_only_one() {
    let mut game = round(2);
    game.win_cars(CARS);
    (game.run().wood, game.run().scrap) = (0, 2);
    for who in 0..2 {
        begin_to_make(&mut game, who, Recipe::Stove);
        nearly_pay(&mut game, who);
    }
    game.wait(2.0);
    let run = game.run();
    assert!(run.people().all(|it| it.has_made(Recipe::Stove)));
    let cost = Recipe::Stove.cost();
    assert_eq!((run.wood, run.scrap), (cost.wood, cost.scrap));
}

#[test]
fn a_watchdog_only_takes_from_and_earns_for_whoever_placed_it() {
    let mut game = round(2);
    game.sit(1);
    let mut run = game.run();
    let cost = Kind::Watchdog.make().cost;
    run.place(Kind::Watchdog, Place::new(0, 1), cost);
    run.for_each(|run| (run.me.rounds, run.me.embers) = (50, 0));
    run.me.rounds = 2;
    let level = run.me.level;
    // Both stand at its other end, so whoever comes stays in front of it.
    for who in 0..2 {
        game.sit(who);
        game.put(Vec2::new(1.5, 9.0), FLOOR, true);
    }
    let left = |game: &mut Game| {
        let run = game.run();
        [0, 1].map(|who| run.person(who).map(|it| it.rounds))
    };
    let send = |game: &mut Game, health: f32| {
        let mut other = new_stranger(Breed::Walker, true).stare(60.0);
        other.set_health(health);
        game.send(other, Vec2::new(1.5, 5.0), FLOOR);
    };
    send(&mut game, 0.5);
    game.wait(2.0);
    assert_eq!(left(&mut game), [Some(50), Some(1)]);
    // The other one picks up what it has left.
    game.sit(0);
    game.put(Vec2::new(1.5, 5.5), FLOOR, true);
    game.wait(1.5);
    game.put(Vec2::new(1.5, 9.0), FLOOR, true);
    let embers = [0, 1].map(|who| {
        let run = game.run();
        let person = run.person(who).unwrap();
        (person.level > level, person.embers)
    });
    assert_eq!(embers[0], (false, 0), "it was not theirs");
    assert!(embers[1] > (false, 0));
    send(&mut game, 1000.0);
    game.wait(2.0);
    assert_eq!(
        left(&mut game),
        [Some(50), Some(0)],
        "and then it is silent"
    );
    game.sit(1);
    let dog = Kind::Watchdog;
    game.run().place(dog, Place::new(0, 8), Cost::default());
    game.sit(0);
    crate::see_off(game.0.world_mut(), 1);
    game.wait(1.0);
    assert_eq!(left(&mut game), [Some(50), None]);
    let run = game.run();
    let dogs = run.belongings.iter().filter(|it| it.kind == dog);
    let builders: Vec<_> = dogs.map(|it| it.builder).collect();
    assert_eq!(builders, [Some(1), Some(0)], "only the plan is taken over");
}
