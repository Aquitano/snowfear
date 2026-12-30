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
use turning::{Bench, Ink, around};

const BORE: Ink = Ink(0x101419, Finish::Matt);
const BLACK: Ink = Ink(0x20232b, Finish::Iron);
const BLUE: Ink = Ink(0x273440, Finish::Blued);
const STEEL: Ink = Ink(0x415060, Finish::Blued);
const EDGE: Ink = Ink(0x8795a0, Finish::Blued);
const BRASS: Ink = Ink(0xb1884a, Finish::Brass);
const LIGHT: Ink = Ink(0xe4c783, Finish::Brass);
const BRONZE: Ink = Ink(0x715031, Finish::Brass);
const COPPER: Ink = Ink(0x9c5e40, Finish::Brass);
const PORCELAIN: Ink = Ink(0xb7b4a1, Finish::Matt);
const WALNUT: Ink = Ink(0x794025, Finish::Varnish);
const RED: Ink = Ink(0x944033, Finish::Iron);
const GLASS: Ink = Ink(0x0b2630, Finish::Lens);
const SPARK: Ink = Ink(0x01ff9a49, Finish::Matt);
const ICE: Ink = Ink(0x019bf4ed, Finish::Matt);

pub fn gun_frame(gun: Gun) -> Shell {
    Bench::make(|m| frame(m, gun))
}

pub fn gun_slide(gun: Gun) -> Shell {
    Bench::make(|m| slide(m, gun))
}

pub fn gun_works(gun: Gun) -> Shell {
    Bench::make(|m| works(m, gun))
}

pub fn whole_gun(gun: Gun) -> Shell {
    Bench::make(|m| {
        frame(m, gun);
        slide(m, gun);
        works(m, gun);
    })
}

fn frame(m: &mut Bench, gun: Gun) {
    // The rifles have a curved wrist cut in one piece with the butt.
    if !matches!(gun, Gun::Scattergun | Gun::Longarm) {
        m.rod(WALNUT, [-4., 0., -12.], [0.8, 0., 2.], 2.45);
        m.band(BLUE, [-4.25, 0., -12.6], [-3.8, 0., -11.3], 2.76);
        m.with(STEEL).thick(0.42).wire(&[
            [0., 0., -4.],
            [4.4, 0., -4.],
            [6.1, 0., -2.6],
            [6.1, 0., 2.],
        ]);
        m.with(BRASS)
            .thick(0.42)
            .wire(&[[3.6, 0., -2.7], [3., 0., -1.6], [3.6, 0., 1.4]]);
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
    m.with(WALNUT).square(0.74).carve(&[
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
    ]);
    m.with(BLACK).square(0.74).carve(&[
        [-32.5, -4., 3., 6.5],
        [-32., -4., 3.4, 6.85],
        [-30.8, -4., 3.4, 6.85],
    ]);
    m.with(BRONZE)
        .square(0.74)
        .carve(&[[-30.83, -4., 3.46, 6.9], [-30.54, -4., 3.48, 6.89]]);
    m.with(BLUE).square(0.6).carve(&[
        [-9.4, 1.66, 0.4, 0.16],
        [-6., 2.22, 0.72, 0.28],
        [-2., 4.7, 0.75, 0.42],
        [3., 6., 1.6, 0.7],
    ]);
    m.with(BLUE).thick(0.38).wire(&[
        [-4., 0., -3.4],
        [2.5, 0., -3.2],
        [4.8, 0., -2.7],
        [6.1, 0., -1.2],
        [6.1, 0., 1.],
    ]);
    m.with(BRASS)
        .thick(0.38)
        .wire(&[[3.1, 0., -2.35], [2.3, 0., -1.3], [2.7, 0., 0.8]]);
}

/// A pneumatic riveter. A piston projects from a cast housing, with a folded
/// shroud over the slide, a return line below and a fork protecting the bead.
fn nailer(m: &mut Bench) {
    m.with(BLUE).square(0.48).carve(&[
        [-6.6, 7.3, 2.52, 2.58],
        [-5.5, 7.2, 3.6, 3.74],
        [-3.4, 6.5, 3.95, 4.86],
        [0., 5.9, 3.98, 5.54],
        [11., 5.8, 3.7, 5.56],
        [15., 6.2, 3.3, 4.58],
        [17., 6.9, 3.1, 3.6],
    ]);
    m.with(STEEL).square(0.66).carve(&[
        [-5.3, 8.35, 3.15, 2.65],
        [-4.7, 8.6, 3.68, 3.06],
        [-3.9, 8.64, 3.77, 3.15],
        [9., 8.6, 3.81, 3.2],
        [14., 8.2, 3.55, 3.],
        [15.2, 8., 3.39, 2.68],
    ]);
    // Red enamel on both sides of the cold metal.
    m.both_sides(|m| {
        m.with(RED).beside(3.87).square(0.53).carve(&[
            [-3., 5.43, 0.22, 1.65],
            [-2.2, 5.58, 0.37, 2.18],
            [6., 5.45, 0.38, 2.18],
            [9., 5.1, 0.15, 1.64],
        ]);
        for x in [-1.6, 6.2] {
            m.rod(BRASS, [x, 3.94, 5.46], [x, 4.28, 5.46], 0.44);
        }
        m.with(BRONZE).thick(0.35).wire(&[
            [4., 3.8, 3.],
            [11., 3.75, 3.],
            [15.2, 2.98, 4.3],
            [18., 1.9, 5.85],
        ]);
    });
    // The exposed piston on the back of the casting.
    m.with(BLACK)
        .up(7.72)
        .lathe(&[[-7.62, 2.63], [-7.1, 2.99], [-5.52, 2.99], [-4.9, 2.8]]);
    m.ring(BRASS, 7.72, [-6.6, -6.12], 3.09);
    m.with(STEEL)
        .up(7.72)
        .lathe(&[[-8.3, 1.94], [-8.02, 2.32], [-7.52, 2.34]]);
    m.rod(BORE, [-8.34, 0., 7.72], [-8.2, 0., 7.72], 1.66);
    for x in [9., 10.4, 11.8] {
        let falls = (x - 9.) * 0.095;
        m.with(BLUE).square(0.66).carve(&[
            [x, 8.64 - falls, 3.98, 3.22],
            [x + 0.74, 8.57 - falls, 3.94, 3.18],
        ]);
    }
    // The rear saddle and blade sight.
    m.with(BLUE).square(0.41).carve(&[
        [-3.9, 11.46, 2.38, 0.54],
        [-3.55, 11.57, 2.38, 0.66],
        [0., 11.52, 2.25, 0.66],
        [1.2, 11.26, 1.7, 0.32],
    ]);
    m.both_sides(|m| {
        m.with(BLUE).beside(1.49).square(0.52).carve(&[
            [-3.85, 12.42, 0.61, 1.03],
            [-3.55, 12.64, 0.74, 1.25],
            [-2.7, 12.6, 0.74, 1.2],
            [-0.2, 11.99, 0.48, 0.44],
        ]);
        m.rod(LIGHT, [-3.9, 1.49, 12.84], [-3.7, 1.49, 12.84], 0.23);
    });
    m.with(BLACK).square(0.46).carve(&[
        [1.21, 11.76, 1., 0.24],
        [11., 11.53, 0.94, 0.28],
        [14., 11., 0.74, 0.21],
    ]);
    m.with(BLACK).up(7.).lathe(&[
        [14., 3.1],
        [16., 3.3],
        [17.6, 2.5],
        [21., 2.5],
        [22., 2.33],
        [24., 2.03],
        [25., 1.62],
        [30., 1.48],
    ]);
    m.ring(BRASS, 7., [15.5, 16.36], 3.41);
    m.ring(EDGE, 7., [20., 21.5], 2.65);
    m.ring(STEEL, 7., [24., 27.], 2.34);
    m.with(BLUE).square(0.48).carve(&[
        [23., 9., 0.58, 0.5],
        [25.3, 10., 0.68, 2.],
        [26.5, 10., 0.58, 2.],
    ]);
    m.bead(SPARK, [25.68, 0., 12.], 0.42);
    m.rod(BORE, [29.9, 0., 7.], [30.07, 0., 7.], 1.08);
    m.with(BLUE).thick(1.1).wire(&[
        [14., 0., 2.2],
        [16., 0., 0.05],
        [19., 0., 0.05],
        [24., 0., 5.7],
    ]);
}

/// Side by side. The two hammers flank the thumb lever. The rounded fences
/// on either side leave the hinge clear for the barrels to drop.
fn scattergun(m: &mut Bench) {
    stock(m);
    m.with(BLUE).square(0.57).carve(&[
        [-2.4, 4.6, 2.6, 2.34],
        [-1.2, 4.55, 3.12, 3.15],
        [1., 4.52, 4.15, 3.98],
        [4., 4.15, 4.82, 4.34],
        [7.8, 4.48, 5., 4.58],
        [8.65, 4.5, 5., 4.52],
    ]);
    m.with(BRONZE).square(0.51).carve(&[
        [1., 1.55, 3.12, 1.31],
        [5.3, 1.83, 4.82, 2.18],
        [9., 1.7, 4.85, 2.12],
        [11., 1.33, 4.22, 1.66],
        [15.85, 1.3, 4.28, 1.38],
    ]);
    m.both_sides(|m| {
        m.with(STEEL).beside(2.5).up(6.).lathe(&[
            [4.8, 2.05],
            [6., 2.51],
            [7.6, 2.75],
            [8.68, 2.73],
        ]);
        m.band(EDGE, [7.8, 2.5, 6.], [8.18, 2.5, 6.], 2.81);
        m.band(BLUE, [15.8, 3.76, 1.3], [15.8, 4.86, 1.3], 1.32);
        m.band(BRASS, [15.8, 4.68, 1.3], [15.8, 5.06, 1.3], 0.87);
        // Long, swept hammers with flat spurs and a brass pivot.
        m.with(STEEL).beside(3.54).square(0.47).carve(&[
            [-2.7, 10.38, 0.56, 0.28],
            [-2.2, 10.42, 0.78, 0.51],
            [-1., 10.12, 0.7, 0.68],
            [0., 9.26, 0.55, 0.96],
            [0.92, 7.26, 0.53, 2.31],
            [2.6, 5.66, 0.64, 2.43],
            [3.46, 5.23, 0.59, 1.1],
        ]);
        m.band(BRASS, [1.95, 3.8, 5.6], [1.95, 4.48, 5.6], 0.78);
        m.rod(BORE, [1.95, 4.45, 5.6], [1.95, 4.53, 5.6], 0.31);
        for x in [-2.14, -1.74, -1.34] {
            let z = 10.88 - (x + 2.14) * 0.17;
            m.rod(EDGE, [x, 3.01, z], [x, 4.07, z], 0.095);
        }
        m.with(BRASS).thick(0.11).wire(&[
            [1.3, 1.45, 8.22],
            [3.4, 1.62, 8.31],
            [6.2, 1.34, 8.77],
            [7.6, 1.14, 8.94],
        ]);
    });
    m.band(BLACK, [4.62, 0., 7.65], [4.62, 0., 9.21], 1.39);
    m.band(BRASS, [4.62, 0., 9.02], [4.62, 0., 9.4], 1.08);
    m.with(STEEL).square(0.6).carve(&[
        [-3.75, 7., 0.46, 0.18],
        [-3.12, 7.24, 1.26, 0.5],
        [-2.2, 7.4, 1.44, 0.56],
        [-0.31, 7.97, 0.86, 0.55],
        [2., 8.68, 0.56, 0.44],
        [4.74, 8.94, 0.96, 0.38],
    ]);
    m.bead(BRASS, [-2.47, 0., 7.66], 0.57);
}

fn barrels(m: &mut Bench) {
    m.both_sides(|m| {
        m.with(BLUE).beside(2.5).up(6.).lathe(&[
            [8.78, 2.58],
            [9.33, 2.73],
            [13.2, 2.71],
            [18., 2.52],
            [23., 2.34],
            [36.9, 2.26],
            [37.6, 2.33],
            [38., 2.22],
        ]);
        m.band(BLACK, [9.3, 2.5, 6.], [11.68, 2.5, 6.], 2.84);
        m.band(BRASS, [11.48, 2.5, 6.], [11.86, 2.5, 6.], 2.87);
        m.rod(BORE, [8.73, 2.5, 6.], [38.05, 2.5, 6.], 1.87);
    });
    m.with(STEEL).square(0.43).carve(&[
        [8.78, 7.8, 0.91, 1.04],
        [13.4, 7.87, 0.86, 0.99],
        [37.9, 7.4, 0.62, 0.88],
    ]);
    m.rod(BRONZE, [9.45, 0., 8.88], [36.3, 0., 8.32], 0.135);
    m.bead(LIGHT, [36.55, 0., 8.59], 0.52);
    m.with(WALNUT).square(0.74).carve(&[
        [11.1, 2., 4., 1.95],
        [12., 1.9, 4.52, 2.6],
        [16., 1.76, 4.2, 2.76],
        [22., 1.8, 3.74, 2.79],
        [26., 2.28, 3.42, 2.12],
        [28.68, 3.3, 2.8, 1.09],
    ]);
    m.with(BLACK).square(0.74).carve(&[
        [26., 2.58, 3.48, 2.27],
        [27.16, 2.77, 3.39, 2.07],
        [29., 3.3, 2.78, 1.16],
    ]);
}

fn longarm(m: &mut Bench) {
    stock(m);
    m.with(WALNUT).square(0.74).carve(&[
        [1., 2., 2.8, 3.8],
        [5., 2., 3.29, 3.9],
        [13., 2., 3.37, 3.88],
        [24., 1.97, 2.88, 3.12],
        [33., 2.23, 2.31, 2.56],
        [35., 3.31, 1.9, 1.56],
    ]);
    m.with(BLUE).up(6.).lathe(&[
        [2.55, 2.65],
        [13., 2.68],
        [16., 2.07],
        [33., 1.6],
        [52.7, 1.14],
        [54., 1.37],
        [55.83, 1.37],
        [56., 1.26],
    ]);
    m.rod(BORE, [55.9, 0., 6.], [56.05, 0., 6.], 0.84);
    m.with(STEEL)
        .square(0.72)
        .carve(&[[31., 3.98, 2.55, 3.72], [32.5, 4., 2.5, 3.74]]);
    m.ring(BLUE, 6., [52.45, 54.1], 1.61);
    m.with(BLUE).square(0.5).carve(&[
        [50.74, 7.28, 0.44, 0.44],
        [53., 8.21, 0.53, 1.76],
        [53.76, 8.29, 0.53, 1.83],
    ]);
    // A loading gate on the near side, below the telescope.
    m.with(STEEL).beside(-2.62).square(0.42).carve(&[
        [1.31, 4.6, 0.78, 2.74],
        [1.84, 4.6, 0.94, 3.21],
        [10.61, 4.6, 0.91, 3.21],
        [11.27, 4.6, 0.68, 2.91],
    ]);
    m.with(BORE)
        .beside(-3.48)
        .square(0.37)
        .carve(&[[1.94, 4.63, 0.29, 2.62], [10.4, 4.63, 0.29, 2.56]]);
    m.rod(BRASS, [2., -3.54, 1.91], [10., -3.58, 1.91], 0.21);
    // The bells of the telescope and its knurled focusing ring.
    for x in [9., 19.] {
        m.with(BLACK)
            .square(0.48)
            .carve(&[[x - 1.08, 8.87, 1.39, 2.3], [x + 1.08, 8.87, 1.38, 2.3]]);
        m.ring(BLUE, 11.4, [x - 1., x + 1.], 2.27);
        m.ring(BRASS, 11.4, [x - 0.18, x + 0.18], 2.32);
    }
    m.with(BLUE).up(11.4).lathe(&[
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
    ]);
    m.ring(BLACK, 11.4, [-2.2, 0.], 3.23);
    m.ring(BRASS, 11.4, [-2.29, -1.74], 3.27);
    m.ring(BLACK, 11.4, [-2.68, -2.14], 2.94);
    m.with(GLASS)
        .up(11.4)
        .lathe(&[[-3.13, 0.45], [-3.09, 1.33], [-2.88, 2.08], [-2.65, 2.58]]);
    // A faint alignment mark on the curved glass.
    m.rod(BORE, [-3.15, -1.56, 11.4], [-3.15, 1.56, 11.4], 0.048);
    m.rod(BORE, [-3.15, 0., 9.7], [-3.15, 0., 13.1], 0.048);
    m.bead(Ink(0x758993, Finish::Lens), [-2.96, -1.34, 12.58], 0.21);
    m.ring(BLACK, 11.4, [25.68, 28.7], 3.42);
    m.ring(BRASS, 11.4, [28.3, 28.85], 3.48);
    m.ring(GLASS, 11.4, [29.11, 29.38], 2.75);
    for side in [Vec3::Z, Vec3::NEG_Y] {
        let p = |length: f32| (Vec3::new(14., 0., 11.4) + side * length).to_array();
        m.band(STEEL, p(1.34), p(2.42), 1.38);
        m.band(BRASS, p(2.1), p(2.64), 1.58);
        m.band(BLACK, p(2.57), p(3.21), 1.42);
    }
    for (s, c) in around(24) {
        let (y, z) = (s * 3.2, 11.4 + c * 3.2);
        m.rod(STEEL, [-1.54, y, z], [-0.38, y, z], 0.091);
    }
}

fn slide(m: &mut Bench, gun: Gun) {
    match gun {
        Gun::Scattergun => barrels(m),
        Gun::Longarm => {
            m.with(STEEL).up(5.72).lathe(&[
                [-4.9, 1.5],
                [-4.5, 1.98],
                [-1.7, 1.98],
                [-1., 2.39],
                [1.5, 2.39],
                [2., 2.02],
                [4., 2.02],
            ]);
            m.ring(BRONZE, 5.72, [-2.74, -2.24], 2.15);
            screw(m, [-4.96, 0., 5.72], 1.14, BLUE);
            m.with(STEEL)
                .thick(0.68)
                .wire(&[[1., 1.84, 5.6], [1., 4.8, 5.25], [1., 7.4, 4.2]]);
            m.bead(BLUE, [1., 7.4, 4.2], 1.77);
        }
        Gun::Nailer => {
            m.band(STEEL, [4., 0., -13.6], [22., 0., 1.4], 1.93);
            m.rod(BRASS, [6.6, 0., -13.2], [20., 0., -2.27], 1.09);
            m.with(BLUE).square(0.46).carve(&[
                [-5., -13., 1.8, 0.7],
                [-4.1, -13., 2.2, 1.13],
                [5., -13., 2.2, 1.15],
                [7.25, -12., 1.84, 1.09],
            ]);
        }
        Gun::Organ => magazine(m, BORE, 12., 4.78),
        Gun::Lance => magazine(m, ICE, 10., 3.15),
        Gun::Slag => flask(m, RED, SPARK, 4.28),
        Gun::Arc => flask(m, BLUE, ICE, 3.66),
        Gun::Saw => {
            m.with(BLUE)
                .square(0.48)
                .carve(&[[4.8, -3.84, 3.83, 4.5], [13.2, -3.84, 3.8, 4.5]]);
            for z in [-7., -4.6, -2.2] {
                m.band(EDGE, [9., 0., z], [9., 0., z + 0.74], 5.62);
            }
        }
    }
}

/// Six separate pipes, a toothed front collar and a row of hot exhaust ports
/// under the ribs of the cast breech.
fn organ(m: &mut Bench) {
    m.rod(WALNUT, [26., 0., -9.85], [26., 0., 4.], 2.22);
    m.band(BLUE, [26., 0., -10.14], [26., 0., -8.8], 2.65);
    m.rod(STEEL, [11., 0., 0.93], [31., 0., 0.93], 1.6);
    m.with(BLUE).square(0.64).carve(&[
        [-9.72, 7.77, 3.98, 3.86],
        [-8.26, 7.81, 5.48, 5.08],
        [-5.7, 7.2, 6.18, 6.39],
        [0., 6.96, 6.41, 7.35],
        [10., 6.82, 6.38, 7.42],
        [13., 6.5, 6.1, 6.72],
    ]);
    m.with(BLACK)
        .square(0.66)
        .carve(&[[-10., 7.74, 3.15, 3.32], [-9.66, 7.74, 3.62, 3.69]]);
    for (i, w) in [(-1., 1.62), (0., 2.21), (1., 1.62)] {
        let z = 7.8 + i * 1.35;
        m.rod(BORE, [-10.05, -w, z], [-10.05, w, z], 0.47);
        m.rod(SPARK, [-10.48, -w * 0.81, z], [-10.48, w * 0.81, z], 0.13);
    }
    m.both_sides(|m| {
        m.with(BRONZE).thick(0.44).wire(&[
            [-8.76, 3.1, 11.23],
            [-5., 4., 12.99],
            [1., 4., 13.65],
            [10.78, 4., 13.63],
            [13.2, 3.8, 11.08],
        ]);
        for i in 0..5 {
            let x = -2.54 + i as f32 * 2.7;
            m.with(BLACK)
                .beside(6.3)
                .square(0.54)
                .carve(&[[x, 6.73, 0.41, 2.44], [x + 1.37, 6.73, 0.46, 2.64]]);
            m.with(SPARK)
                .beside(6.72)
                .square(0.48)
                .carve(&[[x + 0.38, 6.73, 0.08, 1.97], [x + 0.98, 6.73, 0.08, 2.27]]);
        }
    });
    m.with(RED).square(0.73).carve(&[
        [-8.28, 12., 2.1, 0.98],
        [-6., 12.68, 2.52, 1.55],
        [-1., 13.13, 2.66, 1.81],
        [9.8, 13.11, 2.68, 1.83],
        [12.52, 12.28, 2.12, 1.04],
    ]);
    for x in [-1., 1.54, 4.08, 6.62, 9.16] {
        m.with(BLACK)
            .square(0.58)
            .carve(&[[x - 0.88, 14.33, 1.86, 0.84], [x + 0.68, 14.21, 1.83, 0.78]]);
        let x = x - 0.77;
        m.rod(BRASS, [x, -1.62, 14.98], [x, 1.62, 14.98], 0.27);
    }
    m.ring(BLACK, 6.5, [11.48, 15.9], 6.84);
    m.ring(BRASS, 6.5, [12.2, 13.06], 6.93);
    m.ring(BLUE, 6.5, [21., 22.87], 5.87);
    m.ring(BLUE, 6.5, [32., 35.65], 5.97);
    m.ring(BRONZE, 6.5, [34., 34.61], 6.05);
}

fn cradle(m: &mut Bench) {
    m.with(BLUE).square(0.51).carve(&[
        [-7., 6., 2.4, 2.6],
        [-4.8, 5.7, 3.4, 3.73],
        [0., 5., 4.1, 4.97],
        [9.5, 4.8, 4.14, 4.98],
        [15., 4.2, 3.7, 4.43],
        [18., 3.1, 3.1, 3.4],
        [23., 2.6, 2.9, 3.2],
        [25., 3.2, 2.25, 2.52],
    ]);
    m.with(WALNUT).square(0.64).carve(&[
        [14., 1.89, 3.27, 2.33],
        [15., 1.27, 3.72, 2.84],
        [21., 1.18, 3.7, 2.86],
        [24., 1.36, 3.38, 2.54],
        [26.5, 2.37, 2.83, 1.82],
    ]);
}

/// The slag thrower carries a riveted pressure vessel. A red arc marks the
/// dangerous part of the dial and the needle has a short counterweight.
fn slag(m: &mut Bench) {
    cradle(m);
    let z = 9.;
    m.with(RED).up(z).lathe(&[
        [-8.4, 4.],
        [-7.6, 5.24],
        [-6.3, 6.24],
        [-4.15, 6.69],
        [7.95, 6.69],
        [10.2, 6.18],
        [12.5, 4.43],
        [13., 3.67],
    ]);
    for x in [-5.16, 6.18] {
        m.ring(BLUE, z, [x, x + 1.78], 6.94);
        m.ring(BRONZE, z, [x + 0.34, x + 0.78], 7.);
    }
    m.both_sides(|m| {
        m.with(BRONZE).thick(0.57).wire(&[
            [-6.42, 4.08, 12.71],
            [-3.4, 4.99, 14.56],
            [8.65, 4.99, 14.56],
            [13.82, 3.26, 10.8],
            [17., 3.26, 8.48],
        ]);
        m.with(BLACK).thick(0.84).wire(&[
            [8., 5.57, 6.7],
            [10., 6.5, 5.83],
            [14., 6.5, 5.18],
            [19., 3.4, 6.88],
        ]);
    });
    m.with(BLUE)
        .up(z)
        .lathe(&[[-10.06, 4.25], [-9.58, 4.76], [-7.7, 4.81], [-6.94, 4.73]]);
    m.ring(BRASS, z, [-10.58, -9.88], 4.32);
    m.ring(BLACK, z, [-10.71, -10.42], 3.89);
    let dial = Ink(0xdac89c, Finish::Matt);
    m.rod(dial, [-10.75, 0., z], [-10.68, 0., z], 3.61);
    for i in 0..25 {
        let (s, c) = ((i as f32 - 12.) * 0.19).sin_cos();
        let ink = if i > 19 { RED } else { BORE };
        let (r, w) = match i % 3 {
            0 => (2.31, 0.106),
            _ => (2.83, 0.054),
        };
        let from = [-10.82, s * r, z + c * r];
        m.rod(ink, from, [-10.82, s * 3.28, z + c * 3.28], w);
    }
    m.ring(BLACK, z, [-11.26, -10.8], 0.46);
    m.rod(BRASS, [-11.33, 0., z], [-11.1, 0., z], 0.28);
    m.with(BLUE).up(6.).lathe(&[
        [11., 4.3],
        [15., 4.12],
        [19., 3.94],
        [22., 3.62],
        [27., 3.42],
        [31., 4.8],
        [35.8, 5.36],
    ]);
    for x in [15., 18., 21.] {
        m.ring(STEEL, 6., [x, x + 1.18], 4.36);
    }
    m.ring(BRONZE, 6., [24., 26.], 3.94);
    m.ring(SPARK, 6., [28., 29.], 4.28);
    m.ring(BLACK, 6., [33., 36.], 5.54);
    m.rod(SPARK, [35.7, 0., 6.], [36.08, 0., 6.], 4.53);
    m.rod(BORE, [36., 0., 6.], [36.14, 0., 6.], 3.5);
}

fn saw(m: &mut Bench) {
    // The thin blade runs between two gull-wing guides. A sloping, offset
    // gearbox leaves the leading teeth and the spindle visible above the hands.
    m.with(STEEL).square(0.68).carve(&[
        [-8., 5.72, 2.77, 3.04],
        [-6., 5.62, 3.74, 3.82],
        [-4., 5.36, 4.42, 4.62],
        [3., 5., 4.46, 4.94],
        [8., 4.6, 4.1, 4.68],
        [13., 3.72, 3.72, 4.08],
        [18., 2.46, 3.26, 3.15],
        [28., 2., 2.68, 2.66],
    ]);
    m.with(RED).square(0.65).carve(&[
        [-7., 7.14, 2.56, 1.9],
        [-5.46, 7.53, 3.26, 2.76],
        [1., 7.54, 3.4, 2.76],
        [11., 6.48, 2.56, 2.47],
        [14.5, 5.06, 1.74, 1.67],
    ]);
    m.with(BLACK)
        .up(5.28)
        .lathe(&[[-8.75, 2.31], [-8.44, 2.66], [-7., 2.74]]);
    m.ring(STEEL, 5.28, [-9.13, -8.62], 1.82);
    screw(m, [-9.21, 0., 5.28], 0.81, BRASS);
    m.both_sides(|m| {
        m.with(BRONZE).thick(0.65).wire(&[
            [-0.4, 3.58, 5.75],
            [5., 4.68, 5.55],
            [11.27, 5.2, 5.1],
            [17.6, 9.39, 4.87],
            [26.5, 9.36, 4.87],
        ]);
        m.with(BLUE).beside(9.37).square(0.48).carve(&[
            [16., 4.57, 0.62, 1.11],
            [20., 4.83, 0.91, 1.78],
            [27., 5.1, 0.8, 1.66],
            [31., 5.42, 0.46, 0.83],
        ]);
        m.band(BRASS, [23., 9.37, 6.32], [23., 9.37, 6.79], 0.5);
    });
    for i in 0..6 {
        let x = -4.4 + i as f32 * 1.76;
        let falls = 0.085 * x.max(0.);
        m.with(BLACK).square(0.38).carve(&[
            [x, 9.7 - falls, 2.22, 0.77],
            [x + 0.74, 9.6 - falls, 2.19, 0.68],
        ]);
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
    m.with(BLUE).up(7.).lathe(&[
        [-9.5, 2.4],
        [-8.9, 3.54],
        [-5.4, 4.52],
        [-2., 4.7],
        [10., 4.67],
        [13., 3.8],
    ]);
    m.ring(BRONZE, 7., [-8.3, -7.6], 4.12);
    m.ring(BORE, 7., [-9.83, -9.29], 2.42);
    m.ring(BRASS, 7., [-9.92, -9.58], 2.47);
    m.ring(BLACK, 7., [-10.02, -9.84], 2.24);
    for y in [-1.28, 0., 1.28] {
        m.band(BRASS, [-10.05, y, 7.], [-9.7, y, 7.], 0.55);
        m.rod(ICE, [-10.12, y, 7.], [-9.96, y, 7.], 0.37);
    }
    m.both_sides(|m| {
        m.with(COPPER).thick(0.57).wire(&[
            [-7.7, 2.39, 9.43],
            [-4.8, 3.48, 10.98],
            [10., 3.48, 10.87],
            [14.5, 2.45, 8.94],
        ]);
        m.with(COPPER).thick(0.39).wire(&[
            [-6., 3.6, 7.],
            [0., 5.25, 8.7],
            [9., 5.25, 8.7],
            [13.62, 3.5, 7.34],
        ]);
        for x in [-2.7, 7.26] {
            m.band(PORCELAIN, [x, 3.1, 10.04], [x + 1.12, 3.1, 10.04], 1.61);
        }
    });
    m.ring(BLUE, 6., [11., 37.], 2.66);
    m.ring(ICE, 6., [13., 32.], 2.98);
    for x in [13., 19.46, 25.92] {
        m.ring(PORCELAIN, 6., [x, x + 4.9], 4.05);
        for i in 0..4 {
            let at = x + i as f32 * 1.05 + 0.38;
            m.ring(COPPER, 6., [at, at + 0.98], 4.88);
        }
    }
    m.ring(BLACK, 6., [32., 35.74], 3.87);
    m.both_sides(|m| {
        m.with(STEEL)
            .thick(0.86)
            .wire(&[[34., 2.8, 6.], [37., 3.6, 6.], [41.15, 2.1, 6.]]);
        m.bead(ICE, [41.16, 2.1, 6.], 0.92);
    });
}

/// A long point of frozen light between blued steel fins.
fn lance(m: &mut Bench) {
    cradle(m);
    m.with(BLUE)
        .up(6.)
        .lathe(&[[16., 3.13], [27., 3.21], [35., 2.34], [44., 1.76]]);
    m.ring(STEEL, 6., [27., 30.], 3.48);
    m.with(Ink(0x498091, Finish::Lens)).up(10.43).lathe(&[
        [-4.83, 2.73],
        [-3.4, 3.42],
        [10., 3.42],
        [13., 3.],
        [16., 2.42],
        [18., 1.45],
    ]);
    for x in [-4.3, 10.27] {
        m.ring(BLUE, 10.43, [x, x + 2.01], 3.74);
        m.ring(BRASS, 10.43, [x + 0.76, x + 1.31], 3.81);
    }
    m.ring(STEEL, 10.43, [-5.09, -4.], 3.18);
    m.ring(BORE, 10.43, [-5.29, -5.02], 2.55);
    m.with(GLASS)
        .up(10.43)
        .lathe(&[[-6.06, 1.22], [-5.83, 1.66], [-5.22, 2.14]]);
    m.bead(ICE, [-5.78, 0., 10.43], 0.68);
    m.with(STEEL)
        .up(5.72)
        .lathe(&[[-7.76, 1.58], [-7.51, 1.94], [-6.65, 1.96]]);
    m.ring(BLACK, 5.72, [-7.96, -7.63], 1.39);
    m.rod(BRASS, [-8.03, 0., 4.7], [-8.03, 0., 6.76], 0.16);
    m.both_sides(|m| {
        m.with(EDGE).thick(0.36).wire(&[
            [-3., 2.31, 13.07],
            [11., 2.31, 13.07],
            [16., 1.43, 12.35],
            [24.3, 1.43, 9.1],
        ]);
        m.rod(ICE, [-2.8, 3.09, 12.], [10.98, 3.09, 12.], 0.32);
        m.with(STEEL).beside(2.08).square(0.43).carve(&[
            [19.9, 7.71, 0.44, 1.23],
            [26., 8.15, 0.75, 2.94],
            [30., 8.33, 0.69, 2.48],
            [39., 7.3, 0.55, 1.65],
            [48.17, 6.6, 0.18, 0.41],
        ]);
        m.rod(ICE, [30., 2.77, 8.33], [43., 2.46, 6.95], 0.16);
    });
}

/// The parts that run when fired independently of the magazine. On a
/// weapon in the world they are baked straight into the stationary mesh.
fn works(m: &mut Bench, gun: Gun) {
    match gun {
        Gun::Nailer => {
            m.rod(STEEL, [-8.37, 0., 7.72], [-4.34, 0., 7.72], 1.19);
            // A cocking handle that folds against the end of the piston.
            m.with(EDGE)
                .up(7.72)
                .lathe(&[[-8.78, 1.19], [-8.62, 1.41], [-8.21, 1.41]]);
            m.ring(BLUE, 7.72, [-9., -8.72], 1.08);
            m.with(BRONZE).thick(0.27).wire(&[
                [-8.53, -1.34, 7.72],
                [-9.5, -1.25, 7.72],
                [-9.67, -0.87, 6.52],
                [-9.67, 0.87, 6.52],
                [-9.5, 1.25, 7.72],
                [-8.53, 1.34, 7.72],
            ]);
            m.rod(BRASS, [-9.04, 0., 7.72], [-8.87, 0., 7.72], 0.48);
        }
        Gun::Organ => {
            for (s, c) in around(6) {
                let (y, z) = (s * 3.91, 6.5 + c * 3.91);
                m.with(STEEL).beside(y).up(z).lathe(&[
                    [14., 1.89],
                    [17., 1.89],
                    [18.5, 1.56],
                    [34.62, 1.51],
                    [35.5, 1.68],
                    [39.86, 1.71],
                    [40., 1.54],
                ]);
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
            for (s, c) in around(6) {
                let (x, y) = (27. + s * 4.86, c * 4.86);
                m.rod(BLACK, [x, y, 6.45], [x, y, 6.58], 0.68);
            }
        }
        Gun::Arc => {
            for x in [13., 19.46, 25.92] {
                m.ring(ICE, 6., [x + 4.95, x + 5.42], 3.98);
            }
        }
        Gun::Lance => {
            m.with(ICE)
                .up(6.)
                .lathe(&[[38., 2.72], [43., 2.49], [50., 1.15], [54., 0.15]]);
        }
        Gun::Scattergun | Gun::Longarm => {}
    }
}

/// A box of rounds across the gun, this far ahead and half as wide as `w` says.
fn magazine(m: &mut Bench, round: Ink, x: f32, w: f32) {
    m.with(BRONZE).square(0.46).carve(&[
        [x - 5., -4.67, w - 0.61, 4.71],
        [x - 4.35, -4.58, w, 5.08],
        [x + 4.38, -4.58, w, 5.08],
        [x + 5., -4.67, w - 0.61, 4.71],
    ]);
    for x in [x - 2.66, x, x + 2.66] {
        m.rod(round, [x, -w - 0.1, -4.6], [x, w + 0.1, -4.6], 1.12);
    }
}

/// An upright bottle that shows through a slit how much is in it.
fn flask(m: &mut Bench, metal: Ink, glass: Ink, r: f32) {
    m.band(metal, [9., 0., -10.], [9., 0., 1.], r);
    for z in [-9.42, -3.84] {
        m.band(BRASS, [9., 0., z], [9., 0., z + 0.94], r + 0.21);
    }
    m.rod(glass, [9., 0., -7.], [9., 0., -5.8], r + 0.05);
}

/// Painted flats on an iron bar, with a split claw forged out of the heel.
/// The hooked end follows the same arc as the blow, with its grip at the origin.
pub fn whole_bar() -> Shell {
    let leather = Ink(0x5b3827, Finish::Cloth);
    let paint = Ink(0x903d32, Finish::Iron);
    // A ring in the bend: its middle, half of its width, and the way ahead to its upper edge.
    let bend = |at: [f32; 3], w, [x, z]: [f32; 2]| (at.into(), Vec3::Y * w, Vec3::new(x, 0., z));
    Bench::make(|m| {
        m.with(STEEL).square(0.6).carve(&[
            [-13.6, -0.41, 2.52, 0.12],
            [-9., 0., 2.34, 1.58],
            [-7., 0., 2.14, 2.14],
        ]);
        m.rod(BLACK, [-8., 0., 0.], [13., 0., 0.], 2.34);
        for i in 0..10 {
            let x = i as f32 * 2. - 7.64;
            m.ring(leather, 0., [x, x + 1.93], 2.52);
        }
        m.ring(BLUE, 0., [11.87, 15.4], 2.78);
        for x in [11.77, 14.74] {
            m.ring(BRASS, 0., [x, x + 0.58], 2.85);
        }
        m.rod(BORE, [13.61, -2.81, 0.], [13.61, 2.81, 0.], 0.87);
        m.band(BRASS, [13.61, -2.94, 0.], [13.61, 2.94, 0.], 0.71);
        m.both_sides(|m| {
            m.rod(BORE, [13.42, 2.94, -0.52], [13.8, 2.94, 0.52], 0.107);
        });
        // The paint is recessed slightly between the four bright arrises.
        m.with(paint)
            .square(0.5)
            .carve(&[[15., 0., 2.08, 2.08], [34., 0., 2.08, 2.08]]);
        m.both_sides(|m| {
            for t in [-1., 1.] {
                m.rod(STEEL, [15., 1.67, t * 1.67], [34., 1.67, t * 1.67], 0.23);
                m.with(BRASS).thick(0.11).wire(&[
                    [23.3, 2.1, 0.],
                    [25.5, 2.1, t * 0.78],
                    [27.7, 2.1, 0.],
                ]);
            }
        });
        for x in [30.61, 31.76] {
            m.ring(BRASS, 0., [x, x + 0.49], 2.54);
        }
        m.ring(BLUE, 0., [32.81, 34.45], 2.68);
        m.with(STEEL).square(0.59).sweep(&[
            bend([34., 0., 0.], 2.18, [0., 2.15]),
            bend([37., 0., 0.16], 2.18, [-0.21, 2.17]),
            bend([39.6, 0., 0.66], 2.24, [-0.74, 2.12]),
            bend([41.8, 0., 1.78], 2.38, [-1.34, 1.87]),
            bend([43.59, 0., 3.54], 2.67, [-1.87, 1.39]),
            bend([44.6, 0., 5.64], 2.93, [-2.13, 0.66]),
            bend([44.83, 0., 7.83], 3.18, [-2.09, -0.23]),
            bend([44.32, 0., 9.78], 3.28, [-1.82, -0.83]),
        ]);
        for s in [-1., 1.] {
            let split = bend([40.82, s * 1.81, 14.58], 1.22, [-0.86, -0.88]);
            m.with(STEEL).square(0.47).sweep(&[
                bend([44.56, s * 1.52, 9.26], 1.57, [-1.81, -0.81]),
                bend([43.48, s * 1.71, 11.44], 1.49, [-1.63, -1.14]),
                bend([42.24, s * 1.77, 13.07], 1.37, [-1.22, -1.03]),
                split,
            ]);
            m.with(EDGE)
                .square(0.47)
                .sweep(&[split, bend([37.52, s * 1.89, 17.42], 0.84, [-0.16, -0.22])]);
        }
    })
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
