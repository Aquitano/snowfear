//! At arm's length the sprays have gaps between them. Each bough has a woody
//! stem and a pair of crossed, double-sided fans of needles fixed to the stem.

use bevy::prelude::*;
use fastrand::Rng;

use crate::art::{
    palette::{DARK_WOOD, LINEN, NEEDLES, OCHRE, RED, SNOW, WOOD},
    raster::{Model, Ramp, Shell, noise, plain, tone},
    wilds,
};

const CELL: UVec2 = UVec2::new(128, 80);

struct Sprig(Vec<u8>);

impl Sprig {
    fn new() -> Self {
        Self(vec![0; (CELL.element_product() * 4) as usize])
    }

    fn stroke(&mut self, from: Vec2, to: Vec2, radius: f32, ramp: Ramp, light: f32) {
        let steps = (to - from).abs().max_element().ceil() as i32;
        let width = radius.ceil() as i32;
        for i in 0..=steps {
            let at = from.lerp(to, i as f32 / steps.max(1) as f32);
            for y in -width..=width {
                for x in -width..=width {
                    let p = at.as_ivec2() + IVec2::new(x, y);
                    if p.min_element() < 2 || (CELL.as_ivec2() - p).min_element() < 3 {
                        continue;
                    }
                    if x * x + y * y > (radius * radius) as i32 {
                        continue;
                    }
                    let n = 4 * (p.y * CELL.x as i32 + p.x) as usize;
                    let level = light + noise(p.x, p.y) * 1.4 - 0.6 - y as f32 * 0.28;
                    let [_, r, g, b] = tone(&ramp, level).to_be_bytes();
                    self.0[n..n + 4].copy_from_slice(&[r, g, b, 255]);
                }
            }
        }
    }
}

/// A twig drawn from root to tip. The loose edges are important where the snow
/// on one branch is seen against the dark underside of the next one.
fn spray(rng: &mut Rng, snowy: bool) -> Vec<u8> {
    let mut twig = Sprig::new();
    let stem = |x: f32| Vec2::new(x, 39.0 + (x * 0.036).sin() * 2.4);
    twig.stroke(stem(1.0), stem(114.0), 1.5, DARK_WOOD, 2.3);
    for n in 0..42 {
        let x = 4.0 + n as f32 * 2.49;
        let side = if n % 2 == 0 { 1.0 } else { -1.0 };
        let spread = 1.0 - x * 0.0065;
        let tip = Vec2::new(
            13.0 + 14.0 * rng.f32(),
            side * spread * (18.0 + rng.f32() * 19.0),
        );
        let base = stem(x);
        let lit = 1.4 - 0.5 * side + rng.f32() * 1.3;
        let snow = snowy && side < 0.0 && rng.f32() < 0.82;
        twig.stroke(base, base + tip, 1.4, NEEDLES, lit);
        for needle in 0..24 {
            let p = base + tip * (needle as f32 / 24.0);
            let dir = tip.normalize() + tip.normalize().perp() * (rng.f32() * 2.4 - 1.2);
            let end = p + dir * (2.0 + rng.f32() * 5.0);
            twig.stroke(p, end, 0.5, NEEDLES, lit + rng.f32());
        }
        if snow {
            let ledge = base - Vec2::Y * 3.0;
            twig.stroke(ledge, ledge + tip * 0.8, 3.2, SNOW, 2.8);
            twig.stroke(ledge + tip * 0.65, ledge + tip, 1.6, SNOW, 3.0);
        }
    }
    twig.0
}

/// A few stalks of last year's grass. The wind has bent the tall ones
/// over and the ears are coming apart on the ends.
fn grass(rng: &mut Rng) -> Vec<u8> {
    let mut twig = Sprig::new();
    for i in 0..52 {
        let root = Vec2::new(24. + rng.f32() * 68., 78.);
        let tall = i % 5 == 0;
        let high = if tall { 52. } else { 14. } + rng.f32() * 18.;
        let end = root + Vec2::new(rng.f32() * 45. - 19., -high);
        let mid = root.lerp(end, 0.51) - Vec2::X * 5.;
        let color = if i % 3 == 0 { WOOD } else { OCHRE };
        let light = 1. + rng.f32() * 1.2;
        twig.stroke(root, mid, 1.55, color, light);
        twig.stroke(mid, end, 0.94, color, light + 0.6);
        if tall {
            for j in 0..6 {
                let at = end.lerp(mid, j as f32 * 0.064);
                let side = if j % 2 == 0 { 1. } else { -1. };
                twig.stroke(at, at + Vec2::new(3. * side, -4.), 1., LINEN, light + 0.73);
            }
        }
    }
    twig.0
}

type Fan = (usize, [Vec3; 4]);

pub(super) fn tree(seed: u8) -> Shell {
    let mut rng = Rng::with_seed(39 + u64::from(seed));
    let mut sheets = Vec::new();
    let mut fans = Vec::new();
    let trunk = match seed {
        9..=11 => orchard(seed, &mut rng, &mut sheets, &mut fans),
        2 | 3 | 7 | 8 => wilds::tree(seed),
        _ => pine(seed, &mut rng, &mut sheets, &mut fans),
    };
    let grass_at = sheets.len();
    sheets.extend([grass(&mut rng), grass(&mut rng)]);
    for i in 0..4 {
        let turn = i as f32 * 1.56 + rng.f32() * 1.4;
        let dir = Vec2::from_angle(turn);
        let root = (dir * (6. + rng.f32() * 6.)).extend(-0.9);
        let height = 6. + rng.f32() * 8.;
        let tip = root + Vec3::new(0.5, 1., height);
        for across in [dir, dir.perp()] {
            let d = (across * height * 0.76).extend(0.);
            fans.push((grass_at + i % 2, [tip - d, tip + d, root + d, root - d]));
        }
    }
    let shell = trunk.shell();
    let height = shell.places.iter().map(|p| p[1]).fold(0., f32::max) * 16.;
    shell.with_sprays(&sheets, CELL, fans, height)
}

/// The narrow ends of last summer's growth. A little frost follows the top edge.
fn twig(rng: &mut Rng) -> Vec<u8> {
    let mut twig = Sprig::new();
    let mut from = Vec2::new(1., 40.);
    for i in 0..6 {
        let to = Vec2::new(19. + i as f32 * 19., 32. + rng.f32() * 12.);
        let width = 3.2 - i as f32 * 0.46;
        twig.stroke(from, to, width, DARK_WOOD, 1.6);
        if i < 4 {
            let lift = Vec2::Y * width;
            twig.stroke(from - lift, to - lift, width * 0.51, SNOW, 2.4);
        }
        let side = if i % 2 == 0 { 1. } else { -1. };
        let fork = from + Vec2::new(13., side * (11. + 10. * rng.f32()));
        twig.stroke(from, fork, 1.7, DARK_WOOD, 1.8);
        twig.stroke(fork, fork + Vec2::new(17., side * 5.), 1.0, DARK_WOOD, 1.4);
        twig.stroke(fork, fork + Vec2::new(6., side * 13.), 0.85, DARK_WOOD, 2.1);
        from = to;
    }
    twig.0
}

/// A rowan, a pruned tree and one split by the frost. Leave the red wool
/// around the grafts, as in the little orchard seen from above.
fn orchard(seed: u8, rng: &mut Rng, sheets: &mut Vec<Vec<u8>>, fans: &mut Vec<Fan>) -> Model {
    let bark = plain(DARK_WOOD).grimy(0.7).snowed(0.14);
    let (height, count) = match seed {
        9 => (48., 8),
        10 => (32., 7),
        _ => (40., 5),
    };
    let base = Vec3::new(1.7, -1., height * 0.35);
    let split = Vec3::new(-1.3, 1.8, height * 0.57);
    let crown = Vec3::new(-4.3, 2., height * 0.92);
    let mut tree = Model::new()
        .capsule(Vec3::Z, base, 4.1, bark)
        .capsule(base, split, 3.4, bark)
        .capsule(split, crown, 2.7, bark)
        .capsule(crown, crown + Vec3::new(0.9, -1.6, 4.), 1.4, plain(WOOD))
        .ellipsoid(crown + Vec3::Z * 2.5, [3., 2.7, 1.5], wilds::DRIFTED);
    sheets.extend((0..4).map(|_| twig(rng)));
    for i in 0..count {
        let out = Vec2::from_angle(2.4 * i as f32 + seed as f32);
        let up = split.lerp(crown, i as f32 / count as f32);
        let joint = up + (out * (6. + 8. * rng.f32())).extend(3. + rng.f32() * 6.);
        let end = joint + (out * 5. + out.perp() * 2.4).extend(6. + 6. * rng.f32());
        tree = tree
            .capsule(up, joint, 1.85, bark)
            .capsule(
                up + Vec3::Z * 1.7,
                joint + Vec3::Z * 1.7,
                1.,
                wilds::DRIFTED,
            )
            .capsule(joint, end, 1.26, bark);
        for dir in [-1., 1.] {
            let arm = end + (out * 4. + out.perp() * dir * 4.).extend(4. + rng.f32() * 5.);
            tree = tree.capsule(end, arm, 0.66, bark);
            let tip = arm + (out * 6. + out.perp() * dir * 7.).extend(rng.f32() * 15.);
            let side = ((tip - arm).normalize().cross(Vec3::Z) + Vec3::Z * 0.55) * 4.;
            fans.push((
                rng.usize(0..4),
                [arm + side, tip + side, tip - side, arm - side],
            ));
        }
        if seed == 9 {
            for d in [Vec3::X * 1.6, Vec3::NEG_Y, Vec3::NEG_Z * 2.] {
                tree = tree.ellipsoid(end + d, [1.35; 3], plain(RED));
            }
        } else if (seed == 11 && i == 1) || (seed == 10 && i % 3 == 0) {
            let loose = joint - Vec3::Z * 4. + Vec3::Y;
            tree = tree
                .capsule(joint, joint.lerp(end, 0.26), 1.84, plain(RED))
                .capsule(joint, loose, 0.83, plain(RED))
                .capsule(loose, loose + Vec3::new(1.2, 1., -4.), 0.73, plain(RED));
        }
    }
    wilds::banked(tree, [8., 9.])
}

fn pine(seed: u8, rng: &mut Rng, sheets: &mut Vec<Vec<u8>>, sprays: &mut Vec<Fan>) -> Model {
    // Match the five living varieties in wilds. The tall fir sheds its lower limbs.
    let (height, wide, first, bend, snow) = match seed {
        0 => (104., 19., 0.2, 9.0, 0.45),
        1 => (70., 19., 0.2, 5.0, 0.45),
        4 => (63., 17., 0.22, -3.0, 0.82),
        5 => (118., 19., 0.39, -3.0, 0.6),
        _ => (83., 12., 0.2, -3.0, 0.28),
    };
    sheets.extend((0..8).map(|i| spray(rng, i >= 4)));
    let trunk = |t: f32| Vec3::new(t * 2.0, t * t * bend, t * height);
    let bark = plain(DARK_WOOD).snowed(0.42).grimy(0.85);
    let mut pine = Model::new();
    for joint in 0..6 {
        let t = joint as f32 / 6.0;
        pine = pine.capsule(trunk(t), trunk(t + 1.0 / 6.0), 2.9 - t * 2.6, bark);
    }
    for tier in 0..13 {
        let t = tier as f32 / 13.0;
        let reach = wide * (1.0 - 0.83 * t) * 1.05;
        for spoke in 0..6 {
            if rng.f32() < 0.11 && tier < 9 {
                continue;
            }
            let root = trunk(first + (1.0 - first) * t + 0.03 * rng.f32());
            let angle = spoke as f32 * 1.047 + tier as f32 * 2.36 + rng.f32() * 0.54;
            let out = Vec2::from_angle(angle);
            let span = reach * (0.79 + 0.5 * rng.f32());
            let limb = (out * span).extend(span * (t * 0.49 - 0.5 - rng.f32() * 0.29));
            let snowy = rng.f32() < snow;
            if tier < 8 {
                pine = pine.capsule(root, root + limb * 0.85, 0.63 - t * 0.52, bark);
            }
            // One fan turns down on its heel, the other spreads across the bough.
            let across = out.perp().extend(0.0);
            for normal in [Vec3::Z, across] {
                let half = (normal + (rng.f32() - 0.5) * (across + Vec3::Z)) * (span * 0.4 + 1.35);
                let end = root + limb * 1.2;
                let index = rng.usize(0..4) + if snowy { 4 } else { 0 };
                sprays.push((index, [root + half, end + half, end - half, root - half]));
            }
        }
    }
    wilds::banked(pine, [9.0, 8.0])
}
