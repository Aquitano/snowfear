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
    /// It hangs from a refuelling ram with the claws tucked under its body.
    Folded,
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

pub(super) fn folded() -> Model {
    model(Frame::Folded, 3)
}

fn model(frame: Frame, direction: u8) -> Model {
    let front = Vec2::from_angle(FRAC_PI_4 * f32::from(direction));
    let local = |x: f32, y: f32, z| (front * x + front.perp() * y).extend(z);
    let folded = frame == Frame::Folded;
    let broken = frame == Frame::Wreck;
    let braced = frame == Frame::Brace;
    let open = frame == Frame::Vent;
    let low = match frame {
        Frame::Wreck => 0.,
        Frame::Folded => 13.,
        Frame::Brace => 16.,
        Frame::Vent => 10.,
        Frame::Step(true) => 23.,
        Frame::Step(false) => 25.,
    };
    let signal = if broken || folded {
        plain(COAL)
    } else if open {
        COLD
    } else {
        RED_HOT
    };
    let mut m = if folded {
        Model::new()
    } else {
        Model::body().shadow([0., 0.], [36., 31.])
    };
    for i in 0..6 {
        let angle = TAU * (i as f32 + 0.5) / 6.;
        let reach = front.rotate(Vec2::from_angle(angle));
        let lifts = frame == Frame::Step(i % 2 == 0);
        let joint = reach
            * if folded {
                22.
            } else if braced {
                31.
            } else {
                26.
            };
        let knee = joint.extend(if broken {
            5.
        } else {
            low + 15. + if lifts { 5. } else { 0. }
        });
        let sole = reach
            * if folded {
                16.
            } else if braced || broken {
                42.
            } else {
                34.
            };
        let sole = sole + front * if lifts { 5. } else { -4. };
        let foot = sole.extend(if lifts { 4. } else { 1. });
        let ankle = foot.lerp(knee, 0.28);
        m = m
            .capsule((reach * 9.).extend(low + 4.), knee, 3.9, CAST)
            .capsule((reach * 12.).extend(low + 8.), knee + Vec3::Z, 1.9, ROD)
            .capsule(knee, ankle, 3.6, PAINT)
            .capsule(
                knee.lerp(ankle, 0.38),
                knee.lerp(ankle, 0.58),
                3.95,
                plain(RED),
            )
            .capsule(ankle, foot, 2.3, ROD)
            .ellipsoid(knee.to_array(), [5., 5., 5.], HAZARD)
            .ellipsoid(
                (knee + reach.extend(0.) * 4.).to_array(),
                [2.4, 2.4, 2.4],
                signal,
            )
            .ellipsoid(foot.to_array(), [4.6, 4.6, 2.2], CAST);
    }
    let disk = |z| [0., 0., low + z];
    m = m
        .cylinder(disk(1.), 2, 19., 8., CAST)
        .cylinder(disk(8.), 2, 20., 3., HAZARD)
        .cylinder(disk(11.), 2, 17., 5., CAST)
        .cylinder(disk(13.), 2, 15., 16., signal)
        .cylinder(disk(28.), 2, 19., 4., CAST);
    if broken {
        return m
            .capsule(local(-8., -10., 21.), local(25., -16., 3.), 4., PAINT)
            .capsule(local(-5., 3., 18.), local(-23., 15., 2.), 5., CAST)
            .outlined();
    }
    // A black visor flanked by two striped armour plates.
    let z = low + 25.;
    let nose = local(17., 0., z);
    m = m
        .ellipsoid(disk(31.), [17., 17., 11.], PAINT)
        .cylinder(disk(36.), 2, 14., 3., plain(RED))
        .cylinder(disk(39.), 2, 11., 4., CAST)
        .cylinder(disk(43.), 2, 7., if open { 9. } else { 4. }, signal)
        .capsule(
            nose - front.perp().extend(0.) * 8.,
            nose + front.perp().extend(0.) * 8.,
            6.5,
            plain(RUBBER),
        )
        .capsule(
            local(23., -6., z),
            local(23., 6., z),
            if braced { 3. } else { 2.2 },
            signal,
        );
    for side in [-1., 1.] {
        let out = if open { 12. } else { 0. };
        m = m
            .capsule(
                local(4., (15. + out) * side, z - 11.),
                local(4., (17. + out) * side, z + 8.),
                6.5,
                PAINT,
            )
            .capsule(
                local(5., (15. + out) * side, z - 7.),
                local(5., (15. + out) * side, z - 3.),
                6.9,
                plain(RED),
            );
        let elbow = if folded {
            local(-1., side * 24., z - 11.)
        } else {
            local(1., side * (30. + out), z + if braced { 10. } else { -2. })
        };
        let tip = if folded {
            local(24., side * 12., z - 23.)
        } else {
            local(
                if braced { 45. } else { 30. },
                if braced {
                    side * 15.
                } else {
                    side * (23. + out)
                },
                z - 3.,
            )
        };
        let mid = elbow.lerp(tip, 0.45);
        m = m
            .capsule(local(-6., side * 7., z), elbow, 5.1, CAST)
            .capsule(elbow, mid, 6., HAZARD)
            .capsule(mid, tip, 4.3, CAST)
            .capsule(
                mid + Vec3::Z * 4.,
                tip + Vec3::Z * 4.,
                1.9,
                if braced { RED_HOT } else { ROD },
            )
            .capsule(tip, tip - front.perp().extend(0.) * 6. * side, 2.8, PAINT);
        // The tall bank of vent stacks breaks up the silhouette. At rest
        // there is a sliver of light. Under pressure the caps lift clear.
        for i in 0..3 {
            let from = local(-16. + i as f32 * 7., side * 12., z + 5.);
            let cap = from + Vec3::Z * (26. - i as f32 * 5.);
            let hot = cap + Vec3::Z * if open { 10. } else { 2. };
            m = m
                .capsule(from, cap, 3.3, CAST)
                .capsule(cap - Vec3::Z * 5., cap - Vec3::Z * 4., 3.65, HAZARD)
                .capsule(cap, hot, 3., signal)
                .capsule(hot, hot + Vec3::Z, 3.8, CAST);
        }
    }
    m.outlined()
}
