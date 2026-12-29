//! Light the surfaces that should read at night. The emitters sit on actual
//! fittings in the models, so the two cameras see them in the same place.
//! No gameplay timers, random rolls or collision here.

use bevy::{prelude::*, sprite::Anchor};

use super::district;
use crate::{
    art::{
        Art, Look,
        monuments::{Street, orbit},
    },
    effects::{Cloud, Particle, speck},
    iso::{Layer, Nudge, Pos},
    lamps::{Soft, Spotlight},
    run::Run,
    sky::daylight,
    stops::{AtStop, Hides, Land, Landmark, Stop, districts},
    view::Glow,
};

const HONEY: Vec3 = Vec3::new(1., 0.54, 0.18);
const JADE: Vec3 = Vec3::new(0.18, 1., 0.57);
const RED: Vec3 = Vec3::new(1., 0.09, 0.12);
const COLD: Vec3 = Vec3::new(0.19, 0.71, 1.);

#[derive(Component)]
pub struct StreetLamp(pub Street);

impl StreetLamp {
    pub fn glow(&self, hour: f32, powered: bool) -> Glow {
        let (colour, height, radius) = self.0.fitting();
        let night = 1. - daylight(hour);
        let power = 0.48 + 0.36 * night + if powered { 0.25 } else { 0. };
        let flicker = if self.0 == Street::Brazier {
            0.17
        } else {
            0.025
        };
        Glow::new(colour, radius, power).flickers(flicker).halo(
            radius * 0.28,
            0.3 + power * 0.2,
            height,
        )
    }
}

#[derive(Component)]
pub struct Accent(usize);

#[derive(Component)]
pub struct Drive {
    stop: Stop,
    phase: f32,
}

impl Drive {
    fn tick(&mut self, dt: f32, on: bool, height: &mut f32) -> Look {
        if self.stop == Stop::Pit {
            // The drum slows at both ends of the run. When the crew
            // floods the shaft, the cage returns to the upper landing.
            if on {
                *height = (*height + dt * 33.).min(82.);
            } else {
                self.phase = (self.phase + dt * 0.94) % std::f32::consts::TAU;
                *height = 48. - 34. * self.phase.cos();
            }
            return Look::MineCage(on);
        }
        if self.stop == Stop::Glasshouse {
            return Look::SeedWindow(on);
        }
        let speed = match self.stop {
            Stop::DrillCamp if on => {
                *height = (*height - dt * 17.).max(7.);
                if *height > 7. { 18. } else { 6. }
            }
            Stop::Timber if on => 5.5,
            Stop::Yard if !on => 19.,
            Stop::ColdStore if !on => 13.,
            Stop::Express => {
                if on {
                    18.
                } else {
                    7.
                }
            }
            _ => 0.,
        };
        let frames = if self.stop == Stop::Timber { 32. } else { 8. };
        self.phase = (self.phase + speed * dt) % frames;
        Look::Rotor(self.stop, self.phase as u8)
    }
}

fn place(origin: Vec2, [x, y, z]: [f32; 3]) -> Pos {
    Pos::at(origin + Vec2::new(x, y) / 16., z)
}

pub fn install(commands: &mut Commands, art: &Art, stop: Stop, centre: Pos) {
    super::flocks::install(commands, art, stop, centre);
    let hub = match stop {
        Stop::Pit => Some([0., 0., 14.]),
        Stop::DrillCamp => Some([0., 0., 21.]),
        Stop::Express => Some([68., 0., 80.]),
        Stop::Timber => Some([36., 0., 47.]),
        Stop::Glasshouse => Some([-18., 39., 51.]),
        Stop::ColdStore => Some([9., 46., 37.]),
        Stop::Yard => Some([0., 43., 58.]),
        _ => None,
    };
    if let Some(hub) = hub {
        if matches!(stop, Stop::Pit | Stop::DrillCamp) {
            let frame = Look::Rigging(stop);
            commands.spawn((
                AtStop,
                Landmark,
                Hides(art.bounds(frame)),
                centre,
                Layer::NearSide,
                Nudge(0.2),
                art.sprite(frame),
            ));
        }
        let look = match stop {
            Stop::Pit => Look::MineCage(false),
            Stop::Glasshouse => Look::SeedWindow(false),
            _ => Look::Rotor(stop, 0),
        };
        commands.spawn((
            AtStop,
            Landmark,
            Hides(art.bounds(look)),
            Drive { stop, phase: 0. },
            Nudge(0.1),
            place(centre.tile, hub),
            Layer::NearSide,
            art.sprite(look),
        ));
    }
    if let Some((offset, spot, glow)) = searchlight(stop, 0., false) {
        commands.spawn((
            AtStop,
            Accent(3),
            spot,
            glow,
            Visibility::default(),
            place(centre.tile, offset),
        ));
    }
    for index in 0..3 {
        let (offset, glow) = fitting(stop, index, 0., false);
        let mut lamp = commands.spawn((
            AtStop,
            Accent(index),
            Soft,
            glow,
            Visibility::default(),
            place(centre.tile, offset),
        ));
        if stop == Stop::Laboratory {
            lamp.insert((Layer::NearSide, art.sprite(Look::Planet(index as u8))));
        }
    }
}

fn bulb(colour: Vec3, radius: f32, power: f32, halo: f32) -> Glow {
    Glow::new(colour, radius, power).halo(radius * 0.37, halo * power, 0.)
}

/// A rotating Fresnel lens, the cinema's pair of arc lamps and the survey
/// dish each have a visible pool at the far end of the shaft. Distances
/// are measured in the same model pixels as the fixture above.
fn searchlight(stop: Stop, t: f32, on: bool) -> Option<([f32; 3], Spotlight, Glow)> {
    let white = Vec3::new(0.8, 0.91, 1.);
    let beam = super::searchlight::aimed_at(stop, t)?;
    let (tint, power) = match stop {
        Stop::Post => (HONEY, if on { 3.65 } else { 2.45 }),
        Stop::Boulevard => (white, if on { 1.49 } else { 0.64 }),
        Stop::Array => (if on { JADE } else { Vec3::new(0.63, 0.36, 1.) }, 2.8),
        Stop::Signals => (if on { JADE } else { HONEY }, 2.85),
        _ => return None,
    };
    Some((
        beam.source.to_array(),
        Spotlight {
            axis: beam.target.extend(0.) - beam.source,
            radius: beam.radius,
        },
        Glow::new(tint, 347., power).halo(23., 0.66, 0.),
    ))
}

/// Anchor the three bulbs to the windows, fires and beacons of this stop.
/// Some buildings have moving fittings and supply their own positions.
fn sockets(stop: Stop, index: usize) -> Option<([f32; 3], Vec3)> {
    let at = match stop {
        Stop::ColdStore => [
            ([9., 43., 37.], HONEY),
            ([-20., -19., 166.], RED),
            ([42., 15., 41.], HONEY),
        ],
        Stop::Yard => [
            ([55., 4., 33.], HONEY),
            ([-16., -15., 180.], RED),
            ([24., 20., 138.], HONEY),
        ],
        Stop::Pit => [
            ([0., 26., 43.], HONEY),
            ([-21., 18., 130.], HONEY),
            ([21., 18., 130.], HONEY),
        ],
        Stop::Signals => [
            ([49., 6., 127.], HONEY),
            ([-50., 6., 93.], RED),
            ([-25., 6., 168.], RED),
        ],
        Stop::Glasshouse => [
            ([20., 38., 32.], HONEY),
            ([-10., 26., 136.], JADE),
            ([38., 0., 23.], JADE),
        ],
        Stop::Timber => [
            ([20., 14., 55.], HONEY),
            ([-6., 38., 54.], JADE),
            ([-8., 1., 90.], HONEY),
        ],
        Stop::Lake => [
            ([4., 20., 59.], HONEY),
            ([29., 0., 155.], HONEY),
            ([41., 17., 64.], JADE),
        ],
        Stop::Express => [
            ([17., 78., 112.], RED),
            ([17., -78., 112.], HONEY),
            ([-6., 1., 104.], HONEY),
        ],
        Stop::Post => [
            ([0., 7., 130.], HONEY),
            ([-20., 41., 29.], HONEY),
            ([21., 32., 24.], HONEY),
        ],
        Stop::Boulevard => [
            ([17., 41., 136.], HONEY),
            ([34., 47., 42.], RED),
            ([-29., 51., 21.], HONEY),
        ],
        Stop::TowerBlock => [
            ([23., 41., 25.], HONEY),
            ([-30., -31., 208.], RED),
            ([47., 10., 88.], JADE),
        ],
        Stop::Caravan => [
            ([10., 37., 36.], HONEY),
            ([-39., -26., 102.], COLD),
            ([25., 12., 69.], HONEY),
        ],
        Stop::DrillCamp => [
            ([0., 17., 34.], COLD),
            ([-13., 3., 192.], RED),
            ([14., 20., 150.], HONEY),
        ],
        Stop::Ward => [
            ([22., 41., 39.], JADE),
            ([25., 0., 63.], Vec3::new(0.7, 0.28, 1.)),
            ([-11., 35., 71.], COLD),
        ],
        Stop::Array => [
            ([3., 21., 150.], Vec3::new(0.65, 0.32, 1.)),
            ([0., -13., 102.], HONEY),
            ([18., 24., 22.], COLD),
        ],
        _ => return None,
    };
    Some(at[index])
}

fn fitting(stop: Stop, index: usize, t: f32, on: bool) -> ([f32; 3], Glow) {
    let land = stop.land();
    let wave = |rate: f32| 0.5 + 0.5 * (rate * t).sin();
    if let Some((at, tint)) = sockets(stop, index) {
        let industrial = land == Land::Works;
        let idle = if industrial { 0.32 } else { 1.15 };
        let power = if on {
            idle
        } else {
            0.82 + wave(1.7 + index as f32 * 0.63) * 0.31
        };
        // A sweep and three warm fittings meet in front of the mooring
        // tower. Leave enough contrast for a coat crossing that pool.
        let share = match (stop, land) {
            (Stop::Post, _) => 0.67,
            (Stop::Array, _) | (_, Land::Ice) => 0.8,
            _ => 1.,
        };
        return (
            at,
            bulb(
                tint,
                if index == 0 { 103. } else { 76. },
                power * share,
                0.45 * share,
            ),
        );
    }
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
            bulb(COLD, 112., 0.4 + wave(1.7) * 0.29, 0.52),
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
                    if on { 0.2 } else { 0.76 + wave(2.) * 0.33 },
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
        Land::Ice => (53., 215., if on { 0.49 } else { 0.82 }),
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
    mut lamps: Query<(&Accent, &mut Pos, &mut Glow, Option<&mut Spotlight>)>,
    mut drives: Query<(&mut Drive, &mut Pos, &mut Sprite, &mut Anchor), Without<Accent>>,
    mut street: Query<
        (&StreetLamp, &mut Glow, &mut Sprite, &mut Anchor),
        (Without<Landmark>, Without<Accent>, Without<Drive>),
    >,
    surfaces: Query<&Pos, (With<super::Indicator>, Without<Drive>, Without<Accent>)>,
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
    let mut hub = 0.;
    for (mut drive, mut pos, mut sprite, mut anchor) in &mut drives {
        let colour = sprite.color;
        let mut height = pos.height;
        let look = drive.tick(dt, on, &mut height);
        if height != pos.height {
            pos.height = height;
        }
        hub = height;
        art.repaint(look, colour, &mut sprite, &mut anchor);
    }
    for (lamp, mut light, mut sprite, mut anchor) in &mut street {
        *light = lamp.glow(run.hour, on);
        if lamp.0 == Street::Local(Land::Waste) {
            let frame = if on {
                6
            } else {
                let into_wind = u8::from(run.expedition.clock > super::CYCLE * 0.5);
                into_wind * 3 + ((t * 6.) as u32 % 3) as u8
            };
            let colour = sprite.color;
            art.repaint(Look::Sleeve(frame), colour, &mut sprite, &mut anchor);
        }
    }
    for mut building in &mut buildings {
        *building = central(land, t, on);
        building.power *= 1. - night * 0.18;
    }
    for (accent, mut at, mut glow, spot) in &mut lamps {
        if let Some(mut spot) = spot {
            if let Some((offset, beam, mut light)) =
                searchlight(stop, run.expedition.sweep.seconds(), on)
            {
                *at = place(origin, offset);
                *spot = beam;
                light.power *= 0.68 + night * 0.32;
                *glow = light;
            }
            continue;
        }
        let clock = if stop == Stop::Laboratory {
            *orbit_time
        } else {
            t
        };
        let (mut offset, mut light) = fitting(stop, accent.0, clock, on);
        if accent.0 == 0 {
            match stop {
                Stop::Pit => {
                    offset[2] = hub + 19.;
                    if on {
                        light = bulb(COLD, 85., 0.69, 0.23);
                    }
                }
                Stop::DrillCamp => offset[2] = hub + 17.,
                _ => {}
            }
        }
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
        *next = air(&mut commands, &art, origin, stop, t, on, hub);
        if land == Land::Woods && on {
            // Stagger the wisps so the boots and the grates stay visible.
            for at in &surfaces {
                let patch = (at.tile.x + at.tile.y * 3.) as usize;
                if patch % 7 == (t * 5.) as usize % 7 {
                    puff(
                        &mut commands,
                        &art,
                        *at,
                        t,
                        Vec2::new(0.24, -0.12),
                        13.,
                        17.,
                        0.55,
                        Color::WHITE,
                    );
                }
            }
        }
    }
}

/// A little motion at the source gives each place a different rhythm. Only
/// emit a single puff per frame even if the viewer has been away for a while.
fn air(
    commands: &mut Commands,
    art: &Art,
    origin: Vec2,
    stop: Stop,
    t: f32,
    on: bool,
    hub: f32,
) -> f32 {
    let land = stop.land();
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
            if stop == Stop::Signals {
                return 0.6;
            }
            if !on {
                spark(
                    match stop {
                        Stop::ColdStore => [43., 16., 21.],
                        Stop::Yard => [57., 0., 33.],
                        Stop::Pit => [4., 25., hub + 11.],
                        _ => [38., 38., 22.],
                    },
                    Color::linear_rgb(2.8, 0.67, 0.08),
                    Vec2::new(u, v),
                    41. + 15. * u,
                    62.,
                    1.,
                );
            }
            let tip = if stop == Stop::ColdStore {
                [-20., -19., 166.]
            } else if stop == Stop::Yard {
                [35., 7., 35.]
            } else if stop == Stop::Pit {
                [13., 15., if on { 14. } else { hub + 33. }]
            } else if on {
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
                match stop {
                    Stop::Glasshouse => [-13., 16., 113.],
                    Stop::Timber => [-30., -20., 147.],
                    Stop::Lake => return 0.24,
                    _ => [26., 0., 128.],
                },
                Vec2::new(0.55, -0.22),
                21.,
                24.,
                0.46,
                Color::srgb(0.93, 0.85, 0.69),
                if on { 0.14 } else { 0.32 },
            )
        }
        Land::Waste if stop == Stop::Express => (
            [47., 14., 73.],
            Vec2::new(-1.3, 0.08),
            6.,
            18.,
            0.25,
            frost,
            0.18,
        ),
        Land::Waste if !on && stop == Stop::Camp => {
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
        Land::Ice if stop == Stop::Caravan => (
            [25., 10., 71.],
            Vec2::new(0.55, -0.28),
            16.,
            21.,
            0.36,
            frost,
            0.26,
        ),
        Land::Ice if stop == Stop::DrillCamp && on => (
            [v * 16., u * 16., 18.],
            Vec2::new(u, v) * 0.4,
            17.,
            30.,
            0.35,
            frost,
            0.19,
        ),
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
    puff(
        commands,
        art,
        place(origin, tip),
        t,
        drift,
        rise,
        size,
        alpha,
        colour,
    );
    wait
}

fn puff(
    commands: &mut Commands,
    art: &Art,
    at: Pos,
    t: f32,
    drift: Vec2,
    rise: f32,
    size: f32,
    alpha: f32,
    colour: Color,
) {
    let count = (t * 13.) as usize;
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
        at,
        Layer::NearSide,
        Nudge(6.),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rigging_clears_the_moving_machinery_at_both_limits() {
        let mut cage = Drive {
            stop: Stop::Pit,
            phase: 0.,
        };
        let mut bit = Drive {
            stop: Stop::DrillCamp,
            phase: 0.,
        };
        let (mut lift, mut auger) = (14., 21.);
        for on in [false, true] {
            for _ in 0..120 {
                assert!(cage.tick(0.09, on, &mut lift) == Look::MineCage(on));
                assert!(matches!(
                    bit.tick(0.09, on, &mut auger),
                    Look::Rotor(Stop::DrillCamp, 0..=7)
                ));
                assert!(lift >= 14. && lift + 43. < 134.);
                assert!(auger >= 7. && auger + 81. < 125.);
            }
            if !on {
                assert_eq!(auger, 21.);
            }
        }
        assert_eq!((lift, auger), (82., 7.));
    }

    #[test]
    fn lamps_follow_the_fixtures_in_both_states() {
        for stop in Stop::ALL
            .into_iter()
            .filter(|s| districts::name(*s).is_some())
        {
            for on in [true, false] {
                for step in 0..180 {
                    let t = step as f32 * 0.25;
                    if let Some((source, spot, glow)) = searchlight(stop, t, on) {
                        let at = Vec3::from_array(source);
                        assert!(spot.axis.is_finite() && spot.radius > 0.);
                        assert!(at.z > 0. && (at + spot.axis).z.abs() < 0.01);
                        assert!(spot.axis.length() < glow.radius / std::f32::consts::SQRT_2);
                    }
                    for index in 0..3 {
                        let (offset, gl) = fitting(stop, index, t, on);
                        let at = Vec3::from_array(offset);
                        assert!(at.is_finite() && (0. ..215.).contains(&at.z));
                        assert!((0. ..=2.).contains(&gl.power));
                        if stop == Stop::Laboratory {
                            let radius = (at - Vec3::Z * 100.).length();
                            assert!((radius - [61., 54., 43.][index]).abs() < 0.001);
                        }
                    }
                }
            }
        }
    }
}
