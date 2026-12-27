//! A refuelling crane that learned to walk. Its six legs move in two tripods. The two
//! grab rails close before a shot and separate to expose the blue heart when it vents.

use std::f32::consts::{FRAC_PI_4, TAU};

use bevy::prelude::*;

use super::{
    Look,
    creatures::Act,
    palette::*,
    raster::{Material, Model, Texture, plain, textured},
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Frame {
    Step(bool),
    Brace,
    Vent,
    Wreck,
}

const PAINT: Material = textured(PALE, Texture::Flaking(HULL)).grimy(0.45);
const CAST: Material = textured(IRON, Texture::Plates(6., 8.)).rusty(0.45);
const ROD: Material = plain(BRASS).rusty(0.3);
const RED_HOT: Material = textured(FLARE, Texture::Glowing);
const HAZARD: Material = textured(OCHRE, Texture::Flaking(IRON));
const COLD: Material = textured(
    [0x064968, 0x1675ae, 0x04d4fe, 0xaaedff, 0xfbffff],
    Texture::Glowing,
);

pub fn cut(direction: u8, act: Act, stride: f32) -> Look {
    let frame = match act {
        Act::Wind | Act::Attack => Frame::Brace,
        Act::Reel => Frame::Vent,
        Act::Die | Act::Dead => Frame::Wreck,
        _ => Frame::Step((stride * 1.6) as u32 % 2 == 1),
    };
    Look::Custodian(frame, direction)
}

pub fn all() -> impl Iterator<Item = (Look, Model)> {
    let frames = [
        Frame::Step(false),
        Frame::Step(true),
        Frame::Brace,
        Frame::Vent,
        Frame::Wreck,
    ];
    (0..8).flat_map(move |direction| {
        frames.map(|frame| (Look::Custodian(frame, direction), model(frame, direction)))
    })
}

fn model(frame: Frame, direction: u8) -> Model {
    let front = Vec2::from_angle(FRAC_PI_4 * f32::from(direction));
    let local = |x: f32, y: f32, z| (front * x + front.perp() * y).extend(z);
    let broken = frame == Frame::Wreck;
    let braced = frame == Frame::Brace;
    let open = frame == Frame::Vent;
    let low = match frame {
        Frame::Wreck => 0.,
        Frame::Brace => 12.,
        Frame::Vent => 9.,
        Frame::Step(true) => 16.,
        Frame::Step(false) => 17.,
    };
    let signal = if broken {
        plain(COAL)
    } else if open {
        COLD
    } else {
        RED_HOT
    };
    let mut m = Model::new().shadow([0., 0.], [26., 23.]);
    for i in 0..6 {
        let angle = TAU * (i as f32 + 0.5) / 6.;
        let reach = front.rotate(Vec2::from_angle(angle));
        let lifts = frame == Frame::Step(i % 2 == 0);
        let joint = reach * if braced { 22. } else { 18. };
        let knee = joint.extend(if broken {
            5.
        } else {
            low + 11. + if lifts { 4. } else { 0. }
        });
        let sole = reach * if braced || broken { 31. } else { 26. };
        let sole = sole + front * if lifts { 3. } else { -2. };
        let foot = sole.extend(if lifts { 4. } else { 1. });
        let ankle = foot.lerp(knee, 0.28);
        m = m
            .capsule((reach * 9.).extend(low + 4.), knee, 2.7, CAST)
            .capsule(knee, ankle, 2.7, PAINT)
            .capsule(ankle, foot, 1.8, ROD)
            .ellipsoid(knee.to_array(), [3.6, 3.6, 3.6], HAZARD)
            .ellipsoid(foot.to_array(), [3.4, 3.4, 1.7], CAST);
    }
    let disk = |z| [0., 0., low + z];
    m = m
        .cylinder(disk(1.), 2, 14., 8., CAST)
        .cylinder(disk(8.), 2, 15., 3., HAZARD)
        .cylinder(disk(11.), 2, 12., 5., CAST)
        .cylinder(disk(13.), 2, 10., 11., signal)
        .cylinder(disk(24.), 2, 14., 3., CAST);
    if broken {
        return m
            .capsule(local(-8., -10., 21.), local(25., -16., 3.), 4., PAINT)
            .capsule(local(-5., 3., 18.), local(-23., 15., 2.), 5., CAST)
            .outlined();
    }
    // A black visor flanked by two striped armour plates.
    let z = low + 22.;
    let nose = local(12., 0., z);
    m = m
        .ellipsoid(disk(27.), [13., 13., 8.], PAINT)
        .cylinder(disk(30.), 2, 10., 3., plain(RED))
        .cylinder(disk(33.), 2, 7., 2., CAST)
        .cylinder(disk(35.), 2, 4., 3., signal)
        .capsule(
            nose - front.perp().extend(0.) * 5.,
            nose + front.perp().extend(0.) * 5.,
            5.,
            plain(RUBBER),
        )
        .capsule(
            local(17., -3., z),
            local(17., 3., z),
            if braced { 2.7 } else { 1.6 },
            signal,
        );
    for side in [-1., 1.] {
        let out = if open { 9. } else { 0. };
        m = m
            .capsule(
                local(4., (10. + out) * side, z - 9.),
                local(4., (12. + out) * side, z + 5.),
                5.,
                PAINT,
            )
            .capsule(
                local(5., (10. + out) * side, z - 6.),
                local(5., (10. + out) * side, z - 3.),
                5.3,
                plain(RED),
            );
        let elbow = local(1., side * (21. + out), z + if braced { 7. } else { -2. });
        let tip = local(
            if braced { 32. } else { 22. },
            if braced {
                side * 12.
            } else {
                side * (18. + out)
            },
            z - 3.,
        );
        let mid = elbow.lerp(tip, 0.45);
        m = m
            .capsule(local(-6., side * 7., z), elbow, 4.1, CAST)
            .capsule(elbow, mid, 5., HAZARD)
            .capsule(mid, tip, 3.3, CAST)
            .capsule(
                mid + Vec3::Z * 3.,
                tip + Vec3::Z * 3.,
                1.4,
                if braced { RED_HOT } else { ROD },
            )
            .capsule(tip, tip - front.perp().extend(0.) * 4. * side, 2., PAINT);
        for i in 0..2 {
            let from = local(-9. + i as f32 * 6., side * 8., z + 6.);
            let tip = from + Vec3::Z * if open { 20. } else { 12. + i as f32 * 3. };
            m = m.capsule(from, tip, 2.3, CAST).capsule(
                tip - Vec3::Z * 3.,
                tip,
                2.5,
                if open { COLD } else { HAZARD },
            );
        }
    }
    m.outlined()
}
