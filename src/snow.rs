//! Falling snow, and the wind it shows.

use bevy::prelude::*;

use crate::{
    art::{Art, Look, raster::noise},
    effects::{Cloud, Particle},
    ground::Ground,
    iso::{Layer, Pos, set_place, visible_if},
    journey::Motion,
    own::Own,
    run::{Journey, Run, Screen},
    stops::Stop,
    view::{Outlook, WorldCamera},
};

#[derive(Component)]
pub struct Flake {
    /// 1 moves with the ground, more is closer to the viewer.
    near: f32,
    /// Falls from this strength of the wind on, 0 to 1.
    from: f32,
    /// The flake leaves on one side and comes back on the other of an area this large.
    area: Vec2,
}

/// A long veil that a gust drives along.
#[derive(Component)]
pub struct Veil;

/// How hard it snows where the player is, 0 to 1.
#[derive(Resource, Default)]
pub struct Snowing(pub f32);

/// Exact position of a flake, since what is drawn is rounded to whole pixels.
#[derive(Component)]
pub struct Exact(Vec2);

const SKY: Vec2 = Vec2::new(620.0, 340.0);
const VEIL_COUNT: u8 = 26;
const VEILS: Vec2 = Vec2::new(900.0, 620.0);
/// Pixels per second where nothing blows, and in the storm.
const CALM: Vec2 = Vec2::new(-10.0, -30.0);
pub const STORM: Vec2 = Vec2::new(-250.0, -115.0);
/// Distance between two gusts in pixels, and how fast they come.
const GUST_GAP: f32 = 640.0;
const GUST_SPEED: f32 = 260.0;

/// Number of flakes, near, size, opacity, and the range of wind strengths they start at.
const LAYERS: [(usize, f32, Look, f32, f32, [f32; 2]); 5] = [
    (100, 0.7, Look::Dot, 1.0, 0.45, [0.0, 0.5]),
    (55, 1.0, Look::Dot, 1.0, 0.8, [0.0, 0.5]),
    (22, 1.5, Look::Dot, 2.0, 0.85, [0.0, 0.6]),
    (60, 1.0, Look::Streak, 1.0, 0.45, [0.4, 0.9]),
    (60, 1.7, Look::Streak, 1.0, 0.85, [0.5, 1.0]),
];

pub fn spawn_snow(commands: &mut Commands, art: &Art, rng: &mut fastrand::Rng) {
    let mut flake = |look: Look, scale: f32, alpha: f32, flake: Flake| {
        let (mut sprite, anchor) = art.sprite(look);
        sprite.color = Color::srgba(0.93, 0.96, 1.0, alpha);
        if look == Look::Dot {
            sprite.custom_size = Some(Vec2::splat(scale));
        }
        let at = Exact(Vec2::new(rng.f32(), rng.f32()) * flake.area);
        commands
            .spawn((crate::InRun, flake, at, sprite, anchor))
            .id()
    };
    for (count, near, look, scale, alpha, [from, to]) in LAYERS {
        for index in 0..count {
            let from = from.lerp(to, index as f32 / count as f32);
            let area = SKY;
            flake(look, scale, alpha, Flake { near, from, area });
        }
    }
    let mut veils = Vec::new();
    for index in 0..VEIL_COUNT {
        let veil = Flake {
            near: 1.1 + index as f32 * 0.03,
            from: index as f32 / VEIL_COUNT as f32 * 0.8,
            area: VEILS,
        };
        veils.push(flake(Look::Gust(index % 3), 1.0, 0.0, veil));
    }
    for veil in veils {
        commands.entity(veil).insert(Veil);
    }
}

/// A little powder and chips run along the two wings of the title engine's V-blade.
pub fn plough(mut commands: Commands, run: Res<Run>, motion: Res<Motion>, art: Res<Art>) {
    if !matches!(run.journey, Journey::Rolling) {
        return;
    }
    // Alternate loose powder and clumps every quarter tile, in step with the sleepers.
    let step = (motion.odometer * 4.0) as i32;
    if step == ((motion.odometer - motion.moved) * 4.0) as i32 {
        return;
    }
    for (side, layer) in [(-1, Layer::FarSide), (1, Layer::NearSide)] {
        // The blade sweeps back 58 pixels for every 40 out from the centre.
        let across = 1.8 + noise(step, side) * 1.15;
        let along = -17.5 + across * 58.0 / 40.0;
        let out = side as f32;
        let powder = step % 2 == 0;
        let look = if powder {
            Look::Puff((step % 3) as u8)
        } else {
            Look::Dot
        };
        let (mut sprite, anchor) = art.sprite(look);
        sprite.color = Color::srgb(0.88, 0.94, 1.0);
        sprite.custom_size = Some(Vec2::splat(2.0 + noise(step, side * 2).round()));
        let rise = 96.0 + noise(step, side * 4) * 42.0;
        let gravity = 430.0;
        let seconds = 2.0 * rise / gravity;
        let mut flurry = commands.spawn((
            crate::InRun,
            DespawnOnExit(Screen::Title),
            Pos::new(2.0 + out * across, along, 2.0),
            layer,
            sprite,
            anchor,
            Particle {
                drift: Vec2::new(out * (7.0 + noise(step, side * 3) * 3.0), motion.speed),
                rise,
                gravity,
                left: seconds,
            },
        ));
        if powder {
            flurry.insert(Cloud {
                seconds,
                from: Vec2::new(25.0, 16.0),
                to: Vec2::new(64.0, 39.0),
                alpha: 0.95,
            });
        }
    }
}

pub fn snowfall(
    time: Res<Time>,
    motion: Res<Motion>,
    ground: Res<Ground>,
    outlook: Res<Outlook>,
    own: Res<Own>,
    camera: Single<&Transform, (With<WorldCamera>, Without<Flake>)>,
    mut flakes: Query<(
        &Flake,
        Has<Veil>,
        &mut Transform,
        &mut Exact,
        &mut Sprite,
        &mut Visibility,
        Option<&mut Mesh2d>,
    )>,
    mut snowing: ResMut<Snowing>,
    mut last_view: Local<Vec2>,
) {
    let strength = &mut snowing.0;
    let dt = time.delta_secs().min(0.05);
    let looks_on = outlook.0.is_some();
    let aboard = own.player.aboard && !looks_on;
    let sheltered = ground.indoors.contains(&own.tile.floor().as_ivec2());
    let coming = motion.storm;
    let storm = coming > 0.9;
    let goal = match (aboard || looks_on, sheltered) {
        (true, _) => 0.35 + motion.speed * 0.03,
        // Not a flake gets through a whole roof.
        (_, true) if ground.stop.is_some_and(Stop::is_roofed) => 0.0,
        (_, true) => 0.1 + coming * 0.12,
        _ if storm => 1.0,
        _ => 0.4 + coming * 0.2,
    };
    *strength += (goal - *strength) * (1.0 - (-2.5 * dt).exp());

    let wind = CALM.lerp(STORM, *strength) - Vec2::new(16.0, 8.0) * motion.speed;
    let view = camera.translation.truncate();
    let turned = view - *last_view;
    *last_view = view;
    let depth = if aboard { 190.0 } else { 600.0 };
    for (flake, is_veil, mut transform, mut at, mut sprite, mut visibility, mut mesh) in &mut flakes
    {
        at.0 += wind * flake.near * dt + turned * (1.0 - flake.near);
        let corner = view - flake.area / 2.0;
        at.0 = (at.0 - corner).rem_euclid(flake.area) + corner;
        set_place(&mut transform, mesh.as_mut(), at.0.round().extend(depth));
        // Gusts cross the screen as bands, and there are more of them as the storm gets closer.
        let along = (at.0 - view).dot(-STORM.normalize()) + time.elapsed_secs() * GUST_SPEED;
        let band = (along / GUST_GAP * std::f32::consts::TAU)
            .cos()
            .max(0.0)
            .powi(2);
        let gust = if sheltered { 0.0 } else { band * coming };
        if is_veil {
            let alpha = (*strength * 1.1 + gust * 0.7).min(1.0);
            let alpha = (alpha * 12.0).round() / 12.0;
            if sprite.color.alpha() != alpha {
                sprite.color.set_alpha(alpha);
            }
        }
        visibility.set_if_neq(visible_if(flake.from <= *strength + gust * 0.5));
    }
}
