//! The floor projector in view::warnings reads the live strike. Cancelling a
//! Mender's repair also switches off the light, including through one's own eyes.

use bevy::prelude::*;

use super::{Omen, Reach};
use crate::{
    InRun,
    art::{Art, Look, reactor::Unit},
    effects::{Particle, flash, speck, spray},
    iso::{Layer, Pos},
    stops::AtStop,
};

#[derive(Component, Clone, Copy, PartialEq)]
pub enum Signal {
    Rail,
    Wave,
    Plunger,
    Dive,
    Weld,
    /// Something heavy comes down right there.
    Hammer,
    Steam,
    /// Burns along its whole length for as long as it is there.
    Beam,
    /// The ground around something hot.
    Heat,
}

/// Duration before the first tick of the wind-up.
#[derive(Component)]
pub struct Countdown(pub f32);

#[derive(Component)]
pub struct Rod(Entity);

pub fn mark(commands: &mut Commands, art: &Art, at: Vec2, hit: Omen, signal: Signal) -> Entity {
    let source = commands
        .spawn((
            InRun,
            AtStop,
            hit,
            signal,
            Countdown(hit.left),
            Pos::at(at, 0.),
        ))
        .id();
    if signal == Signal::Plunger {
        commands.spawn((
            InRun,
            AtStop,
            art.sprite(Look::Plant(Unit::Plunger)),
            Rod(source),
            Pos::at(at, 155.),
            Layer::NearSide,
            Visibility::Hidden,
        ));
    }
    source
}

pub fn show(
    mut commands: Commands,
    signals: Query<&Omen>,
    mut rods: Query<(Entity, &Rod, &mut Pos, &mut Visibility)>,
) {
    for (entity, rod, mut pos, mut visible) in &mut rods {
        let Ok(omen) = signals.get(rod.0) else {
            commands.entity(entity).try_despawn();
            continue;
        };
        visible.set_if_neq(crate::iso::visible_if(omen.left < 0.39));
        let drop = 1. - (omen.left / 0.39).min(1.);
        pos.height = 155. * (1. - drop * drop);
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
