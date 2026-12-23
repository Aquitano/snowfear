//! Short lived things: particles, camera jolts, lines of text.

use bevy::prelude::*;

use crate::{
    art::{Art, Look},
    iso::{Layer, Nudge, Pos},
};

/// A line of text for the player.
#[derive(Message, Clone)]
pub struct Say(pub String);

impl Say {
    pub fn new(line: impl Into<String>) -> Self {
        Self(line.into())
    }
}

#[derive(Resource, Default)]
pub struct Effects {
    /// Camera shake in pixels, dies down on its own.
    pub jolt: f32,
}

#[derive(Component)]
pub struct Particle {
    pub drift: Vec2,
    pub rise: f32,
    pub gravity: f32,
    pub left: f32,
}

pub fn spray(
    commands: &mut Commands,
    art: &Art,
    from: Pos,
    layer: Layer,
    color: Color,
    count: usize,
) {
    for index in 0..count {
        let spin = index as f32 * 2.4;
        let push = 0.8 + (index % 5) as f32 * 0.45;
        let (mut sprite, anchor) = art.sprite(Look::Dot);
        sprite.color = color;
        sprite.custom_size = Some(Vec2::splat(1.0 + (index % 3) as f32));
        commands.spawn((
            crate::InRun,
            Particle {
                drift: Vec2::from_angle(spin) * push,
                rise: 40.0 + (index % 7) as f32 * 14.0,
                gravity: 220.0,
                left: 0.5 + (index % 4) as f32 * 0.12,
            },
            Pos {
                tile: from.tile,
                height: from.height + 12.0 + (index % 6) as f32 * 4.0,
            },
            layer,
            Nudge(1.0),
            sprite,
            anchor,
        ));
    }
}

pub fn move_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut particles: Query<(Entity, &mut Particle, &mut Pos)>,
) {
    let dt = time.delta_secs();
    for (entity, mut particle, mut pos) in &mut particles {
        pos.tile += particle.drift * dt;
        pos.height += particle.rise * dt;
        particle.rise -= particle.gravity * dt;
        particle.left -= dt;
        if particle.left <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}
