//! What lives in the works and in the waste, and the big ones there. Drawn as in
//! `assets/figures/paint/works.py`.

use super::*;

/// White as the ground it hides on.
const SNOW: Ramp = [0x69717a, 0x8d9597, 0xb3b8b1, 0xd3d3c5, 0xe6e8e2];
const GOWN: Ramp = [0x15161b, 0x20222a, 0x2a2e3a, 0x384050, 0x4c5670];

const TAP_HOLE: &str = "\
....nnnnnn....
..nnmmmmmmnn..
.nmkoeeeeokmn.
nmkomyyyymokmn
nmoemyyyymeomn
nmeymyyyymyemn
nmeymyyyymyemn
nmeymyyyymyemn
nnnnnnnnnnnnnn
..eyeeyyeeye..
...e.oyyo.e...
.....o.eo.....
.......o......";
const PEEPHOLES: &str = "\
yy..yy
ey..ye";

/// A furnace that has got up: bricks in iron hoops, a chimney for a head and a ladle on each arm.
pub(super) fn smelter() -> Limbs {
    let brick = textured(LEATHER, Texture::Creased).grimy(0.7);
    let hoop = iron(0.24);
    let mut trunk = Model::body().turned(
        [0.0; 3],
        &[
            [9.0, 10.5, -4.0],
            [12.6, 14.0, 1.0],
            [14.4, 16.0, 8.0],
            [14.4, 16.0, 17.0],
            [12.4, 14.0, 24.0],
            [9.0, 10.0, 29.0],
            [7.0, 7.4, 31.5],
        ],
        brick,
    );
    for (deep, wide, up) in [
        (12.6, 14.0, -0.6),
        (14.9, 16.5, 5.0),
        (14.4, 16.0, 18.6),
        (10.4, 11.6, 26.4),
    ] {
        let rings = [[deep, wide, up - 1.0], [deep, wide, up + 1.0]];
        trunk = trunk.turned([0.0; 3], &rings, hoop);
    }
    let pipe = iron(0.45).frosted(0.2);
    let trunk = trunk
        .drawn(AHEAD, (0.0, 17.6), TAP_HOLE, ink)
        .bent(
            &[
                [-10.0, 9.0, 6.0],
                [-15.6, 6.0, 13.0],
                [-16.0, -4.0, 18.0],
                [-10.0, -10.0, 25.0],
            ],
            2.3,
            pipe,
        )
        .lump([0.5, 15.4, 22.6], [6.2, 5.6, 6.0], iron(0.4).frosted(0.4))
        .lump([0.5, -15.4, 22.6], [6.2, 5.6, 6.0], iron(0.4).frosted(0.4));
    let trunk = burning_pipe(
        trunk,
        &[
            [-9.0, 1.0, -1.0],
            [-15.6, 1.0, 4.0],
            [-17.4, 1.0, 10.0],
            [-17.0, 1.0, 19.0],
            [-13.6, 2.5, 26.0],
            [-11.0, 10.0, 30.0],
            [-10.5, 12.0, 37.0],
        ],
        2.5,
    );
    // The chimney with its cowl.
    let head = Model::body()
        .turned(
            [0.0; 3],
            &[[6.0, 6.0, -1.0], [5.0, 5.0, 4.0], [4.7, 4.7, 12.6]],
            iron(0.42).frosted(0.14),
        )
        .turned(
            [0.0; 3],
            &[[6.8, 6.8, 11.6], [6.8, 6.8, 13.4], [5.4, 5.4, 15.2]],
            iron(0.3).frosted(0.3),
        )
        .turned(
            [0.0; 3],
            &[[4.4, 4.4, 15.2], [4.4, 4.4, 15.7]],
            textured(DYING_FIRE, Texture::Glowing),
        )
        .drawn(AHEAD, (0.0, 4.4), PEEPHOLES, ink);
    let rod = iron(0.36).frosted(0.12);
    let upper = || {
        Model::body()
            .limb(&[(-15.0, 3.2), (-7.0, 3.5), (0.0, 4.0), (2.4, 2.8)], rod)
            .lump([0.0, 0.0, -14.5], [4.3, 4.3, 4.3], iron(0.5))
    };
    Limbs {
        bones: Bones {
            hip: 25.0,
            hips: 6.4,
            shoulder: [0.5, 15.4, 22.0],
            upper_arm: 14.5,
            forearm: 14.0,
            elbow: [-0.6, -0.1, 0.7],
            neck: [0.0, 30.0],
        },
        trunk,
        head,
        upper_arms: [upper(), upper()],
        forearms: [ladle(rod), ladle(rod)],
        legs: [(); 2].map(|_| iron_shod(25.0)),
    }
}

/// Iron outside and white hot inside, open where the forearm points.
fn ladle(rod: Material) -> Model {
    Model::body()
        .limb(&[(-14.0, 3.0), (-6.0, 3.3), (0.0, 3.0), (1.6, 2.0)], rod)
        .limb(
            &[(-24.0, 6.8), (-20.0, 6.3), (-15.0, 5.3), (-13.4, 3.0)],
            iron(0.3),
        )
        .limb(
            &[(-24.5, 5.6), (-24.0, 5.8)],
            textured(WHITE_HEAT, Texture::Glowing),
        )
}

/// An astronomer as tall as a door, with a telescope where the head was and rings that turn around it.
pub(super) fn stargazer() -> Limbs {
    let gown = stiff(GOWN).frosted(0.24);
    let brass = plain(BRASS).grimy(0.2);
    let trunk = Model::body()
        .turned(
            [0.0; 3],
            &[
                [3.8, 4.8, -2.0],
                [3.6, 4.5, 4.0],
                [4.1, 5.5, 11.0],
                [4.5, 7.6, 17.0],
                [3.6, 6.0, 20.5],
                [2.4, 3.0, 22.0],
            ],
            gown,
        )
        .turned(
            [0.0; 3],
            &[
                [10.5, 11.5, -26.0],
                [8.6, 9.6, -17.0],
                [6.4, 7.2, -8.0],
                [4.3, 5.0, 1.0],
            ],
            gown.torn(5.0),
        )
        // The clasp all the way down, and the collar behind.
        .capsule([4.2, 0.0, 1.0], [4.9, 0.0, 17.0], 0.6, brass)
        .capsule([4.6, 0.0, 0.0], [9.2, 0.0, -18.0], 0.6, brass)
        .carved(
            [-7.0, -8.0, 18.0],
            [-1.0, 8.0, 27.0],
            &[
                cut([-1.0, 1.0, 0.0], [-7.0, 4.6, 0.0]),
                cut([-1.0, -1.0, 0.0], [-7.0, -4.6, 0.0]),
                cut([1.0, 0.0, -0.5], [-2.6, 0.0, 20.0]),
            ],
            stiff(WINE).frosted(0.4),
        )
        .capsule([0.0, 0.0, 20.0], [1.0, 0.0, 27.0], 1.9, iron(0.2));
    let trunk = burning_pipe(
        trunk,
        &[
            [-2.0, 0.0, 0.0],
            [-4.4, 0.0, 3.0],
            [-4.9, 0.0, 10.0],
            [-6.4, 0.0, 18.0],
            [-7.6, 1.5, 23.0],
            [-7.4, 6.4, 27.0],
            [-7.4, 7.0, 31.5],
        ],
        1.9,
    );
    // The tube, thicker towards its one eye.
    let mut head = Model::body();
    for (from, to, thick) in [
        (-8.5, -2.0, 3.0),
        (-2.0, 5.0, 3.6),
        (5.0, 11.0, 4.3),
        (11.0, 14.6, 5.0),
    ] {
        head = head.capsule([from, 0.0, 3.0], [to, 0.0, 3.6], thick, brass);
    }
    head = head
        .lump([18.0, 0.0, 3.8], [2.2, 4.4, 4.4], plain(ICICLE).grimy(0.0))
        .lump([19.4, 0.0, 3.8], [1.4, 2.6, 2.6], plain([ICICLE[4]; 5]));
    for (tilt, wide) in [(0.35f32, 12.5), (1.25, 11.0), (-0.75, 14.0)] {
        let place = |step: u32| {
            let (aside, along) = (step as f32 / 20.0 * std::f32::consts::TAU).sin_cos();
            [
                wide * along * tilt.cos(),
                wide * aside,
                3.0 + wide * along * tilt.sin(),
            ]
        };
        head = (0..20).fold(head, |head, step| {
            head.capsule(place(step), place(step + 1), 0.75, brass)
        });
    }
    let upper = || {
        let rings = [
            (-17.6, 2.0),
            (-14.0, 2.4),
            (-4.0, 2.6),
            (0.0, 2.8),
            (1.8, 1.8),
        ];
        Model::body().limb(&rings, gown)
    };
    // Wide sleeves, and long fingers.
    let lower = || {
        let rings = [(-13.0, 4.2), (-7.0, 3.2), (0.0, 2.4), (1.4, 1.6)];
        let arm = Model::body()
            .limb(&[(-18.4, 1.2), (-12.0, 1.4)], dead_skin())
            .limb(&rings, gown);
        super::claws(arm, -18.0, [1.4, 0.0, -8.0], 2.4, 0.75)
    };
    Limbs {
        bones: Bones {
            hip: 31.0,
            hips: 2.6,
            shoulder: [0.0, 7.0, 18.6],
            upper_arm: 17.0,
            forearm: 18.0,
            elbow: [-0.5, -0.5, 0.7],
            neck: [1.0, 27.0],
        },
        trunk,
        head,
        upper_arms: [upper(), upper()],
        forearms: [lower(), lower()],
        legs: [(); 2].map(|_| thin_leg(31.0)),
    }
}

const COALS: &str = "\
.eoeeoye.
eyoeykeoe
oekeyoeyo
eoyeokeye
yekoeyeok
.oeyekoe.
..eokeo..";
const PANE: &str = "\
kkkkk
kyeyk
kkkkk";

/// Bent under a basket of glowing coal that is chained to its back, with a shovel in its hand.
pub(super) fn stoker() -> Limbs {
    let coat = stiff(APRON).frosted(0.2);
    let bar = iron(0.36);
    let mut trunk = Model::body()
        .turned(
            [0.0; 3],
            &[
                [4.2, 5.8, -1.0],
                [3.8, 5.4, 4.0],
                [4.6, 6.6, 10.0],
                [4.6, 7.4, 16.0],
                [3.4, 5.4, 19.4],
                [2.2, 2.6, 21.0],
            ],
            coat,
        )
        .patched([4.6, 0.0, 9.0], [3.0, 5.4, 10.0], plain(LEATHER).grimy(0.8))
        .turned(
            [0.0; 3],
            &[[7.4, 8.2, -10.0], [6.4, 7.0, -4.0], [4.4, 5.8, 2.0]],
            plain(LEATHER).grimy(1.0).torn(4.0),
        )
        .capsule([0.6, 0.0, 19.0], [4.0, 0.0, 23.0], 2.2, dead_skin())
        // What it carries.
        .lump(
            [-9.0, 0.0, 17.0],
            [6.0, 7.4, 9.0],
            textured(FIRE, Texture::Glowing),
        )
        .drawn(BEHIND, (0.0, 21.0), COALS, ink);
    for up in [8.6f32, 14.0, 20.0, 25.0] {
        let (deep, wide) = (5.0 + up * 0.09, 6.2 + up * 0.11);
        let rings = [[deep, wide, up - 0.6], [deep, wide, up + 0.6]];
        trunk = trunk.turned([-9.0, 0.0, 0.0], &rings, bar);
    }
    for index in 0..8 {
        let (aside, along) = (index as f32 / 8.0 * std::f32::consts::TAU).sin_cos();
        let foot = [-9.0 + 5.6 * along, 7.0 * aside, 8.0];
        let brim = [-9.0 + 7.4 * along, 9.0 * aside, 26.0];
        trunk = trunk.capsule(foot, brim, 0.7, bar);
    }
    for side in [-5.6, 5.6] {
        let chain = [
            [-3.0, side, 19.0],
            [2.4, side, 20.0],
            [5.0, side * 0.7, 13.0],
        ];
        trunk = trunk.bent(&chain, 0.8, plain(IRON));
    }
    let head = Model::body()
        .turned(
            [1.0, 0.0, 3.0],
            &[
                [3.0, 3.0, -5.6],
                [4.6, 4.3, -3.0],
                [4.9, 4.6, 1.4],
                [4.0, 3.8, 4.8],
                [1.8, 1.8, 6.6],
            ],
            plain(LEATHER).grimy(0.8).frosted(0.2),
        )
        .drawn(AHEAD, (0.0, 6.0), PANE, ink);
    let shovel = bare_arm(15.0)
        .capsule([-7.0, 0.0, -14.0], [11.0, 0.0, -17.0], 0.9, plain(CANVAS))
        .lump([14.6, 0.0, -17.6], [5.0, 3.8, 1.4], iron(0.3));
    Limbs {
        bones: Bones {
            hip: 23.0,
            hips: 3.4,
            shoulder: [0.0, 7.6, 17.0],
            upper_arm: 14.0,
            forearm: 15.0,
            elbow: [-0.4, -0.7, 0.7],
            neck: [3.4, 21.6],
        },
        trunk,
        head,
        upper_arms: [(); 2].map(|_| thin_arm(14.0, coat)),
        forearms: [
            super::claws(bare_arm(15.0), -15.0, [1.0, 0.0, -6.6], 2.2, 0.9),
            shovel,
        ],
        legs: [(); 2].map(|_| thin_leg(23.0)),
    }
}

const TWO_POINTS: &str = "\
.kkkk.
kkkkkk
kekkek
kkkkkk
kkkkkk
.kkkk.";

/// A sentry in a cape as white as the ground, with a hood that has only two red points in it.
pub(super) fn drifter() -> Limbs {
    let white = stiff(SNOW).frosted(0.5);
    let coat = stiff(CANVAS).frosted(0.2);
    let trunk = Model::body()
        .turned(
            [0.0; 3],
            &[
                [3.6, 4.8, -1.0],
                [3.8, 5.0, 6.0],
                [4.2, 6.0, 15.0],
                [2.4, 3.0, 20.4],
            ],
            coat,
        )
        // Open in front, and longer behind.
        .carved(
            [-9.6, -9.6, -14.0],
            [2.6, 9.6, 20.6],
            &[
                cut([-1.0, 1.0, 0.0], [-9.6, 4.4, 0.0]),
                cut([-1.0, -1.0, 0.0], [-9.6, -4.4, 0.0]),
                cut([-0.5, 1.0, 0.6], [0.0, 8.0, 10.0]),
                cut([-0.5, -1.0, 0.6], [0.0, -8.0, 10.0]),
                cut([-1.0, 0.0, 0.5], [-6.0, 0.0, 12.0]),
            ],
            white.torn(5.0),
        )
        .lump([-0.2, 6.6, 17.4], [4.0, 3.8, 3.6], white)
        .lump([-0.2, -6.6, 17.4], [4.0, 3.8, 3.6], white);
    let head = Model::body()
        .turned(
            [0.6, 0.0, 3.6],
            &[
                [3.6, 4.2, -6.0],
                [5.0, 4.9, -2.6],
                [5.2, 5.0, 1.4],
                [4.0, 4.0, 5.0],
                [1.6, 1.8, 7.4],
            ],
            white,
        )
        .bent(
            &[[-2.0, 0.0, 9.0], [-6.0, 0.4, 10.6], [-8.6, 1.0, 8.4]],
            1.5,
            white,
        )
        .drawn(AHEAD, (0.0, 7.2), TWO_POINTS, ink);
    let sleeve = |long: f32| {
        let rings = [(-long, 2.0), (-long * 0.5, 2.7), (0.0, 3.0), (1.6, 1.8)];
        Model::body().limb(&rings, white)
    };
    // The rifle goes on where the forearm points.
    let rags = textured(BANDAGE, Texture::Wound(2.0)).grimy(0.3);
    let rifle = sleeve(12.0)
        .limb(&[(-29.0, 0.9), (-14.0, 1.1)], plain(IRON).grimy(0.6))
        .limb(&[(-24.0, 1.6), (-12.0, 1.8)], rags)
        .lump([0.0, 0.0, -12.6], [1.9, 1.9, 1.8], plain(DARK));
    Limbs {
        bones: Bones {
            hip: 23.0,
            hips: 3.1,
            shoulder: [0.0, 6.4, 17.0],
            upper_arm: 12.5,
            forearm: 12.0,
            elbow: [-0.4, -0.7, 0.7],
            neck: [1.6, 20.6],
        },
        trunk,
        head,
        upper_arms: [sleeve(12.5), sleeve(12.5)],
        forearms: [
            sleeve(12.0).lump([0.0, 0.0, -12.6], [1.9, 1.9, 1.8], plain(DARK)),
            rifle,
        ],
        legs: [(); 2].map(|_| thin_leg(23.0)),
    }
}
