//! The big ones of the sawmill, the breakwater and the flooded station, fought by somebody who walks off
//! the marked ground and shoots when nothing is coming down on them.

use super::*;
use crate::bosses::{Bout, Omen};

/// Slower than anybody walks, and what a nailer does to it when two of three nails hit.
const WALKS: f32 = 3.4;
const NAILS: f32 = 7.5;

struct Fight {
    seconds: f32,
    hits: u32,
}

impl Game {
    fn boss(&mut self) -> Option<(Vec2, bool)> {
        let world = self.0.world_mut();
        let mut strangers = world.query::<(&Stranger, &Pos)>();
        let boss = strangers.iter(world).find(|(it, _)| it.is_boss());
        boss.map(|(it, at)| (at.tile, it.can_be_hurt()))
    }

    fn announced(&mut self) -> Vec<(Vec2, Omen)> {
        let world = self.0.world_mut();
        let mut omens = world.query::<(&Omen, &Pos)>();
        omens.iter(world).map(|(it, at)| (at.tile, *it)).collect()
    }

    /// Fights until it falls. `wish` says where they would like to stand, seen from the boss.
    fn fight(&mut self, wish: impl Fn(&mut Self, Vec2) -> Vec2) -> Fight {
        let mut fight = Fight {
            seconds: 0.0,
            hits: 0,
        };
        // Whoever changes their mind half-way gets nowhere.
        let mut refuge: Option<Vec2> = None;
        while let Some((boss, can_be_hurt)) = self.boss() {
            assert!(fight.seconds < 240.0, "it cannot be beaten");
            // Those it calls leave no marks on the ground.
            self.keep_only_the_boss();
            let here = self.place();
            let wanted = wish(self, boss);
            let omens = self.announced();
            let is_marked = |at: Vec2| {
                omens.iter().any(|(from, omen)| {
                    let around = [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y];
                    let holds = |side: &Vec2| omen.reach.holds(*from, at + *side * 0.12);
                    omen.left < 1.0 && around.iter().any(holds)
                })
            };
            let ground = self.0.world().resource::<Ground>();
            let is_in_danger = is_marked(here);
            let to = if is_in_danger {
                let ways = (0..24).map(|turn| Vec2::from_angle(turn as f32 * 0.2618));
                let far = [0.3, 0.6, 0.9, 1.2, 1.6, 2.0, 2.5, 3.0, 3.6];
                let all = far
                    .iter()
                    .flat_map(|far| ways.clone().map(move |way| here + way * far));
                let is_free = |at: &Vec2| {
                    ground.slide(here, *at - here, false).distance(*at) < 0.05 && !is_marked(*at)
                };
                let kept = refuge.filter(|at| !is_marked(*at));
                refuge = kept.or_else(|| all.into_iter().find(is_free));
                refuge.unwrap_or(here)
            } else {
                refuge = None;
                ground.waypoint(here, wanted, false, None).unwrap_or(here)
            };
            let step = (to - here).clamp_length_max(WALKS * FRAME);
            let next = ground.slide(here, step, false);
            let shoots = can_be_hurt
                && !is_in_danger
                && boss.distance(here) < 11.0
                && ground.is_clear(here, boss);
            if is_in_danger || !is_marked(next) {
                self.put(next, 0.0, false);
            }
            if shoots {
                let world = self.0.world_mut();
                let mut strangers = world.query::<&mut Stranger>();
                let mut boss = strangers.iter_mut(world).find(|it| it.is_boss()).unwrap();
                boss.hurt(NAILS * FRAME, Vec2::ZERO, false, Some(0));
            }
            self.run().me.warmth = 90.0;
            self.frame();
            fight.seconds += FRAME;
            if self.run().me.warmth < 80.0 {
                fight.hits += 1;
            }
        }
        fight
    }

    fn before_the_boss(stop: Stop) -> Self {
        let mut game = Game::later_on();
        // The same moves on every run.
        game.run().rng.seed(7);
        game.arrive_late(stop);
        game.keep_only_the_boss();
        let (boss, _) = game.boss().unwrap();
        game.put(boss - Vec2::X * 6.0, 0.0, false);
        game
    }
}

fn is_fair(fight: &Fight) {
    println!("{:.0} s, hit {} times", fight.seconds, fight.hits);
    assert_eq!(fight.hits, 0, "whoever leaves the marked ground is safe");
    assert!((40.0..150.0).contains(&fight.seconds), "{}", fight.seconds);
}

fn with_a_longarm(stop: Stop) -> Game {
    let mut game = Game::later_on();
    game.run().rng.seed(42);
    game.arrive_late(stop);
    game.keep_only_the_boss();
    {
        let mut run = game.run();
        run.take_gun(Gun::Longarm);
        run.me.assign(Item::Gun(Gun::Longarm), 0);
        run.me.hand = 0;
        run.me.held_mut(Gun::Longarm).unwrap().parts[1] = Some(crate::arms::Part::Barrel);
    }
    game
}

#[test]
fn a_longarm_shot_from_the_platform_draws_a_counterattack() {
    for (stop, y, sight) in [
        (Stop::Sawmill, -4.5, 18.0),
        (Stop::Breakwater, 20.5, 18.0),
        (Stop::Observatory, 1.5, 14.0),
    ] {
        let mut game = with_a_longarm(stop);
        let platform = Vec2::new(4.53, y);
        game.put(platform, 0.0, false);
        game.wait(0.5);
        let (boss, _) = game.boss().unwrap();
        assert!(boss.distance(platform) > sight);
        assert!(game.announced().is_empty());
        game.shoot(boss);
        game.wait_until(3.0, |game| !game.announced().is_empty());
    }
}

#[test]
fn a_spit_or_dive_still_aims_at_the_distant_shooter_when_it_lands() {
    // A clear lane of 22 tiles, and a draw for a spit or a dive.
    for (stop, from, to, seed) in [
        (
            Stop::Foundry,
            Vec2::new(5.5, 28.5),
            Vec2::new(19.5, 11.5),
            1,
        ),
        (Stop::Flooded, Vec2::new(4.5, 28.5), Vec2::new(15.5, 9.5), 0),
    ] {
        let mut game = with_a_longarm(stop);
        let world = game.0.world_mut();
        let mut bosses = world.query_filtered::<&mut Pos, With<Bout>>();
        bosses.single_mut(world).unwrap().tile = to;
        game.put(from, 0.0, false);
        game.wait(0.5);
        game.run().rng.seed(seed);
        game.shoot(to);
        game.wait_until(2.0, |game| {
            let here = game.place();
            game.announced()
                .iter()
                .any(|(at, mark)| mark.reach.holds(*at, here))
        });
        if stop == Stop::Foundry {
            // After the volley it loses sight of somebody who stopped shooting.
            game.wait(4.0);
            let world = game.0.world_mut();
            let bout = world.query::<&Bout>().single(world).unwrap();
            assert_eq!(bout.count, 1);
        }
    }
}

#[test]
fn a_longarm_shot_through_the_door_from_aboard_spares_the_icebound() {
    let mut game = with_a_longarm(Stop::Breakwater);
    let door = Vec2::new(3.5, 7.5);
    game.put(door, FLOOR, true);
    game.wait(0.5);
    let (boss, _) = game.boss().unwrap();
    assert!(game.0.world().resource::<Ground>().is_clear(door, boss));
    let loaded = game.run().me.gun().unwrap().loaded;
    game.shoot(boss);
    assert_eq!(game.run().me.gun().unwrap().loaded, loaded - 1);
    game.wait(1.0);
    assert!(game.player().aboard);
    let world = game.0.world_mut();
    let mut strangers = world.query::<&Stranger>();
    let boss = strangers.iter(world).find(|it| it.is_boss()).unwrap();
    assert_eq!(boss.health_share(), 1.0);
}

#[test]
fn the_sawyer_gets_stuck_in_the_trees_until_it_falls() {
    let mut game = Game::before_the_boss(Stop::Sawmill);
    let trees = game.rich(RichKind::Tree).len();
    let fight = game.fight(|game, boss| {
        // Before a tree, seen from it.
        let trees = game.rich(RichKind::Tree);
        let near = trees.into_iter().filter(|at| at.distance(boss) > 4.0);
        let tree = near.min_by(|a, b| a.distance(boss).total_cmp(&b.distance(boss)));
        tree.map_or(boss, |tree| tree + (boss - tree).normalize() * 1.6)
    });
    is_fair(&fight);
    assert!(
        game.rich(RichKind::Tree).len() < trees,
        "no tree has fallen"
    );
}

#[test]
fn the_icebound_breaks_the_floe_it_stands_on() {
    let mut game = Game::before_the_boss(Stop::Breakwater);
    let sinks = std::cell::Cell::new(false);
    let floe = game.boss().unwrap().0;
    let fight = game.fight(|game, boss| {
        let ground = game.0.world().resource::<Ground>();
        let cell = boss.floor().as_ivec2();
        if ground.ice.contains(&cell) && ground.outside_blocked.contains(&cell) {
            sinks.set(true);
        }
        // So that it stays above the water.
        boss + (floe - boss).normalize_or(Vec2::X) * 3.0
    });
    is_fair(&fight);
    assert!(sinks.get(), "it has never broken in");
}

#[test]
fn the_drowned_dives_until_the_pumps_strand_it_and_it_turns_them_off() {
    let mut game = Game::before_the_boss(Stop::Flooded);
    let fight = game.fight(|game, boss| {
        let away = game.place() - boss;
        boss + away.normalize_or(Vec2::X) * 4.0
    });
    is_fair(&fight);

    let mut game = Game::before_the_boss(Stop::Flooded);
    game.wait(3.0);
    game.run().flooded.powered = true;
    game.run().flooded.timer = 0.0;
    game.wait(0.2);
    let (stranded, is_open) = game.boss().unwrap();
    assert!(is_open && game.run().flooded.level == 0);
    game.put(Vec2::new(4.7, 14.5), 0.0, false);
    game.wait(2.0);
    assert_eq!(game.boss().unwrap().0, stranded, "it lies there");
    game.wait_until(9.5, |game| {
        // It must not freeze or die first: this is about the pumps.
        let mut run = game.run();
        run.me.warmth = run.max_warmth();
        !run.flooded.powered
    });
    assert!(game.boss().unwrap().0.distance(stranded) > 1.0);
}

#[test]
fn a_stalker_keeps_away_from_whoever_looks_and_comes_at_their_back() {
    let mut game = Game::at_a_hard_stop(Stop::Timber);
    game.clear_the_deck();
    let here = Vec2::new(9.5, 12.5);
    game.put(here, 0.0, false);
    let stalker = new_stranger(Breed::Stalker, false).hunt_at_once();
    game.send(stalker, here + Vec2::X * 6.0, 0.0);
    let nearest = |game: &mut Game, looks_at_it: bool| {
        let mut nearest = f32::INFINITY;
        for _ in 0..(5.0 / FRAME) as u32 {
            let Some(&(at, _)) = game.strangers_outside().first() else {
                break;
            };
            nearest = nearest.min(at.distance(here));
            let way = if looks_at_it { at - here } else { here - at };
            let world = game.0.world_mut();
            let mut players = world.query::<&mut Player>();
            players.single_mut(world).unwrap().facing = way.normalize_or(Vec2::X);
            game.frame();
        }
        nearest
    };
    let watched = nearest(&mut game, true);
    assert!(watched > 3.5, "it came to {watched} while one looked at it");
    let behind = nearest(&mut game, false);
    assert!(behind < 1.5, "it stayed {behind} away from somebody's back");
}
