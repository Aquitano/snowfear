//! What this train builds, what the other one carries, and what falls out of both.

use bevy::prelude::*;

use super::{
    models::{CAR, FLOOR, Facing},
    palette::*,
    raster::{self, Material, Model, Texture, plain, textured},
};
use crate::arms::Gun;

const STEEL: Material = plain(IRON).grimy(0.8).rusty(0.35);
const RUSTED: Material = plain(RUST).grimy(0.9).rusty(0.5);
const EMBERS: Material = textured(EMBER, Texture::Glowing);
const DANGER: Material = textured(
    [0x8a0c0c, 0xc81a14, 0xf23a24, 0xff7a4e, 0xffd0a0],
    Texture::Glowing,
);
const FLESH: Material = plain(PALE);

pub fn press() -> Model {
    Model::new()
        .cuboid([-7.0, -8.0, 0.0], [7.0, 8.0, 12.0], STEEL)
        .cuboid(
            [-8.0, -9.0, 12.0],
            [8.0, 9.0, 14.0],
            plain(BRASS).grimy(0.8),
        )
        .cuboid([-5.0, -7.0, 14.0], [-1.0, -4.0, 32.0], STEEL)
        .cuboid([-5.0, 4.0, 14.0], [-1.0, 7.0, 32.0], STEEL)
        .cuboid([-6.0, -8.0, 30.0], [2.0, 8.0, 35.0], plain(RED).grimy(0.8))
        .cylinder([-1.0, 0.0, 20.0], 2, 2.6, 11.0, plain(IRON))
        .cylinder([-1.0, 0.0, 14.0], 2, 3.4, 3.0, plain(COAL))
        .cylinder([2.0, 0.0, 33.0], 0, 7.0, 2.0, plain(IRON))
        .cylinder([4.0, 0.0, 33.0], 0, 2.0, 1.0, plain(BRASS))
        .cuboid([3.0, -7.0, 14.0], [7.0, 7.0, 16.0], plain(BRASS))
        .shadow([0.0, 0.0], [11.0, 12.0])
        .outlined()
}

pub fn gun_stand() -> Model {
    let mut model = Model::new()
        .cuboid(
            [-7.0, -15.0, 0.0],
            [6.0, 15.0, 13.0],
            plain(DARK_WOOD).grimy(0.8),
        )
        .cuboid(
            [-8.0, -16.0, 13.0],
            [7.0, 16.0, 16.0],
            plain(WOOD).grimy(0.6),
        )
        .cuboid([-7.0, -15.0, 16.0], [-5.0, 15.0, 42.0], plain(DARK_WOOD))
        .cuboid([-7.0, -16.0, 40.0], [-4.0, 16.0, 43.0], STEEL);
    for (y, length) in [(-10.0, 18.0), (-3.0, 21.0), (4.0, 15.0), (11.0, 19.0)] {
        model = model
            .cuboid(
                [-5.0, y - 1.0, 19.0],
                [-3.0, y + 1.0, 19.0 + length],
                plain(IRON),
            )
            .cuboid([-5.0, y - 1.5, 17.0], [-2.0, y + 1.5, 23.0], plain(LEATHER));
    }
    model
        .cuboid(
            [-1.0, -12.0, 16.0],
            [5.0, -5.0, 20.0],
            plain(GREEN).grimy(0.7),
        )
        .capsule([2.0, 2.0, 17.0], [4.0, 11.0, 17.0], 1.0, plain(BRASS))
        .shadow([0.0, 0.0], [11.0, 18.0])
        .outlined()
}

pub fn watchdog() -> Model {
    Model::new()
        .capsule([0.0, 0.0, 14.0], [6.0, 5.0, 0.0], 1.1, plain(IRON))
        .capsule([0.0, 0.0, 14.0], [6.0, -5.0, 0.0], 1.1, plain(IRON))
        .capsule([0.0, 0.0, 14.0], [-7.0, 0.0, 0.0], 1.1, plain(IRON))
        .cylinder([0.0, 0.0, 13.0], 2, 3.5, 4.0, STEEL)
        .cuboid(
            [-6.0, -4.0, 17.0],
            [4.0, 4.0, 24.0],
            plain(OCHRE).grimy(0.8),
        )
        .cylinder([4.0, -1.6, 20.5], 0, 1.3, 8.0, plain(COAL))
        .cylinder([4.0, 1.6, 20.5], 0, 1.3, 8.0, plain(COAL))
        .cuboid([1.0, -1.5, 24.0], [4.5, 1.5, 27.0], plain(COAL))
        .cuboid(
            [4.5, -1.0, 24.6],
            [5.0, 1.0, 26.4],
            textured(COLD_LIGHT, Texture::Glowing),
        )
        .shadow([0.0, 0.0], [9.0, 9.0])
        .outlined()
}

/// An open car: a floor, chains, and what is nailed to it.
pub fn deck_car() -> Model {
    let floor = textured(IRON, Texture::Plates(32.0, 18.0))
        .grimy(1.0)
        .rusty(0.8);
    let edge = textured(RED, Texture::Flaking(IRON)).grimy(0.9);
    let top = FLOOR + 4.0;
    let mut model = Model::new()
        .cuboid(
            [2.0, 2.0, 1.0],
            [58.0, CAR - 2.0, 9.0],
            plain(COAL).snowed(0.25),
        )
        .cuboid([0.0, 0.0, 9.0], [64.0, CAR, FLOOR], floor)
        .cuboid([-3.0, 0.0, 5.0], [0.0, CAR, top], edge)
        .cuboid([64.0, 0.0, 5.0], [67.0, CAR, top], edge)
        .cuboid([24.0, CAR, 5.0], [40.0, CAR + 16.0, FLOOR], floor);
    for (index, y) in [3.0, 27.0, 51.0, 75.0, CAR - 4.0].into_iter().enumerate() {
        let lean = [2.0, -1.5, 3.0, -3.0, 1.0][index];
        for x in [-1.5, 65.5] {
            model = model.capsule(
                [x, y, top],
                [x + if x > 0.0 { 3.0 } else { -3.0 }, y + lean, top + 13.0],
                1.0,
                RUSTED,
            );
        }
    }
    for y in [26.0, CAR - 26.0] {
        model = model
            .cylinder([58.0, y - 11.0, 6.0], 0, 7.0, 6.0, STEEL)
            .cylinder([58.0, y + 11.0, 6.0], 0, 7.0, 6.0, STEEL);
    }
    // Old blood on the boards.
    for (x, y, wide) in [
        (20.0, 40.0, 9.0),
        (28.0, 52.0, 6.0),
        (14.0, 98.0, 11.0),
        (40.0, 118.0, 7.0),
    ] {
        model = model.ellipsoid([x, y, FLOOR - 0.4], [wide, wide * 0.7, 0.9], plain(GORE));
    }
    model
}

pub fn red_lamp() -> Model {
    Model::new()
        .cuboid([-2.5, -2.5, 0.0], [2.5, 2.5, 3.0], STEEL)
        .cylinder([0.0, 0.0, 3.0], 2, 0.9, 19.0, STEEL)
        .cylinder([0.0, 0.0, 21.0], 2, 2.6, 5.5, DANGER)
        .cylinder([0.0, 0.0, 26.5], 2, 3.4, 1.5, plain(COAL))
        .shadow([0.0, 0.0], [5.0, 5.0])
        .outlined()
}

/// A passenger of the other train.
pub fn cage() -> Model {
    let mut model = Model::new()
        .cuboid([-7.0, -7.0, 0.0], [7.0, 7.0, 2.0], RUSTED)
        .ellipsoid([-1.0, 0.0, 9.0], [4.0, 4.0, 7.0], plain(DENIM).snowed(0.4))
        .ellipsoid([0.5, 0.0, 18.0], [3.2, 3.2, 3.8], FLESH.snowed(0.3))
        .capsule([1.0, 3.0, 13.0], [6.0, 5.5, 20.0], 1.2, FLESH)
        .capsule([2.0, -3.0, 4.0], [6.0, -3.0, 3.0], 1.8, plain(COAL))
        .cuboid([-7.5, -7.5, 30.0], [7.5, 7.5, 32.0], RUSTED);
    for step in 0..4 {
        let at = -6.5 + step as f32 * 4.3;
        for (x, y) in [(at, 6.5), (6.5, at), (at, -6.5), (-6.5, at)] {
            model = model.cylinder([x, y, 2.0], 2, 0.6, 28.0, RUSTED);
        }
    }
    model.shadow([0.0, 0.0], [11.0, 11.0]).outlined()
}

pub fn chest(open: bool) -> Model {
    let tin = plain(OCHRE).grimy(0.8).rusty(0.6);
    let mut model = Model::new()
        .cuboid([-6.0, -9.0, 0.0], [6.0, 9.0, 10.0], tin)
        .cuboid([-6.4, -7.0, 0.0], [6.4, -5.0, 10.4], STEEL)
        .cuboid([-6.4, 5.0, 0.0], [6.4, 7.0, 10.4], STEEL);
    model = if open {
        model
            .cuboid([-5.0, -8.0, 9.6], [5.0, 8.0, 10.2], plain(COAL))
            .cuboid([-8.0, -9.0, 9.0], [-6.0, 9.0, 21.0], tin)
    } else {
        model
            .cuboid([-6.6, -9.4, 10.0], [6.6, 9.4, 13.0], tin)
            .cuboid([6.4, -2.0, 6.0], [7.6, 2.0, 11.0], plain(BRASS))
    };
    model.shadow([0.0, 0.0], [10.0, 12.0]).outlined()
}

pub fn coupling_lever() -> Model {
    Model::new()
        .cuboid([-6.0, -4.0, 0.0], [6.0, 4.0, 5.0], STEEL)
        .cuboid([-6.2, -1.5, 1.0], [6.2, 1.5, 5.4], plain(OCHRE))
        .capsule([0.0, 0.0, 5.0], [3.0, 5.0, 25.0], 1.3, plain(IRON))
        .ellipsoid([3.0, 5.0, 26.0], [3.0, 3.0, 3.0], DANGER)
        .shadow([0.0, 0.0], [9.0, 7.0])
        .outlined()
}

/// Somebody outside a window of a train that is moving.
pub fn face() -> Model {
    let mut model = Model::new()
        .ellipsoid([0.0, 0.0, 12.0], [4.0, 5.0, 7.0], FLESH)
        .ellipsoid([3.6, 0.0, 6.6], [1.4, 2.4, 3.4], plain(COAL))
        .ellipsoid([3.2, -2.1, 13.6], [1.4, 1.4, 1.7], plain(COAL))
        .ellipsoid([3.2, 2.1, 13.6], [1.4, 1.4, 1.7], plain(COAL))
        .dot(Vec3::new(4.4, -2.1, 13.6), [1, 1], 0xe8f4ff)
        .dot(Vec3::new(4.4, 2.1, 13.6), [1, 1], 0xe8f4ff);
    for side in [-1.0, 1.0] {
        let palm = Vec3::new(3.0, side * 9.5, 9.0);
        model = model.ellipsoid(palm, [1.0, 2.0, 2.4], FLESH);
        for finger in -1..=1 {
            let tip = palm + Vec3::new(0.0, finger as f32 * 1.9, 6.0);
            model = model.capsule(palm, tip, 0.7, FLESH);
        }
    }
    model
}

/// Half of somebody. It pulls itself along on its arms.
pub fn crawler(direction: u8, frame: u8) -> Model {
    let facing = Facing::new(direction);
    let at = |forward, right, up| facing.at(forward, right, up);
    let pull = [0.0, 5.0, 0.0, -5.0, 6.0][frame as usize];
    let rises = if frame == 4 { 9.0 } else { 0.0 };
    let skin = plain(PALE).grimy(0.5);
    let gore = plain(GORE);
    let mut model = Model::new();
    for side in [-1.0, 1.0] {
        let shoulder = at(3.0, 4.6 * side, 9.0 + rises);
        let elbow = at(8.0 + pull * side * 0.4, 8.5 * side, 12.0 + rises);
        let hand = at(13.0 + pull * side, 6.5 * side, 1.5 + rises * 1.4);
        model = model
            .capsule(shoulder, elbow, 1.8, skin)
            .capsule(elbow, hand, 1.5, gore);
        for finger in [-1.3, 1.3] {
            let tip = hand + at(4.0, finger, 0.5);
            model = model.capsule(hand, tip, 0.6, STEEL);
        }
    }
    // What it drags behind it.
    for (index, aside) in [-2.0, 0.5, 2.6].into_iter().enumerate() {
        let far = -15.0 - index as f32 * 3.0 + pull * 0.3;
        model = model.capsule(
            at(-6.0, aside * 0.5, 4.0),
            at(far, aside * 1.7, 1.2),
            1.0,
            gore,
        );
    }
    model
        .capsule(
            at(-6.0, 0.0, 5.0),
            at(4.0, 0.0, 8.0 + rises),
            4.2,
            plain(COAL).grimy(0.9),
        )
        .ellipsoid(at(-7.0, 0.0, 4.5), [3.2, 3.2, 3.0], gore)
        .ellipsoid(at(8.5, 0.0, 13.0 + rises), [3.8, 3.8, 4.2], skin)
        .ellipsoid(at(11.4, 0.0, 10.6 + rises), [1.8, 2.2, 2.6], plain(COAL))
        .ellipsoid(at(11.4, -1.6, 14.4 + rises), [0.9, 0.9, 1.0], EMBERS)
        .ellipsoid(at(11.4, 1.6, 14.4 + rises), [0.9, 0.9, 1.0], EMBERS)
        .shadow([0.0, 0.0], [12.0, 12.0])
        .outlined()
}

/// Two men wide, with a boiler door where the ribs were.
pub fn brute(direction: u8, frame: u8) -> Model {
    let facing = Facing::new(direction);
    let at = |forward, right, up| facing.at(forward, right, up);
    let stride = [0.0, 7.0, 0.0, -7.0, 5.0][frame as usize];
    let strikes = frame == 4;
    let skin = plain(PALE).grimy(0.7);
    let gore = plain(GORE);
    let apron = plain(LEATHER).grimy(1.0).snowed(0.15);
    let mut model = Model::new();
    for side in [-1.0, 1.0] {
        let step = stride * side;
        let knee = at(3.0 + step * 0.5, 6.0 * side, 14.0);
        model = model
            .capsule(at(0.0, 5.0 * side, 26.0), knee, 4.2, apron)
            .capsule(knee, at(step, 6.0 * side, 3.0), 3.2, skin);
    }
    let left_hand = if strikes {
        at(14.0, -9.0, 26.0)
    } else {
        at(5.0 + stride * 0.5, -13.0, 14.0)
    };
    let left_elbow = at(5.0, -14.0, 28.0);
    let right_elbow = at(3.0, 15.0, 30.0);
    // The hammer is his arm.
    let (hammer_from, hammer) = if strikes {
        (at(13.0, 10.0, 20.0), at(20.0, 6.0, 6.0))
    } else {
        (
            at(6.0 - stride * 0.4, 15.0, 17.0),
            at(8.0 - stride * 0.4, 14.0, 6.0),
        )
    };
    model
        .capsule(at(2.0, -9.0, 46.0), left_elbow, 4.0, skin)
        .capsule(left_elbow, left_hand, 3.4, gore)
        .capsule(at(2.0, 9.0, 46.0), right_elbow, 4.4, skin)
        .capsule(right_elbow, hammer_from, 3.0, gore)
        .capsule(hammer_from, hammer, 2.0, STEEL)
        .ellipsoid(hammer, [6.0, 6.0, 5.4], plain(IRON).grimy(1.0).rusty(0.8))
        .capsule(at(-1.0, 0.0, 27.0), at(1.0, 0.0, 43.0), 9.4, apron)
        .ellipsoid(at(0.0, -7.5, 47.0), [6.0, 6.0, 5.0], skin)
        .ellipsoid(at(0.0, 7.5, 47.0), [6.6, 6.6, 6.0], plain(IRON).rusty(0.9))
        .ellipsoid(at(8.4, 0.0, 37.0), [3.4, 3.4, 5.4], EMBERS)
        .capsule(at(11.6, -4.0, 41.0), at(11.6, 4.0, 41.0), 0.8, STEEL)
        .capsule(at(12.0, -4.0, 37.0), at(12.0, 4.0, 37.0), 0.8, STEEL)
        .capsule(at(11.6, -4.0, 33.0), at(11.6, 4.0, 33.0), 0.8, STEEL)
        // A sack over the head, nailed on.
        .ellipsoid(at(4.0, 0.0, 53.0), [4.6, 4.6, 5.6], plain(LINEN).grimy(1.0))
        .ellipsoid(at(8.2, 0.0, 51.4), [1.0, 1.8, 1.0], gore)
        .capsule(at(-6.0, -4.0, 44.0), at(-9.0, -5.0, 60.0), 1.6, STEEL)
        .capsule(at(-6.0, 3.0, 44.0), at(-8.0, 4.0, 56.0), 1.6, STEEL)
        .shadow([0.0, 0.0], [16.0, 16.0])
        .outlined()
}

pub fn gib(kind: u8) -> Model {
    let (meat, bone) = (plain(GORE), plain(PALE));
    match kind {
        0 => Model::new()
            .capsule([-3.0, 0.0, 2.0], [2.0, 1.0, 2.0], 1.7, meat)
            .capsule([2.0, 1.0, 2.0], [5.0, 2.0, 3.0], 0.9, bone),
        1 => Model::new()
            .ellipsoid([0.0, 0.0, 2.5], [3.2, 2.6, 2.6], meat)
            .capsule([0.0, 0.0, 3.0], [0.0, 4.0, 5.0], 0.8, bone),
        _ => Model::new()
            .ellipsoid([0.0, 0.0, 3.0], [2.8, 2.8, 3.2], bone)
            .ellipsoid([1.8, 0.8, 3.0], [1.4, 1.6, 1.6], plain(COAL)),
    }
    .outlined()
}

pub fn lump() -> Model {
    Model::new()
        .ellipsoid([0.0, 0.0, 3.0], [3.8, 3.2, 3.2], plain(COAL).grimy(0.0))
        .ellipsoid([1.6, 1.6, 4.4], [1.7, 1.7, 1.5], plain(IRON))
        .shadow([0.0, 0.0], [5.0, 5.0])
        .outlined()
}

pub fn cog() -> Model {
    let mut model = Model::new().cylinder([0.0, 0.0, 4.0], 0, 3.2, 1.8, plain(BRASS));
    for tooth in 0..6 {
        let way = Vec2::from_angle(tooth as f32 * std::f32::consts::TAU / 6.0) * 3.8;
        model = model.ellipsoid([0.9, way.x, 4.0 + way.y], [1.0, 1.2, 1.2], plain(BRASS));
    }
    model
        .cylinder([1.8, 0.0, 4.0], 0, 1.2, 0.3, plain(COAL))
        .shadow([0.0, 0.0], [5.0, 5.0])
        .outlined()
}

pub fn board() -> Model {
    Model::new()
        .cuboid([-2.0, -6.0, 1.0], [2.0, 6.0, 3.0], plain(WOOD))
        .cuboid([-1.6, -4.0, 3.0], [2.4, 7.0, 5.0], plain(WOOD))
        .shadow([0.0, 0.0], [5.0, 8.0])
        .outlined()
}

pub fn ember() -> Model {
    Model::new()
        .ellipsoid([0.0, 0.0, 3.0], [2.2, 2.2, 2.6], EMBERS)
        .ellipsoid(
            [0.0, 0.0, 6.0],
            [1.0, 1.0, 1.8],
            textured(LAMPLIGHT, Texture::Glowing),
        )
}

pub fn rounds_box() -> Model {
    let mut model = Model::new()
        .cuboid([-3.5, -4.5, 0.0], [3.5, 4.5, 4.5], plain(GREEN))
        .cuboid([-3.7, -4.7, 3.0], [3.7, 4.7, 3.8], plain(OCHRE));
    for y in [-3.0, -1.0, 1.0, 3.0] {
        model = model.cylinder([1.5, y, 4.5], 2, 0.8, 3.0, plain(BRASS));
    }
    model.shadow([0.0, 0.0], [6.0, 7.0]).outlined()
}

pub fn drawing() -> Model {
    let line = textured(MAP_LIGHT, Texture::Glowing);
    Model::new()
        .cylinder([0.0, -6.0, 3.0], 1, 2.2, 12.0, line)
        .cylinder([0.0, -1.0, 3.0], 1, 2.6, 2.0, plain(RED))
        .shadow([0.0, 0.0], [5.0, 8.0])
        .outlined()
}

pub fn stump() -> Model {
    Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 3.6, 6.0, plain(DARK_WOOD))
        .cylinder([0.0, 0.0, 6.0], 2, 3.0, 0.6, plain(WOOD))
        .ellipsoid(
            [0.0, 0.0, -1.0],
            [7.0, 7.0, 3.0],
            textured(SNOW, Texture::Snow),
        )
}

/// Something small that is being made.
pub fn part() -> Model {
    Model::new()
        .cylinder([-1.5, 0.0, 4.0], 0, 4.0, 3.0, plain(IRON))
        .cylinder([1.5, 0.0, 4.0], 0, 1.6, 4.0, plain(BRASS))
        .outlined()
}

/// Seen from the side with the muzzle to the right, since it turns with the hand that holds it.
/// Returns the place where the hand is.
pub fn gun(gun: Gun) -> (Image, Vec2) {
    let (rows, grip): (&[&str], [f32; 2]) = match gun {
        Gun::Nailer => (
            &[
                ".............ooo..",
                "...ooooooooooosso.",
                "..osssbbssssssddo.",
                "..oddddddddddddo..",
                "...owwoodoooooo...",
                "...owwo.o.........",
                "...owwo...........",
                "....oo............",
            ],
            [5.0, 4.0],
        ),
        Gun::Scattergun => (
            &[
                ".....ooooooooooooooooo",
                "..ooodssssssssssssssso",
                "owwwwdddddddddddddddo.",
                "owwwwwbowwwwwwoooooo..",
                "owwwoooooooooo........",
                ".ooo..................",
            ],
            [7.0, 3.0],
        ),
        Gun::Longarm => (
            &[
                ".........oooooo.............",
                "........obbbbbbo............",
                "....oooooooooooooooooooooooo",
                "ooowwsssssssssssssssssssssso",
                "owwwwwwwwwwwwwwwoooooooooooo",
                "owwwooobooooooooo...........",
                ".ooo..oo....................",
            ],
            [8.0, 4.0],
        ),
        Gun::Organ => (
            &[
                ".........oooooooooooooo",
                "..oooooooosssssssssssso",
                ".obbbbbbodddddddddddddo",
                ".obrrrrbosssssssssssso.",
                ".obbbbbbodddddddddddddo",
                "..owwoooosssssssssssso.",
                "..owwo...ooooooooooooo.",
                "..oooo...obbbo.........",
                ".........obbbo.........",
                "..........ooo..........",
            ],
            [5.0, 5.0],
        ),
    };
    let width = rows[0].len();
    let pixels = rows
        .iter()
        .flat_map(|row| row.bytes())
        .flat_map(|cell| {
            let color: u32 = match cell {
                b'o' => 0x080a10,
                b's' => 0x9aa4a8,
                b'd' => 0x4a545a,
                b'w' => 0x7b6047,
                b'b' => 0xb08a4a,
                b'r' => 0xd04a2a,
                _ => return [0; 4],
            };
            let [_, red, green, blue] = color.to_be_bytes();
            // As high as the hand that holds it.
            [red, green, blue, 249]
        })
        .collect();
    (
        raster::image(width as u32, rows.len() as u32, pixels),
        grip.into(),
    )
}

/// The trace of the bar through the air, an arc on the ground plane.
pub fn slash(direction: u8) -> (Image, Vec2) {
    const HALF: Vec2 = Vec2::new(46.0, 24.0);
    let middle = direction as f32 * std::f32::consts::FRAC_PI_4;
    let mut pixels = Vec::new();
    for row in 0..HALF.y as i32 * 2 {
        for column in 0..HALF.x as i32 * 2 {
            let at = Vec2::new(column as f32, row as f32) + 0.5 - HALF;
            let on_ground = Vec2::new(at.y / 16.0 + at.x / 32.0, at.y / 16.0 - at.x / 32.0);
            let turn = Vec2::from_angle(middle).angle_to(on_ground) / 1.15;
            let bow = 1.0 - turn * turn;
            let inner = 1.3 - 0.42 * bow;
            let inside = turn.abs() < 1.0 && (inner..1.3).contains(&on_ground.length());
            let alpha = if !inside {
                0
            } else if on_ground.length() > 1.18 {
                235
            } else {
                120
            };
            pixels.extend([255, 255, 255, alpha]);
        }
    }
    (
        raster::image(HALF.x as u32 * 2, HALF.y as u32 * 2, pixels),
        HALF,
    )
}
