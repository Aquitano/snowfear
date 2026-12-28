//! The district has its own watch. Leaving the train does not bring these
//! machines running. They start when a player enters their patrol area.

use bevy::prelude::*;

use crate::{
    art::{Art, creatures::Act},
    bosses::{
        AimedBy, Omen, Reach, free_way,
        moves::Arena,
        signals::{self, Signal},
    },
    effects::{Say, flash, ring, spray},
    ground::{Ground, within_reach},
    iso::{Layer, Pos},
    player::Player,
    run::Run,
    sound::Cue,
    stops::AtStop,
    strangers::{Breed, Stranger, new_stranger, spawn_stranger},
};

#[derive(Debug)]
pub struct Post {
    at: Vec2,
    breed: Breed,
    up: bool,
}

pub fn post(run: &mut Run, mark: u8, at: Vec2) {
    let breed = match mark {
        b'^' => Breed::Ballista,
        b'~' => Breed::Skimmer,
        b'$' => Breed::Mender,
        _ => unreachable!(),
    };
    run.expedition.posts.push(Post {
        at,
        breed,
        up: false,
    });
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Step {
    Seek,
    Aim,
    Dive { left: f32 },
    Cool,
}

#[derive(Component)]
pub struct Guard {
    post: usize,
    home: Vec2,
    step: Step,
    clock: f32,
    shot: Vec2,
    count: u32,
}

impl Guard {
    fn new(post: usize, home: Vec2) -> Self {
        Self {
            post,
            home,
            step: Step::Seek,
            clock: 1.55,
            shot: Vec2::ZERO,
            count: 0,
        }
    }
}

pub fn wake(
    mut commands: Commands,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    people: Query<(&Player, &Pos)>,
    mut say: MessageWriter<Say>,
) {
    if super::district(&run).is_none() || run.expedition.posts.iter().all(|p| p.up) {
        return;
    }
    let living: Vec<_> = people
        .iter()
        .filter(|(p, _)| {
            !p.aboard && p.tram.is_none() && run.person(p.who).is_some_and(|me| me.fallen.is_none())
        })
        .map(|(_, at)| at.tile)
        .collect();
    if living.is_empty() {
        return;
    }
    if let Some(here) = run.tries.overview {
        if !run.expedition.active && living.iter().all(|p| p.distance_squared(here) < 0.25) {
            return;
        }
        run.tries.overview = None;
    }
    let first = run.trips == 0 && !run.tries.touring;
    let mut introduced = false;
    if first && run.expedition.posts.iter().any(|p| p.up) {
        return;
    }
    for (number, post) in run.expedition.posts.iter_mut().enumerate() {
        if post.up
            || !living
                .iter()
                .any(|from| from.distance_squared(post.at) <= 81.)
        {
            continue;
        }
        let clear = |at: Vec2| living.iter().all(|from| from.distance_squared(at) > 4.);
        let at = if clear(post.at) {
            post.at
        } else {
            let from = post.at.floor().as_ivec2();
            let nearby = within_reach(from, |cell| {
                ground.is_open(cell, false) && cell.distance_squared(from) <= 16
            });
            let Some(place) = nearby
                .iter()
                .map(|tile| tile.as_vec2() + 0.5)
                .find(|at| clear(*at))
            else {
                continue;
            };
            place
        };
        post.up = true;
        let guard = new_stranger(post.breed, false).hunt_at_once();
        spawn_stranger(&mut commands, &art, at, 0., guard)
            .insert((AtStop, Guard::new(number, post.at)));
        let line = match post.breed {
            Breed::Ballista => "A ballista. Hit its blue furnace after the shot.",
            Breed::Skimmer => "A skimmer. Sidestep its dive.",
            Breed::Mender => "Mender. Hit the welder to cut the repair beam.",
            _ => unreachable!(),
        };
        // Two overlapping posts should never fill the screen with instructions.
        if !introduced {
            say.write(Say::new(line));
            introduced = true;
        }
        if first {
            break;
        }
    }
}

fn announce(
    arena: &mut Arena,
    owner: Entity,
    from: Vec2,
    reach: Reach,
    left: f32,
    damage: f32,
    breed: Breed,
) {
    let id = signals::mark(
        &mut arena.commands,
        &arena.art,
        from,
        Omen {
            reach,
            left,
            damage,
            push: 6.,
        },
        match breed {
            Breed::Mender => Signal::Weld,
            Breed::Skimmer => Signal::Dive,
            _ => Signal::Rail,
        },
    );
    arena.commands.entity(id).insert(AimedBy(owner));
    arena.sounds(Cue::FrameRattles, from);
}

/// The lanes are fixed at the start of the wind-up. The ballista is armoured
/// until it fires. The skimmer physically crosses its marked lane. The Mender
/// has a safe spot at its feet, and any hit interrupts the repair cycle.
pub fn defend(
    mut arena: Arena,
    mut units: Query<(Entity, &mut Stranger, &mut Pos, Option<&mut Guard>)>,
) {
    let dt = arena.dt();
    if dt == 0. || super::district(&arena.run).is_none() {
        return;
    }
    let mut order: Vec<_> = units
        .iter()
        .filter_map(|(id, _, _, it)| it.map(|guard| (guard.post, id)))
        .collect();
    order.sort_by_key(|(index, _)| *index);
    let mut repairs = Vec::new();
    for (_, id) in order {
        let Ok((_, mut unit, mut pos, Some(mut guard))) = units.get_mut(id) else {
            continue;
        };
        let breed = unit.breed;
        if !unit.is_steady() {
            guard.step = Step::Seek;
            guard.clock = 0.85;
            unit.set_boss_resistance(1.);
            continue;
        }
        guard.clock -= dt;
        match guard.step {
            Step::Seek => {
                let Some(to) = arena
                    .prey(pos.tile, guard.count, true)
                    .filter(|at| at.distance_squared(guard.home) < 14. * 14.)
                else {
                    if pos.tile.distance(guard.home) > 1. {
                        unit.go_to(&arena.ground, &mut pos, guard.home, 2., dt);
                    }
                    unit.stand_guard();
                    continue;
                };
                unit.rouse();
                let to = unit
                    .distracted_by(pos.tile, to)
                    .filter(|&bait| {
                        bait.distance_squared(guard.home) < 14. * 14.
                            && arena.ground.is_clear(pos.tile, bait)
                    })
                    .unwrap_or(to);
                let (speed, range, seconds, damage) = match breed {
                    Breed::Ballista => (1.65, 10., 1.35, 15.),
                    Breed::Skimmer => (4.2, 6., 0.92, 11.),
                    Breed::Mender => (2.4, 6.6, 1.45, 9.),
                    _ => unreachable!(),
                };
                let delta = to - pos.tile;
                let distance = delta.length();
                let way = delta.normalize_or(Vec2::Y);
                unit.facing = way;
                if distance > range || !arena.ground.is_clear(pos.tile, to) {
                    unit.go_to(&arena.ground, &mut pos, to, speed, dt);
                    unit.perform_as(Act::Walk, 0.12);
                    continue;
                }
                if guard.clock > 0. {
                    if breed == Breed::Skimmer {
                        let s = if guard.count.is_multiple_of(2) {
                            1.
                        } else {
                            -1.
                        };
                        let strafe = way.perp() * s * dt * unit.walk_speed(2.);
                        unit.go(&arena.ground, &mut pos, strafe);
                        unit.perform_as(Act::Walk, 0.12);
                    } else {
                        unit.perform_as(Act::Idle, 0.12);
                    }
                    continue;
                }
                let reach = if breed == Breed::Mender {
                    Reach::Ring(1.7, range)
                } else {
                    let far = if breed == Breed::Skimmer {
                        distance + 1.6
                    } else {
                        12.
                    };
                    guard.shot = way * free_way(&arena.ground, pos.tile, way, far);
                    Reach::Lane {
                        along: guard.shot,
                        half: if breed == Breed::Skimmer { 0.72 } else { 0.56 },
                    }
                };
                unit.perform_as(Act::Wind, seconds);
                if breed == Breed::Ballista {
                    unit.set_boss_resistance(0.55);
                }
                guard.step = Step::Aim;
                // Strike counts down this step too.
                guard.clock = seconds - dt;
                announce(&mut arena, id, pos.tile, reach, seconds, damage, breed);
            }
            Step::Aim if breed == Breed::Mender && unit.is_struck_now() => {
                unit.stagger(2.);
                spray(
                    &mut arena.commands,
                    &arena.art,
                    *pos,
                    Layer::NearSide,
                    Color::srgb(0.86, 0.55, 1.),
                    12,
                );
                arena.sounds(Cue::HitsIron, pos.tile);
            }
            Step::Aim if guard.clock <= 0. => {
                guard.count += 1;
                (guard.clock, guard.step) = match breed {
                    Breed::Ballista => {
                        unit.set_boss_resistance(1.65);
                        arena.sounds(Cue::Boom, pos.tile);
                        (1.6, Step::Cool)
                    }
                    Breed::Skimmer => {
                        arena.sounds(Cue::Dashes, pos.tile);
                        (
                            0.32,
                            Step::Dive {
                                left: guard.shot.length(),
                            },
                        )
                    }
                    Breed::Mender => {
                        repairs.push((id, pos.tile));
                        arena.sounds(Cue::Stamps, pos.tile);
                        (2., Step::Cool)
                    }
                    _ => unreachable!(),
                };
                unit.perform_as(Act::Attack, 0.12);
            }
            Step::Aim => unit.perform_as(Act::Wind, 0.12),
            Step::Dive { left } => {
                let step = (guard.shot.length() / 0.32 * dt).min(left);
                let from = pos.tile;
                unit.go(
                    &arena.ground,
                    &mut pos,
                    guard.shot.normalize_or_zero() * step,
                );
                unit.perform_as(Act::Rush, 0.12);
                if guard.clock <= 0. || left <= step || from.distance(pos.tile) < step * 0.75 {
                    guard.step = Step::Cool;
                    guard.clock = 1.35;
                } else {
                    guard.step = Step::Dive { left: left - step };
                }
            }
            Step::Cool => {
                unit.perform_as(Act::Reel, 0.12);
                if guard.clock <= 0. {
                    guard.step = Step::Seek;
                    guard.clock = 1.;
                    unit.set_boss_resistance(1.);
                }
            }
        }
    }
    for (source, from) in repairs {
        for (id, mut unit, pos, _) in &mut units {
            if id == source
                || unit.aboard
                || !unit.can_be_hurt()
                || !unit.is_hunting()
                || unit.health_share() >= 1.
                || from.distance_squared(pos.tile) > 49.
                || !arena.ground.is_clear(from, pos.tile)
            {
                continue;
            }
            unit.heal(0.22);
            flash(
                &mut arena.commands,
                *pos,
                Vec3::new(0.62, 0.36, 1.),
                58.,
                1.3,
                0.35,
            );
            ring(
                &mut arena.commands,
                &arena.art,
                *pos,
                Layer::NearSide,
                Color::srgb(0.7, 0.45, 1.),
                0.8,
            );
        }
    }
}
