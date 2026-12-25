//! The one place of a round that is on no map. It is warm in there, and the deeper the warmer. The
//! door wants its wheel, the inner door wants power, the power wants coal, and at the bottom stands
//! what keeps it warm. Others have found that long ago and stand around it.

use bevy::{ecs::query::Allow, prelude::*, sprite::Anchor};

use crate::{
    art::{
        Art, Look, Ruin, TO_BACK, TO_FRONT, TO_LEFT, TO_RIGHT, WallKind,
        palette::{SNOW, SOOT, STONE},
        raster::{self, clouds, noise, tone},
    },
    controls::{Button, Controls},
    country::hardship,
    effects::{Banner, Cloud, Effects, Particle, Say, chunks, ring, spray},
    furnish::{Placing, What},
    ground::{Ground, Side},
    interact::{Action, Prompt, Target},
    iso::{Layer, Nudge, Pos, unproject},
    journey::Motion,
    lamps::Soft,
    learn::Recipe,
    loot::{Rich, RichKind},
    menu::Menu,
    own::Own,
    player::Player,
    run::{Journey, Loot, Run},
    sound::{By, Cue, CueAt, by},
    spots::is_in_the_pit,
    stops::{AtStop, MAP_CORNER, Stop},
    strangers::{Breed, Stranger, Visit, new_stranger, spawn_stranger},
    train::Kind,
    turns::Away,
    view::{Glow, Halo, Mood},
};

/// Stops behind the train before it is on the page of routes.
const FROM_TRIP: u32 = 3;

pub const MAP: &str = "\
==              T              T
==   ####  T            T           T
==   ...#   #######################
== ,,...#   #l.b....b..#.s........#
== ,,#### i #..........#..........#
==  ,,,,,,  #..........#..........#
==       ,  #s.........#..........# T
==       ,  #########.##..........#
==       ,d #c.....#...#..........#
==       ,  #......#...#..........#
==       ,  #......#..............#
==       ,  #......#...#..........#
==       ,  #.....s#...#.........s# T
==,,,,,,,,  ###.####...############
==       ,  #l....b#...#.l.l.K..s.#
==       ,  #......#...#..........#
==       ,  #..........#.........s#
==     w ,  #......#..............#
==       ,  #......#...#..........# T
==       ,  #.....b#...#.b.b...c..#
==      F,  ###.###################
==   T   ,     ,
==       ,,,,,,,   c
==         c
==        T      w   d";

const WHEEL_AT: IVec2 = IVec2::new(6, 3);
/// The two tiles of the engine, and the middle of them.
const ENGINE: [IVec2; 2] = [IVec2::new(15, 8), IVec2::new(16, 8)];
const ENGINE_AT: Vec2 = Vec2::new(16.0, 8.5);
/// The pit takes two by two tiles.
const PIT: [IVec2; 4] = [
    IVec2::new(28, 7),
    IVec2::new(29, 7),
    IVec2::new(28, 8),
    IVec2::new(29, 8),
];
pub const PIT_AT: Vec2 = Vec2::new(29.0, 8.0);
/// Where they climb out of it.
const OUT_OF_THE_PIT: IVec2 = IVec2::new(28, 9);
/// All of it with its outer walls.
const HOUSE: IRect = IRect {
    min: IVec2::new(12, 2),
    max: IVec2::new(34, 20),
};
const HALL: IRect = IRect {
    min: IVec2::new(24, 3),
    max: IVec2::new(33, 12),
};
/// They stand around it, with a way in between them. The first ones are always there.
const SLEEP_AT: [IVec2; 9] = [
    IVec2::new(29, 4),
    IVec2::new(32, 8),
    IVec2::new(28, 11),
    IVec2::new(32, 5),
    IVec2::new(31, 11),
    IVec2::new(26, 4),
    IVec2::new(33, 3),
    IVec2::new(17, 4),
    IVec2::new(30, 3),
];
/// What stands around in there: its picture, its middle, and the tiles that it takes.
const FURNITURE: [(Look, Vec2, &[(i32, i32)]); 14] = [
    (Look::CoatStand, Vec2::new(17.5, 14.5), &[(17, 14)]),
    (Look::Bench, Vec2::new(13.5, 18.0), &[(13, 17), (13, 18)]),
    (
        Look::GlassTank { broken: false },
        Vec2::new(13.5, 5.5),
        &[(13, 5)],
    ),
    (
        Look::GlassTank { broken: true },
        Vec2::new(15.5, 5.5),
        &[(15, 5)],
    ),
    (
        Look::GlassTank { broken: false },
        Vec2::new(18.5, 3.5),
        &[(18, 3)],
    ),
    (Look::Workbench, Vec2::new(19.5, 6.0), &[(19, 5), (19, 6)]),
    (Look::Drums, Vec2::new(18.5, 9.5), &[(18, 9)]),
    (Look::Drums, Vec2::new(22.5, 19.5), &[(22, 19)]),
    (Look::Drums, Vec2::new(33.5, 14.5), &[(33, 14)]),
    (Look::PalletStack, Vec2::new(29.5, 19.5), &[(29, 19)]),
    (Look::Trolley, Vec2::new(22.5, 14.5), &[(22, 14)]),
    (Look::ControlDesk, Vec2::new(28.0, 3.5), &[(27, 3), (28, 3)]),
    (Look::Drums, Vec2::new(24.5, 12.5), &[(24, 12)]),
    (Look::Drums, Vec2::new(33.5, 10.5), &[(33, 10)]),
];
/// The locker with the second find, for whoever searches the laboratory.
const LOCKER_AT: IVec2 = IVec2::new(16, 3);
/// Vents of the roof.
const VENTS: [IVec2; 5] = [
    IVec2::new(16, 9),
    IVec2::new(16, 17),
    IVec2::new(26, 6),
    IVec2::new(31, 9),
    IVec2::new(28, 16),
];
/// Where the lamps are, and how long after the engine each of them catches.
const LAMPS: [(IVec2, f32); 9] = [
    (IVec2::new(17, 10), 0.3),
    (IVec2::new(15, 16), 0.9),
    (IVec2::new(21, 17), 1.5),
    (IVec2::new(21, 13), 1.9),
    (IVec2::new(21, 9), 2.3),
    (IVec2::new(28, 16), 2.7),
    (IVec2::new(17, 4), 3.0),
    (IVec2::new(25, 10), 3.6),
    (IVec2::new(31, 4), 4.2),
];

/// Pieces of coal that the engine takes, and seconds from one to the next.
const TAKES_COAL: u8 = 4;
const COAL_EVERY: f32 = 0.4;
const WHEEL_SECONDS: f32 = 1.6;
const CORE_SECONDS: f32 = 2.4;
/// Seconds that a door holds against one of them. More of them are faster, up to three.
const HOLDS: f32 = 6.0;
const STEEL_HOLDS: f32 = 14.0;
/// From how close they beat on it, in tiles.
const BEATS_FROM: f32 = 1.35;
const BEATS_EVERY: f32 = 0.8;
/// Seconds after the core is out until the first of them turns round, and between two of them.
const FIRST_WAKES: f32 = 3.0;
const NEXT_WAKES: f32 = 1.3;
/// Seconds after which more of them come out of the pit.
const PIT_OPENS: f32 = 9.0;
/// How fast somebody walks who has the case in both hands.
const HAULS: f32 = 0.6;
/// Warmth that somebody can no longer hold: what each second beside the core takes, the most there
/// is, and how much of it comes back in a second far away from it.
const BURNS: f32 = 8.0;
const CASE_BURNS: f32 = 0.3;
const MOST_DOSE: f32 = 70.0;
const DOSE_HEALS: f32 = 0.14;
const IS_FELT: f32 = 6.0;
/// They come so much sooner to a train that has it.
pub const CORE_DRAWS: f32 = 0.6;
const BLUE: Vec3 = Vec3::new(0.25, 0.62, 1.0);
/// Seconds between two calls of the horn, and how long it goes on.
const ALARM_EVERY: f32 = 2.4;
const ALARM_LASTS: f32 = 26.0;
const LAMP: Vec3 = Vec3::new(0.86, 1.0, 0.84);
const ALARM: Vec3 = Vec3::new(1.0, 0.16, 0.08);

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Door {
    Gate,
    Engine,
    Corridor,
    Laboratory,
    Store,
    /// In front of the hall. It only opens with power.
    Hall,
}

impl Door {
    pub const ALL: [Door; 6] = [
        Door::Gate,
        Door::Engine,
        Door::Corridor,
        Door::Laboratory,
        Door::Store,
        Door::Hall,
    ];

    fn cell(self) -> IVec2 {
        match self {
            Door::Gate => IVec2::new(15, 20),
            Door::Engine => IVec2::new(15, 13),
            Door::Corridor => IVec2::new(19, 16),
            Door::Laboratory => IVec2::new(21, 7),
            Door::Store => IVec2::new(23, 17),
            Door::Hall => IVec2::new(23, 10),
        }
    }

    fn is_steel(self) -> bool {
        matches!(self, Door::Gate | Door::Hall)
    }

    fn look(self, is_open: bool) -> Look {
        Look::SteelDoor {
            along_x: matches!(self, Door::Gate | Door::Engine | Door::Laboratory),
            is_open,
            is_heavy: self.is_steel(),
        }
    }
}

/// What the hands can do something with in there.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Works {
    /// Of the gate. Somebody took it off and did not get far.
    Wheel,
    Door(Door),
    Engine,
    Core,
    /// The core in its case, wherever somebody has put it down.
    Case,
}

#[derive(Clone, Copy, PartialEq, Default, Debug)]
enum Power {
    #[default]
    Off,
    /// For so many seconds.
    On(f32),
    /// The core is out, and for so many seconds only what hangs over the doors still burns.
    Gone(f32),
}

#[derive(Clone, Copy, PartialEq, Default, Debug)]
enum Core {
    #[default]
    InThePit,
    /// By this player.
    Carried(usize),
    Lies(Vec2),
    Aboard,
}

#[derive(Clone, Copy, Default, Debug)]
struct Leaf {
    is_open: bool,
    /// Has been opened before.
    is_known: bool,
    is_broken: bool,
    strain: f32,
}

/// How far somebody has got in there.
#[derive(Clone, Default, Debug)]
pub struct Station {
    /// There is one in a round.
    is_passed: bool,
    has_wheel: bool,
    coal: u8,
    power: Power,
    core: Core,
    doors: [Leaf; Door::ALL.len()],
    has_opened_the_pit: bool,
}

impl Station {
    /// Whether it is one of the ways on, with so many stops behind.
    pub fn is_ahead(&self, trips: u32) -> bool {
        trips >= FROM_TRIP && !self.is_passed
    }

    fn door(&self, door: Door) -> Leaf {
        self.doors[door as usize]
    }
}

fn tile_of(cell: IVec2) -> Vec2 {
    (MAP_CORNER + cell).as_vec2() + 0.5
}

fn cell_at(tile: Vec2) -> IVec2 {
    tile.floor().as_ivec2() - MAP_CORNER
}

/// How near the core is, 0 to 1. Doors and walls do not count.
fn depth(tile: Vec2) -> f32 {
    let away = tile.distance(MAP_CORNER.as_vec2() + PIT_AT);
    (1.0 - away / 26.0).clamp(0.0, 1.0)
}

impl Run {
    /// It stays where whoever carried it fell.
    pub fn drop_the_core(&mut self, tile: Vec2) {
        if self.carries_the_core() {
            self.station.core = Core::Lies(tile);
        }
    }

    pub fn carries_the_core(&self) -> bool {
        self.station.core == Core::Carried(self.turn())
    }

    pub fn has_the_core(&self) -> bool {
        self.unpacked.contains(&Kind::Core)
            || self.belongings.iter().any(|it| it.kind == Kind::Core)
    }

    /// Whether it stands in this car and keeps it warm.
    pub fn is_warmed_by_the_core(&self, car: usize) -> bool {
        car < self.cars_open
            && self
                .belongings
                .iter()
                .any(|it| it.kind == Kind::Core && !it.is_lifted && it.car() == car)
    }

    pub fn haul(&self) -> f32 {
        if self.carries_the_core() { HAULS } else { 1.0 }
    }

    /// For trying it out: the next part of the way is done. Returns where that ends.
    pub fn skip_ahead(&mut self, ground: &mut Ground) -> Option<Vec2> {
        if self.journey != Journey::Docked(Stop::Station) {
            return None;
        }
        let mut pass = |station: &mut Station, doors: &[Door]| {
            for door in doors {
                let leaf = &mut station.doors[*door as usize];
                (leaf.is_open, leaf.is_known) = (true, true);
                open(ground, *door);
            }
        };
        let station = &mut self.station;
        let cell = match station.power {
            _ if !station.door(Door::Gate).is_open => {
                station.has_wheel = true;
                pass(station, &[Door::Gate]);
                IVec2::new(15, 18)
            }
            Power::Off => {
                station.power = Power::On(0.0);
                pass(station, &[Door::Engine, Door::Corridor]);
                IVec2::new(20, 16)
            }
            _ => {
                pass(station, &[Door::Hall]);
                IVec2::new(25, 10)
            }
        };
        Some(tile_of(cell))
    }

    fn is_at_the_core(&self) -> bool {
        self.station.core == Core::InThePit
    }

    fn coal_in_the_bag(&self) -> usize {
        let is_coal = |loot: &&Loot| **loot == Loot::Coal;
        self.me.bag.iter().filter(is_coal).count()
    }

    pub fn offers(&self, works: Works) -> bool {
        let station = &self.station;
        match works {
            Works::Wheel => !station.has_wheel,
            Works::Door(door) => !station.door(door).is_broken,
            Works::Engine => station.power == Power::Off,
            Works::Core => self.is_at_the_core(),
            Works::Case => matches!(station.core, Core::Lies(_)),
        }
    }
}

/// Warmth that the air in there gives each second, as long as the core is where it belongs.
pub fn warmth(run: &Run, ground: &Ground, tile: Vec2) -> Option<f32> {
    let is_inside = ground.stop == Some(Stop::Station)
        && run.is_at_the_core()
        && ground.indoors.contains(&tile.floor().as_ivec2())
        && cell_at(tile).x > 12;
    is_inside.then(|| 1.0 + 14.0 * depth(tile) * depth(tile))
}

pub fn prompt(works: Works, run: &Run) -> Prompt {
    let key = Button::Use;
    match works {
        Works::Wheel => Prompt::press(key, "Take the wheel"),
        Works::Door(door) => {
            let leaf = run.station.door(door);
            match door {
                _ if leaf.is_open => Prompt::press(key, "Shut the door"),
                Door::Gate if !run.station.has_wheel => Prompt::refused(key, "The wheel is gone"),
                Door::Gate if !leaf.is_known => Prompt::hold(key, "Turn the wheel"),
                Door::Hall if run.station.power == Power::Off => Prompt::refused(key, "No power"),
                _ => Prompt::press(key, "Open the door"),
            }
        }
        Works::Engine => match run.coal_in_the_bag() {
            0 => Prompt::refused(key, "It is cold. No coal in your bag"),
            coal => Prompt::hold(key, format!("Throw coal in ({coal} in your bag)")),
        },
        Works::Core => Prompt::hold(key, "Take it out"),
        Works::Case => Prompt::press(key, "Take it in both hands"),
    }
}

/// Part of the place that shows how far it has got.
#[derive(Component)]
pub struct Fitting(Works);

#[derive(Component)]
pub struct Lamp {
    after: f32,
}

#[derive(Component)]
pub struct CoreLight;

/// Covers the inside as long as one looks at it from outside.
#[derive(Component)]
pub struct Roof;

/// Stands in the warmth until it is gone.
#[derive(Component)]
pub struct Sleeps {
    after: f32,
}

/// The two sides of the house that one sees from outside. From inside they are cut away.
fn outer_wall(cell: IVec2) -> Option<Look> {
    let arms = match (cell.x == HOUSE.max.x, cell.y == HOUSE.max.y) {
        (true, true) => TO_LEFT | TO_BACK,
        (true, false) => TO_BACK | TO_FRONT,
        (false, true) => TO_LEFT | TO_RIGHT,
        _ => return None,
    };
    let is_window = (cell.x + cell.y) % 4 == 1 && arms != TO_LEFT | TO_BACK;
    Some(Look::Wall {
        ruin: Ruin::Station,
        arms,
        kind: if is_window {
            WallKind::Window
        } else {
            WallKind::Plain
        },
        worn: (noise(cell.x, cell.y) * 3.0) as u8,
    })
}

fn house() -> impl Iterator<Item = IVec2> {
    (HOUSE.min.x..=HOUSE.max.x)
        .flat_map(|x| (HOUSE.min.y..=HOUSE.max.y).map(move |y| IVec2::new(x, y)))
}

pub fn outer_walls() -> impl Iterator<Item = Look> {
    house().filter_map(outer_wall)
}

/// The roof is painted in pieces, so that what stands in front of one of them is not under another.
pub const ROOF: std::ops::Range<u8> = 0..30;
const ROOF_SIDE: i32 = 4;
const ROOF_HEIGHT: f32 = 51.0;

/// On the far side the roof can hide the player even though they are still in the snow.
pub fn behind_roof(run: &Run, tile: Vec2) -> bool {
    if run.journey != Journey::Docked(Stop::Station) {
        return false;
    }
    // The line from the feet to the viewer crosses both axes equally. At a corner it can
    // enter the wall and come out again before it reaches the height of the roof.
    let enters = ((MAP_CORNER + HOUSE.min).as_vec2() - tile).max_element();
    enters > 0.0
        && enters <= unproject(Vec2::ZERO, ROOF_HEIGHT).x
        && HOUSE.contains(cell_at(tile + Vec2::splat(enters)))
}

fn roof_corner(piece: u8) -> IVec2 {
    let columns = (HOUSE.width() + 1 + ROOF_SIDE - 1) / ROOF_SIDE;
    let piece = i32::from(piece);
    HOUSE.min + IVec2::new(piece % columns, piece / columns) * ROOF_SIDE
}

/// Snow, and over the hall wet sheets where it has melted.
pub fn paint_roof(piece: u8) -> (Image, Vec2) {
    let corner = roof_corner(piece);
    let size = (HOUSE.max + 1 - corner)
        .min(IVec2::splat(ROOF_SIDE))
        .as_vec2()
        * 16.0;
    let hall = HALL.as_rect().inflate(0.5);
    raster::ground(size.x, size.y, |x, y| {
        let at = corner.as_vec2() * 16.0 + Vec2::new(x, y);
        let tile = at / 16.0;
        let grit = noise(at.x as i32, at.y as i32);
        let from_hall = tile.distance(tile.clamp(hall.min, hall.max + 1.0));
        let ragged = clouds(at.x / 13.0, at.y / 13.0) * 3.4 + clouds(at.x / 4.0, at.y / 4.0) * 0.8;
        let snow = from_hall - 2.6 + ragged;
        let seam = at.x.rem_euclid(24.0) < 1.0 || at.y.rem_euclid(48.0) < 1.0;
        let drifts = clouds((at.x - at.y) / 40.0, (at.x + at.y) / 18.0);
        Some(match snow {
            0.5.. => tone(&SNOW, 1.7 + drifts * 1.5 + grit * 0.15),
            0.0.. => tone(&SOOT, 1.6 + drifts + grit * 0.4),
            _ if seam => tone(&STONE, 0.4),
            _ => tone(&STONE, 0.9 + drifts * 1.6 + grit * 0.25),
        })
    })
}

/// Everything that the map does not know. The tiles of the ground are where they are once the train
/// stands, and `offset` is how far that is away.
pub fn set_up(commands: &mut Commands, art: &Art, run: &mut Run, ground: &mut Ground, offset: f32) {
    run.station = Station {
        is_passed: true,
        ..default()
    };
    let shifted = |cell: Vec2| {
        let tile = MAP_CORNER.as_vec2() + cell + Vec2::Y * offset;
        Pos { tile, height: 0.0 }
    };
    let middle = |cell: IVec2| cell.as_vec2() + 0.5;
    let mut put = |works: Works, at: Vec2| {
        let part = (
            AtStop,
            Fitting(works),
            Action::Works(works),
            Layer::NearSide,
        );
        commands.spawn((part, shifted(at), art.sprite(look(works, &run.station))));
    };
    put(Works::Wheel, middle(WHEEL_AT));
    put(Works::Engine, ENGINE_AT);
    put(Works::Core, PIT_AT);
    put(Works::Case, PIT_AT);
    for door in Door::ALL {
        put(Works::Door(door), middle(door.cell()));
        shut(ground, door);
    }
    for cell in ENGINE.into_iter().chain(PIT) {
        ground.outside_blocked.insert(MAP_CORNER + cell);
    }
    for (look, at, tiles) in FURNITURE {
        commands.spawn((AtStop, shifted(at), Layer::NearSide, art.sprite(look)));
        let tiles = tiles.iter().map(|&(x, y)| MAP_CORNER + IVec2::new(x, y));
        ground.outside_blocked.extend(tiles);
    }
    let cell = MAP_CORNER + LOCKER_AT;
    ground.outside_blocked.insert(cell);
    commands.spawn((
        AtStop,
        shifted(middle(LOCKER_AT)),
        Layer::NearSide,
        art.sprite(Look::Locker),
        Rich {
            kind: RichKind::Locker,
            left: 2.0,
            taken: 0.0,
            yields: vec![Loot::Flare, Loot::Made(Recipe::Counter)],
            cell: Some(cell),
        },
    ));
    let gate = Door::Gate.cell();
    for cell in house() {
        if let Some(wall) = outer_wall(cell).filter(|_| cell != gate) {
            let cover = (AtStop, Roof, shifted(middle(cell)), Layer::NearSide);
            commands.spawn((cover, Nudge(0.4), art.sprite(wall)));
        }
    }
    let mut on_top = |at: Vec2, nudge: f32, look: Look| {
        let at = Pos {
            height: ROOF_HEIGHT,
            ..shifted(at)
        };
        let cover = (AtStop, Roof, at, Layer::NearSide, Nudge(nudge));
        commands.spawn((cover, art.sprite(look)));
    };
    for piece in ROOF {
        // In front of everything that lies under it.
        let corner = roof_corner(piece).as_vec2();
        on_top(corner, 2.0 * ROOF_SIDE as f32 + 0.5, Look::RoofPiece(piece));
    }
    for vent in VENTS {
        on_top(middle(vent), 9.0, Look::Vent);
    }
    for (cell, after) in LAMPS {
        commands.spawn((
            AtStop,
            Lamp { after },
            // Over the heads, not in the faces.
            Pos {
                height: 16.0,
                ..shifted(middle(cell))
            },
            Layer::NearSide,
            Nudge(1.0),
            art.sprite(Look::HangingLamp),
            Soft,
            Glow {
                color: LAMP,
                radius: 125.0,
                power: 0.0,
                flicker: 0.05,
                lift: 24.0,
                in_train: false,
                halo: None,
            },
        ));
    }
    commands.spawn((
        AtStop,
        CoreLight,
        shifted(PIT_AT + Vec2::splat(0.4)),
        Layer::NearSide,
        Visibility::default(),
        Glow {
            color: BLUE,
            radius: 230.0,
            power: 1.7,
            flicker: 0.04,
            lift: 26.0,
            in_train: false,
            halo: Some(Halo {
                radius: 46.0,
                power: 0.6,
                lift: 26.0,
            }),
        },
    ));
    let hard = hardship(run.trips) as usize;
    let count = run.for_two(4 + hard as u32) as usize;
    for (index, cell) in SLEEP_AT.into_iter().take(count).enumerate() {
        let tile = shifted(middle(cell)).tile;
        let mut other = new_stranger(Breed::Walker, false).wait();
        other.facing = (PIT_AT - middle(cell)).normalize_or(Vec2::Y);
        let entity = spawn_stranger(commands, art, tile, 0.0, other);
        let after = FIRST_WAKES + index as f32 * NEXT_WAKES;
        commands.entity(entity).insert((AtStop, Sleeps { after }));
    }
}

fn shut(ground: &mut Ground, door: Door) {
    let cell = MAP_CORNER + door.cell();
    ground.outside_blocked.insert(cell);
    ground.cover.insert(cell);
    ground.doors.insert(cell);
}

fn open(ground: &mut Ground, door: Door) {
    let cell = MAP_CORNER + door.cell();
    ground.unblock(cell);
    ground.doors.remove(&cell);
}

fn look(works: Works, station: &Station) -> Look {
    match works {
        Works::Wheel => Look::DoorWheel {
            taken: station.has_wheel,
        },
        Works::Door(door) => {
            let leaf = station.door(door);
            door.look(leaf.is_open || leaf.is_broken)
        }
        Works::Engine => Look::CoalEngine {
            runs: matches!(station.power, Power::On(_)),
        },
        Works::Core => Look::Pit {
            full: station.core == Core::InThePit,
        },
        Works::Case => Look::CoreCase,
    }
}

/// What the hands do to all of it.
pub fn work(
    mut commands: Commands,
    art: Res<Art>,
    time: Res<Time>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    mut ground: ResMut<Ground>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &Pos, &mut Target)>,
    people: Query<&Pos, (Or<(With<Player>, With<Stranger>)>, Allow<Away>)>,
) {
    let (mut player, pos, mut target) = player.into_inner();
    let Some(Action::Works(works)) = target.action else {
        return;
    };
    if menu.is_open() || player.dazed > 0.0 || !run.is_docked() || !run.offers(works) {
        return;
    }
    let key = controls.of(Button::Use);
    let prompt = prompt(works, &run);
    if key.just && prompt.is_refused {
        cues.write(by(Cue::MenuRefuse));
    }
    if !key.held || prompt.is_refused || !key.just && !prompt.is_held {
        target.held = 0.0;
        return;
    }
    let seconds = match works {
        Works::Door(_) => WHEEL_SECONDS,
        Works::Core => CORE_SECONDS,
        _ => COAL_EVERY,
    };
    player.reach = 0.2;
    player.busy = true;
    if prompt.is_held {
        // A key that is still down from something else does not begin anything.
        if !key.just && target.held == 0.0 {
            return;
        }
        let before = target.held;
        target.held_by = Some(Button::Use);
        target.held += time.delta_secs() / seconds;
        let creaks = |share: f32| (share * 3.0).floor();
        if works != Works::Engine && creaks(before) != creaks(target.held) {
            cues.write(By(Cue::WheelTurns, 0.7 + 0.15 * target.held));
            effects.jolt(1.0);
        }
        if target.held < 1.0 {
            return;
        }
        // The next piece of coal follows as long as the button stays down.
        target.held = match works {
            Works::Engine => 0.001,
            _ => 0.0,
        };
    }
    let at = Pos {
        tile: target.at,
        height: 0.0,
    };
    let dust = Color::srgb(0.6, 0.62, 0.6);
    match works {
        Works::Wheel => {
            run.station.has_wheel = true;
            cues.write(by(Cue::Found));
            say.write(Say::new("The wheel of a door. He held on to it."));
        }
        Works::Door(door) => {
            let leaf = &mut run.station.doors[door as usize];
            if leaf.is_open {
                let middle = tile_of(door.cell());
                let is_free = |at: &Pos| (at.tile - middle).abs().max_element() > 0.78;
                if !people.iter().all(is_free) {
                    cues.write(by(Cue::MenuRefuse));
                    return;
                }
                leaf.is_open = false;
                shut(&mut ground, door);
            } else {
                let is_new = !std::mem::replace(&mut leaf.is_known, true);
                leaf.is_open = true;
                open(&mut ground, door);
                if is_new && door == Door::Gate {
                    say.write(Say::new("Warm air. Nobody has heated in here for years."));
                }
            }
            effects.jolt(if door.is_steel() { 4.0 } else { 2.0 });
            let pitch = if door.is_steel() { 0.7 } else { 1.0 };
            cues.write(By(Cue::DoorGives, pitch));
            spray(&mut commands, &art, at, Layer::NearSide, dust, 8);
        }
        Works::Engine => {
            let coal = run.me.bag.iter().position(|loot| *loot == Loot::Coal);
            let Some(index) = coal else { return };
            run.me.bag.remove(index);
            run.station.coal += 1;
            let coal = run.station.coal;
            cues.write(By(Cue::Stoked, 0.9 + 0.08 * f32::from(coal)));
            let sparks = Color::srgb(1.6, 0.8, 0.3);
            spray(&mut commands, &art, at, Layer::NearSide, sparks, 8);
            effects.jolt(1.5);
            if coal >= TAKES_COAL {
                target.held = 0.0;
                run.station.power = Power::On(0.0);
                cues.write(by(Cue::FireFlares));
                cues.write(by(Cue::Boom));
                effects.jolt(6.0);
            }
        }
        Works::Core => {
            run.station.core = Core::Carried(run.turn());
            run.station.power = Power::Gone(0.0);
            cues.write(by(Cue::PowerDies));
            effects.jolt(9.0);
            effects.freeze(6);
            ring(
                &mut commands,
                &art,
                at,
                Layer::NearSide,
                Color::srgb(0.5, 0.8, 1.6),
                3.2,
            );
            say.write(Say::new("It gets cold. They feel it too."));
        }
        Works::Case => {
            let is_near = at.tile.distance(pos.tile) < 2.6;
            if is_near {
                run.station.core = Core::Carried(run.turn());
                cues.write(by(Cue::PickUp));
            }
        }
    }
}

/// Both hands are full. Whoever wants to use them for something else puts it down first, and with it in
/// their hands they climb aboard and look for a place.
pub fn carry(
    mut controls: ResMut<Controls>,
    mut run: ResMut<Run>,
    ground: Res<Ground>,
    mut banner: ResMut<Banner>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &Pos, &Target)>,
) {
    if !run.carries_the_core() {
        return;
    }
    let (mut player, pos, target) = player.into_inner();
    if player.aboard {
        run.station.core = Core::Aboard;
        run.unpacked.push(Kind::Core);
        player.placing = Some(Placing::new(What::Unpacked(Kind::Core)));
        cues.write(by(Cue::Found));
        banner.show("The core", Kind::Core.make().about);
        return;
    }
    let wants = |button: Button| controls.of(button).just;
    let works = wants(Button::Use) && target.action == Some(Action::Rich);
    let puts_down = wants(Button::Hit) || wants(Button::Fire) || works;
    if puts_down || run.me.fallen.is_some() {
        let ahead = pos.tile + player.facing * 0.7;
        let is_open = ground.is_open(ahead.floor().as_ivec2(), false);
        run.station.core = Core::Lies(if is_open { ahead } else { pos.tile });
        cues.write(by(Cue::Drop));
    }
    player.is_breaking = false;
    for button in [Button::Hit, Button::Fire, Button::Flare] {
        controls.spend(button);
    }
}

/// The counter from the laboratory ticks at home too, beside whatever is there and should not be.
fn ticks_aboard(run: &Run, tile: Vec2) -> f32 {
    const HEARS: f32 = 7.0;
    let Some(haunt) = run.haunt().filter(|_| run.has_made(Recipe::Counter)) else {
        return 0.0;
    };
    let there = run.hiding_place(haunt).as_vec2() + 0.5;
    let near = (1.0 - there.distance(tile) / HEARS).max(0.0);
    0.5 * near * near
}

/// How fast it ticks and burns at a place, 0 to 1 each.
fn rays(run: &Run, ground: &Ground, tile: Vec2) -> (f32, f32) {
    if ground.stop != Some(Stop::Station) {
        return (0.0, 0.0);
    }
    if run.carries_the_core() {
        return (0.12, CASE_BURNS / BURNS);
    }
    let is_inside = ground.indoors.contains(&tile.floor().as_ivec2()) && cell_at(tile).x > 12;
    if !run.is_at_the_core() || !is_inside {
        return (0.0, 0.0);
    }
    let near = depth(tile);
    let burns = match HALL.contains(cell_at(tile)) {
        true => 0.12 + 0.88 * ((near - 0.65) / 0.3).clamp(0.0, 1.0),
        false => 0.0,
    };
    (0.02 + near * near * near, burns)
}

/// The harm that no fire heals: whoever has it cannot hold as much warmth, and only time helps. One
/// hears it long before.
pub fn feel(
    time: Res<Time>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&Player, &Pos)>,
    // Seconds until the next tick, and how many there have been.
    mut next: Local<(f32, i32)>,
) {
    let dt = time.delta_secs().min(0.05);
    let (player, pos) = *player;
    let (ticks, burns) = match player.aboard {
        true => (ticks_aboard(&run, pos.tile), 0.0),
        false => rays(&run, &ground, pos.tile),
    };
    if ticks > 0.0 {
        next.0 -= dt * 24.0 * ticks;
        if next.0 <= 0.0 {
            let dice = noise(next.1, 7 + run.turn() as i32);
            *next = (0.25 + 1.5 * dice, next.1.wrapping_add(1));
            cues.write(By(Cue::Counts, 0.94 + 0.12 * dice));
        }
    }
    let before = run.me.dose;
    if burns > 0.0 && !run.tries.is_unhurt {
        run.me.dose = (before + BURNS * burns * dt).min(MOST_DOSE);
    } else {
        run.me.dose = (before - DOSE_HEALS * dt).max(0.0);
    }
    run.me.warmth = run.me.warmth.min(run.max_warmth());
    if before < IS_FELT && run.me.dose >= IS_FELT {
        say.write(Say::new(
            "You taste iron. This is not the warmth of a fire.",
        ));
    }
}

/// What goes on in there by itself: the lamps, the doors that hold or do not, and those who wake.
pub fn live(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut ground: ResMut<Ground>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    mut sleepers: Query<(&mut Stranger, &Pos, Option<&Sleeps>)>,
) {
    if run.journey != Journey::Docked(Stop::Station) {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let mut at_doors = [0; Door::ALL.len()];
    for (other, at, _) in &sleepers {
        if other.aboard || !other.is_hunting() {
            continue;
        }
        for door in Door::ALL {
            if at.tile.distance(tile_of(door.cell())) < BEATS_FROM {
                at_doors[door as usize] += 1;
            }
        }
    }
    for (door, count) in Door::ALL.into_iter().zip(at_doors) {
        let leaf = &mut run.station.doors[door as usize];
        if leaf.is_open || leaf.is_broken || count == 0 {
            continue;
        }
        let tile = tile_of(door.cell());
        let before = leaf.strain;
        leaf.strain += dt * (count.min(3) as f32 * 0.5 + 0.5);
        let blows = |strain: f32| (strain / BEATS_EVERY) as u32;
        if blows(before) != blows(leaf.strain) {
            effects.jolt(1.5);
            cues.write(CueAt {
                cue: Cue::Knocks,
                tile,
            });
        }
        let holds = if door.is_steel() { STEEL_HOLDS } else { HOLDS };
        if leaf.strain >= holds {
            leaf.is_broken = true;
            open(&mut ground, door);
            effects.jolt(6.0);
            cues.write(CueAt {
                cue: Cue::DoorGives,
                tile,
            });
            let iron = Color::srgb(0.4, 0.45, 0.45);
            let at = Pos { tile, height: 0.0 };
            chunks(&mut commands, &art, at, Layer::NearSide, iron, 12);
        }
    }
    let (before, now) = match &mut run.station.power {
        Power::Off => return,
        Power::On(seconds) | Power::Gone(seconds) => {
            let before = *seconds;
            *seconds += dt;
            (before, *seconds)
        }
    };
    let passes = |at: f32| before < at && now >= at;
    if matches!(run.station.power, Power::On(_)) {
        for (cell, after) in LAMPS {
            if passes(after) {
                cues.write(CueAt {
                    cue: Cue::LampsCatch,
                    tile: tile_of(cell),
                });
            }
        }
        return;
    }
    let calls = |seconds: f32| ((seconds - 0.8) / ALARM_EVERY).ceil();
    if calls(before) != calls(now) && now < ALARM_LASTS {
        cues.write(CueAt {
            cue: Cue::Alarm,
            tile: tile_of(Door::Hall.cell()),
        });
    }
    for (mut other, at, sleeps) in &mut sleepers {
        if !sleeps.is_some_and(|sleeps| passes(sleeps.after)) || !other.can_be_hurt() {
            continue;
        }
        other.wake();
        // They follow the warmth, also into the train.
        other.come_in();
        cues.write(CueAt {
            cue: Cue::Roars,
            tile: at.tile,
        });
    }
    if now >= PIT_OPENS && !run.station.has_opened_the_pit {
        run.station.has_opened_the_pit = true;
        say.write(Say::new("Something climbs out of the pit."));
        let count = run.for_two(2 + hardship(run.trips) / 2).min(6);
        for index in 0..count {
            let tile = tile_of(OUT_OF_THE_PIT) + Vec2::X * (index % 3) as f32 * 0.5;
            let other = new_stranger(Breed::Crawler, false).visits(Visit::Comes);
            let entity = spawn_stranger(&mut commands, &art, tile, 0.0, other);
            commands.entity(entity).insert(AtStop);
        }
    }
}

/// The case is where the hands are that carry it.
pub fn place_case(
    run: Res<Run>,
    players: Query<(&Player, &Pos)>,
    mut case: Query<(&Fitting, &mut Pos), Without<Player>>,
) {
    for (_, mut at) in case.iter_mut().filter(|(it, _)| it.0 == Works::Case) {
        match run.station.core {
            Core::Lies(tile) => *at = Pos { tile, height: 0.0 },
            Core::Carried(who) => {
                let Some((player, pos)) = players.iter().find(|(it, _)| it.who == who) else {
                    continue;
                };
                *at = Pos {
                    tile: pos.tile + player.facing * 0.42,
                    height: Side::Snow.floor() + pos.height + 11.0,
                };
            }
            Core::InThePit | Core::Aboard => {}
        }
    }
}

pub fn show(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    run: Res<Run>,
    own: Res<Own>,
    ground: Res<Ground>,
    motion: Res<Motion>,
    mut mood: ResMut<Mood>,
    mut covers: Query<
        (&Pos, &mut Visibility, Has<Roof>, Has<Lamp>),
        (
            With<AtStop>,
            Or<(With<Roof>, With<Lamp>, With<Stranger>)>,
            Without<Fitting>,
        ),
    >,
    mut next_puff: Local<f32>,
    mut fittings: Query<(&Fitting, &mut Sprite, &mut Anchor, &mut Visibility)>,
    mut lamps: Query<(&Lamp, &mut Glow), Without<CoreLight>>,
    mut core: Query<&mut Glow, With<CoreLight>>,
) {
    let station = &run.station;
    let is_there = run.journey == Journey::Docked(Stop::Station);
    let is_inside = is_there && !own.player.aboard && HOUSE.contains(cell_at(own.tile));
    // Under its roof there is no day.
    let step = 2.5 * time.delta_secs();
    let is_dark = is_inside || is_in_the_pit(&own, &ground);
    let roofed = if is_dark { 1.0 } else { 0.0 };
    mood.roofed += (roofed - mood.roofed).clamp(-step, step);
    // Lamps and even the heads of the sleepers stand higher than the roof.
    if ground.stop == Some(Stop::Station) {
        for (at, mut visibility, is_roof, is_lamp) in &mut covers {
            let under = is_lamp || HOUSE.contains(cell_at(at.tile - Vec2::Y * motion.stop_offset));
            let visible = if is_roof {
                !is_inside
            } else {
                is_inside || !under
            };
            visibility.set_if_neq(if visible {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
    *next_puff -= time.delta_secs();
    if is_there && !is_inside && station.core == Core::InThePit && *next_puff <= 0.0 {
        *next_puff = 0.22;
        steam_off_the_roof(&mut commands, &art, time.elapsed_secs());
    }
    for (fitting, mut sprite, mut anchor, mut visibility) in &mut fittings {
        let is_there = match fitting.0 {
            Works::Case => matches!(station.core, Core::Carried(_) | Core::Lies(_)),
            _ => true,
        };
        visibility.set_if_neq(match is_there {
            true => Visibility::Inherited,
            false => Visibility::Hidden,
        });
        art.repaint(
            look(fitting.0, station),
            Color::WHITE,
            &mut sprite,
            &mut anchor,
        );
    }
    let seconds = time.elapsed_secs();
    for (lamp, mut glow) in &mut lamps {
        // The roof keeps it in.
        (glow.color, glow.power) = match station.power {
            _ if !is_inside => (LAMP, 0.0),
            Power::Off => (LAMP, 0.0),
            // They stutter before they catch.
            Power::On(since) if since < lamp.after => (LAMP, 0.0),
            Power::On(since) if since < lamp.after + 0.5 => {
                let is_on = (seconds * 37.0 + lamp.after).sin() > 0.0;
                (LAMP, if is_on { 0.7 } else { 0.1 })
            }
            Power::On(_) => (LAMP, 0.7),
            Power::Gone(since) if since < 0.7 => (ALARM, 0.0),
            Power::Gone(_) => (ALARM, 0.45 + 0.35 * (seconds * 5.0).sin()),
        };
    }
    for mut glow in &mut core {
        let is_there = is_inside && station.core == Core::InThePit;
        glow.power = if is_there { 1.7 } else { 0.0 };
        if let Some(halo) = &mut glow.halo {
            halo.power = if is_there { 0.6 } else { 0.0 };
        }
    }
}

/// The hall breathes through its vents.
fn steam_off_the_roof(commands: &mut Commands, art: &Art, seconds: f32) {
    const RISES_FOR: f32 = 3.2;
    let turn = (seconds * 4.5) as usize;
    let vent = VENTS[2 + turn % 2];
    let (sprite, anchor) = art.sprite(Look::Puff((turn % 3) as u8));
    commands.spawn((
        crate::InRun,
        AtStop,
        sprite,
        anchor,
        Particle {
            drift: Vec2::new(0.35, -0.15),
            rise: 19.0,
            gravity: 2.0,
            left: RISES_FOR,
        },
        Cloud {
            seconds: RISES_FOR,
            from: Vec2::new(10.0, 7.0),
            to: Vec2::new(46.0, 32.0),
            alpha: 0.55,
        },
        Pos {
            tile: tile_of(vent),
            height: ROOF_HEIGHT + 13.0,
        },
        Layer::NearSide,
        Nudge(9.0),
    ));
}
