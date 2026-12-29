//! The workshop weapons up close. The grip at the origin, the moving parts
//! and the muzzle all use the same coordinates as the hands in `reach_of`.

mod fittings;
mod turning;

pub use fittings::{EXTENSION, empty_case, on_the_gun, rifle_clip, shotgun_shell};

use bevy::prelude::*;

use crate::{
    arms::Gun,
    art::raster::{Shell, grain::Finish},
};
use turning::{Bench, Ink};

const BORE: Ink = Ink(0x101419, Finish::Matt);
const BLACK: Ink = Ink(0x20232b, Finish::Iron);
const BLUE: Ink = Ink(0x273440, Finish::Blued);
const STEEL: Ink = Ink(0x415060, Finish::Blued);
const EDGE: Ink = Ink(0x8795a0, Finish::Blued);
const BRASS: Ink = Ink(0xb1884a, Finish::Brass);
const LIGHT: Ink = Ink(0xe4c783, Finish::Brass);
const BRONZE: Ink = Ink(0x715031, Finish::Brass);
const WALNUT: Ink = Ink(0x794025, Finish::Varnish);
const RED: Ink = Ink(0x944033, Finish::Iron);
const GLASS: Ink = Ink(0x0b2630, Finish::Lens);
const SPARK: Ink = Ink(0x01ff9a49, Finish::Matt);
const ICE: Ink = Ink(0x019bf4ed, Finish::Matt);

pub fn gun_frame(gun: Gun) -> Shell {
    let mut m = Bench::default();
    frame(&mut m, gun);
    m.finish()
}

pub fn gun_slide(gun: Gun) -> Shell {
    let mut m = Bench::default();
    slide(&mut m, gun);
    m.finish()
}

pub fn whole_gun(gun: Gun) -> Shell {
    let mut m = Bench::default();
    frame(&mut m, gun);
    slide(&mut m, gun);
    works(&mut m, gun);
    m.finish()
}

pub fn gun_works(gun: Gun) -> Shell {
    let mut m = Bench::default();
    works(&mut m, gun);
    m.finish()
}

fn frame(m: &mut Bench, gun: Gun) {
    // The rifles have a curved wrist cut in one piece with the butt.
    if !matches!(gun, Gun::Scattergun | Gun::Longarm) {
        m.rod(WALNUT, [-4., 0., -12.], [0.8, 0., 2.], 2.45);
        m.band(BLUE, [-4.25, 0., -12.6], [-3.8, 0., -11.3], 2.76);
        m.wire(
            STEEL,
            0.42,
            &[
                [0., 0., -4.],
                [4.4, 0., -4.],
                [6.1, 0., -2.6],
                [6.1, 0., 2.],
            ],
        );
        m.wire(
            BRASS,
            0.42,
            &[[3.6, 0., -2.7], [3., 0., -1.6], [3.6, 0., 1.4]],
        );
    }
    match gun {
        Gun::Nailer => nailer(m),
        Gun::Scattergun => scattergun(m),
        Gun::Longarm => longarm(m),
        Gun::Organ => organ(m),
        Gun::Saw => saw(m),
        Gun::Arc => arc(m),
        Gun::Lance => lance(m),
        Gun::Slag => slag(m),
    }
}

/// A screw head looking back along the barrel.
fn screw(m: &mut Bench, [x, y, z]: [f32; 3], r: f32, ink: Ink) {
    m.rod(BORE, [x, y, z], [x + 0.5, y, z], r * 1.14);
    m.band(ink, [x - 0.12, y, z], [x + 0.16, y, z], r);
    m.rod(
        BORE,
        [x - 0.12, y - r * 0.68, z - r * 0.56],
        [x - 0.12, y + r * 0.68, z + r * 0.56],
        r * 0.16,
    );
}

/// The comb, the wrist, the upper tang and the trigger guard.
fn stock(m: &mut Bench) {
    m.carve(
        WALNUT,
        0.,
        0.74,
        &[
            [-31., -4., 3.2, 6.6],
            [-25., -3.1, 3.54, 6.7],
            [-13., -1.6, 3., 5.9],
            [-11.4, -1.7, 2.7, 5.5],
            [-10., -2.3, 2.55, 4.55],
            [-8., -2.3, 2.32, 3.5],
            [-5.2, -1.1, 2.18, 3.18],
            [-2., 1.42, 2.36, 3.45],
            [0., 2.2, 2.55, 3.8],
            [3.6, 3., 2.95, 3.6],
        ],
    );
    m.carve(
        BLACK,
        0.,
        0.74,
        &[
            [-32.5, -4., 3., 6.5],
            [-32., -4., 3.4, 6.85],
            [-30.8, -4., 3.4, 6.85],
        ],
    );
    m.carve(
        BRONZE,
        0.,
        0.74,
        &[[-30.83, -4., 3.46, 6.9], [-30.54, -4., 3.48, 6.89]],
    );
    m.carve(
        BLUE,
        0.,
        0.6,
        &[
            [-9.4, 1.66, 0.4, 0.16],
            [-6., 2.22, 0.72, 0.28],
            [-2., 4.7, 0.75, 0.42],
            [3., 6., 1.6, 0.7],
        ],
    );
    m.wire(
        BLUE,
        0.38,
        &[
            [-4., 0., -3.4],
            [2.5, 0., -3.2],
            [4.8, 0., -2.7],
            [6.1, 0., -1.2],
            [6.1, 0., 1.],
        ],
    );
    m.wire(
        BRASS,
        0.38,
        &[[3.1, 0., -2.35], [2.3, 0., -1.3], [2.7, 0., 0.8]],
    );
}

/// A pneumatic riveter. A piston projects from a cast housing, with a folded
/// shroud over the slide, a return line below and a fork protecting the bead.
fn nailer(m: &mut Bench) {
    m.carve(
        BLUE,
        0.,
        0.48,
        &[
            [-6.6, 7.3, 2.52, 2.58],
            [-5.5, 7.2, 3.6, 3.74],
            [-3.4, 6.5, 3.95, 4.86],
            [0., 5.9, 3.98, 5.54],
            [11., 5.8, 3.7, 5.56],
            [15., 6.2, 3.3, 4.58],
            [17., 6.9, 3.1, 3.6],
        ],
    );
    m.carve(
        STEEL,
        0.,
        0.66,
        &[
            [-5.3, 8.35, 3.15, 2.65],
            [-4.7, 8.6, 3.68, 3.06],
            [-3.9, 8.64, 3.77, 3.15],
            [9., 8.6, 3.81, 3.2],
            [14., 8.2, 3.55, 3.],
            [15.2, 8., 3.39, 2.68],
        ],
    );
    // Red enamel on both sides of the cold metal.
    for s in [-1., 1.] {
        m.carve(
            RED,
            3.87 * s,
            0.53,
            &[
                [-3., 5.43, 0.22, 1.65],
                [-2.2, 5.58, 0.37, 2.18],
                [6., 5.45, 0.38, 2.18],
                [9., 5.1, 0.15, 1.64],
            ],
        );
        for x in [-1.6, 6.2] {
            m.rod(BRASS, [x, s * 3.94, 5.46], [x, s * 4.28, 5.46], 0.44);
        }
        m.wire(
            BRONZE,
            0.35,
            &[
                [4., 3.8 * s, 3.],
                [11., 3.75 * s, 3.],
                [15.2, 2.98 * s, 4.3],
                [18., 1.9 * s, 5.85],
            ],
        );
    }
    // The exposed piston on the back of the casting.
    m.lathe(
        BLACK,
        0.,
        7.72,
        &[[-7.62, 2.63], [-7.1, 2.99], [-5.52, 2.99], [-4.9, 2.8]],
    );
    m.band(BRASS, [-6.6, 0., 7.72], [-6.12, 0., 7.72], 3.09);
    m.lathe(
        STEEL,
        0.,
        7.72,
        &[[-8.3, 1.94], [-8.02, 2.32], [-7.52, 2.34]],
    );
    m.rod(BORE, [-8.34, 0., 7.72], [-8.2, 0., 7.72], 1.66);
    for x in [9., 10.4, 11.8] {
        m.carve(
            BLUE,
            0.,
            0.66,
            &[
                [x, 8.64 - (x - 9.) * 0.095, 3.98, 3.22],
                [x + 0.74, 8.57 - (x - 9.) * 0.095, 3.94, 3.18],
            ],
        );
    }
    // The rear saddle and blade sight.
    m.carve(
        BLUE,
        0.,
        0.41,
        &[
            [-3.9, 11.46, 2.38, 0.54],
            [-3.55, 11.57, 2.38, 0.66],
            [0., 11.52, 2.25, 0.66],
            [1.2, 11.26, 1.7, 0.32],
        ],
    );
    for s in [-1., 1.] {
        m.carve(
            BLUE,
            1.49 * s,
            0.52,
            &[
                [-3.85, 12.42, 0.61, 1.03],
                [-3.55, 12.64, 0.74, 1.25],
                [-2.7, 12.6, 0.74, 1.2],
                [-0.2, 11.99, 0.48, 0.44],
            ],
        );
        m.rod(
            LIGHT,
            [-3.9, s * 1.49, 12.84],
            [-3.7, s * 1.49, 12.84],
            0.23,
        );
    }
    m.carve(
        BLACK,
        0.,
        0.46,
        &[
            [1.21, 11.76, 1., 0.24],
            [11., 11.53, 0.94, 0.28],
            [14., 11., 0.74, 0.21],
        ],
    );
    m.lathe(
        BLACK,
        0.,
        7.,
        &[
            [14., 3.1],
            [16., 3.3],
            [17.6, 2.5],
            [21., 2.5],
            [22., 2.33],
            [24., 2.03],
            [25., 1.62],
            [30., 1.48],
        ],
    );
    m.band(BRASS, [15.5, 0., 7.], [16.36, 0., 7.], 3.41);
    m.band(EDGE, [20., 0., 7.], [21.5, 0., 7.], 2.65);
    m.band(STEEL, [24., 0., 7.], [27., 0., 7.], 2.34);
    m.carve(
        BLUE,
        0.,
        0.48,
        &[
            [23., 9., 0.58, 0.5],
            [25.3, 10., 0.68, 2.],
            [26.5, 10., 0.58, 2.],
        ],
    );
    m.bead(SPARK, [25.68, 0., 12.], 0.42);
    m.rod(BORE, [29.9, 0., 7.], [30.07, 0., 7.], 1.08);
    m.wire(
        BLUE,
        1.1,
        &[
            [14., 0., 2.2],
            [16., 0., 0.05],
            [19., 0., 0.05],
            [24., 0., 5.7],
        ],
    );
}

/// Side by side. The two hammers flank the thumb lever. The rounded fences
/// on either side leave the hinge clear for the barrels to drop.
fn scattergun(m: &mut Bench) {
    stock(m);
    m.carve(
        BLUE,
        0.,
        0.57,
        &[
            [-2.4, 4.6, 2.6, 2.34],
            [-1.2, 4.55, 3.12, 3.15],
            [1., 4.52, 4.15, 3.98],
            [4., 4.15, 4.82, 4.34],
            [7.8, 4.48, 5., 4.58],
            [8.65, 4.5, 5., 4.52],
        ],
    );
    m.carve(
        BRONZE,
        0.,
        0.51,
        &[
            [1., 1.55, 3.12, 1.31],
            [5.3, 1.83, 4.82, 2.18],
            [9., 1.7, 4.85, 2.12],
            [11., 1.33, 4.22, 1.66],
            [15.85, 1.3, 4.28, 1.38],
        ],
    );
    for s in [-1., 1.] {
        m.lathe(
            STEEL,
            2.5 * s,
            6.,
            &[[4.8, 2.05], [6., 2.51], [7.6, 2.75], [8.68, 2.73]],
        );
        m.band(EDGE, [7.8, 2.5 * s, 6.], [8.18, 2.5 * s, 6.], 2.81);
        m.band(BLUE, [15.8, s * 3.76, 1.3], [15.8, 4.86 * s, 1.3], 1.32);
        m.band(BRASS, [15.8, s * 4.68, 1.3], [15.8, 5.06 * s, 1.3], 0.87);
        // Long, swept hammers with flat spurs and a brass pivot.
        m.carve(
            STEEL,
            3.54 * s,
            0.47,
            &[
                [-2.7, 10.38, 0.56, 0.28],
                [-2.2, 10.42, 0.78, 0.51],
                [-1., 10.12, 0.7, 0.68],
                [0., 9.26, 0.55, 0.96],
                [0.92, 7.26, 0.53, 2.31],
                [2.6, 5.66, 0.64, 2.43],
                [3.46, 5.23, 0.59, 1.1],
            ],
        );
        m.band(BRASS, [1.95, s * 3.8, 5.6], [1.95, s * 4.48, 5.6], 0.78);
        m.rod(BORE, [1.95, s * 4.45, 5.6], [1.95, s * 4.53, 5.6], 0.31);
        for x in [-2.14, -1.74, -1.34] {
            m.rod(
                EDGE,
                [x, 3.01 * s, 10.88 + (x + 2.14) * -0.17],
                [x, 4.07 * s, 10.88 + (x + 2.14) * -0.17],
                0.095,
            );
        }
        m.wire(
            BRASS,
            0.11,
            &[
                [1.3, s * 1.45, 8.22],
                [3.4, s * 1.62, 8.31],
                [6.2, s * 1.34, 8.77],
                [7.6, s * 1.14, 8.94],
            ],
        );
    }
    m.band(BLACK, [4.62, 0., 7.65], [4.62, 0., 9.21], 1.39);
    m.band(BRASS, [4.62, 0., 9.02], [4.62, 0., 9.4], 1.08);
    m.carve(
        STEEL,
        0.,
        0.6,
        &[
            [-3.75, 7., 0.46, 0.18],
            [-3.12, 7.24, 1.26, 0.5],
            [-2.2, 7.4, 1.44, 0.56],
            [-0.31, 7.97, 0.86, 0.55],
            [2., 8.68, 0.56, 0.44],
            [4.74, 8.94, 0.96, 0.38],
        ],
    );
    m.bead(BRASS, [-2.47, 0., 7.66], 0.57);
}

fn barrels(m: &mut Bench) {
    for y in [-2.5, 2.5] {
        m.lathe(
            BLUE,
            y,
            6.,
            &[
                [8.78, 2.58],
                [9.33, 2.73],
                [13.2, 2.71],
                [18., 2.52],
                [23., 2.34],
                [36.9, 2.26],
                [37.6, 2.33],
                [38., 2.22],
            ],
        );
        m.band(BLACK, [9.3, y, 6.], [11.68, y, 6.], 2.84);
        m.band(BRASS, [11.48, y, 6.], [11.86, y, 6.], 2.87);
        m.rod(BORE, [8.73, y, 6.], [38.05, y, 6.], 1.87);
    }
    m.carve(
        STEEL,
        0.,
        0.43,
        &[
            [8.78, 7.8, 0.91, 1.04],
            [13.4, 7.87, 0.86, 0.99],
            [37.9, 7.4, 0.62, 0.88],
        ],
    );
    m.rod(BRONZE, [9.45, 0., 8.88], [36.3, 0., 8.32], 0.135);
    m.bead(LIGHT, [36.55, 0., 8.59], 0.52);
    m.carve(
        WALNUT,
        0.,
        0.74,
        &[
            [11.1, 2., 4., 1.95],
            [12., 1.9, 4.52, 2.6],
            [16., 1.76, 4.2, 2.76],
            [22., 1.8, 3.74, 2.79],
            [26., 2.28, 3.42, 2.12],
            [28.68, 3.3, 2.8, 1.09],
        ],
    );
    m.carve(
        BLACK,
        0.,
        0.74,
        &[
            [26., 2.58, 3.48, 2.27],
            [27.16, 2.77, 3.39, 2.07],
            [29., 3.3, 2.78, 1.16],
        ],
    );
}

fn longarm(m: &mut Bench) {
    stock(m);
    m.carve(
        WALNUT,
        0.,
        0.74,
        &[
            [1., 2., 2.8, 3.8],
            [5., 2., 3.29, 3.9],
            [13., 2., 3.37, 3.88],
            [24., 1.97, 2.88, 3.12],
            [33., 2.23, 2.31, 2.56],
            [35., 3.31, 1.9, 1.56],
        ],
    );
    m.lathe(
        BLUE,
        0.,
        6.,
        &[
            [2.55, 2.65],
            [13., 2.68],
            [16., 2.07],
            [33., 1.6],
            [52.7, 1.14],
            [54., 1.37],
            [55.83, 1.37],
            [56., 1.26],
        ],
    );
    m.rod(BORE, [55.9, 0., 6.], [56.05, 0., 6.], 0.84);
    m.carve(
        STEEL,
        0.,
        0.72,
        &[[31., 3.98, 2.55, 3.72], [32.5, 4., 2.5, 3.74]],
    );
    m.band(BLUE, [52.45, 0., 6.], [54.1, 0., 6.], 1.61);
    m.carve(
        BLUE,
        0.,
        0.5,
        &[
            [50.74, 7.28, 0.44, 0.44],
            [53., 8.21, 0.53, 1.76],
            [53.76, 8.29, 0.53, 1.83],
        ],
    );
    // A loading gate on the near side, below the telescope.
    m.carve(
        STEEL,
        -2.62,
        0.42,
        &[
            [1.31, 4.6, 0.78, 2.74],
            [1.84, 4.6, 0.94, 3.21],
            [10.61, 4.6, 0.91, 3.21],
            [11.27, 4.6, 0.68, 2.91],
        ],
    );
    m.carve(
        BORE,
        -3.48,
        0.37,
        &[[1.94, 4.63, 0.29, 2.62], [10.4, 4.63, 0.29, 2.56]],
    );
    m.rod(BRASS, [2., -3.54, 1.91], [10., -3.58, 1.91], 0.21);
    // The bells of the telescope and its knurled focusing ring.
    for x in [9., 19.] {
        m.carve(
            BLACK,
            0.,
            0.48,
            &[[x - 1.08, 8.87, 1.39, 2.3], [x + 1.08, 8.87, 1.38, 2.3]],
        );
        m.band(BLUE, [x - 1., 0., 11.4], [x + 1., 0., 11.4], 2.27);
        m.band(BRASS, [x - 0.18, 0., 11.4], [x + 0.18, 0., 11.4], 2.32);
    }
    m.lathe(
        BLUE,
        0.,
        11.4,
        &[
            [-1.42, 2.74],
            [-1.12, 2.9],
            [3.3, 2.91],
            [4.1, 2.7],
            [6., 1.98],
            [7., 1.85],
            [20.6, 1.85],
            [23.87, 2.9],
            [25., 3.21],
            [29., 3.21],
            [29.24, 2.94],
        ],
    );
    m.band(BLACK, [-2.2, 0., 11.4], [0., 0., 11.4], 3.23);
    m.band(BRASS, [-2.29, 0., 11.4], [-1.74, 0., 11.4], 3.27);
    m.band(BLACK, [-2.68, 0., 11.4], [-2.14, 0., 11.4], 2.94);
    m.lathe(
        GLASS,
        0.,
        11.4,
        &[[-3.13, 0.45], [-3.09, 1.33], [-2.88, 2.08], [-2.65, 2.58]],
    );
    // A faint alignment mark on the curved glass.
    m.rod(BORE, [-3.15, -1.56, 11.4], [-3.15, 1.56, 11.4], 0.048);
    m.rod(BORE, [-3.15, 0., 9.7], [-3.15, 0., 13.1], 0.048);
    m.bead(Ink(0x758993, Finish::Lens), [-2.96, -1.34, 12.58], 0.21);
    m.band(BLACK, [25.68, 0., 11.4], [28.7, 0., 11.4], 3.42);
    m.band(BRASS, [28.3, 0., 11.4], [28.85, 0., 11.4], 3.48);
    m.band(GLASS, [29.11, 0., 11.4], [29.38, 0., 11.4], 2.75);
    for side in [Vec3::Z, Vec3::NEG_Y] {
        let p = |length: f32| (Vec3::new(14., 0., 11.4) + side * length).to_array();
        m.band(STEEL, p(1.34), p(2.42), 1.38);
        m.band(BRASS, p(2.1), p(2.64), 1.58);
        m.band(BLACK, p(2.57), p(3.21), 1.42);
    }
    for i in 0..24 {
        let (s, c) = (std::f32::consts::TAU * i as f32 / 24.).sin_cos();
        m.rod(
            STEEL,
            [-1.54, s * 3.2, 11.4 + c * 3.2],
            [-0.38, s * 3.2, 11.4 + c * 3.2],
            0.091,
        );
    }
}

fn slide(m: &mut Bench, gun: Gun) {
    match gun {
        Gun::Scattergun => barrels(m),
        Gun::Longarm => {
            m.lathe(
                STEEL,
                0.,
                5.72,
                &[
                    [-4.9, 1.5],
                    [-4.5, 1.98],
                    [-1.7, 1.98],
                    [-1., 2.39],
                    [1.5, 2.39],
                    [2., 2.02],
                    [4., 2.02],
                ],
            );
            m.band(BRONZE, [-2.74, 0., 5.72], [-2.24, 0., 5.72], 2.15);
            screw(m, [-4.96, 0., 5.72], 1.14, BLUE);
            m.wire(
                STEEL,
                0.68,
                &[[1., 1.84, 5.6], [1., 4.8, 5.25], [1., 7.4, 4.2]],
            );
            m.bead(BLUE, [1., 7.4, 4.2], 1.77);
        }
        Gun::Nailer => {
            m.band(STEEL, [4., 0., -13.6], [22., 0., 1.4], 1.93);
            m.rod(BRASS, [6.6, 0., -13.2], [20., 0., -2.27], 1.09);
            m.carve(
                BLUE,
                0.,
                0.46,
                &[
                    [-5., -13., 1.8, 0.7],
                    [-4.1, -13., 2.2, 1.13],
                    [5., -13., 2.2, 1.15],
                    [7.25, -12., 1.84, 1.09],
                ],
            );
        }
        _ => cartridge(m, gun),
    }
}

/// Six separate pipes, a toothed front collar and a row of hot exhaust ports
/// under the ribs of the cast breech.
fn organ(m: &mut Bench) {
    m.rod(WALNUT, [26., 0., -9.85], [26., 0., 4.], 2.22);
    m.band(BLUE, [26., 0., -10.14], [26., 0., -8.8], 2.65);
    m.rod(STEEL, [11., 0., 0.93], [31., 0., 0.93], 1.6);
    m.carve(
        BLUE,
        0.,
        0.64,
        &[
            [-9.72, 7.77, 3.98, 3.86],
            [-8.26, 7.81, 5.48, 5.08],
            [-5.7, 7.2, 6.18, 6.39],
            [0., 6.96, 6.41, 7.35],
            [10., 6.82, 6.38, 7.42],
            [13., 6.5, 6.1, 6.72],
        ],
    );
    m.carve(
        BLACK,
        0.,
        0.66,
        &[[-10., 7.74, 3.15, 3.32], [-9.66, 7.74, 3.62, 3.69]],
    );
    for (i, w) in [(-1., 1.62), (0., 2.21), (1., 1.62)] {
        let z = 7.8 + i * 1.35;
        m.rod(BORE, [-10.05, -w, z], [-10.05, w, z], 0.47);
        m.rod(SPARK, [-10.48, -w * 0.81, z], [-10.48, w * 0.81, z], 0.13);
    }
    for s in [-1., 1.] {
        m.wire(
            BRONZE,
            0.44,
            &[
                [-8.76, s * 3.1, 11.23],
                [-5., s * 4., 12.99],
                [1., s * 4., 13.65],
                [10.78, s * 4., 13.63],
                [13.2, s * 3.8, 11.08],
            ],
        );
        for i in 0..5 {
            let x = -2.54 + i as f32 * 2.7;
            m.carve(
                BLACK,
                s * 6.3,
                0.54,
                &[[x, 6.73, 0.41, 2.44], [x + 1.37, 6.73, 0.46, 2.64]],
            );
            m.carve(
                SPARK,
                s * 6.72,
                0.48,
                &[[x + 0.38, 6.73, 0.08, 1.97], [x + 0.98, 6.73, 0.08, 2.27]],
            );
        }
    }
    m.carve(
        RED,
        0.,
        0.73,
        &[
            [-8.28, 12., 2.1, 0.98],
            [-6., 12.68, 2.52, 1.55],
            [-1., 13.13, 2.66, 1.81],
            [9.8, 13.11, 2.68, 1.83],
            [12.52, 12.28, 2.12, 1.04],
        ],
    );
    for x in [-1., 1.54, 4.08, 6.62, 9.16] {
        m.carve(
            BLACK,
            0.,
            0.58,
            &[[x - 0.88, 14.33, 1.86, 0.84], [x + 0.68, 14.21, 1.83, 0.78]],
        );
        m.rod(
            BRASS,
            [x - 0.77, -1.62, 14.98],
            [x - 0.77, 1.62, 14.98],
            0.27,
        );
    }
    m.band(BLACK, [11.48, 0., 6.5], [15.9, 0., 6.5], 6.84);
    m.band(BRASS, [12.2, 0., 6.5], [13.06, 0., 6.5], 6.93);
    m.band(BLUE, [21., 0., 6.5], [22.87, 0., 6.5], 5.87);
    m.band(BLUE, [32., 0., 6.5], [35.65, 0., 6.5], 5.97);
    m.band(BRONZE, [34., 0., 6.5], [34.61, 0., 6.5], 6.05);
}

const PORCELAIN: Ink = Ink(0xb7b4a1, Finish::Matt);
const COPPER: Ink = Ink(0x9c5e40, Finish::Brass);

fn cradle(m: &mut Bench) {
    m.carve(
        BLUE,
        0.,
        0.51,
        &[
            [-7., 6., 2.4, 2.6],
            [-4.8, 5.7, 3.4, 3.73],
            [0., 5., 4.1, 4.97],
            [9.5, 4.8, 4.14, 4.98],
            [15., 4.2, 3.7, 4.43],
            [18., 3.1, 3.1, 3.4],
            [23., 2.6, 2.9, 3.2],
            [25., 3.2, 2.25, 2.52],
        ],
    );
    m.carve(
        WALNUT,
        0.,
        0.64,
        &[
            [14., 1.89, 3.27, 2.33],
            [15., 1.27, 3.72, 2.84],
            [21., 1.18, 3.7, 2.86],
            [24., 1.36, 3.38, 2.54],
            [26.5, 2.37, 2.83, 1.82],
        ],
    );
}

/// The slag thrower carries a riveted pressure vessel. A red arc marks the
/// dangerous part of the dial and the needle has a short counterweight.
fn slag(m: &mut Bench) {
    cradle(m);
    let z = 9.;
    m.lathe(
        RED,
        0.,
        z,
        &[
            [-8.4, 4.],
            [-7.6, 5.24],
            [-6.3, 6.24],
            [-4.15, 6.69],
            [7.95, 6.69],
            [10.2, 6.18],
            [12.5, 4.43],
            [13., 3.67],
        ],
    );
    for x in [-5.16, 6.18] {
        m.band(BLUE, [x, 0., z], [x + 1.78, 0., z], 6.94);
        m.band(BRONZE, [x + 0.34, 0., z], [x + 0.78, 0., z], 7.);
    }
    for s in [-1., 1.] {
        m.wire(
            BRONZE,
            0.57,
            &[
                [-6.42, s * 4.08, 12.71],
                [-3.4, s * 4.99, 14.56],
                [8.65, s * 4.99, 14.56],
                [13.82, s * 3.26, 10.8],
                [17., s * 3.26, 8.48],
            ],
        );
        m.wire(
            BLACK,
            0.84,
            &[
                [8., s * 5.57, 6.7],
                [10., s * 6.5, 5.83],
                [14., s * 6.5, 5.18],
                [19., s * 3.4, 6.88],
            ],
        );
    }
    m.lathe(
        BLUE,
        0.,
        z,
        &[[-10.06, 4.25], [-9.58, 4.76], [-7.7, 4.81], [-6.94, 4.73]],
    );
    m.band(BRASS, [-10.58, 0., z], [-9.88, 0., z], 4.32);
    m.band(BLACK, [-10.71, 0., z], [-10.42, 0., z], 3.89);
    m.rod(
        Ink(0xdac89c, Finish::Matt),
        [-10.75, 0., z],
        [-10.68, 0., z],
        3.61,
    );
    for i in 0..25 {
        let (s, c) = ((i as f32 - 12.) * 0.19).sin_cos();
        let (r, w) = if i % 3 == 0 {
            (2.31, 0.106)
        } else {
            (2.83, 0.054)
        };
        m.rod(
            if i > 19 { RED } else { BORE },
            [-10.82, s * r, z + c * r],
            [-10.82, s * 3.28, z + c * 3.28],
            w,
        );
    }
    m.band(BLACK, [-11.26, 0., z], [-10.8, 0., z], 0.46);
    m.rod(BRASS, [-11.33, 0., z], [-11.1, 0., z], 0.28);
    m.lathe(
        BLUE,
        0.,
        6.,
        &[
            [11., 4.3],
            [15., 4.12],
            [19., 3.94],
            [22., 3.62],
            [27., 3.42],
            [31., 4.8],
            [35.8, 5.36],
        ],
    );
    for x in [15., 18., 21.] {
        m.band(STEEL, [x, 0., 6.], [x + 1.18, 0., 6.], 4.36);
    }
    m.band(BRONZE, [24., 0., 6.], [26., 0., 6.], 3.94);
    m.band(SPARK, [28., 0., 6.], [29., 0., 6.], 4.28);
    m.band(BLACK, [33., 0., 6.], [36., 0., 6.], 5.54);
    m.rod(SPARK, [35.7, 0., 6.], [36.08, 0., 6.], 4.53);
    m.rod(BORE, [36., 0., 6.], [36.14, 0., 6.], 3.5);
}

fn saw(m: &mut Bench) {
    // The thin blade runs between two gull-wing guides. A sloping, offset
    // gearbox leaves the leading teeth and the spindle visible above the hands.
    m.carve(
        STEEL,
        0.,
        0.68,
        &[
            [-8., 5.72, 2.77, 3.04],
            [-6., 5.62, 3.74, 3.82],
            [-4., 5.36, 4.42, 4.62],
            [3., 5., 4.46, 4.94],
            [8., 4.6, 4.1, 4.68],
            [13., 3.72, 3.72, 4.08],
            [18., 2.46, 3.26, 3.15],
            [28., 2., 2.68, 2.66],
        ],
    );
    m.carve(
        RED,
        0.,
        0.65,
        &[
            [-7., 7.14, 2.56, 1.9],
            [-5.46, 7.53, 3.26, 2.76],
            [1., 7.54, 3.4, 2.76],
            [11., 6.48, 2.56, 2.47],
            [14.5, 5.06, 1.74, 1.67],
        ],
    );
    m.lathe(
        BLACK,
        0.,
        5.28,
        &[[-8.75, 2.31], [-8.44, 2.66], [-7., 2.74]],
    );
    m.band(STEEL, [-9.13, 0., 5.28], [-8.62, 0., 5.28], 1.82);
    screw(m, [-9.21, 0., 5.28], 0.81, BRASS);
    for s in [-1., 1.] {
        m.wire(
            BRONZE,
            0.65,
            &[
                [-0.4, s * 3.58, 5.75],
                [5., s * 4.68, 5.55],
                [11.27, s * 5.2, 5.1],
                [17.6, s * 9.39, 4.87],
                [26.5, s * 9.36, 4.87],
            ],
        );
        m.carve(
            BLUE,
            9.37 * s,
            0.48,
            &[
                [16., 4.57, 0.62, 1.11],
                [20., 4.83, 0.91, 1.78],
                [27., 5.1, 0.8, 1.66],
                [31., 5.42, 0.46, 0.83],
            ],
        );
        m.band(BRASS, [23., 9.37 * s, 6.32], [23., 9.37 * s, 6.79], 0.5);
    }
    for i in 0..6 {
        let x = -4.4 + i as f32 * 1.76;
        m.carve(
            BLACK,
            0.,
            0.38,
            &[
                [x, 9.7 - 0.085 * x.max(0.), 2.22, 0.77],
                [x + 0.74, 9.6 - 0.085 * x.max(0.), 2.19, 0.68],
            ],
        );
    }
    m.band(BLUE, [27., 0., 3.], [27., 0., 5.75], 3.7);
    m.band(BLACK, [27., 0., 6.5], [27., 0., 6.87], 3.34);
    m.band(BRASS, [27., 0., 6.8], [27., 0., 7.43], 1.71);
    m.band(BLUE, [27., 0., 7.33], [27., 0., 7.94], 0.93);
}

/// Three banks of copper coils on porcelain, with the charge running in
/// the gap between each pair. The two electrodes curve towards each other.
fn arc(m: &mut Bench) {
    cradle(m);
    m.lathe(
        BLUE,
        0.,
        7.,
        &[
            [-9.5, 2.4],
            [-8.9, 3.54],
            [-5.4, 4.52],
            [-2., 4.7],
            [10., 4.67],
            [13., 3.8],
        ],
    );
    m.band(BRONZE, [-8.3, 0., 7.], [-7.6, 0., 7.], 4.12);
    m.band(BORE, [-9.83, 0., 7.], [-9.29, 0., 7.], 2.42);
    m.band(BRASS, [-9.92, 0., 7.], [-9.58, 0., 7.], 2.47);
    m.band(BLACK, [-10.02, 0., 7.], [-9.84, 0., 7.], 2.24);
    for offset in [-1., 0., 1.] {
        let y = offset * 1.28;
        m.band(BRASS, [-10.05, y, 7.], [-9.7, y, 7.], 0.55);
        m.rod(ICE, [-10.12, y, 7.], [-9.96, y, 7.], 0.37);
    }
    for s in [-1., 1.] {
        m.wire(
            COPPER,
            0.57,
            &[
                [-7.7, s * 2.39, 9.43],
                [-4.8, s * 3.48, 10.98],
                [10., s * 3.48, 10.87],
                [14.5, s * 2.45, 8.94],
            ],
        );
        m.wire(
            COPPER,
            0.39,
            &[
                [-6., s * 3.6, 7.],
                [0., s * 5.25, 8.7],
                [9., s * 5.25, 8.7],
                [13.62, s * 3.5, 7.34],
            ],
        );
        for x in [-2.7, 7.26] {
            m.band(
                PORCELAIN,
                [x, s * 3.1, 10.04],
                [x + 1.12, s * 3.1, 10.04],
                1.61,
            );
        }
    }
    m.band(BLUE, [11., 0., 6.], [37., 0., 6.], 2.66);
    m.band(ICE, [13., 0., 6.], [32., 0., 6.], 2.98);
    for x in [13., 19.46, 25.92] {
        m.band(PORCELAIN, [x, 0., 6.], [x + 4.9, 0., 6.], 4.05);
        for i in 0..4 {
            let at = x + i as f32 * 1.05 + 0.38;
            m.band(COPPER, [at, 0., 6.], [at + 0.98, 0., 6.], 4.88);
        }
    }
    m.band(BLACK, [32., 0., 6.], [35.74, 0., 6.], 3.87);
    for s in [-1., 1.] {
        m.wire(
            STEEL,
            0.86,
            &[[34., s * 2.8, 6.], [37., s * 3.6, 6.], [41.15, s * 2.1, 6.]],
        );
        m.bead(ICE, [41.16, s * 2.1, 6.], 0.92);
    }
}

/// A long point of frozen light between blued steel fins.
fn lance(m: &mut Bench) {
    cradle(m);
    m.lathe(
        BLUE,
        0.,
        6.,
        &[[16., 3.13], [27., 3.21], [35., 2.34], [44., 1.76]],
    );
    m.band(STEEL, [27., 0., 6.], [30., 0., 6.], 3.48);
    m.lathe(
        Ink(0x498091, Finish::Lens),
        0.,
        10.43,
        &[
            [-4.83, 2.73],
            [-3.4, 3.42],
            [10., 3.42],
            [13., 3.],
            [16., 2.42],
            [18., 1.45],
        ],
    );
    for x in [-4.3, 10.27] {
        m.band(BLUE, [x, 0., 10.43], [x + 2.01, 0., 10.43], 3.74);
        m.band(BRASS, [x + 0.76, 0., 10.43], [x + 1.31, 0., 10.43], 3.81);
    }
    m.band(STEEL, [-5.09, 0., 10.43], [-4., 0., 10.43], 3.18);
    m.band(BORE, [-5.29, 0., 10.43], [-5.02, 0., 10.43], 2.55);
    m.lathe(
        GLASS,
        0.,
        10.43,
        &[[-6.06, 1.22], [-5.83, 1.66], [-5.22, 2.14]],
    );
    m.bead(ICE, [-5.78, 0., 10.43], 0.68);
    m.lathe(
        STEEL,
        0.,
        5.72,
        &[[-7.76, 1.58], [-7.51, 1.94], [-6.65, 1.96]],
    );
    m.band(BLACK, [-7.96, 0., 5.72], [-7.63, 0., 5.72], 1.39);
    m.rod(BRASS, [-8.03, 0., 4.7], [-8.03, 0., 6.76], 0.16);
    for s in [-1., 1.] {
        m.wire(
            EDGE,
            0.36,
            &[
                [-3., s * 2.31, 13.07],
                [11., s * 2.31, 13.07],
                [16., s * 1.43, 12.35],
                [24.3, s * 1.43, 9.1],
            ],
        );
        m.rod(ICE, [-2.8, s * 3.09, 12.], [10.98, s * 3.09, 12.], 0.32);
        m.carve(
            STEEL,
            s * 2.08,
            0.43,
            &[
                [19.9, 7.71, 0.44, 1.23],
                [26., 8.15, 0.75, 2.94],
                [30., 8.33, 0.69, 2.48],
                [39., 7.3, 0.55, 1.65],
                [48.17, 6.6, 0.18, 0.41],
            ],
        );
        m.rod(ICE, [30., s * 2.77, 8.33], [43., s * 2.46, 6.95], 0.16);
    }
}

/// The parts that run when fired independently of the magazine. On a
/// weapon in the world they are baked straight into the stationary mesh.
fn works(m: &mut Bench, gun: Gun) {
    match gun {
        Gun::Nailer => {
            m.rod(STEEL, [-8.37, 0., 7.72], [-4.34, 0., 7.72], 1.19);
            // A cocking handle that folds against the end of the piston.
            m.lathe(
                EDGE,
                0.,
                7.72,
                &[[-8.78, 1.19], [-8.62, 1.41], [-8.21, 1.41]],
            );
            m.band(BLUE, [-9., 0., 7.72], [-8.72, 0., 7.72], 1.08);
            m.wire(
                BRONZE,
                0.27,
                &[
                    [-8.53, -1.34, 7.72],
                    [-9.5, -1.25, 7.72],
                    [-9.67, -0.87, 6.52],
                    [-9.67, 0.87, 6.52],
                    [-9.5, 1.25, 7.72],
                    [-8.53, 1.34, 7.72],
                ],
            );
            m.rod(BRASS, [-9.04, 0., 7.72], [-8.87, 0., 7.72], 0.48);
        }
        Gun::Organ => {
            for i in 0..6 {
                let (s, c) = (std::f32::consts::TAU * i as f32 / 6.).sin_cos();
                let (y, z) = (s * 3.91, 6.5 + c * 3.91);
                m.lathe(
                    STEEL,
                    y,
                    z,
                    &[
                        [14., 1.89],
                        [17., 1.89],
                        [18.5, 1.56],
                        [34.62, 1.51],
                        [35.5, 1.68],
                        [39.86, 1.71],
                        [40., 1.54],
                    ],
                );
                m.rod(BORE, [39.92, y, z], [40.07, y, z], 1.06);
                m.band(BLACK, [16., y, z], [18., y, z], 1.95);
            }
        }
        Gun::Slag => {
            m.rod(RED, [-11., 0., 8.07], [-11., 0., 11.84], 0.13);
        }
        Gun::Saw => {
            m.band(EDGE, [27., 0., 5.5], [27., 0., 6.29], 7.75);
            for i in 0..22 {
                let t = i as f32 * std::f32::consts::TAU / 22.;
                let on = |r: f32, th: f32, z| Vec3::new(27. + r * th.cos(), r * th.sin(), z);
                let a = on(7.5, t - 0.14, 6.45);
                let b = on(7.5, t + 0.13, 6.45);
                let c = on(9.03, t + 0.19, 6.45);
                m.facet(EDGE, [a, c, b]);
                m.facet(STEEL, [b - Vec3::Z, c - Vec3::Z, a - Vec3::Z]);
                for (u, v) in [(a, c), (c, b)] {
                    m.facet(STEEL, [u, u - Vec3::Z, v]);
                    m.facet(STEEL, [v, u - Vec3::Z, v - Vec3::Z]);
                }
            }
            m.band(STEEL, [27., 0., 6.21], [27., 0., 6.54], 6.26);
            for i in 0..6 {
                let (s, c) = (i as f32 * std::f32::consts::TAU / 6.).sin_cos();
                let (x, y) = (27. + s * 4.86, c * 4.86);
                m.rod(BLACK, [x, y, 6.45], [x, y, 6.58], 0.68);
            }
        }
        Gun::Arc => {
            for x in [13., 19.46, 25.92] {
                m.band(ICE, [x + 4.95, 0., 6.], [x + 5.42, 0., 6.], 3.98);
            }
        }
        Gun::Lance => {
            m.lathe(
                ICE,
                0.,
                6.,
                &[[38., 2.72], [43., 2.49], [50., 1.15], [54., 0.15]],
            );
        }
        Gun::Scattergun | Gun::Longarm => {}
    }
}

fn cartridge(m: &mut Bench, gun: Gun) {
    match gun {
        Gun::Slag | Gun::Arc => {
            let (r, glass, metal) = if gun == Gun::Arc {
                (3.66, ICE, BLUE)
            } else {
                (4.28, SPARK, RED)
            };
            m.band(metal, [9., 0., -10.], [9., 0., 1.], r);
            for z in [-9.42, -3.84] {
                m.band(BRASS, [9., 0., z], [9., 0., z + 0.94], r + 0.21);
            }
            m.rod(glass, [9., 0., -7.], [9., 0., -5.8], r + 0.05);
        }
        Gun::Saw => {
            m.carve(
                BLUE,
                0.,
                0.48,
                &[[4.8, -3.84, 3.83, 4.5], [13.2, -3.84, 3.8, 4.5]],
            );
            for z in [-7., -4.6, -2.2] {
                m.band(EDGE, [9., 0., z], [9., 0., z + 0.74], 5.62);
            }
        }
        Gun::Organ | Gun::Lance => {
            let (x, w) = if gun == Gun::Organ {
                (12., 4.78)
            } else {
                (10., 3.15)
            };
            m.carve(
                BRONZE,
                0.,
                0.46,
                &[
                    [x - 5., -4.67, w - 0.61, 4.71],
                    [x - 4.35, -4.58, w, 5.08],
                    [x + 4.38, -4.58, w, 5.08],
                    [x + 5., -4.67, w - 0.61, 4.71],
                ],
            );
            for offset in [-2.66, 0., 2.66] {
                m.rod(
                    if gun == Gun::Organ { BORE } else { ICE },
                    [x + offset, -w - 0.1, -4.6],
                    [x + offset, w + 0.1, -4.6],
                    1.12,
                );
            }
        }
        _ => unreachable!(),
    }
}

/// Painted flats on an iron bar, with a split claw forged out of the heel.
/// The hooked end follows the same arc as the blow, with its grip at the origin.
pub fn whole_bar() -> Shell {
    let mut m = Bench::default();
    let leather = Ink(0x5b3827, Finish::Cloth);
    let paint = Ink(0x903d32, Finish::Iron);
    m.carve(
        STEEL,
        0.,
        0.6,
        &[
            [-13.6, -0.41, 2.52, 0.12],
            [-9., 0., 2.34, 1.58],
            [-7., 0., 2.14, 2.14],
        ],
    );
    m.rod(BLACK, [-8., 0., 0.], [13., 0., 0.], 2.34);
    for i in 0..10 {
        let x = i as f32 * 2. - 7.64;
        m.band(leather, [x, 0., 0.], [x + 1.93, 0., 0.], 2.52);
    }
    m.band(BLUE, [11.87, 0., 0.], [15.4, 0., 0.], 2.78);
    for x in [11.77, 14.74] {
        m.band(BRASS, [x, 0., 0.], [x + 0.58, 0., 0.], 2.85);
    }
    m.rod(BORE, [13.61, -2.81, 0.], [13.61, 2.81, 0.], 0.87);
    m.band(BRASS, [13.61, -2.94, 0.], [13.61, 2.94, 0.], 0.71);
    for s in [-1., 1.] {
        m.rod(
            BORE,
            [13.42, s * 2.94, -0.52],
            [13.8, s * 2.94, 0.52],
            0.107,
        );
    }
    // The paint is recessed slightly between the four bright arrises.
    m.carve(
        paint,
        0.,
        0.5,
        &[[15., 0., 2.08, 2.08], [34., 0., 2.08, 2.08]],
    );
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            m.rod(
                STEEL,
                [15., s * 1.67, t * 1.67],
                [34., s * 1.67, t * 1.67],
                0.23,
            );
            m.wire(
                BRASS,
                0.11,
                &[
                    [23.3, s * 2.1, 0.],
                    [25.5, s * 2.1, t * 0.78],
                    [27.7, s * 2.1, 0.],
                ],
            );
        }
    }
    for x in [30.61, 31.76] {
        m.band(BRASS, [x, 0., 0.], [x + 0.49, 0., 0.], 2.54);
    }
    m.band(BLUE, [32.81, 0., 0.], [34.45, 0., 0.], 2.68);
    let ring = |x, z, y, w: f32, a, b| (Vec3::new(x, y, z), Vec3::Y * w, Vec3::new(a, 0., b));
    m.sweep(
        STEEL,
        16,
        0.59,
        &[
            ring(34., 0., 0., 2.18, 0., 2.15),
            ring(37., 0.16, 0., 2.18, -0.21, 2.17),
            ring(39.6, 0.66, 0., 2.24, -0.74, 2.12),
            ring(41.8, 1.78, 0., 2.38, -1.34, 1.87),
            ring(43.59, 3.54, 0., 2.67, -1.87, 1.39),
            ring(44.6, 5.64, 0., 2.93, -2.13, 0.66),
            ring(44.83, 7.83, 0., 3.18, -2.09, -0.23),
            ring(44.32, 9.78, 0., 3.28, -1.82, -0.83),
        ],
    );
    for s in [-1., 1.] {
        let split = ring(40.82, 14.58, s * 1.81, 1.22, -0.86, -0.88);
        m.sweep(
            STEEL,
            16,
            0.47,
            &[
                ring(44.56, 9.26, s * 1.52, 1.57, -1.81, -0.81),
                ring(43.48, 11.44, s * 1.71, 1.49, -1.63, -1.14),
                ring(42.24, 13.07, s * 1.77, 1.37, -1.22, -1.03),
                split,
            ],
        );
        m.sweep(
            EDGE,
            16,
            0.47,
            &[split, ring(37.52, 17.42, s * 1.89, 0.84, -0.16, -0.22)],
        );
    }
    m.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arms::Part;

    #[test]
    fn the_polished_sides_of_every_weapon_face_the_light() {
        let check = |shell: Shell, name: &str| {
            let at = |i: u32| Vec3::from(shell.places[i as usize]);
            let normal = |i: u32| Vec3::from(shell.normals[i as usize]);
            // Back faces are culled. A turn in the wrong direction would
            // leave a hole or an inverted reflection along the bevel.
            for triangle in shell.indices.as_chunks::<3>().0 {
                let [a, b, c] = triangle.map(at);
                let face = (b - a).cross(c - a);
                let [na, nb, nc] = triangle.map(normal);
                assert!(
                    face.dot(na + nb + nc) > 0.,
                    "{name} {triangle:?} at {a}, {b}, {c}"
                );
            }
        };
        check(whole_bar(), "bar");
        for gun in Gun::ALL {
            check(whole_gun(gun), &format!("{gun:?}"));
            for part in Part::ALL {
                check(on_the_gun(gun, part), &format!("{gun:?} {part:?}"));
            }
        }
        check(rifle_clip(4), "stripper clip");
        check(empty_case(), "spent case");
        check(shotgun_shell(), "shell");
    }
}
