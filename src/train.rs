//! The cars, and everything that can stand in them.

use bevy::prelude::*;

use crate::{
    art::{Look, icons::Icon, models::FLOOR},
    fire::Notch,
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
/// From the first car to the tip of the engine.
pub const ENGINE_LENGTH: f32 = 14.5;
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
    Stove,
    Workbench,
    Press,
    Stand,
    Watchdog,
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
    /// The same in large letters.
    pub title: &'static str,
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

const fn found(
    look: Look,
    name: &'static str,
    title: &'static str,
    marks: &'static [Mark],
) -> Make {
    Make {
        look,
        name,
        title,
        cost: cost(0, 0),
        about: "Yours now. You hold a little more warmth.",
        size: TILE,
        on_the_wall: false,
        in_the_way: true,
        comfort: 4.0,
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

static STOVE: Make = Make {
    size: IVec2::new(2, 1),
    comfort: 0.0,
    ..found(Look::Stove, "stove", "Stove", &[])
};
static WORKBENCH: Make = Make {
    cost: cost(4, 3),
    about: "Everything else is made on it.",
    size: LONG,
    comfort: 0.0,
    ..found(
        Look::Workbench,
        "workbench",
        "Workbench",
        &[(
            "Your tools, in the order you left them.",
            "Your tools. The order is better than yours.",
        )],
    )
};
static PRESS: Make = Make {
    cost: cost(2, 6),
    about: "Stamps rounds out of scrap.",
    comfort: 0.0,
    ..found(
        Look::Press,
        "cartridge press",
        "Cartridge press",
        &[("It smells of hot iron.", "It smells of breath.")],
    )
};
static STAND: Make = Make {
    cost: cost(5, 9),
    about: "Makes parts that fit on a gun.",
    size: LONG,
    comfort: 0.0,
    ..found(
        Look::GunStand,
        "gun vice",
        "Gun vice",
        &[("Four hooks for guns.", "Four hooks. They close a little.")],
    )
};
static WATCHDOG: Make = Make {
    cost: cost(2, 12),
    about: "Shoots whatever comes aboard, but only in the half it faces. Takes your rounds.",
    comfort: 0.0,
    ..found(Look::Watchdog, "watchdog", "Watchdog", &[])
};
static LAKE: Make = hung(found(
    Look::Picture,
    "picture",
    "Picture",
    &[(
        "A summer lake. One boat.",
        "A summer lake. The boat is empty.",
    )],
));
static PORTRAIT: Make = hung(found(
    Look::Portrait,
    "portrait",
    "Portrait",
    &[(
        "A family of four. They look at the camera.",
        "A family of five. They look at you.",
    )],
));
static RADIO: Make = found(
    Look::Radio,
    "radio",
    "Radio",
    &[(
        "Static. Slow tapping underneath.",
        "Static. The tapping stops when you listen.",
    )],
);
static CACTUS: Make = found(
    Look::Cactus,
    "cactus",
    "Cactus",
    &[(
        "Alive. It leans toward the window.",
        "Alive. It leans toward you.",
    )],
);
static CLOCK: Make = hung(found(
    Look::Clock,
    "clock",
    "Clock",
    &[("Four minutes slow.", "Exactly on time.")],
));
static LANTERN: Make = small(found(
    Look::Lantern,
    "lantern",
    "Lantern",
    &[(
        "The glass is cracked. The flame flickers.",
        "The glass is cracked. The flame stands still.",
    )],
));
static COAT: Make = hung(found(
    Look::Coat,
    "coat",
    "Coat",
    &[(
        "A conductor's coat. The third button is missing.",
        "A conductor's coat. Every button is there.",
    )],
));
static BOOTS: Make = small(found(
    Look::Boots,
    "boots",
    "Boots",
    &[("The left lace is wire.", "Two left boots.")],
));
static CHAIR: Make = found(
    Look::Chair,
    "chair",
    "Chair",
    &[(
        "One leg is short. A ticket props it up.",
        "One leg is short. Nothing props it up.",
    )],
);
static PEARS: Make = found(
    Look::SupplyCrate,
    "crate",
    "Tinned pears",
    &[(
        "Tinned pears. Eleven left.",
        "Tinned pears. The tins are warm.",
    )],
);
static TOY: Make = small(found(
    Look::Toy,
    "toy train",
    "Toy train",
    &[(
        "A wooden engine and two cars.",
        "A wooden engine and three cars.",
    )],
));

impl Kind {
    pub fn icon(self) -> Icon {
        match self {
            Kind::Stove => Icon::Stove,
            Kind::Workbench => Icon::Workbench,
            Kind::Press => Icon::Press,
            Kind::Stand => Icon::GunVice,
            Kind::Watchdog => Icon::Watchdog,
            Kind::Lake => Icon::Picture,
            Kind::Portrait => Icon::Portrait,
            Kind::Radio => Icon::Radio,
            Kind::Cactus => Icon::Cactus,
            Kind::Clock => Icon::Clock,
            Kind::Lantern => Icon::Lantern,
            Kind::Coat => Icon::ConductorsCoat,
            Kind::Boots => Icon::Boots,
            Kind::Chair => Icon::Chair,
            Kind::Pears => Icon::Pears,
            Kind::Toy => Icon::Toy,
        }
    }

    pub fn make(self) -> &'static Make {
        match self {
            Kind::Stove => &STOVE,
            Kind::Workbench => &WORKBENCH,
            Kind::Press => &PRESS,
            Kind::Stand => &STAND,
            Kind::Watchdog => &WATCHDOG,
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

    /// What somebody in front of it does with a click.
    pub fn action(self) -> Action {
        match self {
            Kind::Stove => Action::Stove,
            Kind::Workbench | Kind::Stand => Action::Bench,
            Kind::Press => Action::Press,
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

/// The middle of the windows of a car, measured from its start.
pub const WINDOWS: [f32; 4] = [1.32, 3.44, 5.56, 7.68];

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

    /// Every pillar of the first cars.
    pub fn on_the_walls(cars: usize) -> impl Iterator<Item = Self> {
        (0..cars * PILLARS.len()).map(|pillar| Self::new(-1, pillar as i32))
    }

    #[cfg(test)]
    pub fn on_the_wall_near(y: f32) -> Self {
        let away = |place: &Self| (place.pillar() - y).abs();
        Self::on_the_walls(CARS)
            .min_by(|a, b| away(a).total_cmp(&away(b)))
            .unwrap()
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

    /// Where the front of it is turned.
    pub fn faces(self) -> Vec2 {
        if self.turned { Vec2::X } else { Vec2::Y }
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

const fn on_a_wall(car: usize, look: Look, x: f32, y: f32, action: Action) -> Fixture {
    Fixture {
        car,
        look,
        at: Pos::new(x, car as f32 * CAR_PITCH + y, FLOOR),
        action,
        tiles: &[],
    }
}

/// The first car has no switches, since the stove itself warms and lights it.
pub static FIXTURES: &[Fixture] = &[
    Fixture {
        car: 0,
        look: Look::RouteTable,
        at: Pos::new(3.4, 0.6, FLOOR),
        action: Action::RouteTable,
        tiles: &[(3, 0)],
    },
    on_a_wall(
        0,
        Look::Regulator(Notch::Normal),
        2.3,
        0.08,
        Action::Regulator,
    ),
    on_a_wall(0, Look::SteamValve, 0.08, 1.75, Action::Valve),
    on_a_wall(1, Look::HeatingSwitch(true), 0.55, 0.1, Action::Heating(1)),
    on_a_wall(1, Look::LampSwitch(true), 3.45, 0.1, Action::Lamps(1)),
    on_a_wall(2, Look::HeatingSwitch(true), 0.55, 0.1, Action::Heating(2)),
    on_a_wall(2, Look::LampSwitch(true), 3.45, 0.1, Action::Lamps(2)),
];

/// Tiles that stay free: the place at the valve, the doorstep with the way to it, and the seat
/// between stove and route table.
pub const KEPT_FREE: [IVec2; 5] = [
    IVec2::new(0, 1),
    IVec2::new(3, 7),
    IVec2::new(2, 7),
    IVec2::new(3, 1),
    IVec2::new(2, 0),
];
