//! Rules that must hold for many combinations of supplies, skills and keys.

use super::*;
use crate::{
    feed::{Flying, Lands},
    learn::Perk,
    run::SLOTS,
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
        run.rounds = 12;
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
    fn routes_offer_new_stops_while_there_are_any(
        seed in any::<u64>(),
        choices in vec(0..=1usize, 14..24),
    ) {
        let mut run = Run::new(seed, Legacy::default());
        let mut seen = Vec::new();
        let mut here = Stop::Halt;
        for choice in choices {
            run.depart(here);
            run.journey = Journey::Docked(here);
            if !seen.contains(&here) {
                seen.push(here);
            }
            run.deal_forks();
            // The station is an extra choice with its own rules.
            let stops: Vec<_> = run.forks.iter()
                .map(|fork| fork.stop)
                .filter(|stop| *stop != Stop::Station)
                .collect();
            prop_assert_eq!(stops.len(), 2);
            prop_assert_ne!(stops[0], stops[1]);
            prop_assert!(!stops.contains(&here));
            let new = stops.iter().filter(|stop| !seen.contains(stop)).count();
            prop_assert_eq!(new, (Stop::ALL.len() - 1 - seen.len()).min(2));
            here = stops[choice];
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
    // The first player is still looking at the page when the second puts in the last piece.
    game.sit(1);
    let mut run = game.run();
    run.lay_out(Recipe::Edge);
    let job = run.job_mut(Kind::Workbench).as_mut().unwrap();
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
