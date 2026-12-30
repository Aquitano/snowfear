//! The hands of the player from close by. They have fingers, unlike those of everybody else, and wear the
//! gloves and the sleeves of the clothes that the player has chosen.
//!
//! Each is made around the place where it holds something, in the same fine measure as what it holds.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::{
    bodies::own_sleeve,
    palette::{BRASS, LEATHER, LINEN},
    raster::{Material, Model, Ramp, Texture, plain, textured},
    trim::Trim,
};
use crate::{arms::Gun, wardrobe::Skin};

/// How a hand is closed, and around what.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Grip {
    /// Around the bar, or around nothing.
    Fist,
    /// Around the handle or the stock of a gun, with a finger on the trigger.
    Trigger(Gun),
    /// Around the front of a gun.
    Front(Gun),
    /// Under the magazine of a gun.
    Magazine(Gun),
    /// Around the knob of the bolt.
    Bolt,
    /// The palm is up and the fingers are nearly straight.
    Open,
}

/// Cut across, what a hand holds is a box with round corners, and the hand lies around it. All of it counts ahead
/// and aside of the hand, which is towards the back of the hand and its fingers.
#[derive(Clone, Copy)]
struct Closed {
    half: Vec2,
    corner: f32,
    /// Where the palm lies on it: 0 is behind it, and more is farther along towards the fingers. In radians.
    turned: f32,
    /// How much higher the fingers get on their way around, and the wrist lower.
    slant: f32,
    /// How far the wrist bends aside and up.
    bends: [f32; 2],
    /// Where there is little room the fingers do not reach as far.
    reach: f32,
    /// Where the finger on the trigger ends.
    trigger: Option<[f32; 3]>,
}

const FIST: Closed = Closed {
    half: Vec2::splat(2.5),
    corner: 2.5,
    turned: 0.9,
    slant: 0.0,
    bends: [0.0; 2],
    reach: 1.0,
    trigger: None,
};

impl Grip {
    fn closed(self) -> Closed {
        let around = |ahead: f32, aside: f32, corner: f32| Closed {
            half: Vec2::new(ahead, aside),
            corner,
            ..FIST
        };
        // From below: the wrist comes from behind.
        let under = |high: f32, wide: f32, corner: f32| Closed {
            turned: 0.0,
            slant: 0.35,
            ..around(high, wide, corner)
        };
        match self {
            Grip::Fist | Grip::Open => FIST,
            Grip::Trigger(Gun::Scattergun | Gun::Longarm) => Closed {
                turned: 1.2,
                slant: 0.35,
                trigger: Some([6.2, -0.6, 6.9]),
                ..around(2.9, 2.25, 2.2)
            },
            Grip::Trigger(_) => Closed {
                turned: 1.1,
                trigger: Some([4.8, -0.6, 5.1]),
                ..around(2.45, 2.45, 2.45)
            },
            Grip::Front(Gun::Nailer) => Closed {
                turned: 0.2,
                ..under(1.95, 1.95, 1.95)
            },
            Grip::Front(Gun::Organ) => Closed {
                bends: [4.0, -5.0],
                ..around(2.25, 2.25, 2.25)
            },
            Grip::Front(Gun::Scattergun) => under(4.75, 4.7, 2.5),
            Grip::Front(Gun::Longarm) => under(4.7, 3.1, 2.4),
            Grip::Front(Gun::Slag) => under(6.0, 4.3, 3.0),
            // Between the blade and the rods that hold it.
            Grip::Front(Gun::Saw) => Closed {
                slant: 0.2,
                bends: [0.0, -2.0],
                reach: 0.75,
                ..under(3.8, 3.8, 2.5)
            },
            Grip::Front(Gun::Lance) => under(5.3, 3.65, 2.5),
            Grip::Front(Gun::Arc) => under(6.0, 4.8, 3.2),
            Grip::Magazine(Gun::Organ) => under(5.0, 4.9, 1.2),
            Grip::Magazine(Gun::Lance) => under(5.0, 3.3, 1.2),
            Grip::Magazine(Gun::Saw) => under(4.6, 3.9, 1.2),
            Grip::Magazine(Gun::Arc) => under(5.0, 3.9, 1.2),
            Grip::Magazine(_) => under(5.0, 4.5, 1.2),
            Grip::Bolt => around(1.8, 1.8, 1.8),
        }
    }

    /// Where the sleeve begins: ahead, to the right and up.
    pub fn wrist(self) -> [f32; 3] {
        match self {
            Grip::Open => [-11.0, 0.0, -0.8],
            _ => self.closed().wrist(),
        }
    }
}

impl Closed {
    /// How far a place is outside of what is held, and the way out.
    fn outside(&self, at: Vec2) -> (f32, Vec2) {
        let over = at.abs() - self.half + self.corner;
        let sign = Vec2::new(1f32.copysign(at.x), 1f32.copysign(at.y));
        let way = match over.max(Vec2::ZERO).try_normalize() {
            Some(way) => way,
            None if over.x > over.y => Vec2::X,
            None => Vec2::Y,
        };
        let far = over.max(Vec2::ZERO).length() + over.max_element().min(0.0);
        (far - self.corner, way * sign)
    }

    /// The closest place so far outside of it.
    fn on_it(&self, at: Vec2, thick: f32) -> Vec2 {
        let (far, way) = self.outside(at);
        at + way * (thick - far)
    }

    /// Lays a bone around it, from a joint on. `way` is 1 for a finger and -1 for the thumb.
    fn lays(&self, joint: Vec2, long: f32, thick: f32, way: f32) -> Vec2 {
        let mut at = self.on_it(joint, thick);
        while at.distance(joint) < long {
            let (_, out) = self.outside(at);
            at = self.on_it(at - out.perp() * way * 0.1, thick);
        }
        at
    }

    /// The middle of the palm, the way out of what it lies on, and the way to the fingers.
    fn palm(&self) -> [Vec2; 3] {
        let way = Vec2::new(-self.turned.cos(), self.turned.sin());
        let mut at = way * self.half.min_element() * 0.5;
        while self.outside(at).0 < 0.0 {
            at += way * 0.05;
        }
        let (_, out) = self.outside(at);
        [at, out, -out.perp()]
    }

    fn wrist(&self) -> [f32; 3] {
        let [at, out, along] = self.palm();
        let at = at + out * 2.6 - along * 10.5;
        let [aside, up] = self.bends;
        [at.x, at.y + aside, up - 10.5 * self.slant]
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
        _ => closed_hand(cloth, worn, at, grip.closed()),
    }
}

fn closed_hand(
    cloth: Material,
    worn: Material,
    at: impl Fn(f32, f32, f32) -> [f32; 3],
    held: Closed,
) -> Model {
    /// How thick a finger is.
    const THICK: f32 = 1.3;
    let [middle, out, along] = held.palm();
    // So far along the hand and so far out of what it holds.
    let on_back = |far: f32, off: f32| middle + along * far + out * off;
    let rises = |far: f32| far * held.slant;
    let lift = |place: Vec2, up: f32| at(place.x, place.y, up);
    let mut model = Model::body();
    for (up, thick) in [(3.1, 2.0), (0.2, 2.15), (-2.9, 1.95)] {
        let [from, to] = [-4.0, 2.2].map(|far| lift(on_back(far, thick), up * 0.94 + rises(far)));
        model = model.capsule(from, to, thick, cloth);
    }
    for (finger, up) in [3.95, 1.32, -1.32, -3.9].into_iter().enumerate() {
        let long = [0.94, 1.0, 0.95, 0.8][finger] * held.reach;
        let thick = THICK - if finger == 3 { 0.14 } else { 0.0 };
        let knuckle = on_back(3.0, 2.1);
        let line = match held.trigger.filter(|_| finger == 0) {
            Some([ahead, aside, high]) => [
                lift(knuckle, up + rises(3.0)),
                at(ahead - 1.6, held.half.y + 2.0, high),
                at(ahead, held.half.y - 0.6, high),
                at(ahead, aside, high),
            ],
            None => {
                let first = held.lays(knuckle, 5.0 * long, thick, 1.0);
                let second = held.lays(first, 3.6 * long, thick, 1.0);
                let third = held.lays(second, 2.8 * long, thick, 1.0);
                [
                    lift(knuckle, up + rises(3.0)),
                    lift(first, up + rises(7.0)),
                    lift(second, up + rises(10.0)),
                    lift(third, up + rises(12.0)),
                ]
            }
        };
        for (joint, [from, to]) in line.array_windows::<2>().enumerate() {
            let material = if joint == 2 { worn } else { cloth };
            model = model.capsule(*from, *to, thick - joint as f32 * 0.05, material);
        }
        // Pads over the knuckles.
        model = model.ellipsoid(line[0], [1.6, 1.6, 1.3], worn);
    }
    let root = on_back(-3.4, 1.7);
    let first = held.lays(root, 4.6 * held.reach, 1.55, -1.0);
    let second = held.lays(first, 3.4 * held.reach, 1.4, -1.0);
    let third = held.lays(second, 2.6 * held.reach, 1.35, -1.0);
    // It points ahead a little, as the wrist comes from behind.
    let line = [
        lift(root, 1.6),
        lift(first, 3.2 + rises(3.0)),
        lift(second, 4.2 + rises(6.0)),
        lift(third, 4.6 + rises(8.0)),
    ];
    let wrist = held.wrist();
    let wrist = at(wrist[0], wrist[1], wrist[2]);
    model
        .capsule(line[0], line[1], 1.8, cloth)
        .capsule(line[1], line[2], 1.5, cloth)
        .capsule(line[2], line[3], 1.4, worn)
        .capsule(lift(on_back(-4.2, 2.4), rises(-4.2)), wrist, 3.2, cloth)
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
