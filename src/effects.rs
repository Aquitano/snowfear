//! Short lived things: particles, camera jolts, lines of text.

use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    iso::{Layer, Nudge, Pos},
};

/// A line of text for everybody, or for one player.
#[derive(Message, Clone, PartialEq)]
pub struct Say {
    pub line: String,
    /// Shown in front of the line. Without one it is what the player thinks or sees.
    pub speaker: Option<&'static str>,
    pub to: Option<usize>,
}

impl Say {
    pub fn new(line: impl Into<String>) -> Self {
        Self {
            line: line.into(),
            speaker: None,
            to: None,
        }
    }

    pub fn by(speaker: &'static str, line: impl Into<String>) -> Self {
        Self {
            speaker: Some(speaker),
            ..Self::new(line)
        }
    }

    pub fn to(who: usize, line: impl Into<String>) -> Self {
        Self {
            to: Some(who),
            ..Self::new(line)
        }
    }
}

#[derive(Resource, Default)]
pub struct Effects {
    /// How much the picture of each player shakes, in pixels. Dies down on its own.
    pub jolts: [f32; 2],
}

impl Effects {
    pub fn jolt(&mut self, who: usize, pixels: f32) {
        self.jolts[who] = self.jolts[who].max(pixels);
    }

    pub fn jolt_all(&mut self, pixels: f32) {
        self.jolts = self.jolts.map(|jolt| jolt.max(pixels));
    }
}

#[derive(Component)]
pub struct Particle {
    pub drift: Vec2,
    pub rise: f32,
    pub gravity: f32,
    pub left: f32,
}

/// Comes to rest at this height instead of falling on.
#[derive(Component)]
pub struct Settles(pub f32);

/// Steam or breath: grows and thins out over the life of its particle.
#[derive(Component)]
pub struct Cloud {
    pub seconds: f32,
    pub from: Vec2,
    pub to: Vec2,
    pub alpha: f32,
}

/// The picture of a small particle.
pub fn speck(art: &Art, color: Color, size: f32) -> impl Bundle + use<> {
    let (mut sprite, anchor) = art.sprite(Look::Dot);
    sprite.color = color;
    sprite.custom_size = Some(Vec2::splat(size));
    (crate::InRun, sprite, anchor)
}

/// Splinters or snow bursting off something that has been hit.
pub fn spray(
    commands: &mut Commands,
    art: &Art,
    from: Pos,
    layer: Layer,
    color: Color,
    count: usize,
) {
    let ground = if layer == Layer::Train { FLOOR } else { 0.0 };
    for index in 0..count {
        let spin = index as f32 * 2.4;
        let push = 0.6 + (index % 5) as f32 * 0.55;
        // Uneven in tone, so that the pieces do not melt into one blot.
        let shade = 0.7 + (index % 4) as f32 * 0.16;
        let color = LinearRgba::from(color) * shade;
        commands.spawn((
            speck(art, color.with_alpha(1.0).into(), 1.0 + (index % 3) as f32),
            Particle {
                drift: Vec2::from_angle(spin) * push,
                rise: 30.0 + (index % 7) as f32 * 16.0,
                gravity: 260.0,
                left: 0.7 + (index % 4) as f32 * 0.3,
            },
            Settles(ground),
            Pos {
                tile: from.tile,
                height: from.height + 8.0 + (index % 6) as f32 * 4.0,
            },
            layer,
            Nudge(1.0),
        ));
    }
}

pub fn move_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut particles: Query<(Entity, &mut Particle, &mut Pos, Option<&Settles>)>,
) {
    let dt = time.delta_secs();
    for (entity, mut particle, mut pos, settles) in &mut particles {
        particle.left -= dt;
        if particle.left <= 0.0 {
            commands.entity(entity).despawn();
        }
        if settles.is_some_and(|ground| pos.height <= ground.0 && particle.rise <= 0.0) {
            continue;
        }
        pos.tile += particle.drift * dt;
        pos.height += particle.rise * dt;
        particle.rise -= particle.gravity * dt;
        if let Some(ground) = settles {
            pos.height = pos.height.max(ground.0);
        }
    }
}

pub fn fade_clouds(mut clouds: Query<(&Cloud, &Particle, &mut Sprite)>) {
    for (cloud, particle, mut sprite) in &mut clouds {
        let age = 1.0 - (particle.left / cloud.seconds).clamp(0.0, 1.0);
        sprite.custom_size = Some(cloud.from.lerp(cloud.to, age).round());
        sprite.color.set_alpha(cloud.alpha * (1.0 - age));
    }
}
