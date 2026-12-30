//! The big ones of the sawmill, the breakwater and the flooded station, and the one that lives in the
//! woods. Their sheets are painted by `woods.py`.

use super::*;

const ICE: Ramp = [0x3f5468, 0x5f7a8e, 0x86a2b2, 0xb4cdd6, 0xe4f0f2];
const BIRCH: Ramp = [0x444a55, 0x717a80, 0x9aa3a3, 0xbcc1ba, 0xd8d9cd];
const DIVING: Ramp = [0x1f2a1e, 0x2a382a, 0x3a4c35, 0x4f6440, 0x66794f];
const GOLD: Ramp = [0x4b3c2f, 0x7a5f3f, 0xa88548, 0xcaa462, 0xe6cb8e];
const TIMBER: Ramp = [0x3a2a20, 0x553e2f, 0x7a5f47, 0x9a7d5e, 0xb3956f];

fn ice() -> Material {
    plain(ICE).grimy(0.3).frosted(0.3)
}

fn bark() -> Material {
    textured(BIRCH, Texture::Wound(3.4)).frosted(0.24)
}

fn twig() -> Material {
    plain(TIMBER).grimy(0.4).frosted(0.34)
}

/// A saw blade that stands along the way its bearer looks.
fn saw(model: Model, [x, y, z]: [f32; 3], far: f32) -> Model {
    let steel = plain(IRON).grimy(0.2);
    let model = model.lump([x, y, z], [far, 0.9, far], steel).lump(
        [x, y, z],
        [far * 0.3, 1.5, far * 0.3],
        iron(0.6),
    );
    (0..12).fold(model, |model, tooth| {
        let turn = tooth as f32 * std::f32::consts::TAU / 12.0;
        let at = |turn: f32, far: f32| [x + turn.cos() * far, y, z + turn.sin() * far];
        model.capsule(
            at(turn, far * 0.88),
            at(turn + 0.16, far * 1.14),
            1.0,
            blood(),
        )
    })
}

/// A branch with three twigs, up from its root and out to this side.
fn branch(model: Model, [x, y, z]: [f32; 3], side: f32, high: f32) -> Model {
    let up = |ahead: f32, out: f32, up: f32| [x + ahead, y + side * out, z + up * high];
    model
        .bent(
            &[up(0.0, 0.0, 0.0), up(-2.0, 5.0, 0.45), up(-1.5, 7.5, 1.0)],
            1.1,
            twig(),
        )
        .capsule(up(-1.6, 4.4, 0.4), up(2.4, 9.0, 0.7), 0.7, twig())
        .capsule(up(-1.8, 6.0, 0.62), up(-4.4, 3.0, 0.95), 0.65, twig())
        .capsule(up(-1.6, 6.6, 0.78), up(1.6, 5.0, 1.05), 0.6, twig())
}

const SLIT: &str = "\
kkkkkkkk
keyyyyek
kkkkkkkk
........
.k.kk.k.
.k.kk.k.
.k.kk.k.";

/// The one who fed the saw. A blade is where his right hand was, and another one sits in his back.
pub(super) fn sawyer() -> Limbs {
    let stoker = walker();
    let trunk = Model::body()
        .turned(
            [0.0; 3],
            &[
                [4.2, 5.6, -1.0],
                [4.0, 5.4, 4.0],
                [5.0, 6.6, 10.0],
                [5.2, 7.8, 16.0],
                [4.0, 6.0, 19.6],
                [2.2, 2.8, 21.6],
            ],
            stiff(WINE).frosted(0.36),
        )
        .drawn(AHEAD, (0.0, 19.0), HARNESS, ink)
        .drawn(BEHIND, (0.0, 19.0), BURNING_SPINE, ink)
        .drawn(AHEAD, (0.0, 18.4), BURNT_THROUGH, ink)
        .turned(
            [0.0; 3],
            &[[7.0, 7.8, -10.6], [6.0, 6.6, -4.0], [4.6, 5.8, 1.6]],
            stiff(WINE).frosted(0.12).torn(5.0),
        )
        .lump([-0.2, 8.0, 18.0], [4.2, 4.0, 3.8], iron(0.45).frosted(0.46))
        .lump(
            [-0.2, -8.0, 18.0],
            [4.2, 4.0, 3.8],
            iron(0.45).frosted(0.46),
        );
    // Beside the fire in its back, as in the flat picture.
    let trunk = saw(trunk, [-7.0, -2.5, 15.0], 9.0);
    let trunk = branch(trunk, [-2.6, 6.0, 19.0], 1.0, 17.0);
    let trunk = branch(trunk, [-2.6, -6.0, 19.0], -1.0, 20.0);
    let head = Model::body()
        .turned(
            [1.4, 0.0, 2.4],
            &[
                [3.2, 3.2, -5.0],
                [4.8, 4.4, -2.0],
                [5.0, 4.6, 2.4],
                [3.6, 3.4, 5.6],
                [1.4, 1.4, 7.0],
            ],
            plain(LEATHER).grimy(0.6).frosted(0.36),
        )
        .drawn(AHEAD, (-1.6, 6.0), SLIT, ink);
    let [left, right] = stoker.forearms;
    Limbs {
        trunk,
        head,
        forearms: [left, saw(right, [2.0, 0.6, -24.0], 11.0)],
        upper_arms: [(); 2].map(|_| thin_arm(14.0, stiff(WINE).frosted(0.26))),
        ..stoker
    }
}

const IN_THE_ICE: &str = "\
.ffffff.
fkkkkkkf
fkyykyyk
fkyykyyk
fkkkkkkf
ffkffkff
.ffffff.";

/// A bargeman with a floe around him: blocks for shoulders, shards on the back, an anchor in his hand.
pub(super) fn icebound() -> Limbs {
    let smith = brute();
    let trunk = Model::body()
        .turned(
            [0.0; 3],
            &[
                [8.6, 10.6, -9.0],
                [9.6, 11.4, 0.0],
                [11.4, 13.0, 9.0],
                [11.2, 13.4, 16.0],
                [8.8, 11.4, 22.0],
                [4.4, 6.0, 26.0],
            ],
            ice(),
        )
        .patched([9.6, 0.0, 9.0], [4.4, 7.0, 7.4], stiff(NAVY))
        .bent(
            &[[9.6, -6.6, 4.0], [12.4, 0.0, 9.0], [10.0, 7.0, 14.6]],
            1.3,
            iron(0.8),
        )
        .lump([0.0, 13.6, 23.0], [8.4, 8.0, 7.6], ice())
        .lump([0.0, -13.6, 23.0], [8.4, 8.0, 7.6], ice());
    let shards = [
        ([-6.0f32, 0.0, 19.0], [-14.0f32, 0.0, 40.0], 3.4),
        ([-6.0, 6.4, 18.0], [-13.0, 11.0, 35.0], 2.9),
        ([-6.0, -6.4, 18.0], [-13.0, -11.0, 37.0], 2.9),
        ([-9.0, 3.4, 11.0], [-19.0, 6.0, 25.0], 2.6),
        ([-9.0, -3.4, 11.0], [-19.0, -5.0, 27.0], 2.6),
    ];
    let trunk = shards.into_iter().fold(trunk, |trunk, (root, tip, thick)| {
        let middle = std::array::from_fn(|axis| (root[axis] + tip[axis]) / 2.0);
        trunk
            .capsule(root, middle, thick, ice())
            .capsule(middle, tip, thick * 0.45, ice())
    });
    let trunk = burning_pipe(
        trunk,
        &[
            [-7.0, 0.0, -2.0],
            [-12.0, 0.0, 2.0],
            [-14.0, 0.0, 8.0],
            [-14.2, 0.0, 17.0],
            [-12.0, 2.0, 24.0],
            [-9.0, 6.0, 30.0],
            [-9.0, 6.5, 38.0],
        ],
        2.4,
    );
    let head = Model::body()
        .lump([1.6, 0.0, 4.4], [6.8, 6.8, 7.6], ice())
        .drawn(AHEAD, (-0.6, 9.4), IN_THE_ICE, ink);
    let arm = || {
        let rings = [(-16.4, 5.0), (-10.0, 5.8), (-1.0, 5.6), (2.6, 3.8)];
        Model::body().limb(&rings, ice())
    };
    let hand = || {
        let rings = [(-15.0, 5.4), (-9.0, 6.2), (0.0, 5.0), (2.4, 3.4)];
        Model::body().limb(&rings, ice())
    };
    let old_iron = iron(0.7).frosted(0.2);
    let foot = -36.0;
    let anchor = hand()
        .capsule([0.0, 0.0, -12.0], [0.0, 0.0, foot], 1.7, old_iron)
        .capsule([0.0, -5.0, -19.0], [0.0, 5.0, -19.0], 1.2, old_iron)
        .bent(
            &[
                [0.0, -11.0, foot + 8.0],
                [0.0, -6.0, foot + 1.0],
                [0.0, 0.0, foot - 1.0],
                [0.0, 6.0, foot + 1.0],
                [0.0, 11.0, foot + 8.0],
            ],
            1.9,
            old_iron,
        )
        .lump([0.0, 11.0, foot + 8.0], [2.0, 3.2, 2.8], old_iron)
        .lump([0.0, -11.0, foot + 8.0], [2.0, 3.2, 2.8], old_iron);
    let leg = || {
        Model::body()
            .limb(
                &[(-17.0, 5.2), (-10.0, 5.0), (-3.0, 5.6), (2.0, 4.0)],
                stiff(NAVY).frosted(0.4),
            )
            .lump([1.6, 0.0, -21.0], [7.4, 6.0, 4.8], ice())
    };
    Limbs {
        trunk,
        head,
        upper_arms: [arm(), arm()],
        forearms: [hand(), anchor],
        legs: [leg(), leg()],
        ..smith
    }
}

const PORTHOLE: &str = "\
..mmmm..
.mkoekm.
mkeyyekm
mkyyyykm
mkeyyekm
.mkeokm.
..mmmm..";

/// A diver with a brass helmet as wide as he is. The hoses that gave him air hang down his back.
pub(super) fn drowned() -> Limbs {
    let smith = brute();
    let dress = stiff(DIVING);
    let brass = plain(GOLD).grimy(0.5);
    let trunk = Model::body()
        .turned(
            [0.0; 3],
            &[
                [9.0, 10.6, -4.0],
                [12.0, 13.2, 3.0],
                [12.6, 14.0, 9.0],
                [10.8, 12.6, 16.0],
                [7.8, 10.6, 21.0],
                [5.0, 7.0, 24.0],
            ],
            dress,
        )
        .patched([10.0, 0.0, 11.0], [4.0, 5.0, 5.0], blood())
        .turned(
            [0.0; 3],
            &[[12.4, 13.6, 1.4], [12.8, 14.0, 4.6]],
            plain(LEATHER).grimy(0.6),
        )
        .turned(
            [0.0, 0.0, 20.0],
            &[[10.4, 12.6, 0.0], [9.4, 11.0, 2.0], [6.6, 7.4, 4.6]],
            brass,
        );
    let hoses = [
        (5.0, 1.7, plain(TEAL)),
        (-5.0, 1.7, plain(SCALE).grimy(0.4)),
        (1.0, 1.4, plain(TEAL)),
    ];
    let trunk = hoses
        .into_iter()
        .fold(trunk, |trunk, (side, thick, rubber)| {
            let line = [
                [-5.0, side, 28.0],
                [-13.0, side * 1.5, 27.0],
                [-17.0, side * 2.4, 8.0],
                [-18.0, side * 2.2, -14.0],
                [-23.0, side * 1.6, -22.0],
            ];
            trunk.bent(&line, thick, rubber)
        });
    let trunk = burning_pipe(
        trunk,
        &[
            [-8.0, -1.4, -1.0],
            [-13.0, -1.4, 3.0],
            [-14.6, -1.4, 9.0],
            [-13.0, -1.4, 17.0],
            [-11.0, -3.0, 22.0],
            [-10.0, -11.0, 28.0],
            [-9.0, -12.6, 37.0],
        ],
        2.4,
    );
    let head = Model::body()
        .turned(
            [0.0, 0.0, 6.4],
            &[
                [6.0, 6.0, -8.4],
                [9.2, 9.2, -5.0],
                [10.6, 10.6, 0.0],
                [9.2, 9.2, 5.6],
                [5.2, 5.2, 9.4],
                [1.6, 1.6, 10.6],
            ],
            brass,
        )
        .lump([0.0, 0.0, 18.0], [2.2, 2.2, 2.2], brass)
        .drawn(AHEAD, (1.6, 12.4), PORTHOLE, ink)
        .drawn(RIGHT, (3.0, 10.6), PORTHOLE, ink)
        .drawn(LEFT, (3.0, 10.6), PORTHOLE, ink);
    let arm = || {
        let rings = [(-16.4, 4.4), (-9.0, 5.6), (-1.0, 5.6), (2.6, 3.6)];
        let weed = |model: Model, at: f32| {
            model.capsule([0.0, 3.6, at], [0.6, 5.4, at - 7.0], 0.8, plain(OLIVE))
        };
        let arm = Model::body().limb(&rings, dress);
        weed(weed(arm, -3.0), -9.0)
    };
    let hand = || {
        let arm = Model::body()
            .limb(
                &[(-14.6, 3.0), (-9.0, 4.2), (0.0, 4.4), (2.4, 3.0)],
                dead_skin(),
            )
            .turned(
                [0.0, 0.0, -11.6],
                &[[4.6, 4.6, 0.0], [4.8, 4.8, 2.2]],
                brass,
            )
            .lump([0.4, 0.0, -15.6], [3.8, 3.9, 3.4], dead_skin());
        claws(arm, -17.4, [2.0, 0.0, -8.0], 4.0, 1.3)
    };
    let leg = || {
        Model::body()
            .limb(
                &[(-18.0, 4.4), (-10.0, 5.2), (-3.0, 6.4), (2.0, 4.4)],
                dress,
            )
            .lump([2.0, 0.0, -22.4], [6.6, 4.6, 3.4], iron(0.7))
    };
    Limbs {
        trunk,
        head,
        upper_arms: [arm(), arm()],
        forearms: [hand(), hand()],
        legs: [leg(), leg()],
        ..smith
    }
}

const SKULL: &str = "\
.tttttt.
tkkttkkt
tkyttykt
ttkttktt
.tttttt.
.tkttkt.
..kttk..
..gttg..";

/// Four long legs, a hide like birch bark, and branches on the head.
pub(super) fn stalker() -> Limbs {
    // It lies along its way, so what is up for it is ahead, and its legs hang from its belly.
    let hind = |model: Model, side: f32| {
        model.bent(
            &[
                [2.0, side * 3.4, 1.0],
                [6.0, side * 4.4, -3.4],
                [13.0, side * 4.6, 2.4],
                [21.0, side * 4.6, -1.0],
            ],
            1.7,
            bark(),
        )
    };
    let trunk = Model::body()
        .turned(
            [0.0; 3],
            &[
                [2.6, 3.0, -4.0],
                [4.4, 4.4, 0.0],
                [4.2, 4.0, 6.0],
                [5.8, 5.0, 12.0],
                [4.4, 4.2, 16.4],
                [2.4, 2.4, 18.6],
            ],
            bark(),
        )
        .patched([2.0, 4.0, 10.0], [4.0, 2.0, 4.0], blood())
        .patched([2.0, -4.0, 10.0], [4.0, 2.0, 4.0], blood())
        .capsule([-0.6, 0.0, 16.0], [-3.4, 0.0, 22.6], 2.3, bark());
    let trunk = hind(hind(trunk, 1.0), -1.0);
    let bone = plain(BONE).grimy(0.4);
    let head = Model::body()
        .lump([2.4, 0.0, 2.0], [6.4, 3.0, 3.4], bone)
        .capsule([4.0, 0.0, 0.4], [9.6, 0.0, -0.6], 1.9, bone)
        .drawn(AHEAD, (-2.2, 5.4), SKULL, ink);
    let head = branch(head, [-1.0, 2.0, 4.6], 1.0, 20.0);
    let head = branch(head, [-1.0, -2.0, 4.6], -1.0, 20.0);
    let hoof = || {
        let rings = [(-19.0, 1.3), (-15.0, 1.5), (-4.0, 1.9), (1.6, 1.5)];
        let arm = Model::body().limb(&rings, bark());
        claws(arm, -18.4, [2.6, 0.0, -2.6], 1.4, 0.9)
    };
    Limbs {
        bones: Bones {
            hip: 20.0,
            hips: 0.0,
            shoulder: [0.4, 4.0, 14.0],
            upper_arm: 13.0,
            forearm: 18.0,
            elbow: [-0.9, 0.2, 0.2],
            neck: [-3.4, 22.4],
        },
        trunk,
        head,
        upper_arms: [(); 2].map(|_| thin_arm(13.0, bark())),
        forearms: [hoof(), hoof()],
        legs: [Model::body(), Model::body()],
    }
}
