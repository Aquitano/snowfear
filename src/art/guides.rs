//! Little pathfinders for the walk back to the train. Each has a light
//! you can follow even when the silhouette turns away.

use bevy::prelude::*;
use std::f32::consts::FRAC_PI_4;

use super::{
    Land, Look,
    palette::*,
    raster::{Material, Model, Texture, plain, textured},
};

pub const REST: u8 = 4;
const SOLE: Material = plain(COAL);
const MILK: Material = plain([0x604338, 0x916956, 0xbfa079, 0xe9d296, 0xfff6d5]);
const RED_LEAD: Material = plain([0x320f20, 0x79222a, 0xc13d28, 0xe1652b, 0xffc763]);
const RIVET: Material = plain(BRASS);
const TYRE: Material = plain(IRON);
const GLOW: Material = textured(LAMPLIGHT, Texture::Glowing);
const FROST: Material = textured(COLD_LIGHT, Texture::Glowing);
const JADE: Material = textured(
    [0x127967, 0x22b483, 0x60ef9b, 0xb7ffbd, 0xf1ffdc],
    Texture::Glowing,
);

pub(super) fn include(models: &mut Vec<(Look, Model)>) {
    for land in Land::ALL {
        for heading in 0..8 {
            for frame in 0..=REST {
                models.push((
                    Look::Guide(land, frame, heading),
                    model(land, frame, heading),
                ));
            }
        }
    }
}

fn model(land: Land, frame: u8, heading: u8) -> Model {
    let pose = Pose {
        forward: Vec2::from_angle(FRAC_PI_4 * heading as f32),
        frame: frame as usize,
    };
    match land {
        Land::Woods => pose.marten(),
        Land::Works => pose.pilot_engine(),
        Land::Waste => pose.biplane(),
        Land::City => pose.hare(),
        Land::Ice => pose.whale(),
        Land::Institute => pose.dragonfly(),
    }
    .shadow([0., 0.], [8., 7.])
}

struct Pose {
    forward: Vec2,
    // Four phases and a separate waiting pose.
    frame: usize,
}

impl Pose {
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        (self.forward * x + self.forward.perp() * y).extend(z)
    }

    fn key(&self, values: [f32; 5]) -> f32 {
        values[self.frame]
    }

    // The tail arrives a beat later than the paws. She sits up to look
    // for you when you stop, keeping her front paws off the snow.
    fn marten(&self) -> Model {
        const PELT: Material = plain([0x301718, 0x58231a, 0x9d4821, 0xd27533, 0xffbf55]);
        const MITT: Material = plain([0x150d1a, 0x2a181a, 0x482623, 0x77412c, 0xaa754e]);
        let at = |x, y, z| self.at(x, y, z);
        let x = self.key([5., 7., 6., 4., 1.]);
        let z = self.key([10., 9., 7., 8., 14.]);
        let hind = self.key([7., 9., 10., 7., 4.]);
        let curl = self.key([10., 6., 10., 15., 4.]);
        let fore = self.key([4., 5., -2., -4., 3.]);
        let back = self.key([3., -4., -6., 1., 1.]);
        let cheek = z + 4.;
        let mut m = Model::body()
            .outlined()
            .capsule(at(-5., 0., hind), at(x, 0., z), 4.3, PELT)
            .capsule(at(-7., 0., hind), at(-13., 0., curl), 2.6, MITT)
            .capsule(at(-13., 0., curl), at(-18., 1., curl + 3.), 3.1, PELT)
            .capsule(at(-18., 1., curl + 3.), at(-21., 2., curl + 4.), 2.2, MITT)
            .ellipsoid(at(x + 1., 0., z), [4., 4.4, 4.7], MILK)
            .ellipsoid(at(x + 2., 0., cheek), [5.1, 5.1, 4.7], PELT)
            .ellipsoid(at(x + 5.6, 0., cheek - 1.), [3., 3., 2.2], MILK)
            .ellipsoid(at(x + 8., 0., cheek), [1.4, 1.4, 1.2], SOLE)
            .ellipsoid(at(x - 2., 0., z + 0.9), [4.4, 4.4, 4.3], plain(TEAL));
        for s in [-1., 1.] {
            let toe = self.key([2., 6., 2., 1.4, 8.]);
            m = m
                .ellipsoid(at(x + 1., 3.2 * s, cheek + 3.5), [2., 2., 2.4], MILK)
                .ellipsoid(at(x + 2.2, 3.3 * s, cheek + 3.5), [1.4, 1.4, 1.4], MITT)
                .ellipsoid(at(x + 5.4, 3.4 * s, cheek + 0.6), [1.3, 1.3, 1.4], SOLE)
                .capsule(
                    at(x, 2.4 * s, z - 1.),
                    at(x + fore + s, 2.4 * s, toe),
                    1.6,
                    MITT,
                )
                .capsule(
                    at(-5., 2.5 * s, hind),
                    at(-5. + back, 2.6 * s, toe.min(hind) + s * 0.4),
                    1.9,
                    MITT,
                )
                .ellipsoid(at(x - 2., s * 4., z + 1.), [2.3, 1.6, 2.8], RIVET)
                .ellipsoid(at(x - 2., s * 5., z + 1.), [1.7, 1.7, 1.9], JADE);
        }
        m
    }

    // A little rack engine with two sets of linked cranks, a high
    // chimney and a V-shaped brass plough for the hard snow.
    fn pilot_engine(&self) -> Model {
        let at = |x, y, z| self.at(x, y, z);
        let off = self.key([1.7, 0., -1.7, 0., -1.2]);
        let rise = self.key([0., 1.7, 0., -1.7, 1.1]);
        let h = self.key([10., 10.4, 10., 9.6, 9.6]);
        let mut m = Model::body()
            .outlined()
            .capsule(at(-9., 0., 6.), at(9., 0., 6.), 3.8, TYRE)
            .capsule(at(-5., 0., h), at(7., 0., h), 5., plain(TEAL))
            .ellipsoid(at(7., 0., h), [5.3, 5.3, 5.3], RIVET)
            .ellipsoid(at(9., 0., h), [4.3, 4.3, 4.4], TYRE)
            .ellipsoid(at(12., 0., h), [2., 3., 3.1], GLOW)
            .cylinder(at(6., 0., h + 3.).to_array(), 2, 2.4, 10.5, TYRE)
            .cylinder(at(6., 0., h + 11.).to_array(), 2, 3.2, 2.5, TYRE)
            .cylinder(at(6., 0., h + 13.5).to_array(), 2, 3.2, 1., RIVET)
            .cylinder(
                at(6., 0., h + 14.5).to_array(),
                2,
                1.6,
                0.5,
                textured(EMBER, Texture::Glowing),
            )
            .cylinder(at(-1., 0., h + 3.).to_array(), 2, 2.3, 3., RIVET);
        for s in [-1., 1.] {
            m = m
                .capsule(at(-8., s * 3., 9.), at(-8., s * 3., h + 9.), 3.4, RED_LEAD)
                .capsule(
                    at(-9., s * 5.3, h + 5.5),
                    at(-6., s * 5.3, h + 5.5),
                    2.3,
                    GLOW,
                )
                .capsule(
                    at(-12., s * 5.6, h + 10.),
                    at(-3., s * 5.6, h + 10.),
                    1.7,
                    TYRE,
                )
                .capsule(at(15., 0., 2.8), at(10., s * 7., 2.8), 2.3, RIVET)
                .capsule(at(14., 0., 5.), at(10., s * 6., 5.), 1.4, RED_LEAD);
            for x in [-6., 5.] {
                m = m
                    .ellipsoid(at(x, s * 4., 4.), [4., 4., 4.], TYRE)
                    .ellipsoid(at(x, s * 6., 4.), [2.8, 2.8, 2.8], RED_LEAD)
                    .ellipsoid(at(x, s * 8., 4.), [1.5, 1.5, 1.5], RIVET);
            }
            m = m.capsule(
                at(-6. + off, s * 8.6, 4. + rise),
                at(5. + off, s * 8.6, 4. + rise),
                1.,
                MILK,
            );
        }
        for x in [-12., -9., -6., -3.] {
            m = m.capsule(at(x, -5.8, h + 10.5), at(x, 5.8, h + 10.5), 2., TYRE);
        }
        m
    }

    // Two staggered wings, linen struts and a white airmail stripe.
    fn biplane(&self) -> Model {
        let bank = self.key([-2., 0., 2., 0., -0.5]);
        let at = |x, y, z| self.at(x, y, z + bank * y / 14. + 19.);
        let h = self.key([1.5, 0., -1.5, 0., 0.]);
        let blade = Vec2::from_angle(FRAC_PI_4 * self.frame as f32) * 7.5;
        let mut m = Model::body()
            .outlined()
            .capsule(at(-13., 0., h + 4.), at(2., 0., h + 3.), 2.5, RED_LEAD)
            .capsule(at(-2., 0., h + 3.), at(7., 0., h + 3.), 4.3, RED_LEAD)
            .capsule(at(-12., 0., h + 5.), at(-14., 0., h + 9.), 1.8, MILK)
            .ellipsoid(at(-1., 0., h + 6.), [3., 3., 3.], plain(GLASS))
            .ellipsoid(at(8., 0., h + 3.), [4.2, 4.2, 4.3], TYRE)
            .ellipsoid(at(11.5, 0., h + 3.), [2.2, 2.2, 2.3], GLOW);
        for s in [-1., 1.] {
            m = m
                .capsule(
                    at(-11., 0., h + 5.),
                    at(-12., 6. * s, h + 5.),
                    1.7,
                    RED_LEAD,
                )
                .capsule(at(3., 11. * s, h + 2.), at(5., 11. * s, h + 9.), 0.8, MILK)
                .capsule(at(3., 5. * s, h + 2.), at(5., 5. * s, h + 9.), 0.8, MILK)
                .capsule(
                    at(12., 0., h + 3.),
                    at(12., blade.x * s, h + 3. + blade.y * s),
                    0.9,
                    TYRE,
                )
                .ellipsoid(
                    at(12., blade.x * s, h + 3. + blade.y * s),
                    [1., 1., 1.],
                    GLOW,
                );
            for (x, z) in [(2., h + 1.), (4., h + 9.)] {
                for edge in [-1., 1.] {
                    let p = x + edge * 1.35;
                    m = m
                        .capsule(at(p, 0., z), at(p - 1.6, s * 14., z), 1.7, RED_LEAD)
                        .capsule(at(p - 1., s * 10., z), at(p - 1.25, s * 11., z), 1.84, MILK);
                }
                m = m.ellipsoid(at(x - 1.5, 15. * s, z), [1.6, 1.6, 1.5], GLOW);
            }
        }
        m
    }

    // A neon sign that got loose. White tubes sit inside the violet
    // body. The two ears swing independently on each hop.
    fn hare(&self) -> Model {
        const INK: Material = plain([0x1d1235, 0x401652, 0x8b3779, 0xc45c9c, 0xffa4c7]);
        const PINK: Material = textured(
            [0x9a1641, 0xd63174, 0xff5d9c, 0xff9ec2, 0xffd9ff],
            Texture::Glowing,
        );
        const WHITE: Material = textured(
            [0xcb68a5, 0xffa5dd, 0xffd0ed, 0xfffbfa, 0xffffff],
            Texture::Glowing,
        );
        let x = self.key([5., 7., 7., 3., 2.]);
        let z = self.key([10., 9., 7., 6., 11.]);
        let h = self.key([6., 10., 10., 6., 5.]);
        let f = self.key([2., 5., 1., -2., 1.]);
        let b = self.key([2., -4., -6., 4., 4.]);
        let tilt = self.key([3., 7., 9., 6., 1.]);
        let toe = self.key([2., 5., 1., 1., 1.]);
        let at = |x, y, z| self.at(x, y, z);
        let mut m = Model::body()
            .outlined()
            .capsule(at(-4., 0., h), at(x, 0., z), 4.6, INK)
            .ellipsoid(at(-9., 0., h + 2.), [2.8, 2.8, 3.], WHITE)
            .ellipsoid(at(x + 1., 0., z + 3.), [5.1, 5.1, 5.], INK)
            .ellipsoid(at(x + 4., 0., z + 2.), [3.2, 3.2, 2.4], PINK)
            .ellipsoid(at(x + 6.8, 0., z + 2.7), [1., 1., 1.1], WHITE);
        for s in [-1., 1.] {
            let from = at(x, s * 2.7, z + 6.);
            let tip = at(x - tilt, s * (5. + 2. * s), z + 18. - tilt * 0.55 + s);
            m = m
                .ellipsoid(at(-4., s * 2.5, h), [4., 4., 4.], INK)
                .capsule(
                    at(-5., s * 5.7, h + 1.),
                    at(-2., s * 5.2, h - 2.),
                    1.1,
                    PINK,
                )
                .capsule(
                    at(-4., s * 3., h - 1.),
                    at(-5. + b, s * 3., toe + 1.),
                    1.9,
                    INK,
                )
                .capsule(
                    at(-5. + b, s * 3., toe),
                    at(-1. + b, s * 3., toe),
                    1.2,
                    PINK,
                )
                .capsule(
                    at(x, s * 2., z - 1.),
                    at(x + f, s * 2., toe + 1.),
                    1.5,
                    PINK,
                )
                .ellipsoid(at(x + f + 1., s * 2., toe), [1.7, 1.7, 1.4], WHITE)
                .capsule(from, tip, 2., PINK)
                .capsule(from + Vec3::Z, tip + Vec3::Z, 1., WHITE)
                .ellipsoid(at(x + 4., s * 3.6, z + 4.), [1.5, 1.5, 1.7], WHITE);
        }
        m
    }

    // The ribs on the shore hint at a calf passing under the ice.
    // Flexible flukes follow the rise and fall of the head.
    fn whale(&self) -> Model {
        const BACK: Material = plain([0x142243, 0x1c4868, 0x3881a0, 0x68b2c5, 0xacdfeb]);
        let at = |x, y, z| self.at(x, y, z + 10.);
        let z = self.key([3., 1., -1., 1., 0.]);
        let bend = self.key([0., -4., 1., 5., 3.]);
        let tail = self.key([6., 1., -3., 2., 4.]);
        let mut m = Model::body()
            .outlined()
            .capsule(at(-3., 0., 4.), at(7., 0., 4. + z), 6.2, BACK)
            .ellipsoid(at(8., 0., 4. + z), [7., 7., 6.5], BACK)
            .capsule(at(1., 0., 0.), at(10., 0., z + 0.4), 4.6, plain(RIME))
            .capsule(at(-4., 0., 4.), at(-10., 0., 3. + bend), 3.7, BACK)
            .capsule(at(-10., 0., 3. + bend), at(-15., 0., 5. + tail), 2.3, BACK)
            .capsule(at(-4., 0., 9.), at(-6., 0., 11.), 1.8, BACK)
            .ellipsoid(at(4., 0., 10. + z), [1.9, 1.9, 1.6], FROST);
        for s in [-1., 1.] {
            m = m
                .capsule(
                    at(-15., 0., 5. + tail),
                    at(-16., s * 6., 5. + tail),
                    2.1,
                    plain(RIME),
                )
                .capsule(
                    at(-16., s * 6., 5. + tail),
                    at(-19., s * 9., 7. + tail),
                    1.4,
                    FROST,
                )
                .capsule(
                    at(0., s * 5., 4.),
                    at(-5., s * 10., 2. - bend * 0.45),
                    2.1,
                    BACK,
                )
                .ellipsoid(at(-5., s * 10., 2. - bend * 0.45), [1.7, 1.8, 2.2], FROST)
                .ellipsoid(at(9.6, s * 6.1, 4.7 + z), [1.45, 1.45, 1.55], SOLE)
                .ellipsoid(at(10.2, s * 6.9, 5.1 + z), [0.66; 3], FROST);
            for (x, y) in [(-2., 5.), (2., 4.7), (6., 5.4)] {
                m = m.ellipsoid(at(x, s * y, 7.3 + z * (x + 2.) / 8.), [1.; 3], FROST);
            }
        }
        m
    }

    // Two pairs of articulated survey vanes. The front pair lead.
    fn dragonfly(&self) -> Model {
        const LENS: Material = textured(
            [0x6d30bb, 0x954fd8, 0xb87eff, 0xdfb2ff, 0xffedff],
            Texture::Glowing,
        );
        const WING: Material = plain([0x332753, 0x56408c, 0x8366b2, 0xa096cb, 0xe3ceef]);
        let at = |x, y, z| self.at(x, y, z + 20.);
        let mut m = Model::body()
            .outlined()
            .capsule(at(-4., 0., 3.), at(5., 0., 4.), 3.8, plain(TEAL))
            .ellipsoid(at(7., 0., 4.), [4.2, 4.2, 4.3], RIVET)
            .capsule(at(-4., 0., 3.), at(-17., 0., 2.), 1.6, TYRE)
            .ellipsoid(at(-17., 0., 2.), [2.; 3], LENS);
        for x in [-6., -10., -14.] {
            m = m.ellipsoid(at(x, 0., 3. + (x + 4.) / 13.), [1.5, 2., 2.], RIVET);
        }
        for s in [-1., 1.] {
            m = m.ellipsoid(at(8.8, s * 3., 4.6), [2.8; 3], TYRE).ellipsoid(
                at(10., s * 3.3, 4.8),
                [2.4; 3],
                LENS,
            );
            for (x, tip, rise) in [
                (2., 8., self.key([8., -1., -5., 3., 5.])),
                (-2., -10., self.key([0., 6., -1., -5., 3.])),
            ] {
                let reach = 16. - 0.45 * f32::abs(rise);
                let from = at(x, 1.7 * s, 6.);
                let end = at(tip, reach * s, 7. + rise);
                m = m
                    .capsule(from, end, 1.25, WING)
                    .capsule(from.lerp(end, 0.42), end, 2.1, WING)
                    .capsule(from + Vec3::Z, end + Vec3::Z * 2., 0.85, LENS)
                    .ellipsoid(end, [1.6, 1.6, 2.4], LENS)
                    .ellipsoid(from, [1.9; 3], RIVET)
                    .capsule(at(x, s, 2.), at(x - 2., s * 4., -2.), 0.8, TYRE);
            }
        }
        m
    }
}
