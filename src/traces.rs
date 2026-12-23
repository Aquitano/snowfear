//! What bodies and fires leave in the air and in the snow. Each of these tells the player something.

use bevy::prelude::*;

use crate::{
    art::{Art, Look},
    cold::{Exposure, STORM_AFTER, Stage, Warms},
    effects::{Cloud, Particle, Settles, speck},
    ground::Ground,
    interact::{Action, Target},
    iso::{Layer, Nudge, Pos},
    journey::Motion,
    player::Player,
    run::{Journey, Run},
    stops::{AtStop, MAP_CORNER},
    strangers::Stranger,
    train::{DOOR_Y, TRAIN_WIDTH, car_at},
};

const SNOW: Color = Color::srgb(0.86, 0.92, 0.97);
const BREATH: Color = Color::srgb(0.94, 0.98, 1.0);
const WATER: Color = Color::srgb(0.55, 0.72, 0.85);
const MOUTH: f32 = 32.0;
/// How much closer to the ground the mouth of somebody in the snow is.
const LYING_LOWER: f32 = 26.0;
/// In tiles from the side door.
const DOOR_LETS_COLD_IN: f32 = 1.8;
const PLATFORM_ENDS: f32 = MAP_CORNER.x as f32 + 2.0;
const STEP: f32 = 0.45;
const PRINT_SECONDS: f32 = 30.0;
const MOST_PRINTS: usize = 150;

/// Air blown out, which only shows in the cold. Strangers have none.
pub fn breathe(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    run: Res<Run>,
    players: Query<(&Player, &Pos, &Layer)>,
    mut next: Local<[f32; 2]>,
) {
    for (player, pos, layer) in &players {
        let next = &mut next[player.who];
        *next -= time.delta_secs();
        let stage = Stage::of(run.crew[player.who].warmth);
        let is_cold = stage > Stage::Warm || breath_shows(player.aboard, pos.tile, &run);
        if *next > 0.0 || !is_cold {
            continue;
        }
        *next = match stage {
            Stage::Warm | Stage::Chilled => 2.2,
            Stage::Freezing => 1.3,
            Stage::Numb => 0.9,
        };
        let lowered = if player.is_up() { 0.0 } else { LYING_LOWER };
        let head = Pos {
            height: pos.height - lowered,
            ..*pos
        };
        breathe_out(&mut commands, &art, head, player.facing, *layer);
    }
}

/// Outside, aboard at the open side door, and in every car without a fire.
pub fn breath_shows(aboard: bool, at: Vec2, run: &Run) -> bool {
    let door = Vec2::new(TRAIN_WIDTH, DOOR_Y);
    let is_by_the_open_door =
        matches!(run.journey, Journey::Docked(_)) && at.distance(door) < DOOR_LETS_COLD_IN;
    !aboard || is_by_the_open_door || run.is_cold_in(car_at(at.y))
}

pub fn breathe_out(commands: &mut Commands, art: &Art, pos: Pos, facing: Vec2, layer: Layer) {
    for index in 0..5 {
        let index = index as f32;
        let aside = facing.perp() * (index * 2.4).sin() * 0.12;
        commands.spawn((
            speck(art, BREATH, 1.0),
            Particle {
                drift: facing * (0.25 + index * 0.13) + aside,
                rise: 4.0 + index * 1.5,
                gravity: 0.0,
                left: 1.1,
            },
            Cloud {
                seconds: 1.1,
                from: Vec2::splat(2.0),
                to: Vec2::new(5.0, 4.0),
                alpha: 0.75,
            },
            Pos {
                tile: pos.tile + facing * 0.45 + aside,
                height: pos.height + MOUTH,
            },
            layer,
            Nudge(0.6),
        ));
    }
}

/// Snow that comes off the coat in the warm car, and what is left of it dripping down.
pub fn thaw(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    run: Res<Run>,
    players: Query<(&Player, &Pos, &Layer, &Exposure)>,
    mut was_outside: Local<[bool; 2]>,
    mut next: Local<[f32; 2]>,
) {
    for (player, pos, layer, exposure) in &players {
        let who = player.who;
        let mut fall = |spin: f32, push: f32, height: f32, color: Color| {
            let around = Vec2::from_angle(spin);
            commands.spawn((
                speck(&art, color, 1.0),
                Particle {
                    drift: around * push,
                    rise: push * 14.0,
                    gravity: 150.0,
                    left: 1.4,
                },
                Settles(pos.height),
                Pos {
                    tile: pos.tile + around * 0.2,
                    height: pos.height + height,
                },
                *layer,
                Nudge(0.6),
            ));
        };
        if player.aboard && was_outside[who] {
            for index in 0..26 {
                let index = index as f32;
                fall(index * 2.4, 0.3 + index % 4.0 * 0.3, 12.0 + index, SNOW);
            }
        }
        was_outside[who] = !player.aboard;
        next[who] -= time.delta_secs();
        let has_ice = run.crew[who].warmth < run.max_warmth(who) - 1.0;
        if exposure.per_second > 0.0 && has_ice && next[who] <= 0.0 {
            next[who] = 0.16;
            let spin = time.elapsed_secs() * 40.0 + who as f32;
            fall(spin, 0.0, 14.0 + spin % 12.0, WATER);
        }
    }
}

/// Shakes with cold, a pixel to the side in short fits. Runs after the sprites have been placed.
pub fn shiver(time: Res<Time>, run: Res<Run>, mut players: Query<(&Player, &mut Transform)>) {
    for (player, mut transform) in &mut players {
        let every = match Stage::of(run.crew[player.who].warmth) {
            Stage::Warm | Stage::Chilled => continue,
            Stage::Freezing => 2.0,
            Stage::Numb => 0.9,
        };
        let seconds = time.elapsed_secs() + player.who as f32 * 0.7;
        if seconds % every < 0.5 && ((seconds * 24.0) as u32).is_multiple_of(2) {
            transform.translation.x += 1.0;
        }
    }
}

/// Leaves footprints. Remembers where the last one is.
#[derive(Component, Default)]
pub struct Treads {
    last: Vec2,
    left_foot: bool,
}

/// A footprint that fills up with snow again.
#[derive(Component)]
pub struct Print {
    left: f32,
}

pub fn leave_prints(
    mut commands: Commands,
    art: Res<Art>,
    run: Res<Run>,
    ground: Res<Ground>,
    mut walkers: Query<(&Pos, &mut Treads, Has<Stranger>)>,
    prints: Query<(Entity, &Print)>,
) {
    let docked = matches!(run.journey, Journey::Docked(_));
    for (pos, mut treads, is_stranger) in &mut walkers {
        let way = pos.tile - treads.last;
        if way.length() < STEP {
            continue;
        }
        treads.last = pos.tile;
        let in_snow =
            pos.tile.x > PLATFORM_ENDS && !ground.indoors.contains(&pos.tile.floor().as_ivec2());
        if !docked || !in_snow || way.length() > STEP * 2.0 {
            continue;
        }
        treads.left_foot = !treads.left_foot;
        let side = way.normalize().perp() * if treads.left_foot { 0.15 } else { -0.15 };
        let (mut sprite, anchor) = art.sprite(Look::Dot);
        sprite.custom_size = Some(if is_stranger {
            Vec2::new(4.0, 2.0)
        } else {
            Vec2::new(3.0, 2.0)
        });
        sprite.color = Color::srgba(0.16, 0.25, 0.4, 0.0);
        commands.spawn((
            crate::InRun,
            AtStop,
            Print {
                left: PRINT_SECONDS,
            },
            Pos {
                tile: pos.tile + side,
                height: 0.0,
            },
            Layer::Ground,
            Nudge(32.0),
            sprite,
            anchor,
        ));
        for index in 0..3 {
            let turn = Vec2::from_angle(index as f32 * 2.1 + pos.tile.x * 9.0);
            commands.spawn((
                speck(&art, SNOW, 1.0),
                Particle {
                    drift: turn * 0.5 - way * 0.6,
                    rise: 26.0 + index as f32 * 9.0,
                    gravity: 170.0,
                    left: 0.4,
                },
                Settles(0.0),
                Pos {
                    tile: pos.tile + side,
                    height: 1.0,
                },
                Layer::NearSide,
            ));
        }
    }
    let surplus = prints.iter().len().saturating_sub(MOST_PRINTS);
    if surplus > 0 {
        let mut oldest: Vec<_> = prints.iter().collect();
        oldest.sort_by(|(_, a), (_, b)| a.left.total_cmp(&b.left));
        for (entity, _) in oldest.into_iter().take(surplus) {
            commands.entity(entity).despawn();
        }
    }
}

pub fn fill_prints(
    mut commands: Commands,
    time: Res<Time>,
    motion: Res<Motion>,
    mut prints: Query<(Entity, &mut Print, &mut Sprite)>,
) {
    let speed = if motion.outside_for > STORM_AFTER {
        4.0
    } else {
        1.0
    };
    for (entity, mut print, mut sprite) in &mut prints {
        print.left -= time.delta_secs() * speed;
        if print.left <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let alpha = (print.left / PRINT_SECONDS * 4.0).ceil() / 4.0 * 0.8;
        if sprite.color.alpha() != alpha {
            sprite.color.set_alpha(alpha);
        }
    }
}

/// Throws sparks although it does not warm anyone outside.
#[derive(Component)]
pub struct Embers;

/// Sparks over everything that burns, and from a door under the pry bar.
pub fn throw_sparks(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    targets: Query<&Target>,
    fires: Query<(&Pos, &Layer, &InheritedVisibility), Or<(With<Warms>, With<Embers>)>>,
    places: Query<&Pos>,
    mut next: Local<f32>,
) {
    *next -= time.delta_secs();
    if *next > 0.0 {
        return;
    }
    *next = 0.14;
    let seed = time.elapsed_secs() * 37.0;
    let mut spark = |pos: Pos, layer: Layer, spin: f32, particle: Particle| {
        let hot = Color::srgb(1.0, 0.62 + spin.sin() * 0.25, 0.25);
        commands.spawn((speck(&art, hot, 1.0), particle, pos, layer, Nudge(1.0)));
    };
    for (index, (pos, layer, visible)) in fires.iter().enumerate() {
        let spin = seed + index as f32 * 1.9;
        // Not every time, so that the sparks do not come in a rhythm.
        if !visible.get() || spin.sin() < -0.3 {
            continue;
        }
        let drift = Vec2::from_angle(spin * 3.0) * 0.35;
        let from = Pos {
            tile: pos.tile + drift * 0.4,
            height: pos.height + 9.0,
        };
        let particle = Particle {
            drift,
            rise: 26.0 + spin.cos() * 10.0,
            gravity: -8.0,
            left: 0.8 + spin.cos() * 0.3,
        };
        spark(from, *layer, spin, particle);
    }
    let pried = targets
        .iter()
        .find(|target| target.action == Some(Action::StuckDoor) && target.held > 0.0)
        .and_then(|target| places.get(target.entity?).ok());
    if let Some(pos) = pried {
        for index in 0..3 {
            let spin = seed + index as f32 * 2.2;
            let from = Pos {
                tile: pos.tile + Vec2::splat(0.4),
                height: 20.0,
            };
            let particle = Particle {
                drift: Vec2::from_angle(spin) * 1.6,
                rise: 40.0,
                gravity: 240.0,
                left: 0.45,
            };
            spark(from, Layer::NearSide, spin, particle);
        }
    }
}
