//! Light on the actual danger area. Every dot belongs to its warning. Breaking
//! a Mender's repair cycle therefore clears the ring the same frame the danger passes.

use bevy::prelude::*;

use super::{Omen, Reach};
use crate::{
    InRun,
    art::{Art, Look, reactor::Unit},
    effects::{Particle, flash, speck, spray},
    iso::{Layer, Nudge, Pos},
    stops::AtStop,
};

#[derive(Component, Clone, Copy, PartialEq)]
pub enum Signal {
    Rail,
    Wave,
    Plunger,
    Dive,
    Weld,
}

enum Mark {
    Rim(f32),
    Fuse(f32),
    Rod,
}

#[derive(Component)]
pub struct Light {
    source: Entity,
    mark: Mark,
    seconds: f32,
}

pub fn mark(commands: &mut Commands, art: &Art, at: Vec2, hit: Omen, signal: Signal) -> Entity {
    let source = commands
        .spawn((InRun, AtStop, hit, signal, Pos::at(at, 0.)))
        .id();
    let light = |mark| Light {
        source,
        mark,
        seconds: hit.left,
    };
    let mut dot = |off: Vec2, shape| {
        commands.spawn((
            AtStop,
            speck(art, Color::WHITE, 3.),
            light(shape),
            Pos::at(at + off, 1.5),
            Layer::NearSide,
            Nudge(-0.25),
        ));
    };
    for (i, off) in hit.reach.edge(0.35).into_iter().enumerate() {
        dot(off, Mark::Rim((i % 6) as f32 / 6.));
    }
    match hit.reach {
        Reach::Lane { along, .. } => {
            let count = (along.length() * 2.).ceil().max(1.) as usize;
            for step in 1..=count {
                let t = step as f32 / count as f32;
                dot(along * t, Mark::Fuse(t));
            }
        }
        Reach::Ring(inner, outer) => {
            // Moving dashes *between* the two circles distinguish a hollow
            // attack from a solid one. The centre is safe.
            let count = (outer * 4.).ceil() as usize;
            for i in 0..count {
                let d = Vec2::from_angle(std::f32::consts::TAU * i as f32 / count as f32);
                for t in [0.26, 0.5, 0.74] {
                    dot(d * inner.lerp(outer, t), Mark::Fuse(t));
                }
            }
        }
        Reach::Circle(far) => {
            for axis in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
                for t in [0.25, 0.50, 0.75] {
                    dot(axis * far * t, Mark::Fuse(1. - t));
                }
            }
            commands.spawn((
                InRun,
                AtStop,
                art.sprite(Look::Plant(Unit::Plunger)),
                light(Mark::Rod),
                Pos::at(at, 155.),
                Layer::NearSide,
                Visibility::Hidden,
            ));
        }
    }
    source
}

pub fn show(
    mut commands: Commands,
    signals: Query<(&Omen, &Signal)>,
    mut lights: Query<(Entity, &Light, &mut Pos, &mut Sprite, &mut Visibility)>,
) {
    for (entity, light, mut pos, mut sprite, mut visible) in &mut lights {
        let Ok((omen, signal)) = signals.get(light.source) else {
            commands.entity(entity).try_despawn();
            continue;
        };
        let t = 1. - omen.left / light.seconds;
        let colour = match signal {
            Signal::Weld => Color::srgb(2.4, 0.62, 2.),
            Signal::Dive => Color::srgb(2., 1.1, 0.24),
            Signal::Wave => Color::srgb(2.8, 0.37, 0.43),
            _ => Color::srgb(3.2, 0.52, 0.09),
        };
        let (size, white) = match light.mark {
            Mark::Rod => {
                visible.set_if_neq(crate::iso::visible_if(omen.left < 0.39));
                let drop = 1. - (omen.left / 0.39).min(1.);
                pos.height = 155. * (1. - drop * drop);
                continue;
            }
            Mark::Rim(phase) => {
                let lead = (t * 1.7 + phase).fract() < 0.20;
                (if lead || t > 0.84 { 5. } else { 3.5 }, lead)
            }
            Mark::Fuse(progress) => {
                let passing = (progress - t).abs() < 0.12;
                (if passing { 5. } else { 2. }, passing || t > 0.9)
            }
        };
        sprite.color = if white {
            Color::srgb(3.8, 2.1, 0.87)
        } else {
            colour
        };
        sprite.custom_size = Some(Vec2::new(size, size * 0.72));
    }
}

/// A quick streak from one rail to the other end of the marked lane, or
/// a physical rod that stays in the floor long enough to see the impact.
pub(super) fn impact(commands: &mut Commands, art: &Art, from: Pos, reach: Reach, signal: Signal) {
    match (signal, reach) {
        (Signal::Rail, Reach::Lane { along, .. }) => {
            for i in 0..=4 {
                let t = i as f32 / 4.;
                flash(
                    commands,
                    Pos::at(from.tile + along * t, 14.),
                    Vec3::new(1., 0.45, 0.14),
                    63.,
                    2.25,
                    0.18,
                );
            }
            let count = (along.length() * 5.).ceil().max(1.) as usize;
            for i in 0..=count {
                let t = i as f32 / count as f32;
                commands.spawn((
                    AtStop,
                    speck(art, Color::srgb(3.4, 2.4, 0.95), 5.),
                    Particle {
                        drift: Vec2::ZERO,
                        rise: 24.,
                        gravity: 96.,
                        left: 0.12 + 0.08 * t,
                    },
                    Pos::at(from.tile + along * t, 12.),
                    Layer::NearSide,
                ));
            }
        }
        (Signal::Plunger, _) => {
            commands.spawn((
                InRun,
                AtStop,
                art.sprite(Look::Plant(Unit::Plunger)),
                Particle {
                    drift: Vec2::ZERO,
                    rise: 0.,
                    gravity: 330.,
                    left: 0.38,
                },
                from,
                Layer::NearSide,
            ));
            spray(
                commands,
                art,
                from,
                Layer::NearSide,
                Color::srgb(2.4, 1.3, 0.25),
                16,
            );
        }
        _ => {}
    }
}
