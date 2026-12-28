//! A few birds have stayed through the long winter. Turned sideways on the
//! eaves, their wings fold back into the tail until something makes them rise.

use bevy::prelude::*;

use super::{
    Look,
    palette::*,
    raster::{Model, plain},
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Bird {
    Raven,
    Gull,
    Redpoll,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Wing {
    Perched,
    Peck,
    Up,
    Glide,
    Down,
    Fold,
}

pub(super) fn include(models: &mut Vec<(Look, Model)>) {
    use Wing::*;
    for species in [Bird::Raven, Bird::Gull, Bird::Redpoll] {
        for pose in [Perched, Peck, Up, Glide, Down, Fold] {
            for right in [true, false] {
                models.push((Look::Bird(species, pose, right), draw(species, pose, right)));
            }
        }
    }
}

fn draw(species: Bird, pose: Wing, right: bool) -> Model {
    let (coat, breast, head, bill, tip, size) = match species {
        Bird::Raven => (DENIM, HULL, COAL, IRON, COAL, 1.),
        Bird::Gull => (PALE, RIME, RIME, OCHRE, IRON, 1.04),
        Bird::Redpoll => (LEATHER, RED, STONE, PAPER, DARK_WOOD, 0.72),
    };
    let front = Vec2::new(1., -1.).normalize() * if right { 1. } else { -1. };
    let q = |x: f32, y: f32, z: f32| size * (front * x + front.perp() * y).extend(z);
    let flying = !matches!(pose, Wing::Perched | Wing::Peck);
    let peck = pose == Wing::Peck;
    let (nose, chin) = match (flying, peck) {
        (true, _) => (5.4, 6.7),
        (_, true) => (4.9, 3.9),
        _ => (3.4, 9.),
    };
    let bill_length = if species == Bird::Redpoll { 3. } else { 4.7 };
    let mut m = Model::body()
        .capsule(q(-1., 0., 5.), q(2., 0., 5.5), 3.25 * size, plain(breast))
        .ellipsoid(q(nose, 0., chin), [2.4 * size; 3], plain(head))
        .capsule(
            q(nose + 1.7, 0., chin),
            q(nose + bill_length, 0., chin - if peck { 1.7 } else { 0.72 }),
            0.87 * size,
            plain(bill),
        );
    if species == Bird::Redpoll {
        m = m.ellipsoid(
            q(nose + 0.5, 0., chin + 1.85),
            [1.32, 1.55, 0.95],
            plain(RED),
        );
    }
    for side in [-1., 1.] {
        let eye = if species == Bird::Raven { PAPER } else { COAL };
        m = m
            .ellipsoid(
                q(nose + 0.86, 2.15 * side, chin + 0.2),
                [0.68 * size; 3],
                plain(eye),
            )
            .capsule(
                q(-2., 0., 5.5),
                q(-8.1, side * 0.75, if flying { 6. } else { 3.2 }),
                1.28 * size,
                plain(tip),
            );
        if !flying {
            m = m
                .capsule(
                    q(-0.2, side, 3.2),
                    q(0., side * 1.3, 0.),
                    0.53 * size,
                    plain(bill),
                )
                .capsule(
                    q(1., side * 2.1, 6.8),
                    q(-5., side * 1.8, 4.7),
                    1.75 * size,
                    plain(coat),
                );
            continue;
        }
        // Elbow, wrist, then individual primaries. The upstroke is folded.
        let (wrist, high, span, sweep, lift) = match pose {
            Wing::Up => (4.9, 12.1, 9.5, 1.6, 18.),
            Wing::Glide => (7.5, 8.6, 16., 1., 7.8),
            Wing::Down => (7., 4.7, 12.6, 0., -3.1),
            Wing::Fold => (4., 7.3, 9., 5., 3.6),
            _ => unreachable!(),
        };
        let joint = q(1., side * wrist, high);
        m = m.capsule(q(0., side * 1.5, 6.4), joint, 2.08 * size, plain(coat));
        for n in 0..4 {
            let i = n as f32;
            let end = q(
                -sweep - i * 1.65,
                (span - i * 0.8) * side,
                lift + (high - lift) * 0.08 * i,
            );
            let root = joint - q(i * 0.9, i * 0.45 * side, 0.);
            let joint = root.lerp(end, 0.64);
            m = m.capsule(root, joint, 1.32 * size, plain(coat)).capsule(
                joint,
                end,
                size,
                plain(tip),
            );
        }
    }
    m
}
