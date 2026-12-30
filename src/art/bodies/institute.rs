//! The ones from the institute, with the measures of `assets/figures/paint/institute.py`.

use super::*;

const WAN: Ramp = [0x3a3444, 0x63596b, 0x857884, 0xb0a1a5, 0xe0d2cf];
const GOWN: Ramp = [0x414b57, 0x66727d, 0x94a0a7, 0xbfc7c9, 0xe8edea];
const BROTH: Ramp = [0x17786a, 0x2fae93, 0x4fc9a9, 0x6fe0bd, 0xd2ffe9];

fn wan() -> Material {
    textured(WAN, Texture::Veined)
}

fn broth() -> Material {
    textured(BROTH, Texture::Glowing)
}

const LAMPS: &str = "\
kkkkkkkkk
kLLkLkLLk
kkkkkkkkk
.........
.........
..kkkkk..
..ktktk..";
const STITCHES: &str = "\
.L.
kkk
.L.
.L.
kkk
.L.
.L.
kkk
.L.";
/// A star of four lips.
const LIPS: &str = "\
....g....
...gkg...
..gtktg..
.gtkLktg.
gkkLLLkkg
.gtkLktg.
..gtktg..
...gkg...
....g....";
/// The light between the ribs, from above.
const RIBS: &str = "\
.LLLLLLL.
sssssssss
LLLLLLLLL
LLLLLLLLL
sssssssss
LLLLLLLLL
LLLLLLLLL
sssssssss
.LLLLLLL.
..LLLLL..";

fn inks(letter: char) -> Option<Material> {
    match letter {
        'L' => Some(broth()),
        's' => Some(wan()),
        other => ink(other),
    }
}

/// Somebody in a gown with one arm too large for him, and the bottle on his back.
pub(super) fn subject() -> Limbs {
    let gown = stiff(GOWN);
    let steel = plain(IRON).grimy(0.2);
    let trunk = Model::body()
        .turned(
            [0.0; 3],
            &[
                [3.6, 4.8, -1.0],
                [3.4, 4.6, 4.0],
                [4.2, 5.4, 10.0],
                [4.5, 6.6, 16.0],
                [3.6, 4.8, 19.0],
                [2.0, 2.4, 20.8],
            ],
            gown,
        )
        .patched([4.2, 0.0, 12.0], [2.6, 2.6, 7.4], wan())
        .drawn(AHEAD, (0.0, 17.0), STITCHES, inks)
        .turned(
            [0.0; 3],
            &[[7.0, 7.4, -11.4], [5.6, 6.0, -4.0], [4.0, 5.0, 1.6]],
            gown.torn(3.0),
        )
        .patched([5.0, 3.0, -6.0], [3.0, 3.6, 3.4], blood())
        .turned(
            [-7.0, 1.0, 11.5],
            &[
                [2.4, 2.8, -7.0],
                [3.2, 3.6, -5.0],
                [3.2, 3.6, 5.0],
                [2.4, 2.8, 7.0],
            ],
            steel,
        )
        .turned(
            [-7.0, 1.0, 11.5],
            &[[3.5, 3.9, -3.4], [3.5, 3.9, 3.4]],
            broth(),
        )
        .bent(
            &[[-6.6, 2.4, 18.0], [-6.0, 4.4, 23.4], [0.0, 3.6, 24.0]],
            1.0,
            broth(),
        )
        .lump([0.0, 7.8, 17.2], [4.6, 4.4, 4.0], gown)
        .capsule([0.6, 0.0, 19.0], [3.4, 0.0, 22.8], 1.9, wan());
    let head = Model::body()
        .turned(
            [1.0, 0.0, 3.4],
            &[
                [2.6, 2.6, -4.6],
                [4.2, 3.9, -2.4],
                [4.7, 4.3, 1.4],
                [4.0, 3.7, 4.4],
                [1.8, 1.7, 6.0],
            ],
            wan(),
        )
        .turned([1.0, 0.0, 3.4], &[[4.9, 4.5, -0.6], [5.0, 4.6, 2.4]], steel)
        .drawn(AHEAD, (0.0, 6.4), LAMPS, inks);
    let bound = Model::body().limb(
        &[(-8.4, 1.5), (-4.0, 1.9), (0.0, 2.0), (1.2, 1.3)],
        plain(BANDAGE),
    );
    let swollen = Model::body()
        .limb(
            &[
                (-15.6, 3.0),
                (-11.0, 4.9),
                (-5.0, 5.2),
                (0.0, 3.8),
                (2.0, 2.4),
            ],
            wan(),
        )
        .patched([2.6, 2.6, -7.0], [2.6, 2.6, 2.6], broth())
        .patched([-1.0, 4.4, -10.4], [2.0, 2.0, 2.0], broth());
    Limbs {
        bones: Bones {
            hip: 21.5,
            hips: 2.9,
            shoulder: [0.0, 6.8, 16.6],
            upper_arm: 14.0,
            forearm: 15.0,
            elbow: [-0.6, 0.0, 0.8],
            neck: [2.6, 21.4],
        },
        trunk,
        head,
        upper_arms: [
            thin_arm(14.0, gown),
            Model::body().limb(&[(-14.6, 3.2), (-7.0, 4.2), (-1.0, 4.3), (2.0, 2.6)], wan()),
        ],
        forearms: [bound, claws(swollen, -15.0, [2.4, 0.0, -8.4], 3.2, 1.2)],
        legs: [(); 2].map(|_| bare_leg(21.5, 1.0)),
    }
}

/// Without a shoe, on three claws.
fn bare_leg(hip: f32, size: f32) -> Model {
    let leg = Model::body().limb(
        &[
            (2.0 - hip, 1.9 * size),
            (-hip * 0.55, 2.3 * size),
            (-hip * 0.45, 2.6 * size),
            (-hip * 0.1, 3.4 * size),
            (1.0, 2.2 * size),
        ],
        wan(),
    );
    [-1.0, 0.0, 1.0].into_iter().fold(leg, |leg, side: f32| {
        leg.capsule(
            [0.0, side * size, 2.0 - hip],
            [6.0 * size, side * 3.0 * size, 0.8 - hip],
            1.1 * size,
            plain(IRON).grimy(0.6),
        )
    })
}

pub(super) fn specimen() -> Limbs {
    grown(1.0)
}

/// What splits off it is the same, half as large.
pub(super) fn copied() -> Limbs {
    grown(0.56)
}

/// Four arms, of which the lower two stay where they are, no face but a mouth, and ribs around a light.
fn grown(s: f32) -> Limbs {
    let at = |x: f32, y: f32, z: f32| [x * s, y * s, z * s];
    let rings =
        |all: &[[f32; 3]]| -> Vec<[f32; 3]> { all.iter().map(|it| it.map(|v| v * s)).collect() };
    let spike = plain(IRON).grimy(0.8);
    let mut trunk = Model::body()
        .turned(
            [0.0; 3],
            &rings(&[
                [4.6, 6.0, -2.0],
                [4.0, 5.2, 3.0],
                [6.0, 7.6, 9.0],
                [7.8, 10.6, 16.0],
                [6.8, 9.6, 22.0],
                [3.4, 4.4, 25.0],
            ]),
            wan(),
        )
        .patched(at(6.4, 0.0, 13.0), at(4.6, 6.6, 8.8), broth())
        .drawn(AHEAD, (0.0, 20.0 * s), RIBS, inks)
        // A piece of the tank is still around its hips.
        .turned(
            [0.0; 3],
            &rings(&[[7.6, 9.2, -1.6], [7.8, 9.4, 2.8]]),
            plain(IRON).grimy(0.3),
        )
        .capsule(at(3.0, 0.0, 23.0), at(9.0, 0.0, 31.0), 2.8 * s, wan());
    for (up, aside, long) in [
        (22.0, 4.0, 10.5),
        (21.0, -4.5, 8.5),
        (15.0, 5.0, 7.5),
        (13.0, -4.0, 9.0),
    ] {
        trunk = trunk.bent(
            &[
                at(-5.5, aside, up),
                at(-5.5 - long * 0.7, aside * 1.4, up + long * 0.5),
                at(-5.5 - long * 1.2, aside * 1.7, up),
            ],
            1.5 * s,
            plain(DARK).grimy(0.6),
        );
    }
    // What splits off it has none.
    if s == 1.0 {
        trunk = burning_pipe(
            trunk,
            &[
                [-2.0, 0.0, 3.0],
                [-6.4, 0.0, 4.6],
                [-8.0, 0.0, 10.0],
                [-10.0, 0.0, 17.0],
                [-9.0, 0.5, 22.5],
                [-7.0, 6.4, 27.5],
                [-7.0, 7.4, 34.0],
            ],
            2.0,
        );
    }
    for side in [-1.0, 1.0] {
        let elbow = at(7.0, side * 15.0, 9.0);
        let wrist = at(19.0, side * 9.0, -2.0);
        trunk = trunk
            .capsule(at(4.0, side * 7.6, 13.0), elbow, 2.6 * s, wan())
            .capsule(elbow, wrist, 2.1 * s, wan());
        for finger in [-1.0, 0.0, 1.0] {
            let tip = at(27.0, side * 8.0 + finger * 3.0, -6.0);
            trunk = trunk.capsule(wrist, tip, 0.95 * s, spike);
        }
    }
    let head = Model::body()
        .turned(
            at(-2.0, 0.0, 2.0),
            &rings(&[
                [5.0, 3.4, -5.6],
                [8.8, 5.6, -2.6],
                [9.6, 6.1, 1.0],
                [8.0, 5.2, 4.6],
                [4.0, 2.8, 6.6],
            ]),
            wan(),
        )
        .drawn(
            AHEAD,
            (0.0, 6.6 * s),
            if s < 1.0 { LAMPS } else { LIPS },
            inks,
        );
    let forearm = || {
        let arm = Model::body().limb(
            &[
                (-19.6, 2.0),
                (-14.0, 2.6),
                (-5.0, 3.2),
                (0.0, 2.9),
                (2.0, 1.8),
            ]
            .map(|(up, thick)| (up * s, thick * s)),
            wan(),
        );
        let arm = arm.patched(at(0.0, 0.0, -17.0), at(4.0, 4.0, 4.0), blood());
        claws(arm, -19.0 * s, at(2.6, 0.0, -12.0), 4.2 * s, 1.35 * s)
    };
    let upper_arm = || {
        Model::body().limb(
            &[(-20.0, 2.8), (-10.0, 3.6), (-1.0, 4.6), (3.0, 3.0)]
                .map(|(up, thick)| (up * s, thick * s)),
            wan(),
        )
    };
    Limbs {
        bones: Bones {
            hip: 30.0 * s,
            hips: 4.4 * s,
            shoulder: at(0.0, 11.0, 21.0),
            upper_arm: 19.5 * s,
            forearm: 19.0 * s,
            elbow: [-0.3, 0.5, 0.9],
            neck: [9.0 * s, 31.0 * s],
        },
        trunk,
        head,
        upper_arms: [upper_arm(), upper_arm()],
        forearms: [forearm(), forearm()],
        legs: [(); 2].map(|_| bare_leg(30.0 * s, 1.3 * s)),
    }
}
