//! Salvaged machines defending the district. The same pose indicates a
//! charged attack on each one. Collapsed versions remain on the ground.

use bevy::prelude::*;
use std::f32::consts::FRAC_PI_4;

use super::{
    Look,
    creatures::Act,
    palette::*,
    raster::{Material, Model, Texture, plain, textured},
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind {
    Ballista,
    Skimmer,
    Mender,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Pose {
    Step(bool),
    Wind,
    Open,
    Dead,
}

const RIVETS: Material = textured(IRON, Texture::Plates(6., 6.)).rusty(0.35);
const EDGE: Material = plain(BRASS).rusty(0.35);
const RED_PAINT: Material = textured(RED, Texture::Flaking(IRON)).rusty(0.22);
const WHITE: Material = textured(PALE, Texture::Flaking(IRON)).grimy(0.44);
const STEEL: Material = textured(TEAL, Texture::Flaking(IRON)).grimy(0.38);
const RED_EYE: Material = textured(FLARE, Texture::Glowing);
const HOT: Material = textured(EMBER, Texture::Glowing);
const COLD: Material = textured(COLD_LIGHT, Texture::Glowing);
const VIOLET: Material = textured(
    [0x451773, 0x7d349d, 0xbc6aff, 0xf5aaff, 0xffe6ff],
    Texture::Glowing,
);

impl Kind {
    pub fn look(self, direction: u8, act: Act, stride: f32) -> Look {
        let pose = match act {
            Act::Wind | Act::Attack | Act::Rush => Pose::Wind,
            Act::Reel | Act::Hit => Pose::Open,
            Act::Dead | Act::Die => Pose::Dead,
            _ => Pose::Step((stride * 2.0) as u32 % 2 == 1),
        };
        Look::Watch(self, pose, direction)
    }
}

pub(super) fn include(models: &mut Vec<(Look, Model)>) {
    // A six-tooth pinion, the end of a brass piston and a strip of armour.
    let mut gear = Model::new()
        .cylinder([0., 0., 0.], 2, 4.1, 2.5, EDGE)
        .cylinder([0., 0., 2.5], 2, 2., 1., RIVETS);
    for tooth in 0..6 {
        let spoke = Vec2::from_angle(std::f32::consts::TAU * tooth as f32 / 6.);
        gear = gear.capsule(
            (spoke * 3.2).extend(1.3),
            (spoke * 5.).extend(1.3),
            1.25,
            EDGE,
        );
    }
    let piston = Model::new()
        .cylinder([-6., 0., 2.], 0, 1.4, 12., EDGE)
        .cylinder([0., 0., 2.], 0, 2.4, 5., RIVETS)
        .cylinder([-6., 0., 2.], 0, 2., 1.4, RED_PAINT);
    let dent = Model::new()
        .cuboid([-3.5, -4., 0.], [3.5, 5., 1.4], WHITE)
        .cuboid([-3.5, -1.5, 1.4], [3.5, 1.5, 1.8], RED_PAINT)
        .cuboid([-3.5, 4., 1.4], [3.5, 5., 4.], RIVETS);
    models.extend([
        (Look::Shrapnel(0), gear),
        (Look::Shrapnel(1), piston),
        (Look::Shrapnel(2), dent),
    ]);
    for kind in [Kind::Ballista, Kind::Skimmer, Kind::Mender] {
        for pose in [
            Pose::Step(true),
            Pose::Step(false),
            Pose::Wind,
            Pose::Open,
            Pose::Dead,
        ] {
            for direction in 0..8 {
                let frame = Frame {
                    pose,
                    front: Vec2::from_angle(FRAC_PI_4 * direction as f32),
                };
                let model = match kind {
                    Kind::Ballista => frame.ballista(),
                    Kind::Skimmer => frame.skimmer(),
                    Kind::Mender => frame.mender(),
                };
                models.push((Look::Watch(kind, pose, direction), model));
            }
        }
    }
}

struct Frame {
    pose: Pose,
    front: Vec2,
}

impl Frame {
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        (self.front * x + self.front.perp() * y).extend(z)
    }

    fn bulb(&self, usual: Material) -> Material {
        match self.pose {
            Pose::Dead => plain(COAL),
            Pose::Open => COLD,
            Pose::Wind => RED_EYE,
            Pose::Step(_) => usual,
        }
    }

    fn ballista(&self) -> Model {
        let dead = self.pose == Pose::Dead;
        let h = if dead { 5. } else { 17. };
        let hot = self.pose == Pose::Wind;
        let spread = if self.pose == Pose::Open { 14. } else { 9. };
        let at = |x, y, z| self.at(x, y, h + z);
        let mut m = Model::new()
            .shadow([0., 0.], [16., 13.])
            .cylinder([0., 0., 1.], 2, 10., 7., RIVETS)
            .ellipsoid(at(0., 0., 0.), [11., 11., 8.], RED_PAINT)
            .cylinder([0., 0., h + 4.], 2, 8., 3., RIVETS)
            .ellipsoid(at(8., 0., 2.), [4., 5., 4.], self.bulb(HOT));
        for s in [-1., 1.] {
            m = m
                .capsule(
                    self.at(-10., 10. * s, 4.),
                    self.at(10., 10. * s, 4.),
                    4.5,
                    plain(RUBBER),
                )
                .capsule(
                    self.at(-10., 10. * s, 7.),
                    self.at(10., 10. * s, 7.),
                    2.3,
                    EDGE,
                )
                .capsule(
                    at(-6., spread * s, 0.),
                    at(7., spread * s, 2.),
                    4.,
                    RED_PAINT,
                )
                .capsule(
                    at(3., 6. * s, 4.),
                    at(
                        if hot { 24. } else { 17. },
                        6. * s,
                        if dead { -3. } else { 4. },
                    ),
                    2.3,
                    RIVETS,
                )
                .capsule(
                    at(11., 6. * s, 4.),
                    at(14., 6. * s, if dead { -1. } else { 4. }),
                    2.9,
                    if hot { HOT } else { EDGE },
                );
            if !dead {
                m = m
                    .capsule(at(-5., 8. * s, 6.), at(-9., 9. * s, 13.), 2., RIVETS)
                    .ellipsoid(at(-9., 9. * s, 13.), [2., 2., 2.], self.bulb(HOT));
            }
        }
        m
    }

    fn skimmer(&self) -> Model {
        let h: f32 = match self.pose {
            Pose::Dead => 4.,
            Pose::Open => 11.,
            Pose::Step(false) => 23.,
            Pose::Step(true) => 26.,
            Pose::Wind => 32.,
        };
        let at = |x, y, z| self.at(x, y, h + z);
        let dead = self.pose == Pose::Dead;
        let spread = if self.pose == Pose::Wind { 17. } else { 13. };
        let mut m = Model::new()
            .shadow([0., 0.], [10., 10.])
            .ellipsoid(at(0., 0., 0.), [7., 7., 6.], STEEL)
            .ellipsoid(at(5., 0., 0.), [4., 4., 3.], self.bulb(COLD))
            .capsule(at(-4., 0., 1.), at(-16., 0., 2.), 2.5, RIVETS)
            .capsule(
                at(-14., 0., 2.),
                at(-19., 0., if dead { 0. } else { 7. }),
                2.,
                WHITE,
            );
        for s in [-1., 1.] {
            let engine = at(-2., s * spread, 1.).to_array();
            m = m
                .capsule(at(0., 0., 0.), at(-2., spread * s, 1.), 2., WHITE)
                .cylinder(engine, 2, 7., 2.5, RIVETS)
                .cylinder(at(-2., spread * s, 3.5).to_array(), 2, 5.5, 1.3, WHITE)
                .cylinder(
                    at(-2., spread * s, 4.8).to_array(),
                    2,
                    3.7,
                    1.,
                    self.bulb(COLD),
                )
                .capsule(at(3., 3. * s, -1.), at(12., 7. * s, -3.), 1.8, EDGE);
            if !dead {
                let swing = if self.pose == Pose::Step(true) {
                    4.
                } else {
                    -4.
                };
                m = m
                    .capsule(
                        at(-10., spread * s - swing, 6.),
                        at(6., spread * s + swing, 6.),
                        0.8,
                        STEEL,
                    )
                    .capsule(at(12., 7. * s, -3.), at(16., 4. * s, -9.), 1.4, WHITE);
            }
        }
        m
    }

    /// A six-footed field welder with a pair of articulated repair leads.
    /// Its forearms open to expose the live arc before it repairs an ally.
    fn mender(&self) -> Model {
        let dead = self.pose == Pose::Dead;
        let charged = self.pose == Pose::Wind;
        let h: f32 = if dead {
            4.
        } else if self.pose == Pose::Open {
            9.
        } else {
            15.
        };
        let at = |x, y, z| self.at(x, y, h + z);
        let arc = self.bulb(VIOLET);
        let mut m = Model::body()
            .shadow([0., 0.], [16., 13.])
            .capsule(at(-8., 0., 0.), at(6., 0., 0.), 7.8, RIVETS)
            .capsule(at(-7., 0., 4.), at(4., 0., 4.), 6.6, WHITE)
            .capsule(at(8., -5., 2.), at(8., 5., 2.), 3.8, plain(RUBBER))
            .capsule(at(11.5, -4., 2.), at(11.5, 4., 2.), 1.8, arc)
            .capsule(at(-6., -7., 11.), at(-6., 7., 11.), 4.6, EDGE);
        for side in [-1., 1.] {
            for i in [-1., 0., 1.] {
                let x = i * 8.;
                let up = self.pose == Pose::Step((side > 0.) == (i == 0.));
                let knee = at(x * 1.35, side * 10., if up { 2. } else { -1. });
                let foot = self.at(
                    x + if up { 2.5 } else { -2.5 },
                    14. * side,
                    if up { 3. } else { 1. },
                );
                m = m
                    .capsule(at(x, 3. * side, 0.), knee, 2.1, STEEL)
                    .capsule(knee, foot, 1.8, RIVETS)
                    .ellipsoid(knee, [2.6; 3], EDGE);
            }
            if dead {
                continue;
            }
            let elbow = at(
                -5.,
                side * if charged { 18. } else { 12. },
                if charged { 24. } else { 12. },
            );
            let tool = at(
                if charged { 9. } else { 16. },
                side * if charged { 6. } else { 10. },
                if charged { 30. } else { 5. },
            );
            let bit = tool + self.front.perp().extend(0.) * (-4. * side);
            m = m
                .capsule(at(-8., 8. * side, 8.), elbow, 2., RIVETS)
                .capsule(elbow, tool, 2.6, WHITE)
                .ellipsoid(elbow, [3.2; 3], RED_PAINT)
                .capsule(elbow.lerp(tool, 0.68), tool, 3.2, STEEL)
                .capsule(tool, bit, 1.4, arc)
                .capsule(
                    at(-10., 5. * side, 10.),
                    at(-13., 5. * side, 18.),
                    2.1,
                    EDGE,
                );
            if charged {
                m = m.capsule(bit, at(8., 0., 27. + side), 0.85, COLD);
            }
        }
        m
    }
}
