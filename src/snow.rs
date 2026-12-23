//! Falling snow, and the wind it shows.

use bevy::prelude::*;

use crate::{
    art::{Art, Look},
    cold::{GUSTS_AFTER, STORM_AFTER},
    ground::Ground,
    iso::{Pos, set_place},
    journey::Motion,
    player::Player,
    run::Screen,
    view::{Views, WorldCamera, layers_for},
};

#[derive(Component)]
pub struct Flake {
    view: usize,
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

/// Exact position of a flake, since what is drawn is rounded to whole pixels.
#[derive(Component)]
pub struct Exact(Vec2);

/// What blows through one view.
#[derive(Default, Clone, Copy)]
pub struct Wind {
    strength: f32,
    view: Vec2,
    /// How far the camera has moved since the last frame.
    turned: Vec2,
    aboard: bool,
    sheltered: bool,
}

const SKY: Vec2 = Vec2::new(620.0, 340.0);
const VEIL_COUNT: u8 = 26;
const VEILS: Vec2 = Vec2::new(900.0, 620.0);
/// Pixels per second where nothing blows, and in the storm.
const CALM: Vec2 = Vec2::new(-10.0, -30.0);
const STORM: Vec2 = Vec2::new(-250.0, -115.0);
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

/// Falling snow stays around one camera, so each view needs its own.
pub fn spawn_snow(commands: &mut Commands, art: &Art, rng: &mut fastrand::Rng, view: usize) {
    let layers = layers_for([view == 0, view == 1]);
    let mut flake = |look: Look, scale: f32, alpha: f32, flake: Flake| {
        let (mut sprite, anchor) = art.sprite(look);
        sprite.color = Color::srgba(0.93, 0.96, 1.0, alpha);
        if look == Look::Dot {
            sprite.custom_size = Some(Vec2::splat(scale));
        }
        let at = Exact(Vec2::new(rng.f32(), rng.f32()) * flake.area);
        commands
            .spawn((crate::InRun, layers.clone(), flake, at, sprite, anchor))
            .id()
    };
    for (count, near, look, scale, alpha, [from, to]) in LAYERS {
        for index in 0..count {
            let from = from.lerp(to, index as f32 / count as f32);
            let area = SKY;
            let flakes = Flake {
                view,
                near,
                from,
                area,
            };
            flake(look, scale, alpha, flakes);
        }
    }
    let mut veils = Vec::new();
    for index in 0..VEIL_COUNT {
        let veil = Flake {
            view,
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

pub fn snowfall(
    time: Res<Time>,
    motion: Res<Motion>,
    ground: Res<Ground>,
    screen: Res<State<Screen>>,
    views: Res<Views>,
    players: Query<(&Player, &Pos)>,
    cameras: Query<(&WorldCamera, &Transform), Without<Flake>>,
    mut flakes: Query<(
        &Flake,
        Has<Veil>,
        &mut Transform,
        &mut Exact,
        &mut Sprite,
        &mut Visibility,
        Option<&mut Mesh2d>,
    )>,
    mut winds: Local<[Wind; 2]>,
) {
    let dt = time.delta_secs().min(0.05);
    let title = *screen.get() == Screen::Title;
    let coming = ((motion.outside_for - GUSTS_AFTER) / (STORM_AFTER - GUSTS_AFTER)).clamp(0.0, 1.0);
    let storm = coming == 1.0;
    for (camera, transform) in &cameras {
        let aboard = views.eyes[camera.0].aboard;
        let sheltered = !title
            && players
                .iter()
                .filter(|(player, _)| !views.split || player.who == camera.0)
                .all(|(_, pos)| ground.indoors.contains(&pos.tile.floor().as_ivec2()));
        let goal = match (aboard || title, sheltered) {
            (true, _) => 0.35 + motion.speed * 0.03,
            (_, true) => 0.1 + coming * 0.12,
            _ if storm => 1.0,
            _ => 0.4 + coming * 0.2,
        };
        let wind = &mut winds[camera.0];
        wind.strength += (goal - wind.strength) * (1.0 - (-2.5 * dt).exp());
        let view = transform.translation.truncate();
        wind.turned = view - wind.view;
        wind.view = view;
        wind.aboard = aboard;
        wind.sheltered = sheltered;
    }

    let train_wind = Vec2::new(16.0, 8.0) * motion.speed;
    for (flake, is_veil, mut transform, mut at, mut sprite, mut visibility, mut mesh) in &mut flakes
    {
        let Wind {
            strength,
            view,
            turned,
            aboard,
            sheltered,
        } = winds[flake.view];
        let blows = CALM.lerp(STORM, strength) - train_wind;
        let depth = if aboard { 190.0 } else { 600.0 };
        at.0 += blows * flake.near * dt + turned * (1.0 - flake.near);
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
            let alpha = (strength * 1.1 + gust * 0.7).min(1.0);
            let alpha = (alpha * 12.0).round() / 12.0;
            if sprite.color.alpha() != alpha {
                sprite.color.set_alpha(alpha);
            }
        }
        visibility.set_if_neq(if flake.from <= strength + gust * 0.5 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}
