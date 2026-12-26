//! Run with `cargo test --locked properties`. Proptest saves the original seed,
//! so we also keep the smallest known failures as ordinary tests.

use super::*;
use crate::{feed::Flying, learn::Perk, run::SLOTS, wardrobe::Skin};
use proptest::{collection::vec, prelude::*, sample::select, test_runner::TestCaseResult};

mod quick {
    use super::*;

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
            // Venting costs five seconds, but the last second is protected.
            let expected = before.min((before - 5.0).max(1.0));
            prop_assert_eq!(run.fire.fuel, expected);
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
                for (at, placed) in run.me.slots.iter().enumerate() {
                    prop_assert!(placed.is_none() || !run.me.slots[..at].contains(placed));
                }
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
            prop_assert_eq!(run.me.item(), Some(Item::Gun(gun)));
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
            let rest: Vec<_> = run.me.bag.iter().copied().filter(|item| *item != piece).collect();
            prop_assert_eq!(rest, untouched);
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
}

#[test]
fn venting_leaves_the_last_tick_alone() {
    let mut run = Run::new(1, Legacy::default());
    run.fire = Fire::burning(FRAME);
    run.fire.pressure = 0.8;
    run.vent();
    assert_eq!(run.fire.pressure, 0.0);
    assert_eq!(run.fire.fuel, FRAME);
}

#[test]
fn moving_the_bar_to_an_empty_slot_keeps_it_equipped() {
    let mut run = Run::new(1, Legacy::default());
    run.me.assign(Item::Bar, 1);
    assert_eq!(run.me.hand, 1);
    assert_eq!(run.me.item(), Some(Item::Bar));
}

#[test]
fn swapping_the_longarm_for_the_bar_cancels_the_reload() {
    let mut run = Run::new(1, Legacy::default());
    run.take_gun(Gun::Longarm);
    run.me.held_mut(Gun::Longarm).unwrap().loaded = 0;
    run.me.loading = 0.5;
    run.me.assign(Item::Gun(Gun::Longarm), 0);
    assert_eq!(run.me.item(), Some(Item::Bar));
    assert_eq!(run.me.loading, 0.0);
}

/// The title normally chooses a seed and an outfit from the clock. Freeze both
/// after adding the extra seats so the same inputs always get the same round.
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

fn at_stove(game: &mut Game, seat: usize, stoker: usize) {
    game.sit(seat);
    game.run().me.perks = vec![Perk::Stoker; stoker];
    let stove = game.run().stove().tile;
    game.put(Vec2::new(1.5, 1.8), FLOOR, true);
    game.aim(stove);
}

#[derive(Clone, Copy, Debug, Default)]
struct Thrower {
    stoker: usize,
    coal: u32,
    wood: u32,
}

impl Thrower {
    fn bag(self) -> Vec<Loot> {
        let coal = std::iter::repeat_n(Loot::Coal, self.coal as usize);
        let wood = std::iter::repeat_n(Loot::Wood, self.wood as usize);
        coal.chain(wood).collect()
    }
}

fn take_one(bag: &mut u32, stores: &mut u32) -> bool {
    let stock = if *bag > 0 { bag } else { stores };
    if *stock == 0 {
        return false;
    }
    *stock -= 1;
    true
}

// Model the basic stove independently of the game's fuel and capacity
// functions. Whole seconds keep the expected result exact.
fn check_stove(mut crew: Vec<Thrower>, mut coal: u32, mut wood: u32, fuel: u8) -> TestCaseResult {
    let mut game = round(crew.len());
    let mut run = game.run();
    run.coal = coal;
    run.wood = wood;
    run.fire = Fire::burning(f32::from(fuel));
    let mut expected = u32::from(fuel);
    let mut burnt = 0;
    for (seat, player) in crew.iter_mut().enumerate() {
        at_stove(&mut game, seat, player.stoker);
        game.run().me.bag = player.bag();
        game.keys().press(KeyCode::KeyE);
        // Keep half a coal free in a 50-second stove. Each skill adds 40%.
        if expected >= 43 {
            continue;
        }
        let piece = 5 + 2 * player.stoker as u32;
        if take_one(&mut player.coal, &mut coal) {
            expected += 3 * piece;
            burnt += 1;
        } else if take_one(&mut player.wood, &mut wood) {
            expected += piece;
        }
    }
    game.frame();
    let run = game.run();
    prop_assert_eq!((run.coal, run.wood), (coal, wood));
    for (seat, player) in crew.iter().enumerate() {
        game.sit(seat);
        game.keys().release(KeyCode::KeyE);
        let run = game.run();
        prop_assert_eq!(&run.me.bag, &player.bag(), "bag at seat {}", seat);
    }
    game.wait(0.25);
    let run = game.run();
    prop_assert_eq!(run.tally.coal_burnt, burnt);
    // The fire burns a little as the pieces fly.
    let expected = expected.min(50) as f32;
    prop_assert!(
        (run.fire.fuel - expected).abs() < 0.5,
        "expected about {} seconds, got {}",
        expected,
        run.fire.fuel
    );
    Ok(())
}

fn empty_bags(skills: Vec<usize>) -> Vec<Thrower> {
    skills
        .into_iter()
        .map(|stoker| Thrower {
            stoker,
            ..default()
        })
        .collect()
}

#[test]
fn the_fourth_stoker_can_add_wood_to_the_first_three_pieces() {
    check_stove(empty_bags(vec![0, 0, 0, 1]), 0, 4, 22).unwrap();
}

mod frames {
    use super::*;

    fn thrower() -> impl Strategy<Value = Thrower> {
        (0..=2usize, 0..=2u32, 0..=2u32).prop_map(|(stoker, coal, wood)| Thrower {
            stoker,
            coal,
            wood,
        })
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(32))]

        #[test]
        fn each_piece_uses_its_own_stoker(
            skills in vec(0..=2usize, 2..=SEATS),
            fuel in 0..=50u8,
            coal in any::<bool>(),
        ) {
            check_stove(empty_bags(skills), if coal { 10 } else { 0 }, 10, fuel)?;
        }

        #[test]
        fn mixed_bags_at_the_stove(
            crew in vec(thrower(), 2..=SEATS),
            coal in 0..=4u32,
            wood in 0..=4u32,
            fuel in 0..=50u8,
        ) {
            check_stove(crew, coal, wood, fuel)?;
        }
    }
}

// There are only sixteen combinations. Play each of them once.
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
                let world = game.0.world_mut();
                let piece = world.query::<&Flying>().single(world).unwrap();
                assert_eq!(
                    piece.loot,
                    if supplies.0 == 1 {
                        Loot::Wood
                    } else {
                        Loot::Scrap
                    }
                );
                let next = Recipe::Barrel;
                game.take_row(Page::Station(Kind::Stand), Entry::Wish(Wish::Make(next)));
                game.wait(0.3);
                let run = game.run();
                let job = run.job(Kind::Stand).unwrap();
                assert_eq!(job.recipe, next);
                assert_eq!(
                    (job.paid, run.wood, run.scrap),
                    (Cost::default(), supplies.0, supplies.1),
                    "{old:?} with {supplies:?} after {wait} frames"
                );
            }
        }
    }
}

#[test]
fn a_coal_keeps_its_heat_when_the_stoker_leaves() {
    let mut game = round(2);
    game.run().fire = Fire::burning(5.0);
    at_stove(&mut game, 1, 2);
    // 5 seconds to start, then 15 × (1 + 2 × 0.4) seconds from the coal.
    let expected = 32.0;
    let before = game.run().coal;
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
    let run = game.run();
    let refund = Recipe::Edge.cost();
    let stores_after_refund = (run.wood + refund.wood, run.scrap + refund.scrap);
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
    let run = game.run();
    assert_eq!((run.wood, run.scrap), stores_after_refund);
    let job = run.job(Kind::Workbench).unwrap();
    assert_eq!(job.recipe, Recipe::Flares);
    assert_eq!(job.paid, Cost::default());
}

#[test]
fn the_last_seat_can_still_throw_after_the_middle_one_leaves() {
    let mut game = round(3);
    crate::see_off(game.0.world_mut(), 1);
    game.run().fire = Fire::burning(5.0);
    at_stove(&mut game, 2, 0);
    game.hold(KeyCode::KeyE, FRAME);
    game.wait(0.25);
    assert_eq!(game.run().tally.coal_burnt, 1);
}

#[test]
fn two_coals_on_the_same_tile_land_in_the_same_order_on_both_computers() {
    fn after_landing(reverse: bool) -> (f32, u64) {
        let mut game = round(2);
        game.run().fire = Fire::burning(5.0);
        for seat in 0..2 {
            at_stove(&mut game, seat, 2 * seat);
            game.keys().press(KeyCode::KeyE);
        }
        game.frame();
        // Different computers may return the same two pieces in opposite order.
        let world = game.0.world_mut();
        let mut flying = world.query::<(&mut Flying, &Pos)>();
        let mut pieces = flying.iter_mut(world);
        let (mut a, here) = pieces.next().unwrap();
        let (mut b, there) = pieces.next().unwrap();
        assert!(pieces.next().is_none());
        assert_eq!(here.tile, there.tile);
        a.at = 1.0;
        b.at = 1.0;
        assert_ne!(a.by, b.by);
        if (a.by > b.by) != reverse {
            std::mem::swap(&mut *a, &mut *b);
        }
        // A partly burnt coal leaves a fraction that exposes rounding differences.
        world.resource_mut::<Run>().fire.fuel = (0..423).fold(15.0, |fuel, _| fuel - FRAME);
        world.run_system_cached(crate::feed::fly).unwrap();
        let run = world.resource::<Run>();
        assert_eq!(run.tally.coal_burnt, 2);
        (run.fire.fuel, crate::party::add_up(world))
    }
    assert_eq!(after_landing(false), after_landing(true));
}
