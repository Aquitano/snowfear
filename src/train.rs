//! The cars, and everything that can stand in them.

use bevy::prelude::*;

use crate::{
    art::{Look, icons::Icon, models::FLOOR, upgrades::BOARD},
    fire::{Heat, Notch},
    interact::Action,
    iso::Pos,
    learn::Recipe,
    run::Loot,
    stops::Stop,
};

pub const CAR_LENGTH: f32 = 9.0;
/// A car plus the gangway behind it.
pub const CAR_PITCH: f32 = 10.0;
pub const TRAIN_WIDTH: f32 = 4.0;
pub const CARS: usize = 4;
/// From the first car to the tip of the engine.
pub const ENGINE_LENGTH: f32 = 14.5;
/// Distance of each side door from the front of its car.
pub const DOOR_Y: f32 = 7.0;

pub const fn car_start(car: usize) -> f32 {
    car as f32 * CAR_PITCH
}

pub const fn doorstep(car: usize) -> IVec2 {
    IVec2::new(TRAIN_WIDTH as i32 - 1, (car_start(car) + DOOR_Y) as i32)
}

pub fn side_door(y: f32) -> Vec2 {
    Vec2::new(TRAIN_WIDTH, car_start(car_at(y)) + DOOR_Y)
}

pub fn car_at(y: f32) -> usize {
    ((y.max(0.0) + 0.7) / CAR_PITCH) as usize
}

/// What a car is there for. All of them stand open from the beginning, but only the first one is warm.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Compartment {
    Living,
    Infirmary,
    Armoury,
    Foundry,
}

impl Compartment {
    pub const ALL: [Self; CARS] = [Self::Living, Self::Infirmary, Self::Armoury, Self::Foundry];

    pub fn of(car: usize) -> Self {
        Self::ALL[car.min(CARS - 1)]
    }

    pub fn car(self) -> usize {
        self as usize
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Living => "Living car",
            Self::Infirmary => "Infirmary",
            Self::Armoury => "Armoury",
            Self::Foundry => "Foundry",
        }
    }

    /// What somebody sees who comes into it for the first time.
    pub fn about(self) -> &'static str {
        match self {
            Self::Living => "",
            Self::Infirmary => "A bed under the ice, and colder than outside.",
            Self::Armoury => "Guns, and a coat that nobody wears.",
            Self::Foundry => "A forge, and something that stands in the ice.",
        }
    }

    /// What it is good for once it is warm.
    pub fn gives(self) -> &'static str {
        match self {
            Self::Living => "",
            Self::Infirmary => "The bed closes wounds. Whoever falls gets up on it, once per stop.",
            Self::Armoury => "Better guns, their parts, and rounds from the press.",
            Self::Foundry => "The best gun, a watchdog, and a better boiler.",
        }
    }

    /// What its radiator takes until the ice breaks.
    pub fn price(self) -> Cost {
        match self {
            Self::Living => cost(0, 0),
            Self::Infirmary => cost(8, 6),
            Self::Armoury => cost(10, 10),
            Self::Foundry => cost(14, 22),
        }
    }

    /// Warmth it takes each second while it is frozen. The open takes less.
    pub fn cold(self) -> f32 {
        match self {
            Self::Living => 0.8,
            Self::Infirmary => 5.0,
            Self::Armoury => 8.0,
            Self::Foundry => 11.0,
        }
    }

    /// What is bolted down in it.
    pub fn stations(self) -> &'static [(Kind, Place)] {
        const INFIRMARY: &[(Kind, Place)] = &[(Kind::Sickbed, Place::new(0, 11))];
        const ARMOURY: &[(Kind, Place)] = &[
            (Kind::Stand, Place::new(0, 21)),
            (Kind::Press, Place::new(0, 23)),
        ];
        const FOUNDRY: &[(Kind, Place)] = &[(Kind::Forge, Place::new(0, 37))];
        match self {
            Self::Living => &[],
            Self::Infirmary => INFIRMARY,
            Self::Armoury => ARMOURY,
            Self::Foundry => FOUNDRY,
        }
    }

    /// What was in it before, and is free to be carried around or broken up once the ice is gone.
    pub fn furniture(self) -> &'static [(Kind, Place)] {
        const INFIRMARY: &[(Kind, Place)] = &[
            (Kind::Trolley, Place::new(3, 12)),
            (Kind::Cabinet, Place::new(0, 17)),
        ];
        const ARMOURY: &[(Kind, Place)] = &[
            (Kind::CoatStand, Place::new(3, 22)),
            (Kind::GunRack, Place::new(0, 27)),
        ];
        const FOUNDRY: &[(Kind, Place)] = &[
            (Kind::Anvil, Place::new(3, 32)),
            (Kind::Moulds, Place::new(0, 30)),
        ];
        match self {
            Self::Living => &[],
            Self::Infirmary => INFIRMARY,
            Self::Armoury => ARMOURY,
            Self::Foundry => FOUNDRY,
        }
    }

    /// The finished thing that breaks out of the ice, and where it waits.
    pub fn prize(self) -> Option<(Loot, Pos)> {
        let at = |x: f32, y: f32, height: f32| Pos::new(x, y, FLOOR + height);
        match self {
            Self::Living => None,
            Self::Infirmary => Some((Loot::Made(Recipe::Tin), at(3.45, 12.5, 16.0))),
            Self::Armoury => Some((Loot::Made(Recipe::Coat), at(3.4, 22.5, 0.0))),
            Self::Foundry => Some((Loot::Drawing(Recipe::Stove), at(3.4, 32.5, 15.0))),
        }
    }

    /// What one can make there without finding a drawing first.
    pub fn teaches(self) -> &'static [Recipe] {
        match self {
            Self::Living | Self::Infirmary => &[],
            Self::Armoury => &[Recipe::Scattergun, Recipe::Drum, Recipe::Barrel],
            Self::Foundry => &[Recipe::Organ],
        }
    }

    /// The colour of the lamp under which its prize waits.
    pub fn light(self) -> Vec3 {
        match self {
            Self::Living => Vec3::new(1.0, 0.7, 0.42),
            Self::Infirmary => Vec3::new(0.72, 1.0, 0.86),
            Self::Armoury => Vec3::new(1.0, 0.8, 0.45),
            Self::Foundry => Vec3::new(1.0, 0.46, 0.2),
        }
    }

    /// Its radiator hangs in the middle of the far wall.
    pub fn radiator(self) -> Pos {
        Pos::new(0.05, car_start(self.car()) + 5.0, FLOOR)
    }
}

/// The crates in the cold cars, by the tile each of them stands on.
pub static CRATES: [(IVec2, &[Loot]); 6] = [
    (IVec2::new(3, 14), &[Loot::Coal, Loot::Coal, Loot::Coal]),
    (IVec2::new(3, 18), &[Loot::Coal, Loot::Wood, Loot::Scrap]),
    (IVec2::new(3, 24), &[Loot::Coal, Loot::Coal, Loot::Rounds]),
    (
        IVec2::new(3, 28),
        &[Loot::Coal, Loot::Coal, Loot::Scrap, Loot::Scrap],
    ),
    (
        IVec2::new(3, 34),
        &[Loot::Coal, Loot::Coal, Loot::Coal, Loot::Scrap],
    ),
    (
        IVec2::new(3, 38),
        &[Loot::Coal, Loot::Coal, Loot::Coal, Loot::Rounds],
    ),
];

/// Something that can be built or found, and then stands where somebody has put it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Kind {
    Stove,
    Workbench,
    Stool,
    Table,
    Press,
    Stand,
    Sickbed,
    Forge,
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
    /// Out of the station that is on no map.
    Core,
    Trolley,
    Cabinet,
    CoatStand,
    GunRack,
    Anvil,
    Moulds,
    /// Each of these is at one stop only.
    LemonTree,
    Searchlight,
}

/// What somebody can build after the stove.
pub const BUILT: [Kind; 8] = [
    Kind::Workbench,
    Kind::Stool,
    Kind::Table,
    Kind::Press,
    Kind::Stand,
    Kind::Sickbed,
    Kind::Forge,
    Kind::Watchdog,
];

/// What stands in the other cars from the beginning. It is good for its room and for its pieces.
pub const FURNITURE: [Kind; 6] = [
    Kind::Trolley,
    Kind::Cabinet,
    Kind::CoatStand,
    Kind::GunRack,
    Kind::Anvil,
    Kind::Moulds,
];

/// What only turns up out there. There is one of each.
pub const FOUND: [Kind; 13] = [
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
    Kind::LemonTree,
    Kind::Searchlight,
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
    /// Small enough for a board under a window.
    pub on_a_shelf: bool,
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
        on_a_shelf: false,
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

const fn shelved(make: Make) -> Make {
    Make {
        on_a_shelf: true,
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
    about: "Small things are made on it, and your first gun.",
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
static STOOL: Make = Make {
    cost: cost(3, 0),
    about: "Somewhere to sit. You hold a little more warmth.",
    comfort: 3.0,
    ..found(
        Look::Stool,
        "stool",
        "Stool",
        &[("It wobbles.", "It does not wobble any more.")],
    )
};
static TABLE: Make = Make {
    cost: cost(6, 1),
    about: "It makes a room of the car. You hold more warmth.",
    size: LONG,
    comfort: 7.0,
    ..found(
        Look::Table,
        "table",
        "Table",
        &[(
            "A cup, and a page you did not finish.",
            "Two cups. The page is full.",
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
    about: "Makes guns and the parts that fit on them.",
    size: LONG,
    comfort: 0.0,
    ..found(
        Look::GunStand,
        "gun vice",
        "Gun vice",
        &[("Four hooks for guns.", "Four hooks. They close a little.")],
    )
};
static SICKBED: Make = Make {
    cost: cost(4, 4),
    about: "Closes wounds and warms you fast.",
    size: LONG,
    comfort: 0.0,
    ..found(
        Look::Sickbed,
        "sickbed",
        "Sickbed",
        &[(
            "The sheets are clean. They have been for years.",
            "Somebody has just got up.",
        )],
    )
};
static FORGE: Make = Make {
    cost: cost(6, 14),
    about: "Makes what no bench can hold.",
    size: IVec2::splat(2),
    comfort: 0.0,
    ..found(Look::Forge, "forge", "Forge", &[])
};
static WATCHDOG: Make = Make {
    cost: cost(4, 16),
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
static RADIO: Make = shelved(found(
    Look::Radio,
    "radio",
    "Radio",
    &[(
        "Static. Slow tapping underneath.",
        "Static. The tapping stops when you listen.",
    )],
));
static CACTUS: Make = shelved(found(
    Look::Cactus,
    "cactus",
    "Cactus",
    &[(
        "Alive. It leans toward the window.",
        "Alive. It leans toward you.",
    )],
));
static CLOCK: Make = hung(found(
    Look::Clock,
    "clock",
    "Clock",
    &[("Four minutes slow.", "Exactly on time.")],
));
static LANTERN: Make = shelved(small(found(
    Look::Lantern,
    "lantern",
    "Lantern",
    &[(
        "The glass is cracked. The flame flickers.",
        "The glass is cracked. The flame stands still.",
    )],
)));
static COAT: Make = hung(found(
    Look::Coat,
    "coat",
    "Coat",
    &[(
        "A conductor's coat. The third button is missing.",
        "A conductor's coat. Every button is there.",
    )],
));
static BOOTS: Make = shelved(small(found(
    Look::Boots,
    "boots",
    "Boots",
    &[("The left lace is wire.", "Two left boots.")],
)));
static CHAIR: Make = found(
    Look::Chair,
    "chair",
    "Chair",
    &[(
        "One leg is short. A ticket props it up.",
        "One leg is short. Nothing props it up.",
    )],
);
static PEARS: Make = shelved(found(
    Look::SupplyCrate,
    "crate",
    "Tinned pears",
    &[(
        "Tinned pears. Eleven left.",
        "Tinned pears. The tins are warm.",
    )],
));
static TOY: Make = shelved(small(found(
    Look::Toy,
    "toy train",
    "Toy train",
    &[(
        "A wooden engine and two cars.",
        "A wooden engine and three cars.",
    )],
)));

static LEMON_TREE: Make = Make {
    about: "Alive, and it smells of summer. You hold a good deal more warmth.",
    comfort: 10.0,
    ..found(
        Look::LemonTree,
        "lemon tree",
        "Lemon tree",
        &[(
            "Nine lemons. One has a bite in it.",
            "Nine lemons. All of them have a bite in them.",
        )],
    )
};

static SEARCHLIGHT: Make = Make {
    about: "It lights the platform at every stop. They come later, and not into its light.",
    ..found(
        Look::Searchlight,
        "searchlight",
        "Searchlight",
        &[(
            "A number is scratched into its rim: 12.",
            "A number is scratched into its rim. It is today.",
        )],
    )
};

static CORE: Make = Make {
    about: "It heats the car it stands in, without coal. They want it back.",
    comfort: 0.0,
    ..found(Look::CoreCase, "core", "The core", &[])
};

const fn old(look: Look, name: &'static str, title: &'static str) -> Make {
    Make {
        comfort: 0.0,
        ..found(look, name, title, &[])
    }
}

static TROLLEY: Make = old(Look::Trolley, "trolley", "Trolley");
static CABINET: Make = old(Look::Cabinet, "cupboard", "Cupboard");
static COAT_STAND: Make = old(Look::CoatStand, "coat stand", "Coat stand");
static GUN_RACK: Make = Make {
    size: LONG,
    ..old(Look::GunRack, "gun rack", "Gun rack")
};
static ANVIL: Make = old(Look::Anvil, "anvil", "Anvil");
static MOULDS: Make = Make {
    size: LONG,
    ..old(Look::Moulds, "moulds", "Moulds")
};

impl Kind {
    pub fn icon(self) -> Icon {
        match self {
            Kind::Stove => Icon::Stove,
            Kind::Workbench => Icon::Workbench,
            Kind::Stool => Icon::Stool,
            Kind::Table => Icon::Table,
            Kind::Press => Icon::Press,
            Kind::Stand => Icon::GunVice,
            Kind::Sickbed => Icon::Sickbed,
            Kind::Forge => Icon::Forge,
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
            Kind::Core => Icon::Core,
            Kind::LemonTree => Icon::LemonTree,
            Kind::Searchlight => Icon::Searchlight,
            // They are never on a page.
            Kind::Trolley
            | Kind::Cabinet
            | Kind::CoatStand
            | Kind::GunRack
            | Kind::Anvil
            | Kind::Moulds => Icon::Table,
        }
    }

    pub fn make(self) -> &'static Make {
        match self {
            Kind::Stove => &STOVE,
            Kind::Workbench => &WORKBENCH,
            Kind::Stool => &STOOL,
            Kind::Table => &TABLE,
            Kind::Press => &PRESS,
            Kind::Stand => &STAND,
            Kind::Sickbed => &SICKBED,
            Kind::Forge => &FORGE,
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
            Kind::Core => &CORE,
            Kind::Trolley => &TROLLEY,
            Kind::Cabinet => &CABINET,
            Kind::CoatStand => &COAT_STAND,
            Kind::GunRack => &GUN_RACK,
            Kind::Anvil => &ANVIL,
            Kind::Moulds => &MOULDS,
            Kind::LemonTree => &LEMON_TREE,
            Kind::Searchlight => &SEARCHLIGHT,
        }
    }

    /// The stop that has it, if no other one does.
    pub fn only_at(self) -> Option<Stop> {
        match self {
            Kind::LemonTree => Some(Stop::Glasshouse),
            Kind::Searchlight => Some(Stop::Camp),
            _ => None,
        }
    }

    /// Pieces of wood that come out of it when somebody breaks it up.
    pub fn wood(self) -> u32 {
        match self {
            Kind::Cabinet | Kind::GunRack => 3,
            Kind::Chair | Kind::Pears | Kind::CoatStand | Kind::LemonTree => 2,
            Kind::Lake | Kind::Portrait | Kind::Clock | Kind::Toy | Kind::Coat => 1,
            _ => self.make().cost.wood,
        }
    }

    /// Pieces of scrap that are still good then.
    pub fn scrap(self) -> u32 {
        match self {
            Kind::Trolley => 2,
            Kind::Anvil | Kind::Moulds | Kind::Searchlight => 3,
            _ => self.make().cost.scrap / 2,
        }
    }

    /// What somebody in front of it does with the key.
    pub fn action(self) -> Action {
        match self {
            Kind::Stove => Action::Stove,
            Kind::Workbench | Kind::Stand | Kind::Forge => Action::Bench,
            Kind::Press => Action::Press,
            Kind::Sickbed => Action::Sickbed,
            _ => Action::Belonging,
        }
    }

    /// The car to which it is bolted down. Nobody can carry it into another one.
    pub fn home(self) -> Option<Compartment> {
        Compartment::ALL
            .into_iter()
            .find(|car| car.stations().iter().any(|(kind, _)| *kind == self))
    }

    pub fn can_be_moved(self) -> bool {
        self != Kind::Stove && self.home().is_none()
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

/// Where `Place::cell.x` says that something stands on a board under a window.
const ON_A_SHELF: i32 = -2;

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

    /// Every board under a window of the first cars. `cell.y` counts the windows of the whole train.
    pub fn on_the_shelves(cars: usize) -> impl Iterator<Item = Self> {
        (0..cars * WINDOWS.len()).map(|window| Self::new(ON_A_SHELF, window as i32))
    }

    pub fn is_on_a_shelf(self) -> bool {
        self.cell.x == ON_A_SHELF
    }

    /// Whether it hangs or stands there without a tile of its own.
    pub fn takes_no_floor(self, kind: Kind) -> bool {
        kind.make().on_the_wall || self.is_on_a_shelf()
    }

    #[cfg(test)]
    pub fn on_the_wall_near(y: f32) -> Self {
        let away = |place: &Self| (place.pillar() - y).abs();
        Self::on_the_walls(CARS)
            .min_by(|a, b| away(a).total_cmp(&away(b)))
            .unwrap()
    }

    pub fn size(self, kind: Kind) -> IVec2 {
        let size = kind.make().size;
        if self.turned { size.yx() } else { size }
    }

    /// The tiles it takes, also when people can step over it.
    pub fn cells(self, kind: Kind) -> Vec<IVec2> {
        if self.takes_no_floor(kind) {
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
        if self.is_on_a_shelf() {
            let count = WINDOWS.len() as i32;
            let car = self.cell.y.div_euclid(count) as usize;
            let window = WINDOWS[self.cell.y.rem_euclid(count) as usize];
            return Pos::new(0.36, car_start(car) + window, BOARD);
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
    /// Nothing for what only stands there.
    pub action: Option<Action>,
    pub tiles: &'static [(i32, i32)],
}

const fn on_a_wall(car: usize, look: Look, x: f32, y: f32, action: Action) -> Fixture {
    Fixture {
        car,
        look,
        at: Pos::new(x, car as f32 * CAR_PITCH + y, FLOOR),
        action: Some(action),
        tiles: &[],
    }
}

/// One of the switches on the board beside the stove.
const fn on_the_board(car: usize) -> Fixture {
    on_a_wall(
        0,
        Look::CarSwitch(Compartment::ALL[car], Heat::Sealed),
        2.55 + 0.42 * car as f32,
        0.08,
        Action::Switch(car),
    )
}

const fn radiator(car: usize) -> Fixture {
    on_a_wall(car, Look::Radiator, 0.05, 5.0, Action::Radiator(car))
}

pub static FIXTURES: &[Fixture] = &[
    Fixture {
        car: 0,
        look: Look::RouteTable,
        at: Pos::new(3.4, 0.6, FLOOR),
        action: Some(Action::RouteTable),
        tiles: &[(3, 0)],
    },
    // The corner beside the side door.
    Fixture {
        car: 0,
        look: Look::Stores,
        at: Pos::new(3.5, 8.5, FLOOR),
        action: Some(Action::Stores),
        tiles: &[(3, 8)],
    },
    on_a_wall(
        0,
        Look::Regulator(Notch::Normal),
        2.3,
        0.08,
        Action::Regulator,
    ),
    // By itself at the open side, so that nobody takes it for the regulator.
    Fixture {
        car: 0,
        look: Look::Throttle,
        at: Pos::new(3.6, 1.5, FLOOR),
        action: Some(Action::Lever),
        tiles: &[(3, 1)],
    },
    on_a_wall(0, Look::SteamValve, 0.08, 1.75, Action::Valve),
    on_the_board(1),
    on_the_board(2),
    on_the_board(3),
    radiator(1),
    radiator(2),
    radiator(3),
];

/// Tiles in the living car that stay free: the place at the valve, the way to the door, and the seat
/// between stove, route table and lever.
pub const KEPT_FREE: [IVec2; 4] = [
    IVec2::new(0, 1),
    IVec2::new(2, 7),
    IVec2::new(2, 1),
    IVec2::new(2, 0),
];
