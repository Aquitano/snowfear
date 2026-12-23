//! Snow, trees and poles that pass by, and falling snow.

use bevy::prelude::*;

use crate::{
    art::{Art, CONIFERS, GROUND_CHUNK, Look, MAST_SPACING, TRACK_EDGE},
    effects::Particle,
    ground::Ground,
    iso::{Layer, Nudge, Pos, set_place},
    journey::Motion,
    player::Player,
    run::Screen,
    view::{Focus, WorldCamera},
};

const BEHIND: f32 = 60.0;
const AHEAD: f32 = -50.0;
/// The land beside the track is dealt out in stretches of this many tiles.
const STRETCH: f32 = 10.0;

#[derive(Component)]
pub struct Passing {
    near: bool,
}

/// A tile of snow or track that follows the camera in whole chunks.
#[derive(Component)]
pub struct Repeating {
    cell: Vec2,
    track: bool,
}

#[derive(Component)]
pub struct Flake {
    speed: f32,
    /// The flake leaves on one side and comes back on the other of an area this large.
    area: Vec2,
}

/// Exact position of a flake, since what is drawn is rounded to whole pixels.
#[derive(Component)]
pub struct Exact(Vec2);

#[derive(Component)]
pub struct Smoke;

#[derive(Clone, Copy)]
enum Land {
    Forest,
    Open,
    Ruins,
    Works,
    Freight,
    Wagon,
}

impl Land {
    /// What stands in one stretch on the far side, relative to where the stretch begins.
    fn fill(self, rng: &mut fastrand::Rng) -> Vec<(f32, f32, Look)> {
        let tree = |rng: &mut fastrand::Rng| Look::Conifer(rng.u8(0..CONIFERS));
        let mut things = match self {
            Land::Forest => {
                let mut trees = Vec::new();
                for _ in 0..4 {
                    let (x, y) = (-4.4 - rng.f32() * 9.0, rng.f32() * STRETCH);
                    for _ in 0..rng.u8(2..5) {
                        let apart = Vec2::new(rng.f32() - 0.5, rng.f32() - 0.5) * 3.4;
                        trees.push(((x + apart.x).min(-3.6), y + apart.y, tree(rng)));
                    }
                }
                trees
            }
            Land::Open => vec![(-6.0, 3.0, Look::Boulder), (-9.0, 7.0, tree(rng))],
            Land::Ruins => vec![
                (-9.5, 5.0, Look::Tower(if rng.bool() { 4 } else { 6 })),
                (-5.0, 1.5, Look::Rubble),
                (-5.4, 7.6, Look::Rubble),
                (-4.6, 4.2, Look::Boulder),
            ],
            Land::Works => vec![
                (-7.0, 3.0, Look::Tank),
                (-6.4, 7.6, Look::Container(rng.u8(0..3))),
                (-10.0, 7.0, Look::Container(rng.u8(0..3))),
            ],
            Land::Freight => vec![
                (-5.4, 3.0, Look::Container(0)),
                (-8.4, 4.4, Look::Container(1)),
                (-5.6, 8.0, Look::Vehicle),
            ],
            Land::Wagon => vec![(-6.6, 5.0, Look::DeadWagon), (-11.0, 2.0, tree(rng))],
        };
        for _ in 0..2 {
            let large = rng.bool();
            things.push((
                -4.5 - rng.f32() * 9.0,
                rng.f32() * STRETCH,
                Look::Drift { large },
            ));
        }
        things
    }
}

pub fn spawn_scenery(commands: &mut Commands, art: &Art, rng: &mut fastrand::Rng) {
    for x in -2..=2 {
        for y in -2..=2 {
            commands.spawn((
                crate::InRun,
                Repeating {
                    cell: Vec2::new(x as f32, y as f32),
                    track: false,
                },
                Pos::default(),
                Layer::Ground,
                Nudge(-30.0),
                art.sprite(Look::Snowfield),
            ));
        }
    }
    for y in -3..=3 {
        commands.spawn((
            crate::InRun,
            Repeating {
                cell: Vec2::new(0.0, y as f32),
                track: true,
            },
            Pos::default(),
            Layer::Ground,
            Nudge(20.0),
            art.sprite(Look::Track),
        ));
    }

    let mut pass = |x: f32, y: f32, look: Look| {
        let near = x > 0.0;
        commands.spawn((
            crate::InRun,
            Passing { near },
            Pos::new(x, y, 0.0),
            if near {
                Layer::NearSide
            } else {
                Layer::FarSide
            },
            Visibility::default(),
            art.sprite(look),
        ));
    };
    let stretches = ((BEHIND - AHEAD) / STRETCH) as usize;
    for index in 0..stretches * 10 / MAST_SPACING as usize {
        pass(-2.0, AHEAD + index as f32 * MAST_SPACING, Look::Mast);
    }
    let mut lands = [
        Land::Forest,
        Land::Ruins,
        Land::Forest,
        Land::Wagon,
        Land::Open,
        Land::Freight,
        Land::Forest,
        Land::Ruins,
        Land::Works,
        Land::Forest,
        Land::Open,
    ];
    rng.shuffle(&mut lands[2..]);
    for (index, land) in lands.into_iter().take(stretches).enumerate() {
        let start = AHEAD + index as f32 * STRETCH;
        for (x, y, look) in land.fill(rng) {
            pass(x, start + y, look);
        }
        for _ in 0..3 {
            let large = rng.bool();
            let x = 7.5 + rng.f32() * 11.0;
            pass(x, start + rng.f32() * STRETCH, Look::Drift { large });
        }
        let look = match index % 4 {
            0 => Look::Container(rng.u8(0..3)),
            1 => Look::Boulder,
            2 => Look::Vehicle,
            _ => Look::Rubble,
        };
        pass(10.0 + rng.f32() * 6.0, start + rng.f32() * STRETCH, look);
    }

    for index in 0..14 {
        let (mut sprite, anchor) = art.sprite(Look::Gust(rng.u8(0..3)));
        sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.45);
        commands.spawn((
            crate::InRun,
            Flake {
                speed: 0.8 + index as f32 * 0.05,
                area: Vec2::new(900.0, 620.0),
            },
            Exact(Vec2::new(rng.f32() * 900.0, rng.f32() * 620.0)),
            sprite,
            anchor,
        ));
    }
    for index in 0..150 {
        let (mut sprite, anchor) = art.sprite(Look::Dot);
        let near = index % 3 == 0;
        sprite.custom_size = Some(Vec2::splat(if near { 2.0 } else { 1.0 }));
        sprite.color = Color::srgba(0.93, 0.96, 1.0, if near { 0.8 } else { 0.55 });
        commands.spawn((
            crate::InRun,
            Flake {
                speed: if near { 1.4 } else { 1.0 },
                area: Vec2::new(520.0, 320.0),
            },
            Exact(Vec2::new(rng.f32() * 600.0, rng.f32() * 400.0)),
            sprite,
            anchor,
        ));
    }
}

pub fn pass_by(
    motion: Res<Motion>,
    time: Res<Time>,
    ground: Res<Ground>,
    mut passing: Query<(&Passing, &mut Pos, &mut Visibility)>,
) {
    let step = motion.speed * time.delta_secs().min(0.05);
    for (thing, mut pos, mut visibility) in &mut passing {
        pos.tile.y += step;
        if pos.tile.y > BEHIND {
            pos.tile.y += AHEAD - BEHIND;
        }
        let covered = thing.near && ground.stop.is_some();
        visibility.set_if_neq(if covered {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

pub fn repeat_ground(
    motion: Res<Motion>,
    focus: Res<Focus>,
    mut chunks: Query<(&Repeating, &mut Pos)>,
) {
    let scroll = motion.odometer.rem_euclid(GROUND_CHUNK);
    let home = ((focus.0 - Vec2::Y * scroll) / GROUND_CHUNK).floor();
    for (chunk, mut pos) in &mut chunks {
        let x = if chunk.track {
            -TRACK_EDGE
        } else {
            (chunk.cell.x + home.x) * GROUND_CHUNK
        };
        pos.tile = Vec2::new(x, (chunk.cell.y + home.y) * GROUND_CHUNK + scroll);
    }
}

pub fn snowfall(
    time: Res<Time>,
    motion: Res<Motion>,
    screen: Res<State<Screen>>,
    player: Query<&Player>,
    camera: Single<&Transform, (With<WorldCamera>, Without<Flake>)>,
    mut flakes: Query<(&Flake, &mut Transform, &mut Exact, Option<&mut Mesh2d>)>,
) {
    let dt = time.delta_secs().min(0.05);
    let indoors =
        *screen.get() != Screen::Title && player.single().is_ok_and(|player| player.aboard);
    let depth = if indoors { 190.0 } else { 600.0 };
    // The world runs towards the lower left while the train moves.
    let wind = Vec2::new(-26.0 - motion.speed * 16.0, -44.0 - motion.speed * 8.0);
    for (flake, mut transform, mut at, mut mesh) in &mut flakes {
        at.0 += wind * flake.speed * dt;
        let corner = camera.translation.truncate() - flake.area / 2.0;
        let wrapped = (at.0 - corner).rem_euclid(flake.area) + corner;
        at.0 = wrapped;
        set_place(&mut transform, mesh.as_mut(), wrapped.round().extend(depth));
    }
}

const STEAM_SECONDS: f32 = 2.4;

pub fn smoke(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    motion: Res<Motion>,
    mut next: Local<f32>,
    mut puffs: Query<(&Particle, &mut Sprite), With<Smoke>>,
) {
    *next -= time.delta_secs();
    if *next <= 0.0 {
        *next = if motion.speed > 1.0 { 0.12 } else { 0.4 };
        let (sprite, anchor) =
            art.sprite(Look::Puff(((time.elapsed_secs() * 7.0) as u32 % 3) as u8));
        commands.spawn((
            crate::InRun,
            Smoke,
            Particle {
                drift: Vec2::new(-0.4, 0.4 + motion.speed * 0.7),
                rise: 24.0,
                gravity: 8.0,
                left: STEAM_SECONDS,
            },
            Pos::new(2.0, -3.9, 104.0),
            Layer::Train,
            Nudge(12.0),
            sprite,
            anchor,
        ));
    }
    for (particle, mut sprite) in &mut puffs {
        let age = 1.0 - particle.left / STEAM_SECONDS;
        sprite.custom_size = Some((Vec2::new(12.0, 9.0) + age * 44.0).round());
        sprite.color = Color::srgba(1.0, 1.0, 1.0, 0.6 * (1.0 - age));
    }
}
