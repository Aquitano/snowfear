//! Light the surfaces that should read at night. The emitters sit on actual
//! fittings in the models, so the two cameras see them in the same place.
//! No gameplay timers, random rolls or collision here.

use bevy::prelude::*;

use super::district;
use crate::{
    art::{Art, Look, monuments::orbit},
    effects::{Cloud, Particle, speck},
    iso::{Layer, Nudge, Pos},
    lamps::Soft,
    run::Run,
    sky::daylight,
    stops::{AtStop, Land, Landmark, districts},
    view::Glow,
};

const HONEY: Vec3 = Vec3::new(1., 0.54, 0.18);
const JADE: Vec3 = Vec3::new(0.18, 1., 0.57);
const RED: Vec3 = Vec3::new(1., 0.09, 0.12);
const COLD: Vec3 = Vec3::new(0.19, 0.71, 1.);

#[derive(Component)]
pub struct Accent(usize);

fn place(origin: Vec2, [x, y, z]: [f32; 3]) -> Pos {
    Pos::at(origin + Vec2::new(x, y) / 16., z)
}

pub fn install(commands: &mut Commands, art: &Art, land: Land, centre: Pos) {
    for index in 0..3 {
        let (offset, glow) = fitting(land, index, 0., false);
        let mut lamp = commands.spawn((
            AtStop,
            Accent(index),
            Soft,
            glow,
            Visibility::default(),
            place(centre.tile, offset),
        ));
        if land == Land::Institute {
            lamp.insert((Layer::NearSide, art.sprite(Look::Planet(index as u8))));
        }
    }
}

fn bulb(colour: Vec3, radius: f32, power: f32, halo: f32) -> Glow {
    Glow::new(colour, radius, power).halo(radius * 0.37, halo * power, 0.)
}

fn fitting(land: Land, index: usize, t: f32, on: bool) -> ([f32; 3], Glow) {
    let wave = |rate: f32| 0.5 + 0.5 * (rate * t).sin();
    match (land, index) {
        (Land::Works, 0) => {
            let spill = if on {
                bulb(COLD, 78., 0.78, 0.38)
            } else {
                bulb(HONEY, 110., 1.75, 0.43).flickers(0.16)
            };
            ([39., 39., 24.], spill)
        }
        (Land::Works, 1) => (
            [-20., -27., 190.],
            bulb(RED, 57., 0.2 + wave(3.).powi(8), 0.72),
        ),
        (Land::Works, _) => (
            [25., -6., 59.],
            bulb(RED, 87., if on { 0.08 } else { 0.9 }, 0.4),
        ),
        (Land::Woods, 0) => (
            [33., 32., 84.],
            bulb(HONEY, 118., 1.23, 0.33).flickers(0.05),
        ),
        (Land::Woods, _) => {
            let a = if index == 1 {
                [5., 36., 27.]
            } else {
                [36., 6., 27.]
            };
            (
                a,
                bulb(
                    JADE,
                    81.,
                    if on { 1.05 + wave(3.2) * 0.34 } else { 0.63 },
                    0.47,
                ),
            )
        }
        (Land::Waste, 0) => (
            [112., 0., 111.],
            bulb(HONEY, 72., 0.5 + wave(4.).powi(7), 0.55),
        ),
        (Land::Waste, 1) => (
            [-108., 0., 149.],
            bulb(RED, 60., 0.23 + wave(4.).powi(8), 0.64),
        ),
        (Land::Waste, _) => {
            // The search spot settles under the hatch as soon as the cargo drops.
            let turn = if on { 0. } else { (t * 0.53).sin() };
            (
                [46. + 69. * turn, 48. - 38. * turn, 11.],
                bulb(HONEY, 76., 1.21, 0.22),
            )
        }
        (Land::City, 0) => {
            let step = (t * if on { 6. } else { 2.4 }).floor() % 9.;
            let power = if step > 6. { 0. } else { 1.35 };
            ([44., 44., 55. + 12. * step], bulb(HONEY, 62., power, 0.63))
        }
        (Land::City, 1) => (
            [-10., -9., 206.],
            bulb(RED, 80., 0.3 + wave(3.).powi(8), 0.6),
        ),
        (Land::City, _) => (
            [5., 42., 26.],
            bulb(if on { JADE } else { HONEY }, 112., 1.15, 0.35),
        ),
        (Land::Ice, 2) => (
            [-17., -22., 126.],
            bulb(COLD, 112., 0.5 + wave(1.7) * 0.36, 0.52),
        ),
        (Land::Ice, _) => {
            let eye = if index == 0 {
                [43., 2., 61.]
            } else {
                [2., 43., 61.]
            };
            (
                eye,
                bulb(
                    COLD,
                    64.,
                    if on { 0.22 } else { 0.95 + wave(2.) * 0.41 },
                    0.61,
                ),
            )
        }
        (Land::Institute, _) => {
            let angle = [0.52, -0.37, 0.82][index] * t + [0.2, 1.8, 3.2][index];
            (
                orbit(index, angle),
                bulb([COLD, JADE, RED][index], 62., 1.09, 0.55),
            )
        }
    }
}

fn central(land: Land, t: f32, on: bool) -> Glow {
    let pulse = 0.5 + 0.5 * (t * 2.9).sin();
    let (lift, radius, power) = match land {
        Land::Works if on => (88., 142., 0.37),
        Land::Works => (91., 194., 1.64 + 0.22 * pulse),
        Land::Woods => (65., 178., if on { 0.97 } else { 0.44 }),
        Land::Waste => (54., 172., 0.91),
        Land::City => (120., 195., if on { 1.6 } else { 0.89 }),
        Land::Ice => (53., 215., if on { 0.52 } else { 1.01 }),
        Land::Institute => (101., 207., 1.52 + 0.27 * pulse),
    };
    let tint = if on && land == Land::Works {
        COLD
    } else {
        districts::colour(land)
    };
    Glow::new(tint, radius, power)
        .lifted(lift)
        .halo(radius * 0.38, power * 0.37, lift)
}

pub fn show(
    mut commands: Commands,
    time: Res<Time>,
    run: Res<Run>,
    art: Res<Art>,
    mut buildings: Query<&mut Glow, (With<Landmark>, Without<Accent>)>,
    mut lamps: Query<(&Accent, &mut Pos, &mut Glow)>,
    mut orbit_time: Local<f32>,
    mut next: Local<f32>,
) {
    let Some(stop) = district(&run) else { return };
    let Some(origin) = districts::square(stop) else {
        return;
    };
    let land = stop.land();
    let on = run.expedition.active;
    let night = 1. - daylight(run.hour);
    let t = time.elapsed_secs();
    let dt = time.delta_secs();
    *orbit_time += dt * if on { 1.1 } else { 0.48 };
    for mut building in &mut buildings {
        *building = central(land, t, on);
        building.power *= 1. - night * 0.18;
    }
    for (accent, mut at, mut glow) in &mut lamps {
        let clock = if land == Land::Institute {
            *orbit_time
        } else {
            t
        };
        let (offset, mut light) = fitting(land, accent.0, clock, on);
        let there = place(origin, offset);
        if there.tile != at.tile || there.height != at.height {
            *at = there;
        }
        if let Some(halo) = &mut light.halo {
            halo.power *= 0.8 + 0.36 * night;
        }
        *glow = light;
    }
    *next -= dt;
    if *next <= 0. {
        *next = air(&mut commands, &art, origin, land, t, on);
    }
}

/// A little motion at the source gives each place a different rhythm. Only
/// emit a single puff per frame even if the viewer has been away for a while.
fn air(commands: &mut Commands, art: &Art, origin: Vec2, land: Land, t: f32, on: bool) -> f32 {
    let count = (t * 13.) as usize;
    let (u, v) = (t * 4.7).sin_cos();
    let mut spark = |offset, colour, drift, rise, gravity, left| {
        commands.spawn((
            AtStop,
            speck(art, colour, 1.65),
            Particle {
                drift,
                rise,
                gravity,
                left,
            },
            place(origin, offset),
            Layer::NearSide,
            Nudge(0.35),
        ));
    };
    let frost = Color::srgb(0.65, 0.87, 1.);
    let (tip, drift, rise, size, alpha, colour, wait) = match land {
        Land::Works => {
            if !on {
                spark(
                    [38., 38., 22.],
                    Color::linear_rgb(2.8, 0.67, 0.08),
                    Vec2::new(u, v),
                    41. + 15. * u,
                    62.,
                    1.,
                );
            }
            let tip = if on {
                [4. + 15. * v, 4. + 15. * u, 94.]
            } else if count.is_multiple_of(2) {
                [-27., -27., 188.]
            } else {
                [14., -29., 145.]
            };
            let colour = if on {
                frost
            } else {
                Color::srgb(0.34, 0.28, 0.35)
            };
            (
                tip,
                Vec2::new(0.65, -0.3 + u * 0.17),
                27.,
                40.,
                0.46,
                colour,
                0.13,
            )
        }
        Land::Woods => {
            let at = [u * 62. + 17., v * 57. + 16., 30. + 18. * (t * 3.).sin()];
            spark(
                at,
                Color::linear_rgb(0.57, 2.4, 0.67),
                Vec2::new(v * 0.42, -u * 0.5),
                14.,
                2.,
                1.7,
            );
            (
                [26., 0., 128.],
                Vec2::new(0.55, -0.22),
                21.,
                24.,
                0.46,
                Color::srgb(0.93, 0.85, 0.69),
                if on { 0.14 } else { 0.32 },
            )
        }
        Land::Waste if !on => {
            let side = if count.is_multiple_of(2) { -1. } else { 1. };
            (
                [-49., side * 21., 52.],
                Vec2::new(-1.5, 0.35 * v),
                5.,
                22.,
                0.28,
                frost,
                0.21,
            )
        }
        Land::Ice if !on && (t * 2.).sin() > 0.4 => (
            [36., 36., 46.],
            Vec2::new(0.66 + u * 0.39, 0.66 + v * 0.39),
            1.,
            28.,
            0.36,
            frost,
            0.14,
        ),
        _ => return 0.21,
    };
    let (mut sprite, anchor) = art.sprite(Look::Puff((count % 3) as u8));
    sprite.color = colour;
    commands.spawn((
        crate::InRun,
        AtStop,
        sprite,
        anchor,
        Particle {
            drift,
            rise,
            gravity: 3.,
            left: 1.72,
        },
        Cloud {
            seconds: 1.72,
            from: Vec2::new(7., 4.),
            to: Vec2::new(size, size * 0.72),
            alpha,
        },
        place(origin, tip),
        Layer::NearSide,
        Nudge(6.),
    ));
    wait
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lamps_follow_the_fixtures_in_both_states() {
        for land in Land::ALL {
            for on in [true, false] {
                for step in 0..180 {
                    let t = step as f32 * 0.25;
                    for index in 0..3 {
                        let (offset, gl) = fitting(land, index, t, on);
                        let at = Vec3::from_array(offset);
                        assert!(at.is_finite() && (0. ..215.).contains(&at.z));
                        assert!((0. ..=2.).contains(&gl.power));
                        if land == Land::Institute {
                            let radius = (at - Vec3::Z * 100.).length();
                            assert!((radius - [61., 54., 43.][index]).abs() < 0.001);
                        }
                    }
                }
            }
        }
    }
}
