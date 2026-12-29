//! A refuelling crane that learned to walk. Its six legs move in two tripods. The two
//! grab rails close before a shot and separate to expose the blue heart when it vents.

use std::f32::consts::{FRAC_PI_4, TAU};

use bevy::prelude::*;

use super::{
    Look,
    palette::*,
    raster::{Material, Model, Texture, plain, textured},
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Frame {
    Idle,
    Step(u8),
    Brace,
    Pressure,
    /// Both hammers up while it walks.
    Rods(u8),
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

const PINK: Material = textured(
    [0x86133a, 0xc12a5c, 0xfa4378, 0xff96af, 0xfff8ec],
    Texture::Glowing,
);
const PLASMA: Material = textured(LAMPLIGHT, Texture::Glowing);

/// Tripods trade the load every ten pixels. Each has a flat contact,
/// a push back, a raised foot and a reach forward for the landing.
pub fn walk(stride: f32, moving: bool) -> Frame {
    if moving {
        Frame::Step(((stride * 3.2) as u32 % 4) as u8)
    } else {
        Frame::Idle
    }
}

pub const FRAMES: [Frame; 14] = [
    Frame::Idle,
    Frame::Step(0),
    Frame::Step(1),
    Frame::Step(2),
    Frame::Step(3),
    Frame::Brace,
    Frame::Pressure,
    Frame::Rods(0),
    Frame::Rods(1),
    Frame::Rods(2),
    Frame::Rods(3),
    Frame::Vent,
    Frame::Folded,
    Frame::Wreck,
];

pub fn all() -> impl Iterator<Item = (Look, Model)> {
    let sides = (0..3).flat_map(|worn| (0..8).map(move |direction| (worn, direction)));
    sides.flat_map(|(worn, direction)| {
        FRAMES.map(|frame| {
            let look = Look::Custodian(frame, worn, direction);
            (look, model(frame, worn, direction, false))
        })
    })
}

pub(super) fn folded() -> Model {
    model(Frame::Folded, 0, 3, false)
}

pub(super) fn up_close(frame: Frame, worn: u8, direction: u8) -> Model {
    model(frame, worn, direction, true)
}

/// `worn` is 1 once its plates are gone on one side, and 2 when an arm hangs and its heart shows.
fn model(frame: Frame, worn: u8, direction: u8, close: bool) -> Model {
    let front = Vec2::from_angle(FRAC_PI_4 * f32::from(direction));
    let local = |x: f32, y: f32, z| (front * x + front.perp() * y).extend(z);
    let folded = frame == Frame::Folded;
    let broken = frame == Frame::Wreck;
    let braced = matches!(frame, Frame::Brace | Frame::Pressure | Frame::Rods(_));
    let wave = frame == Frame::Pressure;
    let rods = matches!(frame, Frame::Rods(_));
    let open = frame == Frame::Vent;
    let low = match frame {
        Frame::Wreck => 0.,
        Frame::Folded => 13.,
        Frame::Brace => 16.,
        Frame::Pressure => 8.,
        Frame::Rods(_) => 26.,
        Frame::Vent => 10.,
        Frame::Step(0 | 2) => 23.,
        Frame::Step(_) | Frame::Idle => 25.,
    };
    let signal = match frame {
        Frame::Folded | Frame::Wreck => plain(COAL),
        Frame::Vent => COLD,
        Frame::Pressure => PINK,
        Frame::Brace | Frame::Rods(_) => PLASMA,
        _ => RED_HOT,
    };
    let mut m = if folded {
        Model::new()
    } else {
        Model::body().shadow([0., 0.], [36., 31.])
    };
    for i in 0..6 {
        let angle = TAU * (i as f32 + 0.5) / 6.;
        let reach = front.rotate(Vec2::from_angle(angle));
        let (step, lift) = match frame {
            Frame::Step(beat) | Frame::Rods(beat) => match (beat + (i % 2) * 2) % 4 {
                0 => (0., 0.),
                1 => (-5., 0.),
                2 => (0., 6.),
                _ => (5., 0.),
            },
            _ => (0., 0.),
        };
        let joint = reach
            * if folded {
                22.
            } else if braced {
                31.
            } else {
                26.
            };
        let knee = joint.extend(if broken { 5. } else { low + 15. + lift });
        let sole = reach
            * if folded {
                16.
            } else if braced || broken {
                42.
            } else {
                34.
            };
        let sole = sole + front * step;
        let foot = sole.extend(1. + lift);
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
        if close && !broken {
            // The ram rides beside the shin. The piston disappears into its
            // sleeve as the foot rises. The two bands secure the red gaiter.
            let outer = reach.perp().extend(0.) * 4.2;
            let from = knee + outer;
            let to = foot + outer * 0.73;
            m = m
                .capsule(from, from.lerp(to, 0.56), 1.15, CAST)
                .capsule(from.lerp(to, 0.51), to, 0.77, ROD)
                .capsule(knee, from, 1.65, ROD)
                .capsule(knee.lerp(ankle, 0.44), knee.lerp(ankle, 0.5), 4.18, CAST)
                .capsule(ankle, ankle.lerp(knee, 0.12), 3.82, HAZARD);
        }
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
        .ellipsoid(
            disk(31.),
            [17., 17., 11.],
            if worn > 1 { CAST } else { PAINT },
        )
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
    if close {
        // A single swivelling inspection lamp in the long slit of the visor.
        // Its colour, the exposed heart and the knee lights still signal each attack.
        for (x, radius, metal) in [
            (22.5, 5.9, CAST),
            (24., 5.06, ROD),
            (24.5, 4.15, plain(RUBBER)),
            (25.5, 3.34, signal),
        ] {
            m = m.ellipsoid(local(x, 0., z), [2.28, radius, radius], metal);
        }
        for y in [-10., -6., 6., 10.] {
            m = m.capsule(local(22., y, z - 4.8), local(22., y, z + 4.8), 0.74, CAST);
        }
        m = m
            .cylinder(disk(10.65), 2, 20.25, 0.95, ROD)
            .cylinder(disk(5.2), 2, 19.7, 0.88, HAZARD)
            .cylinder(disk(15.7), 2, 18.1, 0.81, ROD);
        for i in 0..12 {
            let (s, c) = (TAU * i as f32 / 12.).sin_cos();
            m = m.cylinder(
                local(15. * c, 15. * s, low + 15.).into(),
                2,
                1.04,
                13.,
                CAST,
            );
        }
    }
    m = match worn {
        0 | 1 => m
            .cylinder(disk(36.), 2, 14., 3., plain(RED))
            .cylinder(disk(39.), 2, 11., 4., CAST)
            .cylinder(disk(43.), 2, 7., if open { 9. } else { 4. }, signal),
        // The cap is off, and what burns in it stands out of the rest of its rim.
        _ => (0..5).fold(
            m.cylinder(disk(36.), 2, 10., 9., signal)
                .ellipsoid(disk(46.), [7., 7., 6.], signal),
            |m, piece| {
                let way = Vec2::from_angle(TAU * piece as f32 / 5.);
                let foot = (way * 13.).extend(low + 36.);
                m.capsule(foot, foot + (way * 3.).extend(5.), 2.4, CAST)
            },
        ),
    };
    for side in [-1., 1.] {
        // One side has lost its plates, and later the arm on it only hangs.
        let bare = worn > 0 && side < 0.;
        let limp = worn > 1 && side < 0. && !folded;
        let out = if open {
            12.
        } else if wave {
            7.
        } else {
            0.
        };
        m = if bare {
            // Ribs with the fire behind them.
            m.capsule(
                local(3., 13. * side, z - 9.),
                local(3., 14. * side, z + 5.),
                4.6,
                signal,
            )
            .capsule(
                local(8., 14. * side, z - 11.),
                local(-3., 17. * side, z + 7.),
                1.7,
                CAST,
            )
            .capsule(
                local(-3., 15. * side, z - 11.),
                local(8., 17. * side, z + 7.),
                1.7,
                CAST,
            )
        } else {
            m.capsule(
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
            )
        };
        let elbow = if limp {
            local(-2., side * 25., z - 7.)
        } else if folded {
            local(-1., side * 24., z - 11.)
        } else if wave {
            local(-3., side * 36., z + 6.)
        } else if rods {
            local(2., side * 32., z + 11.)
        } else {
            local(1., side * (30. + out), z + if braced { 10. } else { -2. })
        };
        let tip = if limp {
            local(-13., side * 33., 6.)
        } else if folded {
            local(24., side * 12., z - 23.)
        } else if wave {
            local(12., side * 43., z - 17.)
        } else if rods {
            local(4., side * 32., z + 39.)
        } else if braced {
            local(48., side * 13., z - 3.)
        } else {
            local(30., side * (23. + out), z - 3.)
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
                if braced { signal } else { ROD },
            )
            .capsule(tip, tip - front.perp().extend(0.) * 6. * side, 2.8, PAINT);
        match frame {
            _ if limp => {}
            Frame::Pressure => {
                // Both impellers kick out sideways and spin steam across the floor.
                let hub = local(12., side * 43., z - 9.);
                let base = hub - Vec3::Z * 7.;
                m = m
                    .cylinder(base.to_array(), 2, 12., 6., CAST)
                    .cylinder((hub - Vec3::Z).to_array(), 2, 10.5, 1.6, signal)
                    .cylinder(hub.to_array(), 2, 4.2, 4., HAZARD);
                for blade in 0..6 {
                    let radial = Vec2::from_angle(TAU * blade as f32 / 6.);
                    let start = hub + (radial * 4.).extend(1.);
                    let end = hub + (radial * 10. + radial.perp() * side * 3.).extend(2.);
                    m = m.capsule(start, end, 1.7, CAST);
                }
            }
            Frame::Rods(_) => {
                // Stand both hammers on end. Bright collars let the player
                // see them reach above the stacks even from the far side.
                let shaft = mid - Vec3::Z * 10.;
                m = m
                    .cylinder(shaft.to_array(), 2, 6., 20., HAZARD)
                    .cylinder((shaft + Vec3::Z * 4.).to_array(), 2, 6.4, 8., CAST)
                    .cylinder((tip - Vec3::Z * 8.).to_array(), 2, 6.8, 4., signal)
                    .cylinder((tip - Vec3::Z * 4.).to_array(), 2, 8., 4., CAST)
                    .cylinder(tip.to_array(), 2, 5.7, 4., ROD)
                    .cylinder((tip + Vec3::Z * 4.).to_array(), 2, 3.8, 2.5, signal);
            }
            Frame::Brace => {
                let cap = tip - front.extend(0.) * 10.;
                m = m.capsule(cap, tip, 5.2, HAZARD).capsule(
                    cap + Vec3::Z * 4.,
                    tip + Vec3::Z * 4.,
                    2.4,
                    signal,
                );
            }
            _ => {}
        }
        // The tall bank of vent stacks breaks up the silhouette. At rest
        // there is a sliver of light. Under pressure the caps lift clear.
        for i in 0..3 {
            let from = local(-16. + i as f32 * 7., side * 12., z + 5.);
            let high = if bare { 9. } else { 26. };
            let cap = from + Vec3::Z * (high - i as f32 * 5. * (high / 26.));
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
