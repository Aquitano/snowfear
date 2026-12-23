//! The cars, and everything that can stand in them.

use bevy::prelude::*;

use crate::{
    art::{Look, models::FLOOR},
    interact::Action,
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

/// Something that can be built or found, and then stands where somebody has put it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Kind {
    Stool,
    Bunk,
    Stove,
    Table,
    Workbench,
    Lake,
    Portrait,
    Radio,
    Cactus,
    Clock,
    Lantern,
    Coat,
    Boots,
    Chair,
    Pears,
    Toy,
}

/// What can be built from wood and scrap, in the order of the page.
pub const BUILT: [Kind; 5] = [
    Kind::Stool,
    Kind::Bunk,
    Kind::Stove,
    Kind::Workbench,
    Kind::Table,
];

/// What only turns up out there. There is one of each.
pub const FOUND: [Kind; 11] = [
    Kind::Lake,
    Kind::Portrait,
    Kind::Radio,
    Kind::Cactus,
    Kind::Clock,
    Kind::Lantern,
    Kind::Coat,
    Kind::Boots,
    Kind::Chair,
    Kind::Pears,
    Kind::Toy,
];

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Cost {
    pub wood: u32,
    pub scrap: u32,
}

const fn cost(wood: u32, scrap: u32) -> Cost {
    Cost { wood, scrap }
}

/// A detail of the real thing, and what a copy makes of it.
type Mark = (&'static str, &'static str);

pub struct Make {
    pub look: Look,
    pub name: &'static str,
    /// Nothing for what can only be found.
    pub cost: Cost,
    pub about: &'static str,
    /// In tiles, across the car and along it.
    pub size: IVec2,
    /// Hangs on a pillar of the far wall and takes no floor.
    pub on_the_wall: bool,
    pub in_the_way: bool,
    /// How much warmth everybody can hold because it is there.
    pub comfort: f32,
    pub marks: &'static [Mark],
}

const TILE: IVec2 = IVec2::ONE;
const LONG: IVec2 = IVec2::new(1, 2);

const fn found(look: Look, name: &'static str, marks: &'static [Mark]) -> Make {
    Make {
        look,
        name,
        cost: cost(0, 0),
        about: "Found. It makes the car feel lived in.",
        size: TILE,
        on_the_wall: false,
        in_the_way: true,
        comfort: 3.0,
        marks,
    }
}

const fn hung(make: Make) -> Make {
    Make {
        on_the_wall: true,
        in_the_way: false,
        ..make
    }
}

const fn small(make: Make) -> Make {
    Make {
        in_the_way: false,
        ..make
    }
}

static STOOL: Make = Make {
    cost: cost(2, 0),
    about: "Somewhere to sit.",
    ..found(
        Look::Stool,
        "stool",
        &[
            (
                "You split the seat with the last nail.",
                "The seat has no split in it.",
            ),
            (
                "One leg is shorter. You left it.",
                "All the legs are the same.",
            ),
            (
                "The seat is a crate lid. It says ICE.",
                "The seat is a crate lid. It says ICF.",
            ),
        ],
    )
};
static BUNK: Make = Make {
    cost: cost(4, 0),
    about: "Sleep through a ride. Heals frostbite.",
    size: LONG,
    comfort: 5.0,
    ..found(Look::Bunk, "bunk", &[])
};
static STOVE: Make = Make {
    cost: cost(0, 6),
    about: "Heats one more car. Burns 1 coal every ride.",
    size: IVec2::new(2, 1),
    ..found(Look::Stove, "stove", &[])
};
static TABLE: Make = Make {
    cost: cost(4, 0),
    about: "Somewhere to eat.",
    size: LONG,
    comfort: 4.0,
    ..found(
        Look::Table,
        "table",
        &[
            (
                "Three boards, one of them green.",
                "Three boards, all of them green.",
            ),
            (
                "You cut a notch for each night.",
                "There is one notch too many.",
            ),
        ],
    )
};
static WORKBENCH: Make = Make {
    cost: cost(4, 3),
    about: "Make flares, fire cans and better clothes.",
    size: LONG,
    comfort: 2.0,
    ..found(Look::Workbench, "workbench", &[])
};
static LAKE: Make = hung(found(
    Look::Picture,
    "picture",
    &[(
        "A summer lake. One boat.",
        "A summer lake. The boat is empty.",
    )],
));
static PORTRAIT: Make = hung(found(
    Look::Portrait,
    "portrait",
    &[(
        "A family of four. They look at the camera.",
        "A family of five. They look at you.",
    )],
));
static RADIO: Make = found(
    Look::Radio,
    "radio",
    &[(
        "Static. Slow tapping underneath.",
        "Static. The tapping stops when you listen.",
    )],
);
static CACTUS: Make = found(
    Look::Cactus,
    "cactus",
    &[(
        "Alive. It leans toward the window.",
        "Alive. It leans toward you.",
    )],
);
static CLOCK: Make = hung(found(
    Look::Clock,
    "clock",
    &[("Four minutes slow.", "Exactly on time.")],
));
static LANTERN: Make = small(found(
    Look::Lantern,
    "lantern",
    &[(
        "The glass is cracked. The flame flickers.",
        "The glass is cracked. The flame stands still.",
    )],
));
static COAT: Make = hung(found(
    Look::Coat,
    "coat",
    &[(
        "A conductor's coat. The third button is missing.",
        "A conductor's coat. Every button is there.",
    )],
));
static BOOTS: Make = small(found(
    Look::Boots,
    "boots",
    &[("The left lace is wire.", "Two left boots.")],
));
static CHAIR: Make = found(
    Look::Chair,
    "chair",
    &[(
        "One leg is short. A ticket props it up.",
        "One leg is short. Nothing props it up.",
    )],
);
static PEARS: Make = found(
    Look::SupplyCrate,
    "crate",
    &[(
        "Tinned pears. Eleven left.",
        "Tinned pears. The tins are warm.",
    )],
);
static TOY: Make = small(found(
    Look::Toy,
    "toy train",
    &[(
        "A wooden engine and two cars.",
        "A wooden engine and three cars.",
    )],
));

impl Kind {
    pub fn make(self) -> &'static Make {
        match self {
            Kind::Stool => &STOOL,
            Kind::Bunk => &BUNK,
            Kind::Stove => &STOVE,
            Kind::Table => &TABLE,
            Kind::Workbench => &WORKBENCH,
            Kind::Lake => &LAKE,
            Kind::Portrait => &PORTRAIT,
            Kind::Radio => &RADIO,
            Kind::Cactus => &CACTUS,
            Kind::Clock => &CLOCK,
            Kind::Lantern => &LANTERN,
            Kind::Coat => &COAT,
            Kind::Boots => &BOOTS,
            Kind::Chair => &CHAIR,
            Kind::Pears => &PEARS,
            Kind::Toy => &TOY,
        }
    }

    /// What somebody in front of it does with the key.
    pub fn action(self) -> Action {
        match self {
            Kind::Stove => Action::Stove,
            Kind::Bunk => Action::Bunk,
            Kind::Workbench => Action::Workbench,
            _ => Action::Belonging,
        }
    }
}

/// Where something stands, by its first tile. Turned things lie across the car.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Place {
    pub cell: IVec2,
    pub turned: bool,
}

/// The pillars between the windows, measured from the start of a car.
const PILLARS: [f32; 4] = [2.375, 4.5, 6.625, 8.65];

impl Place {
    pub const fn new(x: i32, y: i32) -> Self {
        Self {
            cell: IVec2::new(x, y),
            turned: false,
        }
    }

    /// On the wall, `cell.y` counts the pillars of the whole train.
    fn pillar(self) -> f32 {
        let count = PILLARS.len() as i32;
        car_start(self.cell.y.div_euclid(count) as usize)
            + PILLARS[self.cell.y.rem_euclid(count) as usize]
    }

    /// The free pillar closest to somebody in this car.
    pub fn on_the_wall_near(y: f32) -> Self {
        let car = car_at(y);
        let nearest = (0..PILLARS.len())
            .min_by(|a, b| {
                let away = |pillar: usize| (car_start(car) + PILLARS[pillar] - y).abs();
                away(*a).total_cmp(&away(*b))
            })
            .unwrap_or(0);
        Self::new(-1, (car * PILLARS.len() + nearest) as i32)
    }

    fn size(self, kind: Kind) -> IVec2 {
        let size = kind.make().size;
        if self.turned { size.yx() } else { size }
    }

    /// The tiles it takes, also when people can step over it.
    pub fn cells(self, kind: Kind) -> Vec<IVec2> {
        if kind.make().on_the_wall {
            return Vec::new();
        }
        let size = self.size(kind);
        (0..size.x)
            .flat_map(|x| (0..size.y).map(move |y| IVec2::new(x, y)))
            .map(|by| self.cell + by)
            .collect()
    }

    pub fn pos(self, kind: Kind) -> Pos {
        if kind.make().on_the_wall {
            return Pos::new(0.04, self.pillar(), FLOOR + 6.0);
        }
        let middle = self.cell.as_vec2() + self.size(kind).as_vec2() / 2.0;
        Pos::new(middle.x, middle.y, FLOOR)
    }

    pub fn car(self, kind: Kind) -> usize {
        car_at(self.pos(kind).tile.y)
    }
}

/// Belongs to the train and cannot be moved.
pub struct Fixture {
    pub car: usize,
    pub look: Look,
    pub at: Pos,
    pub action: Action,
    pub tiles: &'static [(i32, i32)],
}

pub static FIXTURES: &[Fixture] = &[
    Fixture {
        car: 0,
        look: Look::RouteTable,
        at: Pos::new(3.4, 0.6, FLOOR),
        action: Action::RouteTable,
        tiles: &[(3, 0)],
    },
    Fixture {
        car: 2,
        look: Look::PloughLever,
        at: Pos::new(0.6, 21.0, FLOOR),
        action: Action::PloughLever,
        tiles: &[(0, 20), (0, 21)],
    },
];

/// Tiles that stay free: the doorstep with the way to it, and the seat between stove and route table.
pub const KEPT_FREE: [IVec2; 4] = [
    IVec2::new(3, 7),
    IVec2::new(2, 7),
    IVec2::new(3, 1),
    IVec2::new(2, 0),
];
