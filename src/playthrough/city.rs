//! The creatures of the city, met with keys and mouse.

use super::*;
use crate::bosses::Omen;

const WAYS: [&[KeyCode]; 9] = [
    &[],
    &[KeyCode::KeyW],
    &[KeyCode::KeyS],
    &[KeyCode::KeyA],
    &[KeyCode::KeyD],
    &[KeyCode::KeyW, KeyCode::KeyA],
    &[KeyCode::KeyW, KeyCode::KeyD],
    &[KeyCode::KeyS, KeyCode::KeyA],
    &[KeyCode::KeyS, KeyCode::KeyD],
];

/// Where these keys lead on the ground.
fn way_of(keys: &[KeyCode]) -> Vec2 {
    let on_screen = keys.iter().map(|key| match key {
        KeyCode::KeyW => Vec2::Y,
        KeyCode::KeyS => Vec2::NEG_Y,
        KeyCode::KeyA => Vec2::NEG_X,
        _ => Vec2::X,
    });
    screen_to_tile_direction(on_screen.sum::<Vec2>().normalize_or_zero())
}

impl Game {
    fn go(&mut self, wanted: &[KeyCode]) {
        for keys in WAYS {
            for key in keys {
                self.keys().release(*key);
            }
        }
        for key in wanted {
            self.keys().press(*key);
        }
    }

    fn was_hit_now(&mut self) -> bool {
        self.player().spared > 0.0
    }

    /// Places on the ground around another one, from which one sees it.
    fn open_around(&self, at: Vec2, far: f32) -> Vec<Vec2> {
        let ground = self.0.world().resource::<Ground>();
        let around =
            (0..16).map(|it| at + Vec2::from_angle(it as f32 * std::f32::consts::FRAC_PI_8) * far);
        let is_open = |it: &Vec2| {
            let cells = [-0.6, 0.0, 0.6].map(|x| [-0.6, 0.0, 0.6].map(|y| *it + Vec2::new(x, y)));
            let mut cells = cells.iter().flatten();
            cells.all(|it| ground.is_open(it.floor().as_ivec2(), false)) && ground.is_clear(at, *it)
        };
        around.filter(is_open).collect()
    }

    fn find(&mut self, breed: Breed) -> Option<(Vec2, f32)> {
        let world = self.0.world_mut();
        let mut others = world.query::<(&Stranger, &Pos)>();
        let mut others = others.iter(world);
        let found = others.find(|(it, _)| it.breed == breed && it.can_be_hurt());
        found.map(|(it, at)| (at.tile, it.health()))
    }

    /// The announced blows, and for how long they still wait.
    pub(super) fn omens(&mut self) -> Vec<(Omen, Vec2)> {
        let world = self.0.world_mut();
        let mut omens = world.query::<(&Omen, &Pos)>();
        omens.iter(world).map(|(it, at)| (*it, at.tile)).collect()
    }
}

/// Alone with a listener a few tiles away, and where one stands.
fn beside_a_listener(seed: u64) -> (Game, Vec2) {
    let mut game = Game::at_a_hard_stop(Stop::Boulevard);
    game.run().tries.is_unhurt = true;
    game.clear_the_deck();
    // Wherever there is room for both.
    let places = (0..200).map(|it| Vec2::new(5.5 + (it % 20) as f32, 0.5 + (it / 20) as f32 * 2.0));
    let has_room = |at: &Vec2| game.open_around(*at, 1.5).len() > 9;
    let places: Vec<_> = places.filter(has_room).collect();
    let far = |a: &Vec2, b: &Vec2| (3.5..6.0).contains(&a.distance(*b));
    let ways = places
        .iter()
        .flat_map(|a| places.iter().map(move |b| (*a, *b)));
    let ground = game.0.world().resource::<Ground>();
    let mut ways = ways.filter(|(a, b)| far(a, b) && ground.is_clear(*a, *b));
    let (me, there) = ways.next().unwrap();
    game.put(me, 0.0, false);
    game.run().rng.seed(seed);
    game.send(new_stranger(Breed::Listener, false), there, 0.0);
    game.wait(0.2);
    (game, me)
}

#[test]
fn a_listener_leaves_the_quiet_alone_and_strikes_where_it_was_loud() {
    // 17, 19 and 46 put the listener's charge within arm's reach of the
    // quiet landing. It must still strike where the dash *began*.
    for seed in [0, 17, 19, 46] {
        listen_for_a_dash(seed);
    }
}

fn listen_for_a_dash(seed: u64) {
    let (mut game, _) = beside_a_listener(seed);
    // A few steps and a pause, over and over, in plain sight.
    for keys in [WAYS[1], WAYS[2], WAYS[1], WAYS[2]] {
        game.go(keys);
        game.wait(0.6);
        game.go(&[]);
        for _ in 0..40 {
            game.frame();
            let world = game.0.world_mut();
            let mut others = world.query::<&Stranger>();
            assert!(!others.single(world).unwrap().is_hunting(), "it heard that");
        }
    }
    // A dash calls it to where it began. Whoever is gone when it comes is not hit, whoever has come back is.
    for stays in [false, true] {
        let loud = game.place();
        game.tap(KeyCode::Space);
        game.wait_until(1.0, |game| !game.player().is_dashing());
        if stays {
            game.put(loud, 0.0, false);
        }
        let mut was_hit = false;
        let mut came = false;
        for _ in 0..240 {
            game.frame();
            was_hit |= game.was_hit_now();
            let (at, _) = game.find(Breed::Listener).unwrap();
            came |= at.distance(loud) < 1.6;
        }
        assert!(came, "it goes to the noise, seed {seed}");
        assert_eq!(was_hit, stays, "seed {seed}");
        game.wait(4.0);
    }
}

/// Seconds, hits and shots until the tenant has fallen, for somebody who steps out of what is marked.
/// They aim like people do: at where it was a moment ago, a little beside it, not while they dodge, and
/// at nothing that they cannot see in the dark.
fn fight_the_tenant(gun: Gun, far: f32) -> (f32, u32, u32) {
    let mut game = Game::at_a_hard_stop(Stop::Skyline);
    game.upgrade_weapons();
    let (boss, _) = game.find(Breed::Tenant).unwrap();
    let world = game.0.world_mut();
    let mut others = world.query::<(Entity, &Stranger)>();
    let others: Vec<_> = others
        .iter(world)
        .filter(|(_, it)| it.breed != Breed::Tenant)
        .map(|(entity, _)| entity)
        .collect();
    for other in others {
        world.despawn(other);
    }
    let from = game.open_around(boss, 5.0)[0];
    game.put(from, 0.0, false);
    let mut run = game.run();
    run.tries.is_unhurt = true;
    run.take_gun(gun);
    run.me.assign(Item::Gun(gun), 0);
    run.me.hand = 0;
    run.me.rounds = 900;
    let (mut hits, mut was_hit) = (0, false);
    let mut seen_at = std::collections::VecDeque::from([boss; 14]);
    let mut dodges_until = 0;
    for step in 0..(200.0 / FRAME) as u32 {
        let Some((boss, _)) = game.find(Breed::Tenant) else {
            // It leaves rounds as well, and they pick them up.
            let shots = 900_u32.saturating_sub(game.run().me.rounds);
            return (step as f32 * FRAME, hits, shots);
        };
        // Nobody else comes to this fight.
        game.run().visitors.near = Near::Nowhere;
        let me = game.place();
        // Nobody sees a mark at once.
        let omens = game.omens();
        let seen: Vec<_> = omens.iter().filter(|(it, _)| it.left < 0.55).collect();
        let is_marked = |at: Vec2| {
            let near = |reach: crate::bosses::Reach, from: Vec2| {
                let around = (0..8)
                    .map(|it| Vec2::from_angle(it as f32 * std::f32::consts::FRAC_PI_4) * 0.3);
                reach.holds(from, at) || around.into_iter().any(|it| reach.holds(from, at + it))
            };
            seen.iter().any(|(it, from)| near(it.reach, *from))
        };
        if step % 6 == 0 {
            let ground = game.0.world().resource::<Ground>();
            // As one would walk: out of what is marked first, then round it at a good distance.
            let round = (step / 240) % 2 == 0;
            let cost = |keys: &&[KeyCode]| {
                let way = way_of(keys);
                let to = me + way * 1.1;
                let is_shut = way != Vec2::ZERO && !ground.is_clear(me, me + way * 0.9);
                let marked = [0.0, 0.4, 0.8]
                    .iter()
                    .filter(|it| is_marked(me + way * 3.75 * **it));
                let blind = !ground.is_clear(to, boss);
                let aside = (boss - me).normalize_or_zero().perp() * if round { 1.0 } else { -1.0 };
                marked.count() as f32 * 10.0
                    + if is_shut { 30.0 } else { 0.0 }
                    + if blind { 4.0 } else { 0.0 }
                    + (to.distance(boss) - far).abs()
                    - way.dot(aside) * 0.6
            };
            let best = WAYS.iter().min_by(|a, b| cost(a).total_cmp(&cost(b)));
            let best = *best.unwrap();
            if is_marked(me) {
                dodges_until = step + 24;
            }
            let is_caught = is_marked(me) && seen.iter().any(|(it, _)| it.left < 0.25);
            game.go(best);
            if is_caught {
                game.keys().press(KeyCode::Space);
            }
        }
        seen_at.push_back(boss);
        let then = seen_at.pop_front().unwrap();
        let wobble = Vec2::from_angle(step as f32 * 0.05) * (step as f32 * 0.023).sin() * 0.11;
        game.aim(then + wobble * me.distance(boss));
        let world = game.0.world_mut();
        let mut fights = world.query::<&crate::bosses::Bout>();
        let is_dark = fights.single(world).is_ok_and(|it| it.step == 8);
        if step % 14 == 0 && step > dodges_until && !is_dark {
            game.buttons().press(MouseButton::Left);
        } else if step % 14 == 7 || step <= dodges_until {
            game.buttons().release(MouseButton::Left);
        }
        game.frame();
        game.keys().release(KeyCode::Space);
        let is_hit = game.was_hit_now();
        hits += u32::from(is_hit && !was_hit);
        was_hit = is_hit;
    }
    let (at, health) = game.find(Breed::Tenant).unwrap();
    panic!("it still stands at {at} with {health}, after {hits} hits");
}

#[test]
fn the_tenant_falls_to_somebody_who_watches_the_ground() {
    let (seconds, hits, shots) = fight_the_tenant(Gun::Nailer, 5.0);
    println!("nailer: {seconds} s, {hits} hits, {shots} shots");
    assert!((35.0..130.0).contains(&seconds), "{seconds} s");
    assert!(hits <= 5, "{hits} hits");
}

#[test]
fn the_tenant_falls_to_a_scattergun_as_well() {
    let (seconds, hits, shots) = fight_the_tenant(Gun::Scattergun, 3.2);
    println!("scattergun: {seconds} s, {hits} hits, {shots} shots");
    assert!((35.0..130.0).contains(&seconds), "{seconds} s");
}

#[test]
fn whoever_stays_in_the_light_of_the_tenant_is_hit_and_whoever_leaves_the_lane_is_not() {
    for leaves in [true, false] {
        let mut game = Game::at_a_hard_stop(Stop::Skyline);
        game.run().tries.is_unhurt = true;
        let (boss, _) = game.find(Breed::Tenant).unwrap();
        let me = game.open_around(boss, 6.0)[0];
        game.put(me, 0.0, false);
        let is_lane =
            |(it, _): &(Omen, Vec2)| matches!(it.reach, crate::bosses::Reach::Lane { .. });
        // Lamps come in between, which nobody has to stand in.
        game.wait_until(30.0, |game| {
            game.put(me, 0.0, false);
            game.omens().iter().any(is_lane)
        });
        game.wait_until(1.0, |game| !game.was_hit_now());
        if leaves {
            let (boss, _) = game.find(Breed::Tenant).unwrap();
            let aside = (me - boss).normalize().perp() * 1.6;
            game.put(me + aside, 0.0, false);
        }
        let mut was_hit = false;
        while game.omens().iter().any(is_lane) {
            game.frame();
            was_hit |= game.was_hit_now();
        }
        assert_eq!(was_hit, !leaves);
    }
}
