//! The hands of the player from close by. They have fingers, unlike those of everybody else, and wear the
//! gloves and the sleeves of the clothes that the player has chosen.
//!
//! Each is made around the place where it holds something, in the same fine measure as what it holds.

use std::f32::consts::PI;

use super::{
    bodies::own_sleeve,
    palette::{BRASS, LEATHER, LINEN},
    raster::{Material, Model, Ramp, Texture, plain, textured},
    trim::Trim,
};
use crate::wardrobe::Skin;

/// How a hand is closed.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Grip {
    /// Around something upright.
    Fist,
    /// The same with a finger on the trigger.
    Trigger,
    /// The palm is up and the fingers are nearly straight.
    Open,
}

impl Grip {
    /// Where the sleeve begins: ahead, to the right and up.
    pub fn wrist(self) -> [f32; 3] {
        match self {
            Grip::Fist | Grip::Trigger => [-11.0, 0.6, -1.8],
            Grip::Open => [-11.0, 0.0, -0.8],
        }
    }
}

/// So close to the eyes black gloves would be a hole in the picture.
fn lighter(ramp: Ramp, by: f32) -> Ramp {
    ramp.map(|color| {
        let [_, red, green, blue] = color.to_be_bytes();
        let part = |part: u8| (f32::from(part) * by).min(255.0) as u8;
        u32::from_be_bytes([0, part(red), part(green), part(blue)])
    })
}

/// `side` is -1 for the left hand and 1 for the right one.
pub fn hand(skin: Skin, side: f32, grip: Grip) -> Model {
    let [_, glove] = own_sleeve(skin);
    let cloth = textured(lighter(glove.ramp, 1.72), Texture::Creased).grimy(0.25);
    // Leather where they wear out first.
    let worn = plain([0x301e19, 0x4f3126, 0x6a4833, 0x916048, 0xa68463]).grimy(0.43);
    let at = |ahead: f32, aside: f32, up: f32| [ahead, aside * side, up];
    match grip {
        Grip::Open => open_hand(cloth, worn, at),
        _ => fist(cloth, worn, at, grip == Grip::Trigger),
    }
}

fn fist(
    cloth: Material,
    worn: Material,
    at: impl Fn(f32, f32, f32) -> [f32; 3],
    is_on_trigger: bool,
) -> Model {
    let mut model = Model::body()
        .capsule(at(-3.6, 1.2, 3.0), at(-3.6, 1.2, -3.4), 3.3, cloth)
        .capsule(at(-1.8, 3.6, 3.6), at(-1.8, 3.6, -3.8), 2.0, worn);
    for (finger, up) in [3.9, 1.3, -1.3, -3.9].into_iter().enumerate() {
        let short = [0.18, 0.0, 0.3, 0.85][finger];
        let pulls = finger == 0 && is_on_trigger;
        let line = if pulls {
            [
                at(-1.0, 4.4, up),
                at(4.4, 4.2, up + 0.4),
                at(7.4, 1.6, up),
                at(6.6, -0.6, up),
            ]
        } else {
            [
                at(-1.0, 4.5, up),
                at(3.2 - short, 4.3, up),
                at(4.6 - short, 0.4, up),
                at(2.24, -2.96 + short, up - 0.22),
            ]
        };
        for (joint, [from, to]) in line.array_windows::<2>().enumerate() {
            let material = if joint == 2 { worn } else { cloth };
            model = model.capsule(
                *from,
                *to,
                1.48 - joint as f32 * 0.07 - short * 0.09,
                material,
            );
        }
        // Pads over the knuckles and the seam where the leather turns under each fingertip.
        model = model.ellipsoid(line[1], [1.32, 1.67, 1.25], worn);
        if !pulls {
            model = model.capsule(
                at(1.63, -3.95 + short, up - 0.85),
                at(2.84, -3.96 + short, up - 0.76),
                0.09,
                plain(LEATHER),
            );
        }
    }
    model
        .ellipsoid(at(-3.82, -1.87, 2.45), [3.4, 2.3, 2.94], cloth)
        .capsule(at(-3.9, -2.42, 3.25), at(0.0, -4.13, 4.6), 1.84, cloth)
        .capsule(at(0.0, -4.13, 4.6), at(3.42, -3.49, 5.12), 1.62, worn)
        .capsule(
            at(0.38, -5.49, 4.0),
            at(3.66, -4.81, 4.47),
            0.14,
            plain(LEATHER),
        )
        .capsule(at(-3.51, -4.1, 3.9), at(-0.15, -5.64, 5.36), 0.19, worn)
        .capsule(at(-5.0, 0.8, -0.6), at(-10.6, 0.6, -1.7), 3.3, cloth)
}

fn open_hand(cloth: Material, worn: Material, at: impl Fn(f32, f32, f32) -> [f32; 3]) -> Model {
    let mut model = Model::body()
        .capsule(at(-3.4, -2.2, 0.0), at(2.4, -2.4, 0.2), 2.4, cloth)
        .capsule(at(-3.4, 2.2, 0.0), at(2.4, 2.4, 0.2), 2.4, cloth)
        .capsule(at(-2.0, 0.0, 0.5), at(2.4, 0.0, 0.7), 2.3, worn);
    for (finger, aside) in [-3.8, -1.3, 1.3, 3.8].into_iter().enumerate() {
        let long = [0.0, 1.0, 1.4, 0.4][finger];
        let line = [
            at(3.0, aside, 0.2),
            at(7.0 + long, aside * 1.08, 0.6),
            at(10.0 + long, aside * 1.04, 2.6),
        ];
        for (joint, [from, to]) in line.array_windows::<2>().enumerate() {
            let material = if joint == 1 { worn } else { cloth };
            model = model.capsule(*from, *to, 1.45, material);
        }
    }
    model
        .capsule(at(-2.4, 4.0, 0.6), at(1.4, 6.6, 2.2), 1.7, cloth)
        .capsule(at(1.4, 6.6, 2.2), at(4.6, 6.4, 3.8), 1.5, worn)
        .capsule(at(-5.0, 0.0, 0.0), at(-10.6, 0.0, -0.7), 3.3, cloth)
}

/// From the wrist down to where nobody sees it any more.
pub fn sleeve(skin: Skin, trim: Option<Trim>) -> Model {
    let [cloth, glove] = own_sleeve(skin);
    let wool = trim.map_or_else(|| lighter(glove.ramp, 1.3), Trim::colours);
    let knitted = textured(wool, Texture::Folds(2.0)).grimy(0.2);
    let around = |thick: f32, up: f32| [thick, thick, up];
    let cloth = cloth.coloured(lighter(cloth.ramp, 1.15));
    let mut sleeve = Model::body()
        .turned(
            [0.0; 3],
            &[
                around(9.4, -58.0),
                around(9.0, -30.0),
                around(8.0, -18.0),
                around(6.4, -8.0),
                around(6.0, -4.6),
            ],
            cloth,
        )
        .turned(
            [0.0; 3],
            &[around(6.5, -6.6), around(6.7, -4.0), around(5.9, -2.6)],
            cloth,
        )
        .turned(
            [0.0; 3],
            &[around(4.7, -4.6), around(4.9, 0.6), around(4.2, 1.8)],
            knitted,
        )
        // A leather keeper with a pair of press studs, between the knit cuff and the service stripes.
        .turned(
            [0.0; 3],
            &[
                around(6.6, -6.42),
                around(6.96, -5.76),
                around(7.0, -4.38),
                around(6.66, -3.82),
            ],
            plain(LEATHER),
        );
    for angle in [0.0, 0.37, PI, PI + 0.37] {
        sleeve = sleeve.ellipsoid(
            [6.9 * angle.cos(), 6.9 * angle.sin(), -5.0],
            [0.36, 0.62, 0.62],
            plain(BRASS),
        );
    }
    if let Some(trim) = trim {
        // Follow the taper of the forearm. Each service stripe sits just proud of the band.
        let ring = |up: f32, raised: f32| around(6.4 - (up + 8.0) * 0.16 + raised, up);
        let end = -8.0 - 2.0 * trim.stripes() as f32;
        sleeve = sleeve.turned(
            [0.0; 3],
            &[ring(end, 0.35), ring(-6.8, 0.35)],
            plain(lighter(trim.colours(), 0.72)).grimy(0.35),
        );
        let thread = plain(lighter(LINEN, 1.55)).grimy(0.1);
        for stripe in 0..trim.stripes() {
            let up = -8.0 - stripe as f32 * 2.0;
            sleeve = sleeve.turned([0.0; 3], &[ring(up - 0.9, 0.55), ring(up, 0.55)], thread);
        }
    }
    sleeve
}
