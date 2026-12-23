//! What stands where in the train.

use crate::{
    art::{Look, models::FLOOR},
    iso::Pos,
};

pub const CAR_LENGTH: f32 = 9.0;
/// A car plus the gangway behind it.
pub const CAR_PITCH: f32 = 10.0;
pub const TRAIN_WIDTH: f32 = 4.0;
pub const CARS: usize = 3;
/// All cars, with those that stay frozen shut.
pub const TRAIN_CARS: u8 = 6;
/// Where the side door of the first car is.
pub const DOOR_Y: f32 = 7.0;

pub fn car_start(car: usize) -> f32 {
    car as f32 * CAR_PITCH
}

pub fn car_at(y: f32) -> usize {
    ((y.max(0.0) + 0.7) / CAR_PITCH) as usize
}

pub type BelongingId = usize;

/// Something that is yours. The strangers copy these.
pub struct Belonging {
    pub car: usize,
    pub look: Look,
    pub home: Pos,
    /// Other places it could stand.
    pub spots: &'static [Pos],
    pub name: &'static str,
    pub note: &'static str,
    /// What you read on a copy.
    pub wrong_note: &'static str,
}

const fn floor(x: f32, y: f32) -> Pos {
    Pos::new(x, y, FLOOR)
}

/// On the far wall, in front of a pillar between two windows.
const fn wall(y: f32, height: f32) -> Pos {
    Pos::new(0.04, y, FLOOR + height)
}

pub static BELONGINGS: &[Belonging] = &[
    Belonging {
        car: 0,
        look: Look::Chair,
        home: floor(1.55, 5.7),
        spots: &[floor(1.55, 7.2), floor(3.45, 4.4)],
        name: "chair",
        note: "Your chair. One leg is short, so there is a folded ticket under it.",
        wrong_note: "Your chair. It stands perfectly level.",
    },
    Belonging {
        car: 0,
        look: Look::SupplyCrate,
        home: floor(3.45, 2.5),
        spots: &[floor(3.45, 3.6), floor(0.5, 7.6)],
        name: "crate",
        note: "Tinned pears. Eleven left. You have been saving them.",
        wrong_note: "Tinned pears. Eleven left. The lid has no nails in it.",
    },
    Belonging {
        car: 0,
        look: Look::Boots,
        home: floor(3.4, 5.6),
        spots: &[floor(3.4, 8.4), floor(1.5, 4.4)],
        name: "boots",
        note: "Your dry pair. The left lace is a bit of wire.",
        wrong_note: "Your dry pair. Two left feet.",
    },
    Belonging {
        car: 0,
        look: Look::Coat,
        home: wall(4.5, 6.0),
        spots: &[wall(8.65, 6.0)],
        name: "coat",
        note: "A conductor's coat. The third button is missing.",
        wrong_note: "A conductor's coat. Every button is there.",
    },
    Belonging {
        car: 0,
        look: Look::Lantern,
        home: Pos::new(0.55, 6.45, FLOOR + 19.5),
        spots: &[floor(3.45, 7.8), floor(3.5, 1.6)],
        name: "lantern",
        note: "The glass is cracked. The flame leans over in every bend.",
        wrong_note: "The flame stands straight up. It gives no heat.",
    },
    Belonging {
        car: 1,
        look: Look::Stool,
        home: floor(1.55, 12.6),
        spots: &[floor(3.45, 13.4), floor(1.5, 17.4)],
        name: "stool",
        note: "Somebody carved M.K. into the seat, before your time.",
        wrong_note: "The seat is smooth.",
    },
    Belonging {
        car: 1,
        look: Look::Radio,
        home: floor(0.5, 15.4),
        spots: &[floor(0.5, 17.6), floor(3.4, 15.6)],
        name: "radio",
        note: "Static, and slow tapping underneath. It has never stopped.",
        wrong_note: "Static. The tapping has stopped.",
    },
    Belonging {
        car: 1,
        look: Look::Cactus,
        home: floor(3.45, 11.5),
        spots: &[floor(3.45, 17.6), floor(0.5, 14.4)],
        name: "cactus",
        note: "Alive, against all advice. It leans towards the light.",
        wrong_note: "It leans towards you.",
    },
    Belonging {
        car: 1,
        look: Look::Bucket,
        home: floor(0.5, 16.6),
        spots: &[floor(3.45, 12.5), floor(0.5, 18.5)],
        name: "ash bucket",
        note: "Ash from this morning. Still warm.",
        wrong_note: "Ash from this morning. Cold as a rail.",
    },
    Belonging {
        car: 1,
        look: Look::Picture,
        home: wall(14.4, 5.0),
        spots: &[wall(16.6, 5.0)],
        name: "picture",
        note: "A lake in summer. One boat.",
        wrong_note: "A lake in summer. Two boats.",
    },
    Belonging {
        car: 2,
        look: Look::Clock,
        home: wall(24.5, 10.0),
        spots: &[wall(26.7, 10.0)],
        name: "clock",
        note: "Four minutes slow. You like it that way.",
        wrong_note: "It shows exactly the right time.",
    },
    Belonging {
        car: 2,
        look: Look::SupplyCrate,
        home: floor(0.5, 23.5),
        spots: &[floor(3.45, 23.5), floor(0.5, 26.5)],
        name: "crate",
        note: "Signal lamps in straw. One is broken.",
        wrong_note: "Signal lamps in straw. The straw is damp and warm.",
    },
];

pub struct Fixture {
    pub car: usize,
    pub look: Look,
    pub at: Pos,
    pub nudge: f32,
    pub tiles: &'static [(i32, i32)],
}

pub static FIXTURES: &[Fixture] = &[
    Fixture {
        car: 0,
        look: Look::Stove,
        at: floor(1.0, 0.55),
        nudge: 0.0,
        tiles: &[(0, 0), (1, 0)],
    },
    Fixture {
        car: 0,
        look: Look::RouteTable,
        at: floor(3.4, 0.6),
        nudge: 0.0,
        tiles: &[(3, 0)],
    },
    Fixture {
        car: 0,
        look: Look::Bunk,
        at: floor(0.55, 2.6),
        nudge: -0.6,
        tiles: &[(0, 1), (0, 2), (0, 3)],
    },
    Fixture {
        car: 0,
        look: Look::Table,
        at: floor(0.6, 5.9),
        nudge: -0.6,
        tiles: &[(0, 5), (0, 6)],
    },
    Fixture {
        car: 1,
        look: Look::Workbench,
        at: floor(0.55, 12.4),
        nudge: -0.6,
        tiles: &[(0, 11), (0, 12), (0, 13)],
    },
    Fixture {
        car: 2,
        look: Look::PloughLever,
        at: floor(0.6, 21.0),
        nudge: 0.0,
        tiles: &[(0, 20), (0, 21)],
    },
];
