//! Magazine and muzzle upgrades. The collar must clear the sights and follow
//! both tubes of a scattergun when the breech opens.

use super::*;
use crate::{arms::Part, art::arsenal::reach_of};

pub const EXTENSION: f32 = 11.;

pub fn on_the_gun(gun: Gun, part: Part) -> Shell {
    let mut m = Bench::default();
    let [x, _, z] = reach_of(gun).muzzle;
    match part {
        Part::Drum => {
            let ([x, y, z], r) = match gun {
                Gun::Nailer => ([9., -8., -6.7], 5.14),
                Gun::Scattergun => ([2.5, -8.4, 4.4], 4.7),
                Gun::Longarm => ([13., -7.4, 0.6], 5.),
                Gun::Organ => ([12., -9.6, -3.], 6.42),
                _ => ([10., -8.4, -2.], 5.4),
            };
            m.band(BLUE, [x, y, z], [x, y + 5.23, z], r);
            m.band(BRONZE, [x, y + 0.86, z], [x, y + 1.81, z], r + 0.08);
            m.band(BLACK, [x, y - 0.31, z], [x, y + 0.17, z], r - 0.42);
            m.band(STEEL, [x, y - 1.11, z], [x, 0., z], 1.53);
            m.band(BRASS, [x, y - 1.27, z], [x, y - 1.04, z], 0.97);
            for i in 0..6 {
                let (s, c) = (i as f32 * std::f32::consts::TAU / 6.).sin_cos();
                let (a, b) = (x + r * s * 0.61, z + r * c * 0.61);
                m.band(BRONZE, [a, y - 0.57, b], [a, y - 0.27, b], 0.69);
            }
        }
        Part::Hot => {
            let [x, y, z] = match gun {
                Gun::Nailer => [8., -2.6, -6.],
                Gun::Scattergun => [1., -5., 4.7],
                Gun::Longarm => [4., -4., 3.4],
                Gun::Organ => [9., -5.2, -4.6],
                _ => [6., -4.1, -3.15],
            };
            m.rod(BLUE, [x - 1., y, z - 1.2], [x + 6.6, y, z - 1.2], 1.23);
            m.rod(STEEL, [x + 2.8, y, z - 1.2], [x + 2.8, 0., z - 1.2], 1.2);
            for a in [x, x + 2.8, x + 5.6] {
                m.band(BRASS, [a, y, z - 2.4], [a, y, z + 1.33], 1.1);
                m.band(BLUE, [a, y, z + 0.92], [a, y, z + 1.72], 1.14);
                m.bead(SPARK, [a, y, z + 2.], 0.88);
            }
        }
        Part::Barrel => {
            let r = match gun {
                Gun::Nailer => 1.94,
                Gun::Longarm => 1.77,
                Gun::Scattergun => 2.43,
                Gun::Organ | Gun::Slag => 5.79,
                _ => 2.92,
            };
            if gun == Gun::Saw {
                for y in [-9.36, 9.36] {
                    m.wire(
                        BLUE,
                        0.83,
                        &[[30., y, 5.], [36., y, 5.], [42., y * 0.25, 5.86]],
                    );
                }
            }
            let tubes: &[f32] = if gun == Gun::Scattergun {
                &[-2.5, 2.5]
            } else {
                &[0.]
            };
            for &y in tubes {
                let a = x + EXTENSION;
                m.band(BRONZE, [x - 2., y, z], [x + 0.5, y, z], r);
                m.lathe(
                    BLUE,
                    y,
                    z,
                    &[
                        [x, r * 0.95],
                        [x + 1.64, r * 0.84],
                        [a - 1., r * 0.72],
                        [a, r * 0.78],
                    ],
                );
                m.band(STEEL, [a - 1.6, y, z], [a, y, z], r * 0.84);
                m.rod(BORE, [a - 0.4, y, z], [a + 0.06, y, z], r * 0.52);
            }
        }
        Part::Spike => {
            let y = match gun {
                Gun::Nailer | Gun::Longarm | Gun::Lance => -3.2,
                Gun::Saw => -9.8,
                _ => -6.6,
            };
            m.band(STEEL, [x - 8., y, z], [x - 8., 0., z], 1.31);
            m.band(BLUE, [x - 9., y, z], [x + 1., y, z], 1.48);
            m.carve(
                BRONZE,
                y,
                0.72,
                &[[x + 0.68, z, 1.8, 2.65], [x + 1.72, z, 1.86, 2.71]],
            );
            m.carve(
                EDGE,
                y,
                1.85,
                &[
                    [x + 1., z, 0.72, 1.77],
                    [x + 13., z, 0.57, 1.56],
                    [x + 19., z + 0.57, 0.06, 0.085],
                ],
            );
            m.rod(STEEL, [x + 2., y - 0.63, z], [x + 12., y - 0.53, z], 0.19);
        }
    }
    m.finish()
}

pub fn shotgun_shell() -> Shell {
    let mut m = Bench::default();
    m.band(RED, [-2., 0., 0.], [4.84, 0., 0.], 1.8);
    m.band(BRASS, [-4., 0., 0.], [-1.6, 0., 0.], 1.88);
    m.band(BRASS, [-4.22, 0., 0.], [-3.72, 0., 0.], 2.08);
    m.rod(BRONZE, [-4.26, 0., 0.], [-4.17, 0., 0.], 0.61);
    m.rod(BORE, [4.77, 0., 0.], [4.86, 0., 0.], 1.43);
    m.finish()
}

fn rifle_case(m: &mut Bench, z: f32) {
    m.lathe(
        BRASS,
        0.,
        z,
        &[[-5., 0.93], [0.69, 0.92], [1.28, 0.68], [2., 0.68]],
    );
    m.band(BRONZE, [-5.24, 0., z], [-4.91, 0., z], 0.97);
}

pub fn empty_case() -> Shell {
    let mut m = Bench::default();
    rifle_case(&mut m, 0.);
    m.rod(BORE, [1.99, 0., 0.], [2.03, 0., 0.], 0.51);
    m.finish()
}

pub fn rifle_clip(rounds: u8) -> Shell {
    let mut m = Bench::default();
    for z in [-3., -1., 1., 3.].into_iter().take(rounds as usize) {
        rifle_case(&mut m, z);
        m.lathe(COPPER, 0., z, &[[2., 0.67], [3.07, 0.61], [4.25, 0.11]]);
    }
    m.carve(
        BLUE,
        0.,
        0.47,
        &[[-5.66, 0., 1.16, 4.23], [-4.34, 0., 1.18, 4.3]],
    );
    m.finish()
}
