//! The places the train can stop at. Each map lies along the near side of the train, with the first
//! column at x = 4 and the first row at y = -5.

use crate::dice::Dice;
use std::sync::LazyLock;

pub mod arenas;
pub mod city;
pub mod districts;
pub mod fronts;
pub mod glaze;
mod grain;
pub use grain::Grain;
pub mod ice;
pub mod institute;
mod sidings;

use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};

use crate::{
    art::{
        Art, BANKS, BUS_HALF, Frozen, Look, PLANTS, Ruin, TO_BACK, TO_FRONT, TO_LEFT, TO_RIGHT,
        TRAM_HALF, TREES, WallKind,
        institute::{Piece, Vat, floor as clean_floor, painted_pad},
        monuments::Street,
        palette::*,
        raster::{self, DIGITS, Model, Seen, Texture, plain, textured, tone},
    },
    country::{crowd, hardship, sift},
    flare::light_flare,
    ground::{Side, within_reach},
    iso::{Layer, Nudge, Pos, project},
    lamps::Soft,
    learn::{Perk, Recipe},
    loot::{Chance, Drop, Rich, RichKind, drop_loot, lay_down, truck_tiles},
    lying_fire,
    player::Player,
    run::{Loot, RouteRule, Run},
    sky::daylight,
    spots, station,
    strangers::{Breed, Stranger, new_stranger, spawn_stranger, spend},
    things::{self, Thing, coal_bridge, lit_window, numbered_block, portal},
    train::{CAR_LENGTH, CARS, DOOR_HALF, DOOR_Y, FOUND, Kind, car_start, side_door},
    view::Glow,
};

pub const MAP_CORNER: IVec2 = IVec2::new(4, -5);
/// The platform runs to the last car, even where the stop itself is shorter.
pub const PLATFORM: IRect = IRect {
    min: MAP_CORNER,
    max: IVec2::new(
        MAP_CORNER.x + 1,
        (car_start(CARS - 1) + CAR_LENGTH) as i32 - 1,
    ),
};
const PLATFORM_LENGTH: i32 = PLATFORM.max.y + 1 - MAP_CORNER.y;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Stop {
    Halt,
    Post,
    ColdStore,
    Yard,
    Timber,
    Signals,
    Lake,
    Express,
    Village,
    Glasshouse,
    Camp,
    Pit,
    /// On no map, once in a round.
    Station,
    /// Optional hand-drawn branches. They are never dealt as ordinary routes.
    Foundry,
    Sawmill,
    Observatory,
    Breakwater,
    Flooded,
    // The city.
    Boulevard,
    TowerBlock,
    Parking,
    Skyline,
    // The ice desert.
    IceShelf,
    Caravan,
    DrillCamp,
    Crevasse,
    // The research facilities.
    Laboratory,
    Array,
    Ward,
    Vault,
}

/// What the country around a stop is like, and the ride to it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Land {
    Woods,
    Works,
    Waste,
    /// Streets between towers.
    City,
    /// An ice desert.
    Ice,
    /// Research facilities.
    Institute,
}

impl Land {
    pub const ALL: [Land; 6] = [
        Land::Woods,
        Land::Works,
        Land::Waste,
        Land::City,
        Land::Ice,
        Land::Institute,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Land::Woods => "Woods",
            Land::Works => "Works",
            Land::Waste => "Waste",
            Land::City => "City",
            Land::Ice => "Ice desert",
            Land::Institute => "Institute",
        }
    }

    pub fn cold_factor(self) -> f32 {
        match self {
            Land::Woods => 0.9,
            Land::Works | Land::City | Land::Institute => 1.0,
            // Keep the open country harsher without hitting the global cap before
            // the normal hardship curve has had a chance to rise.
            Land::Waste | Land::Ice => 1.05,
        }
    }
}

impl Stop {
    /// Every authored map, including optional hand-drawn branches.
    pub const ALL: [Stop; 30] = [
        Stop::Halt,
        Stop::Post,
        Stop::ColdStore,
        Stop::Yard,
        Stop::Timber,
        Stop::Signals,
        Stop::Lake,
        Stop::Express,
        Stop::Village,
        Stop::Glasshouse,
        Stop::Camp,
        Stop::Pit,
        Stop::Station,
        Stop::Foundry,
        Stop::Sawmill,
        Stop::Observatory,
        Stop::Breakwater,
        Stop::Flooded,
        Stop::Boulevard,
        Stop::TowerBlock,
        Stop::Parking,
        Stop::IceShelf,
        Stop::Caravan,
        Stop::DrillCamp,
        Stop::Laboratory,
        Stop::Array,
        Stop::Ward,
        Stop::Skyline,
        Stop::Crevasse,
        Stop::Vault,
    ];

    /// Stops that can appear in the normal two-way route deal.
    pub const ROUTE: [Stop; 22] = [
        Stop::Halt,
        Stop::Post,
        Stop::ColdStore,
        Stop::Yard,
        Stop::Timber,
        Stop::Signals,
        Stop::Lake,
        Stop::Express,
        Stop::Village,
        Stop::Glasshouse,
        Stop::Camp,
        Stop::Pit,
        Stop::Station,
        Stop::Boulevard,
        Stop::TowerBlock,
        Stop::Parking,
        Stop::IceShelf,
        Stop::Caravan,
        Stop::DrillCamp,
        Stop::Laboratory,
        Stop::Array,
        Stop::Ward,
    ];

    pub fn is_siding(self) -> bool {
        matches!(
            self,
            Stop::Foundry
                | Stop::Sawmill
                | Stop::Observatory
                | Stop::Breakwater
                | Stop::Flooded
                | Stop::Skyline
                | Stop::Crevasse
                | Stop::Vault
        )
    }

    /// Its name, and what people say about it.
    fn words(self) -> (&'static str, &'static str) {
        match self {
            Stop::Halt => ("Halt 14", "A coal shed behind the platform."),
            Stop::Post => ("Weather post", "Two huts. The crew left everything."),
            Stop::ColdStore => ("Cold store", "A big warehouse. A long way back."),
            Stop::Yard => ("Breaker's yard", "Dead trucks. They come apart in pieces."),
            Stop::Timber => ("Timber camp", "Trees, a hut, and not much else."),
            Stop::Signals => ("Signal box", "In a cutting without sun. The lamps are out."),
            Stop::Lake => ("Frozen lake", "A ship in the ice. Go light."),
            Stop::Express => ("Dead express", "All seats are taken. Be quiet."),
            Stop::Village => (
                "Pitchwood",
                "Start the log winch. Get clear before they come.",
            ),
            Stop::Glasshouse => ("Glasshouse", "Glass, and green behind it."),
            Stop::Camp => ("Camp 12", "The lamp on the tower still turns."),
            Stop::Pit => (
                "Pit 4",
                "Set the points for coal or an ice drill. Steam wakes the miners.",
            ),
            Stop::Station => (
                "Nuclear facility",
                "A buried reactor. The snow on its roof has melted.",
            ),
            Stop::Foundry => (
                "Foundry line",
                "A line through the casting yard. Keep quiet to open the armoury.",
            ),
            Stop::Sawmill => (
                "Sawmill line",
                "Trees close around a cutting floor. Cover makes the attacker hesitate.",
            ),
            Stop::Observatory => (
                "Observatory line",
                "Instruments watch the open waste. Huts shelter you from each gust.",
            ),
            Stop::Breakwater => (
                "Breakwater line",
                "Barges lie frozen beyond the shore. Lead the brute onto thin ice.",
            ),
            Stop::Flooded => (
                "Flooded station",
                "A station under black water. Reroute the pumps before it rises.",
            ),
            Stop::Boulevard => (
                "Boulevard",
                "Shops without lights. The doors in front are loud.",
            ),
            Stop::TowerBlock => (
                "Tower block",
                "Forty floors. Somebody listens on the lowest.",
            ),
            Stop::Parking => (
                "Parking deck",
                "Dead cars in rows. Taking one apart is loud.",
            ),
            Stop::Skyline => (
                "Skyline line",
                "The tallest tower still has light. Somebody is home.",
            ),
            Stop::IceShelf => ("Ice shelf", "Ice to the horizon."),
            Stop::Caravan => ("Lost caravan", "Sledges in a row. Nobody unloaded them."),
            Stop::DrillCamp => (
                "Drill camp",
                "Four huts. Nothing gets through their floors.",
            ),
            Stop::Crevasse => (
                "Crevasse line",
                "The ice has opened, and something came out.",
            ),
            Stop::Laboratory => ("Laboratory", "White halls. The doors still ask for a card."),
            Stop::Array => ("Listening array", "Dishes that all point at the same spot."),
            Stop::Ward => ("Quarantine ward", "The cells were locked from the outside."),
            Stop::Vault => ("Specimen vault", "One of the tanks is empty."),
        }
    }

    /// Its map, the walls on it, the land around it, the hours that the train takes to get there, how
    /// much the wind adds to the cold once the land gets hard, and how much coal, wood and scrap there
    /// is, 1 to 4.
    fn facts(self) -> (&'static str, Ruin, Land, f32, f32, [u8; 3]) {
        use Land::{City, Ice, Institute, Waste, Woods, Works};
        match self {
            Stop::Halt => (HALT, Ruin::Brick, Works, 1.5, 0.0, [3, 2, 1]),
            Stop::Post => (POST, Ruin::Sheet, Waste, 2.0, 0.3, [1, 2, 2]),
            Stop::ColdStore => (COLD_STORE, Ruin::Concrete, Works, 2.5, 0.2, [3, 1, 3]),
            Stop::Yard => (YARD, Ruin::Brick, Works, 2.0, 0.0, [2, 1, 4]),
            Stop::Timber => (TIMBER, Ruin::Sheet, Woods, 1.5, 0.1, [1, 4, 1]),
            Stop::Signals => (SIGNALS, Ruin::Brick, Works, 2.0, 0.0, [3, 2, 3]),
            Stop::Lake => (LAKE, Ruin::Hull, Woods, 2.5, 0.2, [3, 2, 3]),
            Stop::Express => (EXPRESS, Ruin::Coach, Waste, 1.5, 0.0, [4, 2, 2]),
            Stop::Village => (VILLAGE, Ruin::Log, Woods, 2.0, 0.1, [3, 3, 3]),
            Stop::Glasshouse => (GLASSHOUSE, Ruin::Glass, Woods, 2.0, 0.1, [1, 3, 2]),
            Stop::Camp => (CAMP, Ruin::Sheet, Waste, 2.5, 0.3, [2, 2, 3]),
            Stop::Pit => (PIT, Ruin::Gallery, Works, 1.5, 0.0, [3, 1, 2]),
            Stop::Station => (station::MAP, Ruin::Station, Works, 2.5, 0.3, [2, 1, 3]),
            Stop::Foundry => (sidings::FOUNDRY, Ruin::Brick, Works, 2.5, 0.0, [2, 2, 4]),
            Stop::Sawmill => (sidings::SAWMILL, Ruin::Log, Woods, 2.0, 0.1, [4, 3, 2]),
            Stop::Observatory => (
                sidings::OBSERVATORY,
                Ruin::Sheet,
                Waste,
                2.5,
                0.4,
                [2, 4, 3],
            ),
            Stop::Breakwater => (sidings::BREAKWATER, Ruin::Hull, Woods, 2.5, 0.2, [3, 2, 4]),
            Stop::Flooded => (sidings::FLOODED, Ruin::Station, Works, 2.5, 0.2, [3, 3, 3]),
            Stop::Boulevard => (city::BOULEVARD, Ruin::Shop, City, 2.0, 0.0, [2, 2, 3]),
            Stop::TowerBlock => (city::TOWER_BLOCK, Ruin::Shop, City, 2.0, 0.0, [2, 2, 4]),
            Stop::Parking => (city::PARKING, Ruin::Shop, City, 1.5, 0.0, [1, 2, 4]),
            Stop::Skyline => (city::SKYLINE, Ruin::Shop, City, 2.5, 0.0, [2, 2, 4]),
            Stop::IceShelf => (ice::ICE_SHELF, Ruin::Sheet, Ice, 2.5, 0.3, [2, 1, 2]),
            Stop::Caravan => (ice::CARAVAN, Ruin::Sheet, Ice, 2.0, 0.3, [2, 4, 2]),
            Stop::DrillCamp => (ice::DRILL_CAMP, Ruin::Sheet, Ice, 2.0, 0.3, [3, 2, 3]),
            Stop::Crevasse => (ice::CREVASSE, Ruin::Sheet, Ice, 2.5, 0.3, [4, 2, 2]),
            Stop::Laboratory => (
                institute::LABORATORY,
                Ruin::Institute,
                Institute,
                2.0,
                0.1,
                [1, 2, 3],
            ),
            Stop::Array => (
                institute::ARRAY,
                Ruin::Institute,
                Institute,
                2.5,
                0.2,
                [1, 2, 4],
            ),
            Stop::Ward => (
                institute::WARD,
                Ruin::Institute,
                Institute,
                2.0,
                0.1,
                [2, 2, 3],
            ),
            Stop::Vault => (
                institute::VAULT,
                Ruin::Institute,
                Institute,
                2.5,
                0.1,
                [2, 2, 4],
            ),
        }
    }

    pub fn name(self) -> &'static str {
        self.words().0
    }

    pub fn about(self) -> &'static str {
        self.words().1
    }

    /// A short physical clue for the optional route, shown before the crew commits to it.
    pub fn branch_clue(self) -> Option<&'static str> {
        match self {
            Stop::Foundry => Some("A furnace door hangs open in the snow."),
            Stop::Sawmill => Some("Fresh cuts lead from the trees to the saw."),
            Stop::Observatory => Some("The wind instruments point at something moving."),
            Stop::Breakwater => Some("A heavy track crosses the ice between the barges."),
            Stop::Flooded => Some("A red pump light blinks below the waterline."),
            Stop::Skyline => Some("Light runs up one tower, floor by floor."),
            Stop::Crevasse => Some("The rails hum, and nothing is on them."),
            Stop::Vault => Some("A trail of thawed snow leads out of a broken door."),
            _ => None,
        }
    }

    fn map(self) -> &'static str {
        self.facts().0
    }

    fn ruin(self) -> Ruin {
        self.facts().1
    }

    pub fn land(self) -> Land {
        self.facts().2
    }

    pub fn hours(self) -> f32 {
        self.facts().3
    }

    pub fn wind(self) -> f32 {
        self.facts().4
    }

    pub fn riches(self) -> [u8; 3] {
        self.facts().5
    }

    /// How much of the daylight gets down there.
    pub fn daylight(self) -> f32 {
        match self {
            Stop::Signals => 0.3,
            _ => 1.0,
        }
    }

    /// Its houses have a whole roof.
    pub fn is_roofed(self) -> bool {
        matches!(
            self,
            Stop::Station
                | Stop::Glasshouse
                | Stop::Pit
                | Stop::Observatory
                | Stop::Flooded
                | Stop::TowerBlock
                | Stop::Parking
                | Stop::Ward
                | Stop::Laboratory
                | Stop::Vault
        )
    }
}

// = platform   . floor   , trodden snow   # wall   J jammed door
// c coal   s scrap   w wood   l locker   b crate to smash   K, P lockers with keepsakes
// T tree   o boulder   R rubble   d drift   W vehicle   C container   H tank   S sign   L lamp
// q queue rail   B bench   h loudspeakers   i instrument box   a snow stake   I pillar   p pallets
// e broken sledge   F fence with a coat
// Y radio mast   m, n stranger on snow or floor
// V log winch
// u seat   N seat with somebody asleep in it
// - ice   A bow of the ship
// Z watchtower   r fire basket   X solid rock   M mine cart
// g bed of plants   Q what only this stop has
// j traffic light   t tram   U bus
// f floodlight   x switch of the floodlights   G signal cabin
// O tank of the institute   D dish   k desk

const HALT: &str = "\
== T       d  o    T
==      w        d   T
==  ##########     T
==  #l..#...K#
==  #...#....#    s
==L #...#....#
==  #.b.##J###   e
==  #....s...#
==S #........#  T
==  ##..######      C
==    ,,
==,,,,,,          m
==,,,,,,,,,,,
==      ,,  ,#####
==          ,#c.c#   T
==B      q  ,#...#
==          ,#c..#    T
==    W    m,##..#
==          ,,,,,    T
==   s    b          
==L     b      m    T
==  H        T     o
==                    T
==T h   T  w   d   T  ";

const POST: &str = "\
==     a    a   T   T
==                   T
==  a        #######
==           #l...P#
==  s     w  #.....# T
==           #..b..#
==     i     ###..##  F
==         Y
==              ,,
==L        m    ,,   T
==           ,,,,,
==,,,,,,,,,,,,,,   i
==,,,,,,,,,,         a
==    ,,
==  ##..#       L
==  #s.l#            T
==  #...#    i    b
==  #..b#   w      s
==  #####   m    m   T
==
==     b  i     W
==  a              T
==      T   i         T";

const COLD_STORE: &str = "\
==  T   d       T
==                   T
== ################
== #s.....l#....c.#
== #...b...#..n...#  T
== #.......#......#
== #..I###....I#..#
== #..#ss......#c.#
== #..#.....b.....#
== #......n.......#
== #..I#..##..I#..#  H
==,..............s#
==,......b........#
== #..I#..##..I#..#   T
== #.........c....#
== #l...b....n...l#
== ######..########  T
==
==L w   ,,    w   p
==   W  ,,   m   s
==             b     T
==  p      C
==T              p    ";

const YARD: &str = "\
==  T               T
==    W     C         T
==            s
==  s              b
==L     W  ####J###
==         #l..s.K#   o
==     b   #......#
==  s      #c...b.#  T
==,,,,,,,,,###..###
==,,  , ,,,,,,,    W
== ,b  W     ,,
==,,         ,,   s  T
==L   c   m     W
==                 b
==  W    s   W      T
==     m       s
==        b      m  W
==  T  s     c
==             T   T
==  W    T b      T   T";

const TIMBER: &str = "\
==  T  T    T   T  T
==  T     T    T    T
==    w     m    T
==  T    T     w    T
==L     #####    T
==   T  #l.K#  T    T
==      #...#     w
==,,,,  ##..#  T
==,,,,,,,,,,        T
== ,T     ,,   T  T
== ,   w     T      T
==,,     T      m
==L    b     w    T
==  T      T    T   T
==    c  T    s     T
==  T     m   T   T
==     w    T     w
==  T    T     T    T
==     T    T    T";

const SIGNALS: &str = "\
== T     d   T       T
==    o         T   o
==  T   R    G   d  T
==
==        ########   T
==   s    #l....c#
==  f     #......#   T
==        J...x..#
==  R     #......#  R
==        ###.####
==   ,,,,,,,,,     f
==,,,,     ,,,
==,,         ,       C
==,,    m     ,
==,           ,,
==     f       ,   s
==   o        ,,   w
==            ,,  b    T
==   W      c  ,
==          s  ,m   f
==  T   b    o      ,
==                ##.##
==     d   T      #K..#
==  T         T   #l.c#
==                #####
==      T       T      T";

const LAKE: &str = "\
==  T   --------K---  T
==    ---------------  T
==   ---##############
==  ---#..........c..#
== o---#.b....#..s...#
==  A--#......#....l.J  T
==   ---..c...n....s.#
==    -##..s..#..b...#,
==L    -#####.########,
==  s   ----------- ,,
==       --------m- ,,
==,,,  -----------  ,, T
==,,,,-------------,,
==     -----m------,, o
==      ----------- ,
==  b  ------------ ,
==       ---------  ,  T
==L   s   ------   ,,
==  T       d    ,,,
==   ,,,,,,,,,,,,,  w
==  w     i   m    T
==    T        T";

const EXPRESS: &str = "\
==  T     ######   T
==        #K..c#
==    d   #c..s#      T
==        J...b#   s
==        #l..l#
==        ##..##
==  s     ##..##
==        #u..u#    w
==L       #N..u#
==        #u..N#
==        #ul.u#      T
==,,,     #N..u#
==,,,,    #u..l#
==   ,,   #N..u#
==     ,  ##..##
==     ,  ##..##
==  o  ,  #u..N#
==     ,  #N..u#  ####  T
==  w   , #u.lu#  #P.J
==      , #u..N#  ####
==       ,#N..u#
==  b    ,##..##  c
==  T     ,,,,       T
==      m       s
==    T        T    T";

const VILLAGE: &str = "\
==  T     o      P   T
==   #####    #######
==   #l.c#    #s..l.#
==   #.n.#    #..n..#
==   #..b#    #.b..c#  T
==   ##.##    ###.###
==     ,        ,
==L    ,,   m   ,    w
==      ,,,,,,,,,
==          ,
==,,,,      ,        T
==,,,,,,,,  V  m
==          ,
==  m  ,,,,,,,,,
==     ,       ,     o
==    ##.###   ,
==    #...s#  ##.####
==    #.n..#  #..n..#
==    #c..l#  #b...s#
==    ######  #..c.l#
==L           #######
==  w   T   s      d
==                   T
==   T     T     T";

const GLASSHOUSE: &str = "\
==  T        d     T
==    ################
==    #g.g.g.g.g.g.Q.#
==    #..n.......n...#
==    #g.g.g.g.g.g.g.#
==    ##.#############
==      ,      w  m T
==L     ,   ########
==       ,  #l.g.g.#
==  s    ,  #..n...#
==       ,  J.g.g.b#
==,,,,,,,,  ########
==,,,,,,,,,,,,,,
==        ,    ,  o
==  b     ,    ,   m
==    ####.####.####
==    #g.g.g..g.g.g#
==L   #...n.....n..#
==    #g.g.g..g.gK.#
==    ##############
==        w       c
==   H    m        T
==     T   d";

const CAMP: &str = "\
==  T    d        T
==#####
==#l.c#      m  m  m  T
==#...#
==#b..#       s
==##.##      m  m  m
==
==L
==      m  m  m  m  #####
==    s             #.lQ#
==                  #...#
==,,,,,          m  ....#
==,,,,,,    Z       #.b.#
==,,                #####
==      m  m  m  m
==   w              s
==
==     ######   m  m
==     #c..s#   b     T
==     #....#        w
==L    ##.###   m  m
==        s      c
==  T        d       T
==     T        T";

const PIT: &str = "\
==  XXXXXXXXXXXXXXXXXXXXXXXX
==  XXXXXXXXXX#####XXXXXXXXX
==  XXXXXXXXXX#l.s#XXXXXXXXX
==  XXXXXXXXXX#.n.#XXXXXXXXX
==  XXX##########.#########X
==  XXX#.....r.....r...c.c#X
==L XXX#.............n...Q#X
==  XXX#....b.......c...c.#X
==  XXX#...####.######.####X
==  XXX#...#X#...#XX#.n.#XXX
==  XXX#r..#X#...#XX#s.K#XXX
==, XXX#...#X#####XX#####XXX
==, XXX#...#XXXXXXXXXXXXXXXX
==,,,,,,,,,,
==        ,    b   m    T
==   s    ,,
==L         ,     W
==    w     ,,        s  T
==           ,  H
==  o      m           w
==L    T     w      T
==  T     d     T     T";

/// The rows on which the roofs of the houses of glass end at the front, and their first and last
/// columns. All of them are five tiles deep.
pub const GLASS_ROOFS: [(i32, [i32; 2]); 3] = [(5, [6, 21]), (11, [12, 19]), (19, [6, 19])];

/// The house of glass around a cell of the map: its last cell, and the tiles it stands on.
fn glass_house(cell: IVec2) -> Option<(IVec2, IRect)> {
    GLASS_ROOFS
        .into_iter()
        .map(|(row, [first, last])| (IVec2::new(first, row - 4), IVec2::new(last, row)))
        .find(|(from, to)| cell.cmpge(*from).all() && cell.cmple(*to).all())
        .map(|(from, to)| {
            let tiles = IRect::from_corners(MAP_CORNER + from, MAP_CORNER + to);
            (to, tiles)
        })
}

/// The row of the fire that burns on arrival.
const PIT_ENTRANCE: i32 = 10;
/// The corner of the hill beside the platform.
const HILL_AT: Vec2 = Vec2::new(8.0, 8.0);

/// Lengths of the rails between the pillars of the cold store, in tiles.
pub const HOOK_RAILS: [u8; 2] = [3, 4];

/// Just opposite the working end of the first carriage.
pub const WAITING_ROOM: Vec2 = Vec2::new(-5.75, 6.25);

/// What stands beyond the edges of the map, where nobody can go.
fn backdrop(stop: Stop) -> Vec<Thing> {
    let things: &[(Look, f32, f32)] = match stop {
        Stop::Station => &[
            (Look::CoolingTower, -13.0, 3.0),
            (Look::CoolingTower, 45.0, -11.0),
            (Look::CoolingTower, 57.0, -14.0),
            (Look::PerimeterWall, 70.5, 0.0),
            (Look::PerimeterWall, 70.5, 8.0),
            (Look::PerimeterWall, 70.5, 16.0),
            (Look::PerimeterWall, 70.5, 24.0),
            (Look::PerimeterWall, 70.5, 32.0),
            (Look::Watchtower, 19.0, -8.5),
            (Look::Watchtower, 71.0, 38.5),
            (Look::Pylon, 34.0, -9.0),
            (Look::Pylon, 28.0, 42.0),
        ],
        Stop::Halt => &[
            (Look::MissingBlock, 25.5, -11.6),
            (Look::LaidTable, 27.5, 1.5),
            (Look::Stumps, 30.0, 6.5),
            (Look::Stumps, 30.0, 12.0),
            (Look::Tree(3), 28.0, 9.5),
            (Look::GuardBox, 27.5, -3.5),
            (Look::Barriers, 27.0, 17.0),
            (Look::Stumps, 18.0, 23.5),
            (Look::Tree(2), 11.5, 21.5),
        ],
        Stop::Post => &[
            (Look::SoundMirror, 12.0, -7.0),
            (Look::SnowStake, 6.5, -8.0),
            (Look::SnowStake, 22.0, -8.0),
            (Look::Tree(2), 24.0, -9.0),
            (Look::SnowStake, 14.0, 21.0),
            (Look::Drift { large: true }, 20.0, 23.0),
        ],
        Stop::Yard => &[
            (Look::DeadWagon, 28.0, 2.0),
            (Look::DeadWagon, 28.0, 13.5),
            (Look::Vehicle, 25.5, -7.0),
            (Look::Vehicle, 21.0, -7.5),
            (Look::Barriers, 16.0, -7.0),
            (Look::PerimeterWall, 33.0, -2.0),
            (Look::PerimeterWall, 33.0, 6.0),
            (Look::PerimeterWall, 33.0, 14.0),
            (Look::Mounds, 14.0, 20.5),
            (Look::Vehicle, 21.0, 21.0),
        ],
        Stop::Timber => &[
            (Look::Stumps, 28.0, -2.0),
            (Look::Stumps, 28.0, 4.5),
            (Look::Stumps, 28.0, 11.0),
            (Look::Stumps, 13.0, -8.5),
            (Look::Stumps, 20.0, -8.5),
            (Look::Stumps, 13.0, 21.0),
            (Look::Stumps, 20.0, 21.0),
        ],
        Stop::Village => &[
            (Look::Stumps, 28.0, -4.0),
            (Look::Stumps, 28.0, 14.0),
            (Look::Tree(0), 27.0, 2.0),
            (Look::Tree(1), 28.5, 8.5),
            (Look::Tree(2), 27.0, 11.0),
            (Look::Drift { large: true }, 10.5, -7.5),
            (Look::Drift { large: true }, 22.0, -7.5),
            (Look::SnowStake, 7.0, 20.0),
            (Look::Stumps, 17.0, 21.5),
        ],
        Stop::Glasshouse => &[
            (Look::BoilerHouse, 37.5, 1.0),
            (Look::Chimney, 33.5, 10.5),
            (Look::Tree(0), 12.0, -7.2),
            (Look::Tree(1), 18.5, -8.0),
            (Look::Stumps, 24.5, -8.0),
            (Look::Drift { large: true }, 28.0, 17.5),
            (Look::Tree(1), 26.5, 20.5),
            (Look::Stumps, 15.0, 21.5),
        ],
        Stop::Pit => &[
            (Look::Barriers, 26.5, 9.4),
            (Look::Mounds, 30.0, 14.0),
            (Look::DeadWagon, 33.0, 18.0),
            (Look::Drift { large: true }, 18.0, 21.5),
            (Look::Stumps, 27.0, 21.0),
            (Look::Tank, 36.0, 10.5),
        ],
        Stop::Camp => &[
            (Look::PerimeterWall, 33.0, -4.0),
            (Look::PerimeterWall, 33.0, 4.0),
            (Look::PerimeterWall, 33.0, 12.0),
            (Look::PerimeterWall, 33.0, 20.0),
            (Look::Watchtower, 30.5, -8.0),
            (Look::Loudspeakers, 28.8, 9.0),
            (Look::Barriers, 13.0, -7.4),
            (Look::Barriers, 20.0, -7.4),
            (Look::GuardBox, 9.0, -7.0),
            (Look::Barriers, 15.0, 21.0),
            (Look::Barriers, 22.0, 21.0),
        ],
        Stop::Express => &[
            (Look::Engine { plough: false }, 13.0, -5.2),
            (Look::DeadWagon, 29.0, 1.0),
            (Look::Stumps, 28.5, 11.0),
            (Look::Tree(2), 27.5, 17.0),
            (Look::Barriers, 14.5, 21.5),
            (Look::Semaphore, 20.5, -6.5),
            (Look::Stumps, 23.0, 21.5),
        ],
        Stop::Lake => &[
            (Look::ShipBridge, 21.5, -6.6),
            (Look::ShipMast, 13.5, -5.2),
            (Look::Drift { large: true }, 29.0, 3.0),
            (Look::Drift { large: true }, 29.5, 11.0),
            (Look::Stumps, 28.0, 17.0),
            (Look::Tree(2), 9.0, 19.0),
            (Look::Drift { large: true }, 20.0, 20.5),
        ],
        Stop::Signals => &[
            (Look::Semaphore, 6.4, -8.5),
            (Look::Semaphore, 6.4, 23.5),
            (Look::DeadWagon, 28.5, 2.0),
            (Look::Barriers, 27.5, 10.0),
            (Look::Stumps, 14.0, 24.5),
            (Look::Tree(3), 27.5, 16.0),
        ],
        Stop::ColdStore => &[
            (Look::Silo, 14.5, -7.6),
            (Look::Silo, 19.5, -7.6),
            (Look::SiloBase, 24.5, -7.6),
            (Look::Silo, 29.5, -7.6),
            (Look::PalletStack, 27.5, 4.5),
            (Look::PalletStack, 28.0, 6.0),
            (Look::Vehicle, 29.5, 0.5),
            (Look::Mounds, 29.0, 10.0),
            (Look::Mounds, 29.0, 15.0),
            (Look::PerimeterWall, 33.0, -2.0),
            (Look::PerimeterWall, 33.0, 6.0),
            (Look::PerimeterWall, 33.0, 14.0),
            (Look::Drift { large: true }, 16.0, 23.0),
            (Look::HookRail(4), 10.5, 3.5),
            (Look::HookRail(3), 10.5, 7.0),
            (Look::HookRail(4), 18.5, 3.5),
            (Look::HookRail(3), 18.5, 7.0),
        ],
        Stop::Foundry => &[
            (Look::DeadWagon, 30.0, -6.5),
            (Look::DeadWagon, 30.0, 20.0),
            (Look::PerimeterWall, 33.0, 0.0),
            (Look::PerimeterWall, 33.0, 12.0),
        ],
        Stop::Sawmill => &[
            (Look::Stumps, 31.0, -7.0),
            (Look::Tree(1), 32.0, 4.0),
            (Look::Tree(2), 32.0, 17.0),
        ],
        Stop::Observatory => &[
            (Look::SnowStake, 31.0, -7.0),
            (Look::SnowStake, 31.0, 20.0),
            (Look::Drift { large: true }, 17.0, 23.0),
        ],
        Stop::Breakwater => &[
            (Look::Drift { large: true }, 31.0, 2.0),
            (Look::Drift { large: true }, 31.0, 15.0),
            (Look::Stumps, 12.0, 22.0),
        ],
        Stop::Flooded => &[
            (Look::PerimeterWall, 31.0, -7.0),
            (Look::PerimeterWall, 31.0, 20.0),
        ],
        Stop::Boulevard | Stop::TowerBlock | Stop::Parking | Stop::Skyline => city::backdrop(stop),
        Stop::IceShelf | Stop::Caravan | Stop::DrillCamp | Stop::Crevasse => ice::BACKDROP,
        Stop::Laboratory | Stop::Array | Stop::Ward | Stop::Vault => institute::BACKDROP,
    };
    let place = |&(look, x, y): &(Look, f32, f32)| Thing::new(look, x, y);
    let mut things: Vec<Thing> = things.iter().map(place).collect();
    match stop {
        Stop::Halt => {
            things.extend(portal(-8.0));
            for (x, number) in [(13.5, 11), (19.5, 12), (31.5, 14)] {
                things.extend(numbered_block(number, Vec2::new(x, -11.6)));
            }
            things.push(lit_window(Vec2::new(19.5, -11.6), 2, 1));
        }
        Stop::Post => {
            for row in 0..8 {
                for column in 0..4 {
                    if !matches!((column, row), (1, 2) | (0, 5) | (2, 5)) {
                        let (x, y) = (column as f32 * 3.0, row as f32 * 3.0);
                        things.push(Thing::new(Look::InstrumentBox, 27.5 + x, y - 4.0));
                    }
                }
            }
        }
        Stop::Yard => {
            things.extend(things::container(1, 11.0, -8.5));
        }
        Stop::Timber => {
            for index in 0..7 {
                let along = index as f32 * 4.0 - 7.0;
                things.push(Thing::new(
                    Look::Tree(index % 4),
                    32.0 + (index % 3) as f32,
                    along,
                ));
            }
        }
        Stop::Glasshouse => {
            for (row, [first, last]) in GLASS_ROOFS {
                let corner = (MAP_CORNER + IVec2::new(last, row)).as_vec2() + 0.5;
                things.push(Thing {
                    // After everything that stands in the house.
                    nudge: 0.6,
                    ..Thing::new(
                        Look::GlassRoof((last - first + 1) as u8),
                        corner.x,
                        corner.y,
                    )
                });
            }
        }
        Stop::Pit => {
            things.push(Thing::new(Look::Hill, HILL_AT.x, HILL_AT.y));
            // Leave the bay by the valve clear. A beam here hides the red wheel from the switch.
            for x in [16.0, 20.0, 28.8] {
                things.push(Thing::new(Look::PitProps { along_x: false }, x, 3.15));
            }
            for y in [4.0, 7.0] {
                things.push(Thing::new(Look::PitProps { along_x: true }, 15.15, y));
            }
        }
        Stop::Lake => {
            // It stands on the deck, which is as high as the walls of the hold.
            for thing in &mut things[..2] {
                thing.nudge = 0.0;
            }
        }
        Stop::Signals => {
            for index in 0..5 {
                let along = index as f32 * 4.6;
                things.push(Thing::new(Look::RockFace(index % 2), 9.5 + along, -9.0));
            }
        }
        Stop::Laboratory | Stop::Array | Stop::Ward | Stop::Vault => {
            let posts = (0..6).map(|post| f32::from(post as u8) * 4.0 - 3.0);
            things.extend(posts.map(|y| things::warning_fence(35.6, y)));
        }
        Stop::ColdStore => {
            things.extend(coal_bridge(-7.0));
        }
        _ => {}
    }
    // Keep scenery beyond the snowline when a district is attached. Objects
    // bound to a specific building (glass, pit props) keep their old origins.
    let map = Map::of(stop);
    if districts::name(stop).is_some() {
        let edge = (MAP_CORNER + map.original).as_vec2();
        let growth = map.size().as_vec2() - map.original.as_vec2();
        for thing in &mut things {
            if thing.crosses || matches!(thing.look, Look::GlassRoof(_) | Look::PitProps { .. }) {
                continue;
            }
            let at = &mut thing.at.tile;
            if at.x >= edge.x - 1.5 && at.y >= -5.0 {
                at.x += growth.x;
            }
            if at.y >= edge.y - 1.0 {
                at.y += growth.y;
            }
        }
    }
    // Keep the sign in relief. Its lettering is visible from the train
    // windows in the other camera, and has its own reading light at night.
    let board = WAITING_ROOM + Vec2::X * 0.75;
    let land = stop.land();
    things.push(Thing {
        glow: Some(Glow::new(Vec3::new(1., 0.68, 0.37), 155., 1.35).halo(50., 0.29, 38.)),
        ..Thing::new(Look::WaitingRoom(land), WAITING_ROOM.x, WAITING_ROOM.y)
    });
    things.push(Thing {
        at: Pos::at(board, 53.),
        glow: None,
        nudge: 0.1,
        ..Thing::new(Look::PlaceName(stop), board.x, board.y)
    });
    things
}

/// Snow pushed up all around the ground of a stop, so that one sees where it ends. Where rock or a house
/// ends it, there is none, and where only the platform goes on, blocks of concrete mark its side.
fn banks(stop: Stop) -> Vec<Thing> {
    const CLEAR_OF_THE_TRAIN: f32 = 6.0;
    let map = Map::of(stop);
    let land = bounds(stop);
    let is_land = |cell: IVec2| land.contains(cell) || PLATFORM.contains(cell);
    let mut banks = Vec::new();
    for y in land.min.y..=land.max.y.max(PLATFORM.max.y) {
        for x in land.min.x..=land.max.x {
            let cell = IVec2::new(x, y);
            let on_map = cell - MAP_CORNER;
            let is_wall = matches!(map.at(on_map.x, on_map.y), b'#' | b'X');
            if !is_land(cell) || is_wall {
                continue;
            }
            for out in [IVec2::NEG_Y, IVec2::X, IVec2::Y] {
                let along_x = out.y != 0;
                let place = if along_x { x } else { y };
                let is_beside_the_platform = !along_x && !land.contains(cell);
                if is_land(cell + out) || is_beside_the_platform || place % 2 != 0 {
                    continue;
                }
                let way = out.as_vec2();
                let mut at = cell.as_vec2() + 0.5 + way * 1.05 + way.yx().abs() * 0.5;
                // The first one would lie on the rail.
                if along_x {
                    at.x = at.x.max(CLEAR_OF_THE_TRAIN);
                }
                let kind = (raster::noise(x * 5 + out.y, y * 3) * f32::from(BANKS)) as u8;
                banks.push(Thing::new(Look::Bank { along_x, kind }, at.x, at.y));
            }
        }
    }
    banks
}

/// Follows the scenery while the train brakes and pulls away.
#[derive(Component)]
pub struct AtStop;

/// The land of a stop, which starts at its place and runs this many tiles along the track.
#[derive(Component)]
pub struct Plot {
    pub length: f32,
    /// Where something of the stop crosses the track, counted from the start.
    pub crossing: Option<f32>,
}

/// Goes half transparent while somebody or some loot is behind it. Holds the picture's area around its
/// place.
#[derive(Component)]
pub struct Hides(pub Rect);

/// A boss at the end of an optional branch. The map supplies the counterplay, while the existing
/// stranger breeds supply the attack and art.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BossKind {
    Foundry,
    Sawmill,
    Observatory,
    Breakwater,
    Flooded,
    Skyline,
    Crevasse,
    Vault,
}

impl BossKind {
    pub const ALL: [BossKind; 8] = [
        BossKind::Foundry,
        BossKind::Sawmill,
        BossKind::Observatory,
        BossKind::Breakwater,
        BossKind::Flooded,
        BossKind::Skyline,
        BossKind::Crevasse,
        BossKind::Vault,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Foundry => "The Smelter",
            Self::Sawmill => "The Sawyer",
            Self::Observatory => "The Stargazer",
            Self::Breakwater => "The Icebound",
            Self::Flooded => "The Drowned",
            Self::Skyline => "The Last Tenant",
            Self::Crevasse => "The Maw",
            Self::Vault => "Specimen Nine",
        }
    }

    pub fn clue(self) -> &'static str {
        match self {
            Self::Foundry => "Make it charge into something solid.",
            Self::Sawmill => "Stand before a tree when it rushes. The saw gets stuck.",
            Self::Observatory => "Get under a roof. A gust spoils its aim.",
            Self::Breakwater => "Let it stamp on the ice until it falls in.",
            Self::Flooded => {
                "Leave the marked water. The pumps strand it, until it gets to the switch."
            }
            Self::Skyline => "Dash out of its light or get behind a wall.",
            Self::Crevasse => {
                "It is blind to rock. Let it come up there, or give it a flare to bite."
            }
            Self::Vault => "It heals in the tanks. Break the glass first.",
        }
    }
}

#[derive(Component)]
pub struct BossRule {
    pub kind: BossKind,
    announced: bool,
    /// Quarters of its health that it has lost.
    lost: u8,
}

pub fn boss_kind(stop: Stop) -> Option<BossKind> {
    match stop {
        Stop::Foundry => Some(BossKind::Foundry),
        Stop::Sawmill => Some(BossKind::Sawmill),
        Stop::Observatory => Some(BossKind::Observatory),
        Stop::Breakwater => Some(BossKind::Breakwater),
        Stop::Flooded => Some(BossKind::Flooded),
        Stop::Skyline => Some(BossKind::Skyline),
        Stop::Crevasse => Some(BossKind::Crevasse),
        Stop::Vault => Some(BossKind::Vault),
        _ => None,
    }
}

pub fn boss_breed(kind: BossKind) -> Breed {
    match kind {
        BossKind::Foundry => Breed::Smelter,
        BossKind::Sawmill => Breed::Sawyer,
        BossKind::Observatory => Breed::Stargazer,
        BossKind::Breakwater => Breed::Icebound,
        BossKind::Flooded => Breed::Drowned,
        BossKind::Skyline => Breed::Tenant,
        BossKind::Crevasse => Breed::Maw,
        BossKind::Vault => Breed::Specimen,
    }
}

/// Rounds that a boss leaves for each of the crew, with every quarter of its health that it loses. With
/// what they bring, nobody has to finish it with an empty gun.
const ROUNDS_PER_QUARTER: usize = 3;

/// What a boss says of itself: its clue as soon as the train stands, and when it is half dead. All that
/// it does is in `bosses`.
pub fn announce_bosses(
    mut commands: Commands,
    art: Res<Art>,
    run: Res<Run>,
    mut chance: ResMut<Chance>,
    mut bosses: Query<(&Stranger, &Pos, &mut BossRule)>,
    mut say: MessageWriter<crate::effects::Say>,
) {
    for (boss, at, mut rule) in &mut bosses {
        if boss.health() <= 0.0 {
            continue;
        }
        let title = rule.kind.title();
        if run.is_docked() && !rule.announced {
            rule.announced = true;
            let clue = rule.kind.clue();
            say.write(crate::effects::Say::new(format!("{title}: {clue}")));
        }
        while boss.health_share() <= 1.0 - 0.25 * f32::from(rule.lost + 1) {
            rule.lost += 1;
            for _ in 0..ROUNDS_PER_QUARTER * run.players() {
                let side = Some(Side::Snow);
                drop_loot(
                    &mut commands,
                    &art,
                    &mut chance,
                    Loot::Rounds,
                    at.tile,
                    side,
                );
            }
            if rule.lost == 2 {
                say.write(crate::effects::Say::new(format!("{title} is wounded.")));
            }
        }
    }
}

/// A clear warning for the Observatory's twenty-second gust rhythm. Shelter already uses the normal
/// indoor cold rule, so waiting in a hut is a real tradeoff rather than a second cold system.
pub fn warn_observatory_gust(
    time: Res<Time>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<crate::effects::Say>,
) {
    if run.journey != crate::run::Journey::Docked(Stop::Observatory) {
        run.observatory_gust = false;
        run.observatory_gust_timer = 0.0;
        return;
    }
    run.observatory_gust_timer = (run.observatory_gust_timer + time.delta_secs()).rem_euclid(20.0);
    let gusting = (4.0..10.0).contains(&run.observatory_gust_timer);
    if gusting != run.observatory_gust {
        run.observatory_gust = gusting;
        say.write(crate::effects::Say::new(if gusting {
            "The observatory wind rises and spoils its aim. It is bitterly cold outside."
        } else {
            "The observatory wind falls. Cross the open ground."
        }));
    }
}

impl Hides {
    /// Nothing for what is too low to hide a person.
    fn of(look: Look, art: &Art) -> Option<Self> {
        let mut area = art.bounds(look);
        // One sees everybody between the legs of the tower. Only its cabin is in the way.
        if look == Look::Watchtower {
            area.min.y = area.max.y - TOWER_CABIN;
        }
        if matches!(look, Look::Wall { .. }) {
            area.min.x -= 5.;
            area.max.x += 5.;
        }
        (area.height() > HIDES_A_PERSON).then_some(Self(area))
    }
}

const FIND_IN_A_LOCKER: f32 = 0.4;

/// Pictures higher than this, in pixels, can cover a person.
const HIDES_A_PERSON: f32 = 44.0;
/// How high the upper part of the watchtower is, in pixels.
const TOWER_CABIN: f32 = 70.0;

fn moved(area: Rect, by: Vec2) -> Rect {
    Rect::from_corners(area.min + by, area.max + by)
}

/// A large structure stays solid when a loose item or a distant sentry crosses
/// its silhouette. Only the crew need to see through the whole building.
#[derive(Component)]
pub struct Landmark;

pub fn see_through(
    time: Res<Time>,
    players: Query<&Pos, With<Player>>,
    strangers: Query<(&Stranger, &Pos)>,
    loot: Query<&Pos, With<Drop>>,
    devices: Query<(&crate::expedition::Device, &Pos)>,
    stands: Query<(&Rich, &Pos)>,
    workshops: Query<&Pos, With<crate::expedition::shelters::Burner>>,
    loose: Query<&Pos, With<crate::expedition::breakables::Released>>,
    // Glass opens by a rule of its own.
    mut things: Query<
        (&Pos, &Hides, &mut Sprite, Has<Landmark>, Option<&Nudge>),
        Without<spots::Glazing>,
    >,
) {
    const BODY: Rect = Rect {
        min: Vec2::new(-6.0, 6.0),
        max: Vec2::new(6.0, 40.0),
    };
    const LUMP: Rect = Rect {
        min: Vec2::new(-3.0, 1.0),
        max: Vec2::new(3.0, 6.0),
    };
    // Make room for the little objects above the catch as well as for the
    // person opening it. Stop cutting away the foreground once they step away.
    const SHELF: Rect = Rect {
        min: Vec2::new(-16., 3.),
        max: Vec2::new(16., 38.),
    };
    let shelves = devices
        .iter()
        .filter_map(|(device, at)| (*device == crate::expedition::Device::Cache).then_some(at));
    let equipment = stands
        .iter()
        .filter_map(|(rich, at)| matches!(rich.kind, RichKind::Salvage(_)).then_some(at));
    let in_reach = shelves
        .chain(equipment)
        .chain(loose.iter())
        .filter_map(|at| {
            players
                .iter()
                .any(|pos| pos.tile.distance(at.tile) <= crate::interact::REACH)
                .then_some((at, SHELF))
        });
    // At arm's length the burner, windows and moving parts matter more
    // than a tree in front of them. A passer-by still sees the whole grove.
    const WORKSHOP: Rect = Rect {
        min: Vec2::new(-29., 1.),
        max: Vec2::new(29., 53.),
    };
    let warming = workshops.iter().filter_map(|at| {
        players
            .iter()
            .any(|pos| pos.tile.distance_squared(at.tile) <= 4.0 * 4.0)
            .then_some((at, WORKSHOP))
    });
    // Whoever still lies in wait must not be given away.
    let shown = strangers.iter().filter(|(other, _)| other.shows_itself());
    let crew = players.iter().len();
    let people = players.iter().chain(shown.map(|(_, at)| at));
    let bodies: Vec<(f32, Rect)> = people
        .map(|at| (at, BODY))
        .chain(loot.iter().map(|at| (at, LUMP)))
        .chain(in_reach)
        .chain(warming)
        .map(|(at, area)| {
            (
                at.tile.element_sum(),
                moved(area, project(at.tile, at.height)),
            )
        })
        .collect();
    for (pos, hides, mut sprite, landmark, nudge) in &mut things {
        let place = project(pos.tile, pos.height);
        let area = moved(hides.0, place);
        // The foot of a bridge can be several tiles behind its leading
        // edge. Use the same depth as the sprite when walking underneath.
        let front = pos.tile.element_sum() + nudge.map_or(0., |n| n.0);
        let relevant = if landmark { &bodies[..crew] } else { &bodies };
        let covers = relevant
            .iter()
            .any(|(depth, body)| front > depth + 0.3 && !area.intersect(*body).is_empty());
        let goal = if covers { 0.38 } else { 1.0 };
        let alpha = sprite.color.alpha();
        if alpha != goal {
            let step = time.delta_secs() * 4.0;
            sprite
                .color
                .set_alpha(alpha + (goal - alpha).clamp(-step, step));
        }
    }
}

struct Map {
    rows: Vec<Vec<u8>>,
    original: IVec2,
    square: Option<Vec2>,
}

impl Map {
    fn of(stop: Stop) -> &'static Self {
        static ALL: LazyLock<Vec<(Stop, Map)>> = LazyLock::new(|| {
            Stop::ALL
                .into_iter()
                .map(|stop| {
                    let mut rows: Vec<_> =
                        stop.map().lines().map(|s| s.as_bytes().to_vec()).collect();
                    let original = IVec2::new(
                        rows.iter().map(Vec::len).max().unwrap() as i32,
                        rows.len() as i32,
                    );
                    districts::extend(stop, &mut rows);
                    let mut map = Map {
                        rows,
                        original,
                        square: None,
                    };
                    let square = map
                        .cells()
                        .find(|(_, s)| *s == b'&')
                        .map(|(at, _)| (MAP_CORNER + at).as_vec2() + 0.5);
                    map.square = square;
                    (stop, map)
                })
                .collect()
        });
        &ALL.iter().find(|(other, _)| *other == stop).unwrap().1
    }

    fn size(&self) -> IVec2 {
        IVec2::new(self.width(), self.rows.len() as i32)
    }

    fn at(&self, column: i32, row: i32) -> u8 {
        let row = usize::try_from(row).ok().and_then(|row| self.rows.get(row));
        let cell = usize::try_from(column)
            .ok()
            .and_then(|column| row?.get(column));
        cell.copied().unwrap_or(b' ')
    }

    fn cells(&self) -> impl Iterator<Item = (IVec2, u8)> {
        self.rows.iter().enumerate().flat_map(|(row, cells)| {
            cells
                .iter()
                .enumerate()
                .map(move |(column, cell)| (IVec2::new(column as i32, row as i32), *cell))
        })
    }

    fn width(&self) -> i32 {
        self.rows.iter().map(|row| row.len()).max().unwrap_or(0) as i32
    }

    fn wall(&self, stop: Stop, column: i32, row: i32) -> Option<Look> {
        let goes_on = |x: i32, y: i32| matches!(self.at(column + x, row + y), b'#' | b'J');
        if self.at(column, row) != b'#' {
            return None;
        }
        let arms = [
            (1, 0, TO_RIGHT),
            (-1, 0, TO_LEFT),
            (0, 1, TO_FRONT),
            (0, -1, TO_BACK),
        ]
        .into_iter()
        .filter(|&(x, y, _)| goes_on(x, y))
        .fold(0, |arms, (.., side)| arms | side);
        let hides_room = [(-1, 0), (0, -1), (-1, -1)]
            .iter()
            .any(|(x, y)| self.is_indoors(column + x, row + y));
        let ruin = stop.ruin();
        let is_straight = arms == TO_LEFT | TO_RIGHT || arms == TO_BACK | TO_FRONT;
        let kind = match (ruin, column + row) {
            _ if hides_room => WallKind::Low,
            _ if ruin == Ruin::Glass => WallKind::Plain,
            _ if ruin == Ruin::Hull && arms.count_ones() < 2 => WallKind::Plain,
            _ if arms.count_ones() < 2 => WallKind::Broken,
            _ if !is_straight => WallKind::Plain,
            (Ruin::Concrete, at) if at % 5 != 0 => WallKind::Coils,
            (Ruin::Brick | Ruin::Sheet | Ruin::Log, at) if at % 3 == 1 => WallKind::Window,
            (Ruin::Coach, at) if at % 2 == 1 => WallKind::Window,
            (Ruin::Shop, at) if at % 4 != 0 => WallKind::Window,
            (Ruin::Institute, at) if at % 4 == 1 => WallKind::Window,
            _ => WallKind::Plain,
        };
        Some(Look::Wall {
            ruin,
            arms,
            kind,
            worn: (raster::noise(column * 7 + row, row * 13 + stop as i32) * 3.0) as u8,
        })
    }

    /// The ground right under the walls of a building.
    fn is_footing(&self, column: i32, row: i32) -> bool {
        matches!(self.at(column, row), b'#' | b'I' | b'[' | b']' | b'_')
            && (-1..=1).any(|x| (-1..=1).any(|y| self.is_indoors(column + x, row + y)))
    }

    /// The strangers on it do not stand on a floe of their own.
    fn is_ice(&self, column: i32, row: i32) -> bool {
        let beside = || {
            [(1, 0), (-1, 0)]
                .iter()
                .all(|(x, y)| self.at(column + x, row + y) == b'-')
        };
        match self.at(column, row) {
            b'-' | b'A' => true,
            b'm' | b'K' => beside(),
            _ => false,
        }
    }

    /// Objects stand on whatever their neighbours stand on.
    fn is_indoors(&self, column: i32, row: i32) -> bool {
        match self.at(column, row) {
            b'K' if self.is_ice(column, row) => false,
            b'.' | b'n' | b'J' | b'K' | b'P' | b'l' | b'x' | b'u' | b'N' | b'g' | b'Q' | b'r' => {
                true
            }
            b'c' | b's' | b'b' | b'@' | b'O' | b'k' => [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(x, y)| matches!(self.at(column + x, row + y), b'.' | b'n')),
            _ => false,
        }
    }
}

/// The roofs of its houses, as far as the snow has left them. They begin where its ground does.
pub fn roofs(stop: Stop) -> Option<Model> {
    let boards = match stop.ruin() {
        Ruin::Log => textured(DARK_WOOD, Texture::Planks(1, 5.0)),
        Ruin::Sheet => textured(HULL, Texture::Folds(3.0)).rusty(0.6),
        Ruin::Brick | Ruin::Concrete | Ruin::Shop => textured(PANEL, Texture::Plates(16.0, 16.0)),
        Ruin::Coach | Ruin::Hull => textured(HULL, Texture::Plates(16.0, 24.0)).rusty(0.5),
        Ruin::Institute => plain(PANEL).grimy(0.4),
        Ruin::Station if stop == Stop::Station => return Some(station::ceiling()),
        Ruin::Station => textured(PANEL, Texture::Plates(16.0, 16.0)).rusty(0.3),
        Ruin::Gallery => plain(STONE),
        Ruin::Glass => return None,
    };
    let boards = boards.grimy(0.8).snowed(0.9);
    let beam = plain(DARK_WOOD).grimy(0.8);
    let high = stop.ruin().eaves();
    let map = Map::of(stop);
    let is_house = |cell: IVec2| map.is_indoors(cell.x, cell.y);
    let around = |cell: IVec2| {
        let sides = (-1..=1).flat_map(|x| (-1..=1).map(move |y| IVec2::new(x, y)));
        sides.map(move |side| cell + side)
    };
    let mut model = Model::new();
    // Raise only the hall containing the large machinery. Keep the entrance
    // and perimeter rooms at their original eaves in first person.
    let upper = match stop {
        Stop::Vault => Some((IRect::new(8, 2, 28, 17), 151.)),
        Stop::Flooded => Some((IRect::new(8, 7, 17, 9), 116.)),
        _ => None,
    };
    if let Some((area, top)) = upper {
        let [x, y] = (area.min.as_vec2() * 16.).to_array();
        let [far_x, far_y] = ((area.max.as_vec2() + 1.) * 16.).to_array();
        let lining = textured(HULL, Texture::Folds(4.)).grimy(0.55);
        let girder = plain(IRON).rusty(0.4);
        model = model.cuboid([x, y, top], [far_x, far_y, top + 3.], boards);
        for col in [x, far_x] {
            model = model.cuboid([col - 2., y, high], [col + 2., far_y, top], lining);
        }
        for row in [y, far_y] {
            model = model.cuboid([x, row - 2., high], [far_x, row + 2., top], lining);
        }
        for col in (area.min.x..=area.max.x).step_by(4) {
            let beam = col as f32 * 16. + 8.;
            model = model.cuboid([beam - 3., y, top - 7.], [beam + 3., far_y, top], girder);
        }
    }
    for (cell, symbol) in map.cells() {
        if upper.is_some_and(|(area, _)| area.contains(cell)) {
            continue;
        }
        let is_wall = matches!(symbol, b'#' | b'J') && around(cell).any(is_house);
        if !is_house(cell) && !is_wall {
            continue;
        }
        let [x, y] = (cell.as_vec2() * 16.0).to_array();
        if is_house(cell) {
            let (from, to) = ([x, y + 6.5, high - 3.5], [x + 16.0, y + 9.5, high]);
            model = model.cuboid(from, to, beam);
        }
        // Here and there it has come down, but never over a wall.
        let is_whole = is_wall || stop.is_roofed();
        if is_whole || raster::noise(cell.x * 5 + 3, cell.y * 7) > 0.16 {
            let (from, to) = ([x, y, high], [x + 16.0, y + 16.0, high + 2.5]);
            model = model.cuboid(from, to, boards.stained_from(x + y * 3.0));
        }
    }
    if stop.ruin() == Ruin::Log {
        model = gables(model, map, high);
    }
    Some(model)
}

/// Give each log house a roof in one piece above its ceiling. Look for its four
/// corners in the map so that a notch for a door does not divide the ridge.
fn gables(mut m: Model, map: &Map, high: f32) -> Model {
    let house = |x, y| matches!(map.at(x, y), b'#' | b'.');
    let log = textured(WOOD, Texture::Planks(2, 5.)).grimy(0.7);
    let shake = textured(DARK_WOOD, Texture::Planks(1, 4.)).grimy(0.84);
    let iron = plain(IRON).rusty(0.45);
    let snow = textured(SNOW, Texture::Snow);
    for (p, symbol) in map.cells() {
        if symbol != b'#' || house(p.x - 1, p.y) || house(p.x, p.y - 1) {
            continue;
        }
        let w = (0..).take_while(|i| house(p.x + i, p.y)).count() as i32;
        let d = (0..).take_while(|j| house(p.x, p.y + j)).count() as i32;
        if w < 4 || d < 3 || map.at(p.x + w - 1, p.y + d - 1) != b'#' {
            continue;
        }
        let middle = (p.x as f32 + 0.5 * w as f32) * 16.;
        let start = p.y as f32 * 16.;
        let end = start + d as f32 * 16.;
        let side = w as f32 * 8.;
        let peak = high + side * 0.58;
        // The two boards of the roof project past the gable on all four sides.
        let slope = |s: f32, up: f32| raster::cut([s * 0.58, 0., 1.], [middle, 0., peak + up]);
        m = m.carved(
            [middle - side, start, high + 1.],
            [middle + side, end, peak + 1.],
            &[slope(-1., 0.), slope(1., 0.)],
            log,
        );
        for s in [-1., 1.] {
            let x = middle + s * (side + 4.);
            for (mat, below, above) in [(shake, -0.5, 3.), (snow, 3., 6.)] {
                m = m.carved(
                    [x.min(middle), start - 4.5, high - 4.],
                    [x.max(middle), end + 4.5, peak + above],
                    &[
                        slope(s, above),
                        raster::cut([-s * 0.58, 0., -1.], [middle, 0., peak + below]),
                    ],
                    mat,
                );
            }
            for y in [start - 1., end + 1.] {
                m = m
                    .capsule([x, y, high - 2.], [middle, y, peak], 1.8, shake)
                    .capsule(
                        [middle, y, high + 3.],
                        [middle + s * side * 0.38, y, peak - side * 0.22],
                        1.2,
                        shake,
                    );
            }
        }
        let flue = [middle + side * 0.48, start + 24., peak - side * 0.3];
        m = m
            .cylinder(flue, 2, 3., 29., iron)
            .cylinder([flue[0], flue[1], flue[2] + 25.], 2, 4., 2.5, iron)
            .cylinder([flue[0], flue[1], flue[2] + 29.], 2, 3.5, 1.6, snow);
    }
    m
}

/// Every wall tile that some stop needs.
pub fn walls() -> HashSet<Look> {
    Stop::ALL
        .into_iter()
        .flat_map(|stop| {
            let map = Map::of(stop);
            map.cells()
                .filter_map(|(cell, _)| map.wall(stop, cell.x, cell.y))
                .collect::<Vec<_>>()
        })
        .collect()
}

pub fn bounds(stop: Stop) -> IRect {
    // Whoever looks for a way asks this for every tile.
    static ALL: LazyLock<Vec<(Stop, IRect)>> = LazyLock::new(|| {
        let of = |stop: Stop| {
            let map = Map::of(stop);
            let size = map.size();
            IRect::from_corners(MAP_CORNER, MAP_CORNER + size - 1)
        };
        Stop::ALL.map(|stop| (stop, of(stop))).to_vec()
    });
    let found = ALL.iter().find(|(other, _)| *other == stop);
    found.map(|(_, bounds)| *bounds).unwrap()
}

/// One strip for every stop. Worn yellow stripes line up with the steps of the four cars.
pub fn paint_platform(seen: Seen) -> (Image, Vec2) {
    raster::ground(seen, 32.0, PLATFORM_LENGTH as f32 * 16.0, |x, y| {
        let grit = raster::noise(x as i32, y as i32);
        let stains = raster::clouds(x / 14.0, y / 14.0);
        let snow = raster::clouds(x / 22.0 + 40.0, y / 22.0);
        let along = MAP_CORNER.y as f32 + y / 16.0;
        let across = (along - side_door(along).y).abs();
        let step = across < DOOR_HALF && x < 21.;
        let seam = x.rem_euclid(16.0) < 1.0 || y.rem_euclid(32.0) < 1.0;
        let crack = (raster::clouds(x / 30.0, y / 30.0 + 9.0) - 0.5).abs() < 0.006;
        let level = 1.1 + stains * 1.5 + grit * 0.25;
        Some(match () {
            _ if step && (x + y).rem_euclid(8.0) < 4.0 && grit > 0.12 => tone(&OCHRE, level + 1.4),
            _ if snow > 0.6 - (x / 32.0).powi(3) * 0.12 => tone(&SNOW, 0.7 + snow * 2.2),
            _ if seam || crack => tone(&STONE, 0.6),
            _ if x > 30.0 => tone(&STONE, level + 1.0),
            _ if (5.0..8.0).contains(&x) && stains < 0.55 => tone(&OCHRE, level + 0.4),
            _ => tone(&STONE, level),
        })
    })
}

/// Boots leave tracks in drifts and on the snowy boards, clear of signs
/// and working surfaces.
pub fn takes_prints(stop: Stop, tile: Vec2) -> bool {
    let map = Map::of(stop);
    let at = tile - MAP_CORNER.as_vec2();
    let IVec2 { x, y } = at.floor().as_ivec2();
    let symbol = map.at(x, y);
    x >= 2
        && matches!(
            symbol,
            b' ' | b',' | b'm' | b'w' | b'c' | b's' | b'^' | b'$' | b'~'
        )
        && !map.is_indoors(x, y)
        && !map.is_ice(x, y)
        && map
            .square
            .is_none_or(|center| tile.distance_squared(center) > 30.)
        && (stop != Stop::Station || station::floor::markings(at * 16., 0.5).is_none())
}

/// Floors and paths of a stop as one picture.
pub fn paint_ground(seen: Seen, stop: Stop) -> (Image, Vec2) {
    paint_with_weather(seen, stop, None)
}

fn paint_with_weather(seen: Seen, stop: Stop, field: Option<&Grain>) -> (Image, Vec2) {
    // Don't distort the shoreline twice per pixel on a map without water.
    let shore = Map::of(stop)
        .cells()
        .any(|(_, mark)| matches!(mark, b'-' | b'A'));
    colour_floor(seen, stop, field, shore)
}

fn colour_floor(seen: Seen, stop: Stop, field: Option<&Grain>, has_ice: bool) -> (Image, Vec2) {
    debug_assert!(field.is_none() || seen == Seen::Slanted);
    let map = Map::of(stop);
    let size = Vec2::new(map.width() as f32, map.rows.len() as f32) * 16.0;
    let middles = |wanted: u8| -> Vec<Vec2> {
        map.cells()
            .filter(|(_, symbol)| *symbol == wanted)
            .map(|(cell, _)| cell.as_vec2() * 16.0 + 8.0)
            .collect()
    };
    let (coal, vehicles, trees) = (middles(b'c'), middles(b'W'), middles(b'T'));
    let square = middles(b'&').first().copied();
    let arena = boss_kind(stop);
    raster::ground(seen, size.x, size.y, |x, y| {
        let here = Vec2::new(x, y);
        let cell = |x: f32, y: f32| ((x / 16.0) as i32, (y / 16.0) as i32);
        let (column, row) = cell(x, y);
        let grit = raster::noise(x as i32, y as i32);
        if column < 2 {
            return None;
        }
        let [stains, snow] = field.map_or_else(|| grain::weather(x, y), |grid| grid.at(x, y));
        let blown = |cover: f32| (snow > cover).then(|| tone(&SNOW, 0.7 + snow * 2.2));
        if let Some(centre) = square
            && (column >= map.original.x || row >= map.original.y)
            && let Some(paint) =
                districts::surface(stop, here, map.at(column, row), grit, centre, snow)
        {
            return Some(paint);
        }
        if let Some(kind) = arena
            && let Some(paint) = arenas::markings(kind, here, grit, snow, stains)
        {
            return Some(paint);
        }
        if stop == Stop::Station
            && let Some(paint) = station::floor::markings(here, grit)
        {
            return Some(paint);
        }
        if map.is_indoors(column, row) {
            let level = 0.5 + stains * 1.7 + grit * 0.3;
            // The places with a whole roof.
            let cover = if stop.is_roofed() { 2.0 } else { 0.63 };
            return blown(cover).or(Some(match stop {
                Stop::Post | Stop::Timber | Stop::Village | Stop::Camp => {
                    let gap = y.rem_euclid(5.0) < 1.0;
                    tone(&WOOD, if gap { 0.4 } else { level })
                }
                Stop::Halt | Stop::Yard | Stop::Signals => {
                    let tile = (x / 8.0) as i32 + (y / 8.0) as i32;
                    let missing = raster::noise((x / 8.0) as i32, (y / 8.0) as i32) > 0.84;
                    match (missing, tile % 2 == 0) {
                        (true, _) => tone(&STONE, level * 0.6),
                        (_, true) => tone(&BRICK, level),
                        _ => tone(&LINING, level),
                    }
                }
                Stop::Pit => match rails(x, y) {
                    Some(iron) => iron,
                    None => tone(&SOIL, stains * 1.5 + grit * 0.5),
                },
                Stop::Glasshouse => {
                    // Boards along the middle, and earth that has not been frozen for a long time.
                    let is_aisle = GLASS_ROOFS.iter().any(|(front, _)| row == front - 2);
                    let (gap, edge) = (x.rem_euclid(5.0) < 1.0, y.rem_euclid(16.0));
                    match is_aisle && (3.0..13.0).contains(&edge) && stains < 0.7 {
                        true => tone(&DARK_WOOD, if gap { 0.3 } else { level + 0.5 }),
                        false => tone(&SOIL, 0.3 + stains * 1.6 + grit * 0.5),
                    }
                }
                Stop::Express => {
                    // A runner along the aisle, and boards under the seats.
                    let aisle = (10 * 16 + 3..12 * 16 - 3).contains(&(x as i32));
                    let worn = raster::clouds(x / 9.0, y / 16.0) > 0.58;
                    match (aisle, worn || column > 14) {
                        (true, false) => tone(&RED, level),
                        _ => tone(
                            &DARK_WOOD,
                            if x.rem_euclid(5.0) < 1.0 { 0.4 } else { level },
                        ),
                    }
                }
                Stop::Lake => {
                    let plank = x.rem_euclid(6.0) < 1.0 || y.rem_euclid(44.0) < 1.0;
                    let rusted = raster::clouds(x / 20.0 + 3.0, y / 20.0) > 0.55;
                    match (plank, rusted) {
                        (true, _) => tone(&RUST, 0.2),
                        (_, true) => tone(&RUST, level),
                        _ => tone(&HULL, level),
                    }
                }
                Stop::Station => station::floor::floor(here, level, grit),
                Stop::ColdStore => {
                    let seam = x.rem_euclid(32.0) < 1.0 || y.rem_euclid(32.0) < 1.0;
                    let frozen = raster::clouds(x / 34.0 + 9.0, y / 34.0) > 0.6;
                    match (seam, is_bay_number(x, y) && grit < 0.85) {
                        (true, _) => tone(&STONE, 0.3),
                        (_, true) => tone(&OCHRE, level + 0.6),
                        _ if frozen => tone(&ICE, level + 0.2),
                        _ => tone(&STONE, level),
                    }
                }
                Stop::Boulevard | Stop::TowerBlock | Stop::Parking | Stop::Skyline => {
                    city::floor(stop, x, y, level)
                }
                Stop::IceShelf | Stop::Caravan | Stop::DrillCamp | Stop::Crevasse => {
                    tone(&ICE, level)
                }
                Stop::Laboratory | Stop::Array | Stop::Ward | Stop::Vault => {
                    clean_floor(x, y, level)
                }
                Stop::Foundry => {
                    let seam = x.rem_euclid(16.0) < 1.0 || y.rem_euclid(16.0) < 1.0;
                    tone(&BRICK, if seam { 0.35 } else { level + 0.2 })
                }
                Stop::Sawmill => {
                    let plank = x.rem_euclid(5.0) < 1.0;
                    tone(&DARK_WOOD, if plank { 0.35 } else { level + 0.3 })
                }
                Stop::Observatory => {
                    let metal = x.rem_euclid(24.0) < 1.0 || y.rem_euclid(24.0) < 1.0;
                    tone(&HULL, if metal { 0.35 } else { level })
                }
                Stop::Breakwater | Stop::Flooded => {
                    let plank = x.rem_euclid(6.0) < 1.0 || y.rem_euclid(40.0) < 1.0;
                    if plank {
                        tone(&RUST, 0.25)
                    } else {
                        tone(&HULL, level)
                    }
                }
            }));
        }
        if map.is_footing(column, row) {
            return blown(0.56).or(Some(tone(&STONE, 0.5 + stains * 1.3 + grit * 0.3)));
        }
        if stop == Stop::Array {
            let from = here - (institute::PAD.as_vec2() + 0.5) * 16.0;
            if let Some(pad) = painted_pad(from.x, from.y, grit).filter(|_| snow < 0.6) {
                return Some(pad);
            }
        }
        if stop == Stop::Pit {
            if map.at(column, row) == b'X' {
                return Some(tone(&COAL, stains * 1.2 + grit * 0.3));
            }
            if let Some(iron) = rails(x, y).filter(|_| row < 15 && snow < 0.6) {
                return Some(iron);
            }
        }
        // The warmth behind the glass keeps the ground around it bare.
        if stop == Stop::Glasshouse {
            let thaw = (raster::clouds(x / 10.0, y / 10.0) - 0.3) * 26.0;
            let is_near = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
                .iter()
                .map(|(across, along)| cell(x + across * thaw, y + along * thaw))
                .any(|(column, row)| map.is_footing(column, row));
            if is_near {
                return Some(tone(&SOIL, 0.9 + stains * 1.4 + grit * 0.5));
            }
        }
        // The edge of the ice winds along the shore.
        if has_ice {
            let shore = |phase: f32| (raster::clouds(x / 18.0 + phase, y / 18.0) - 0.5) * 22.0;
            let (over, along) = cell((x + shore(0.0)).max(0.0), (y + shore(70.0)).max(0.0));
            if map.is_ice(over, along) {
                return blown(0.62).or_else(|| Some(ice(x, y)));
            }
        }
        if coal
            .iter()
            .any(|heap| heap.distance(here) + stains * 40.0 < 48.0)
        {
            return Some(tone(&COAL, 1.2 + stains * 2.0 + grit));
        }
        // Whatever was parked here came from the far side and sank in.
        let wander = (raster::smooth_noise(y / 40.0, 7.0) - 0.5) * 14.0;
        let is_rut = vehicles.iter().any(|vehicle| {
            let from = here - vehicle - 8.0;
            (-120.0..0.0).contains(&from.y)
                && ((from.x + wander).abs() - 10.0).abs() < 4.0
                && stains < 0.6
        });
        if is_rut {
            let tread = y.rem_euclid(4.0) < 2.0;
            return Some(tone(&SOOT, if tread { 1.2 } else { 2.1 } + grit * 0.4));
        }
        if stop.land() == Land::City {
            // What stands on the road stands in the middle of it.
            let is_road = |cell: IVec2| matches!(map.at(cell.x, cell.y), b',' | b't' | b'U' | b'@');
            let here = IVec2::new(column, row);
            let goes_along = is_road(here + IVec2::NEG_Y * 4) || is_road(here + IVec2::Y * 4);
            if (is_road(here) || is_road(here + IVec2::X) && is_road(here + IVec2::NEG_X))
                && let Some(road) = city::road(stop, x, y, goes_along, snow)
            {
                return Some(road);
            }
            // The rails of the open street would run into the houses.
            if (city::RAILS.0..city::RAILS.1).contains(&(x + (stains - 0.5) * 24.0)) {
                return Some(tone(&SNOW, 0.7 + snow * 2.2));
            }
        }
        // Under the trees the snow is thin, and beside the works it is black near the line.
        let bare = match stop.land() {
            Land::Woods => trees
                .iter()
                .map(|tree| 1.0 - here.distance(*tree) / 26.0)
                .fold(0.0, f32::max),
            Land::Institute => 0.0,
            Land::Works | Land::City => 0.55 - (x - 32.0) / 176.0,
            Land::Waste | Land::Ice => 0.0,
        };
        if grit * 0.45 + stains * 0.75 < bare {
            return Some(match stop.land() {
                Land::Woods => tone(&SOIL, 1.1 + stains * 1.6 + grit * 0.5),
                _ => tone(&SOOT, 1.9 + stains * 1.8 + grit * 0.4),
            });
        }
        // Feet have worn the paths, so their edges are ragged.
        let ragged = |phase: f32| (raster::smooth_noise(x / 6.0 + phase, y / 6.0) - 0.5) * 14.0;
        let (column, row) = cell((x + ragged(0.0)).max(0.0), (y + ragged(50.0)).max(0.0));
        let step = raster::noise((x / 4.0) as i32, (y / 4.0) as i32);
        // Where they stand they have stood for a long time.
        let is_trodden = match map.at(column, row) {
            b',' => step > 0.2 && stop.land() != Land::City,
            b'm' => stop == Stop::Camp && step > 0.45,
            _ => false,
        };
        is_trodden.then(|| tone(&SOOT, 1.3 + step * 1.0 + grit * 0.4))
    })
}

/// The narrow track on which they brought the coal out, from the face to the platform. The cart follows
/// `pit::Track` along it.
fn rails(x: f32, y: f32) -> Option<u32> {
    let grit = raster::noise(x as i32, y as i32);
    let along_x = |line: f32, from: f32, to: f32| (y - line, x, (from..to).contains(&x));
    let along_y = |line: f32, from: f32, to: f32| (x - line, y, (from..to).contains(&y));
    // Around this place, on the side of it that lies in the bend.
    let bend = |middle: Vec2, side: Vec2| {
        let out = (Vec2::new(x, y) - middle) * side;
        let is_there = out.cmpge(Vec2::ZERO).all();
        (out.length() - 16.0, out.to_angle() * 16.0, is_there)
    };
    [
        // Along the gallery, down to the mouth, and across to the platform.
        along_x(104.0, 168.0, 392.0),
        bend(Vec2::new(168.0, 120.0), Vec2::NEG_ONE),
        along_y(152.0, 120.0, 200.0),
        bend(Vec2::new(136.0, 200.0), Vec2::ONE),
        along_x(216.0, 32.0, 136.0),
        // And the points to the bay behind the boards.
        bend(Vec2::new(264.0, 120.0), Vec2::NEG_ONE),
        along_y(248.0, 120.0, 161.0),
    ]
    .into_iter()
    .filter(|(aside, _, is_there)| *is_there && aside.abs() < 7.0)
    .find_map(|(aside, along, _)| {
        let is_rail = (aside.abs() - 4.5).abs() < 0.8;
        let is_sleeper = along.rem_euclid(8.0) < 3.0;
        match (is_rail, is_sleeper) {
            (true, _) => Some(tone(&IRON, 2.6 + grit)),
            (_, true) => Some(tone(&DARK_WOOD, 1.4 + grit)),
            _ => None,
        }
    })
}

/// Black where one looks into the water, milky where air has frozen in, with old cracks.
fn ice(x: f32, y: f32) -> u32 {
    let bend = raster::clouds(x / 40.0, y / 40.0) * 30.0;
    let crack = |along: f32, seed: f32| {
        let at = raster::smooth_noise(along / 26.0, seed) * 34.0;
        ((along * 0.6 + at + x - y).rem_euclid(97.0) - 48.0).abs() < 0.6
    };
    let depth = raster::clouds((x + bend) / 26.0, (y - bend) / 26.0 + 30.0);
    match crack(x + y, 3.0) || crack(x * 1.7 - y * 0.4 + 200.0, 8.0) {
        true => tone(&ICE, 3.1),
        false => tone(
            &ICE,
            0.15 + depth * 2.4 + raster::noise(x as i32, y as i32) * 0.15,
        ),
    }
}

/// Numbers of the bays on the floor of the cold store, each at the tile where it starts.
const BAYS: [(i32, i32, usize); 6] = [
    (4, 5, 1),
    (11, 5, 2),
    (4, 9, 3),
    (12, 9, 4),
    (8, 11, 5),
    (12, 14, 6),
];

fn is_bay_number(x: f32, y: f32) -> bool {
    const SIZE: f32 = 5.0;
    BAYS.iter().any(|&(column, row, number)| {
        // The digits read along +y, like the lettering on the train.
        let across = ((row + 1) * 16) as f32 - y;
        let down = x - (column * 16) as f32;
        let block = Vec2::new(across, down) / SIZE;
        block.cmpge(Vec2::ZERO).all()
            && block.x < 3.0
            && block.y < 5.0
            && DIGITS[number] >> (14 - (block.y as i32 * 3 + block.x as i32)) & 1 == 1
    })
}

/// What jumps out of it. `finds` are the things that nobody has found yet, in the order they turn up.
fn fill(
    run: &mut Run,
    stop: Stop,
    kind: RichKind,
    symbol: u8,
    finds: &mut Vec<Kind>,
) -> (f32, Vec<Loot>) {
    let more = run.count_for(None, Perk::Hoarder);
    let luck = [Loot::Coal, Loot::Wood, Loot::Scrap].map(|loot| (loot, run.luck_with(loot)));
    let heap = |loot: Loot, count: usize| {
        let luck = luck.iter().find(|(other, _)| *other == loot);
        let luck = luck.map_or(0, |(_, luck)| *luck as isize);
        vec![loot; (count + more).saturating_add_signed(luck)]
    };
    let has_gun = run.people().any(|person| !person.guns.is_empty());
    // Whoever has it already finds a little scrap there.
    let prize = |run: &Run| match stop {
        Stop::Pit => (!run.has_made(Recipe::PitLamp)).then_some(Loot::Made(Recipe::PitLamp)),
        Stop::Flooded if run.blueprint_offer.is_none() => facility_blueprints(run, stop, b'Q')
            .map(|(first, second)| Loot::Blueprints(first, second)),
        _ => finds_only_there(run, stop).map(Loot::Find),
    };
    let small = |rng: &mut fastrand::Rng| match rng.u8(0..10) {
        0..=2 => Loot::Coal,
        3..=4 => Loot::Scrap,
        5..=6 if has_gun => Loot::Rounds,
        7 => Loot::Flare,
        _ => Loot::Wood,
    };
    match kind {
        RichKind::Coal => (3.0, heap(Loot::Coal, 3)),
        RichKind::Scrap => (3.0, heap(Loot::Scrap, 3)),
        RichKind::Wood => (2.0, heap(Loot::Wood, 3)),
        RichKind::Tree => (3.0, heap(Loot::Wood, 2)),
        RichKind::Wreck => {
            let mut yields = heap(Loot::Scrap, 5);
            yields.push(Loot::Coal);
            (6.0, yields)
        }
        RichKind::Crate if symbol == b'b' => (1.0, vec![small(&mut run.rng), small(&mut run.rng)]),
        RichKind::Salvage(_) => (1.0, vec![Loot::Flare, Loot::Coal]),
        RichKind::Crate => (1.0, heap(Loot::Wood, 2)),
        RichKind::Door => (4.0, Vec::new()),
        RichKind::Prize => (
            3.0,
            [Some(Loot::Scrap), prize(run)]
                .into_iter()
                .flatten()
                .collect(),
        ),
        RichKind::Locker | RichKind::Chest => {
            let mut yields = vec![Loot::Scrap, small(&mut run.rng)];
            let is_kept = matches!(symbol, b'K' | b'P');
            if let Some((first, second)) = facility_blueprints(run, stop, symbol) {
                yields.push(Loot::Blueprints(first, second));
            } else if is_kept || run.rng.f32() < FIND_IN_A_LOCKER {
                yields.extend(finds.pop().map(Loot::Find));
            }
            (2.0, yields)
        }
    }
}

/// What is at this stop and nowhere else, if nobody has it yet.
fn finds_only_there(run: &Run, stop: Stop) -> Option<Kind> {
    FOUND
        .into_iter()
        .filter(|kind| kind.only_at() == Some(stop))
        .find(|kind| !run.has_found(*kind))
}

/// Each hand-drawn facility hides one shared choice in its marked locker. The pairs make the
/// branches worth revisiting for different crews without teaching the same armoury recipe again.
fn facility_blueprints(run: &Run, stop: Stop, symbol: u8) -> Option<(Recipe, Recipe)> {
    let candidates: &[Recipe] = match (stop, symbol) {
        (Stop::Foundry, b'K') => &[Recipe::Longarm, Recipe::Hot, Recipe::Spike, Recipe::Barrel],
        (Stop::Sawmill, b'K') => &[Recipe::Drum, Recipe::Spike, Recipe::Scattergun, Recipe::Hot],
        (Stop::Observatory, b'K') => &[
            Recipe::Organ,
            Recipe::Barrel,
            Recipe::Longarm,
            Recipe::Drum,
            Recipe::Hot,
            Recipe::Spike,
        ],
        (Stop::Breakwater, b'P') => &[Recipe::Scattergun, Recipe::Hot, Recipe::Spike, Recipe::Drum],
        (Stop::Skyline, b'K') => &[
            Recipe::Scattergun,
            Recipe::Longarm,
            Recipe::Barrel,
            Recipe::Drum,
        ],
        (Stop::Crevasse, b'K') => &[Recipe::Organ, Recipe::Spike, Recipe::Longarm, Recipe::Hot],
        (Stop::Vault, b'K') => &[Recipe::Organ, Recipe::Hot, Recipe::Drum, Recipe::Barrel],
        (Stop::Flooded, b'Q') => &[Recipe::Longarm, Recipe::Hot, Recipe::Spike, Recipe::Barrel],
        _ => return None,
    };
    let drawing_due = run.drawing_due();
    let mut unseen = candidates
        .iter()
        .copied()
        .filter(|recipe| !run.known.contains(recipe) && Some(*recipe) != drawing_due);
    Some((unseen.next()?, unseen.next()?))
}

/// What it lies in there.
fn prize_look(stop: Stop) -> Look {
    match stop {
        Stop::Camp => Look::LampCase,
        Stop::Pit => Look::MinersChest,
        _ => Look::SeedCabinet,
    }
}

/// Tiles of a stop that only ice carries.
pub fn ice_of(stop: Stop) -> HashSet<IVec2> {
    let map = Map::of(stop);
    map.cells()
        .filter(|(cell, symbol)| *symbol != b'A' && map.is_ice(cell.x, cell.y))
        .map(|(cell, _)| MAP_CORNER + cell)
        .collect()
}

/// Tiles of a stop that lie inside its buildings.
pub fn indoors(stop: Stop) -> HashSet<IVec2> {
    let map = Map::of(stop);
    map.cells()
        .filter(|(cell, _)| map.is_indoors(cell.x, cell.y))
        .map(|(cell, _)| MAP_CORNER + cell)
        .collect()
}

/// Solid tiles under each map symbol, in world coordinates.
fn footprint(cell: IVec2, symbol: u8) -> Vec<IVec2> {
    let reach = match symbol {
        b' ' | b'=' | b',' | b'.' | b'-' | b'm' | b'n' | b'@' | b'^' | b'~' | b'$' | b':' => {
            return Vec::new();
        }
        b'&' => IVec2::splat(2),
        b'*' => IVec2::ONE,
        b'W' => return truck_tiles(cell).collect(),
        b'S' | b'F' => IVec2::Y,
        b'C' => IVec2::new(1, 2),
        b'H' | b'Z' | b'A' | b'O' | b'D' => IVec2::ONE,
        b'M' => IVec2::X,
        b't' => IVec2::new(1, 4),
        b'U' => IVec2::new(1, 2),
        b'G' => IVec2::new(2, 1),
        _ => return vec![cell],
    };
    let mut tiles = Vec::new();
    for x in -reach.x..=reach.x {
        for y in -reach.y..=reach.y {
            // The bow narrows to a point on the left.
            if symbol != b'A' || x >= 0 || y == 0 {
                tiles.push(cell + IVec2::new(x, y));
            }
        }
    }
    tiles
}

/// Half of what a thing covers on the ground, in pixels, where that is clearly less than its tiles.
fn half_of(symbol: u8) -> Option<Vec2> {
    let (x, y) = match symbol {
        b'a' => (3.5, 3.5),
        b'T' | b'L' | b'|' => (4.0, 4.0),
        b'h' => (5.5, 5.5),
        b'I' | b'[' | b']' | b'_' => (7.0, 7.0),
        b'B' => (6.0, 8.0),
        b'S' | b'F' => (4.0, 21.0),
        b'C' => (20.0, 40.0),
        b'H' | b'Z' => (21.0, 21.0),
        b'G' => (36.0, 22.0),
        b't' => TRAM_HALF.into(),
        b'U' => BUS_HALF.into(),
        b'j' | b'(' => (3.0, 3.0),
        b'O' => (18.0, 18.0),
        b'D' => (10.0, 11.0),
        _ => return None,
    };
    Some(Vec2::new(x, y))
}

/// What stands on the blocked tiles of a stop, for everything that does not fill them. The middle of
/// somebody who leans on a wall still stays out of its tile, because shots and eyes go by whole tiles.
pub fn slim(stop: Stop) -> HashMap<IVec2, Vec<Rect>> {
    let map = Map::of(stop);
    // Rock and boards are thicker than any masonry.
    let wall = if stop.ruin() == Ruin::Gallery {
        0.4
    } else {
        0.25
    };
    let mut slim = HashMap::default();
    for (cell, symbol) in map.cells() {
        let own = MAP_CORNER + cell;
        let middle = own.as_vec2() + 0.5;
        if symbol == b'#' {
            let goes_on =
                |way: IVec2| matches!(map.at(cell.x + way.x, cell.y + way.y), b'#' | b'J');
            let reach = |way: IVec2| if goes_on(way) { 0.5 } else { wall };
            let along_x = Rect::new(
                middle.x - reach(IVec2::NEG_X),
                middle.y - wall,
                middle.x + reach(IVec2::X),
                middle.y + wall,
            );
            let along_y = Rect::new(
                middle.x - wall,
                middle.y - reach(IVec2::NEG_Y),
                middle.x + wall,
                middle.y + reach(IVec2::Y),
            );
            slim.insert(own, vec![along_x, along_y]);
            continue;
        }
        let Some(half) = half_of(symbol) else {
            continue;
        };
        let whole = Rect::from_center_half_size(middle, half / 16.0);
        for tile in footprint(own, symbol) {
            let part = whole.intersect(Rect::from_corners(tile.as_vec2(), tile.as_vec2() + 1.0));
            slim.insert(tile, if part.is_empty() { vec![] } else { vec![part] });
        }
    }
    slim
}

/// Builds the stop and returns the tiles nobody can walk on, and those that stop a bullet.
pub fn spawn_stop(
    commands: &mut Commands,
    art: &Art,
    run: &mut Run,
    stop: Stop,
    offset: f32,
) -> (HashSet<IVec2>, HashSet<IVec2>) {
    let map = Map::of(stop);
    let mut blocked = HashSet::default();
    let mut cover = HashSet::default();
    let shifted = |tile: Vec2, height: f32| Pos::at(tile + Vec2::Y * offset, height);
    let corner = MAP_CORNER.as_vec2();
    let scene = backdrop(stop);
    commands.spawn((
        AtStop,
        Plot {
            length: (map.rows.len() as i32).max(PLATFORM_LENGTH) as f32,
            crossing: scene
                .iter()
                .find(|thing| thing.crosses)
                .map(|thing| thing.at.tile.y - corner.y),
        },
        shifted(corner, 0.0),
        Layer::Ground,
        Nudge(30.0),
        art.sprite(Look::StopGround(stop)),
    ));

    commands.spawn((
        AtStop,
        shifted(corner, 0.0),
        Layer::Ground,
        Nudge(30.0),
        art.sprite(Look::Platform),
    ));
    if stop == Stop::Flooded {
        for cell in ice_of(stop) {
            let (mut sprite, anchor) = art.sprite(Look::IceHole);
            sprite.custom_size = Some(Vec2::splat(17.0));
            sprite.color = Color::srgb(0.28, 0.52, 0.72);
            commands.spawn((
                AtStop,
                spots::FloodWater,
                shifted(cell.as_vec2() + 0.5, 0.0),
                Layer::Ground,
                Nudge(31.1),
                sprite,
                anchor,
                Visibility::Hidden,
            ));
        }
    }
    // Concrete blocks mark where the platform continues past the end of the walkable snow.
    let rear = (map.rows.len() as i32 + 2..PLATFORM_LENGTH)
        .step_by(5)
        .map(|row| Thing::new(Look::Barriers, corner.x + 2.8, corner.y + row as f32));
    for thing in scene.into_iter().chain(rear).chain(banks(stop)) {
        let mut entity = commands.spawn((
            AtStop,
            shifted(thing.at.tile, thing.at.height),
            thing.layer,
            Nudge(thing.nudge),
            art.sprite(thing.look),
        ));
        if let Some(glow) = thing.glow {
            entity.insert(glow);
        }
        // What crosses the track and the houses with numbers are in pieces, which would not fade as one.
        // The hill opens by itself.
        let stays_solid =
            thing.crosses || matches!(thing.look, Look::Hill | Look::HousingBlock { .. });
        if thing.layer == Layer::NearSide
            && !stays_solid
            && let Some(hides) = Hides::of(thing.look, art)
        {
            entity.insert(hides);
        }
        match thing.look {
            Look::PlaceName(stop) => {
                // A reading light in front of the letters. A bulb buried
                // inside the board shines through only the central strokes.
                let at = shifted(thing.at.tile + Vec2::X * 1.15, thing.at.height + 11.);
                let colour = districts::colour(stop.land()).lerp(Vec3::ONE, 0.8);
                commands.spawn((
                    AtStop,
                    at,
                    Soft,
                    Visibility::default(),
                    Glow::new(colour, 113., 1.08),
                ));
                continue;
            }
            Look::Hill => entity.insert(spots::Hill),
            Look::GlassRoof(_) => {
                let cell = (thing.at.tile - 0.5).as_ivec2() - MAP_CORNER;
                match glass_house(cell) {
                    Some((_, tiles)) => entity.insert(spots::Glazing(tiles, 0.08)),
                    None => &mut entity,
                }
            }
            Look::PitProps { .. } => entity.insert((spots::UnderTheHill, crate::pit::show::Beam)),
            _ => &mut entity,
        };
    }

    if stop == Stop::Pit {
        let mouth = HILL_AT + Vec2::new(5.5, 0.6);
        commands.spawn((AtStop, shifted(mouth, 0.0), Layer::NearSide, spots::mouth()));
        crate::pit::set_up(commands, art, run, offset, &mut blocked, &mut cover);
    }

    if let Some(kind) = boss_kind(stop) {
        arenas::install(commands, art, stop, kind, offset);
    } else {
        fronts::install(commands, art, stop, offset);
    }
    let mut finds = run.still_out_there();
    run.rng.mix(&mut finds);
    let mut places = Vec::new();
    let mut seats = Vec::new();
    // As long as the sun is up they sleep in the warmth behind the glass. That is settled now, or dusk
    // would wake them at another moment on every computer.
    let is_warm = stop == Stop::Glasshouse && daylight(run.hour) > 0.0;
    let mut lockers: Vec<(Entity, Rich)> = Vec::new();
    let mut tower = None;
    let is_ice = stop.land() == Land::Ice;
    // Rotate the planting order in different places instead of using the
    // same seed for two neighbouring trees in a row of identical cells.
    let mut trees = (stop as usize * 7) % TREES as usize;
    for (cell, symbol) in map.cells() {
        let (column, row) = (cell.x, cell.y);
        let tile = corner + cell.as_vec2() + 0.5;
        let mut put_at = |look: Look, tile: Vec2| -> Entity {
            let mut thing = commands.spawn((
                AtStop,
                shifted(tile, 0.0),
                Layer::NearSide,
                // A tank is so wide that a tree at its corner would tie with it.
                Nudge(if look == Look::Tank { -0.5 } else { 0.0 }),
                art.sprite(look),
            ));
            if let Some(hides) = Hides::of(look, art) {
                thing.insert(hides);
            }
            let is_wall = symbol == b'#';
            if stop == Stop::Pit && (is_wall || map.is_indoors(column, row)) {
                thing.insert(spots::UnderTheHill);
            }
            thing.id()
        };
        let mut put = |look: Look| put_at(look, tile);
        let mut stand = |look: Look| {
            put(look);
        };
        let mut rich = None;
        match symbol {
            b'#' => {
                if let Some(wall) = map.wall(stop, column, row) {
                    let wall = put(wall);
                    // Those on the side of the viewer.
                    let house = (stop == Stop::Glasshouse)
                        .then(|| glass_house(IVec2::new(column, row)))
                        .flatten()
                        .filter(|(last, _)| last.x == column || last.y == row);
                    if let Some((_, tiles)) = house {
                        commands.entity(wall).insert(spots::Glazing(tiles, 0.3));
                    }
                }
            }
            b'*' if let Some(shelter) = districts::shelter(stop, cell) => {
                let entity = put(Look::Shelter(shelter, false));
                commands
                    .entity(entity)
                    .insert(crate::expedition::shelters::frozen(shelter));
            }
            b'&' | b'*' => {
                let spire = symbol == b'&';
                let land = stop.land();
                let look = if spire {
                    Look::Monument(stop)
                } else {
                    Look::Outpost(land)
                };
                let entity = put(look);
                if spire {
                    commands.entity(entity).insert(Landmark);
                    crate::expedition::lights::install(commands, art, stop, shifted(tile, 0.));
                }
                let (radius, lift) = if spire { (210., 66.) } else { (92., 35.) };
                commands.entity(entity).insert((
                    Soft,
                    Glow::new(districts::colour(land), radius, 1.15)
                        .lifted(lift)
                        .halo(radius * 0.35, 0.34, lift),
                ));
            }
            b'^' | b'~' | b'$' => crate::expedition::watch::post(run, symbol, tile),
            b'+' if is_ice => {
                let seam = (column + row * 3).rem_euclid(4) as u8;
                let wall = put(Look::Frozen(Frozen::Seam(seam)));
                commands.entity(wall).insert(crate::expedition::Brittle);
            }
            b'+' => {
                let across = [-1, 1]
                    .iter()
                    .any(|side| map.at(column + side, row) == b'+');
                stand(Look::Bollard(stop.land(), across));
            }
            b':' => {
                commands.spawn((
                    AtStop,
                    crate::expedition::Indicator,
                    shifted(tile, 0.6),
                    Layer::Ground,
                    Nudge(31.3),
                    art.sprite(Look::Dot),
                ));
            }
            b'%' => {
                let stand = put(Look::Salvage(stop));
                // A little spill from the yellow hazard band. Save the
                // distinct colour of each mechanism for when it fires.
                commands.entity(stand).insert((
                    Soft,
                    Glow::new(Vec3::new(1., 0.74, 0.22), 47., 0.64).lifted(6.),
                ));
                rich = Some((stand, RichKind::Salvage(stop)));
            }
            b'(' => stand(Look::Freight(crate::art::monuments::freight::Part::Pole)),
            b'{' => stand(Look::Freight(crate::art::monuments::freight::Part::Pier)),
            b';' => {
                let post = put(Look::Freight(
                    crate::art::monuments::freight::Part::Landing(false),
                ));
                commands.entity(post).insert((
                    Soft,
                    crate::expedition::freight::Landing,
                    Glow::new(Vec3::new(1., 0.79, 0.48), 121., 0.)
                        .lifted(47.)
                        .halo(24., 0., 47.),
                ));
            }
            b'!' | b'?' | b'<' | b'>' | b'}' => {
                let land = stop.land();
                let look = match symbol {
                    b'!' => Look::Activator(land),
                    b'?' => Look::Strongbox(stop, false),
                    b'}' => Look::Freight(crate::art::monuments::freight::Part::Desk),
                    _ => Look::TramStop(0),
                };
                let entity = put(look);
                if symbol == b'}' {
                    crate::expedition::freight::install(commands, art, stop, tile, offset);
                }
                let colour = if symbol == b'?' {
                    Vec3::new(1., 0.76, 0.25)
                } else {
                    districts::colour(land)
                };
                let device = crate::expedition::Device::for_symbol(symbol);
                commands
                    .entity(entity)
                    .insert((device, crate::interact::Action::Device(device)));
                commands.entity(entity).insert((
                    Soft,
                    Glow::new(colour, 65., 0.8).lifted(18.).halo(25., 0.65, 18.),
                ));
            }
            b'_' => stand(Look::Trade(stop.land())),
            b'I' | b'L' | b'|'
                if map.square.is_some() && (column >= map.original.x || row >= map.original.y) =>
            {
                let fixture = if symbol == b'|' {
                    Street::Local(stop.land())
                } else if symbol == b'I' {
                    Street::column(stop)
                } else {
                    Street::lamp(stop, (row + column) % 3 == 0)
                };
                let street = put(Look::Street(fixture));
                let light = crate::expedition::lights::StreetLamp(fixture);
                commands
                    .entity(street)
                    .insert((light.glow(run.hour, false), light));
            }
            b'I' => stand(Look::Pillar),
            b'[' => stand(Look::BrokenPost),
            b']' => stand(Look::JunctionBox(stop.land())),
            b'q' => stand(Look::QueueRail),
            b'h' => stand(Look::Loudspeakers),
            b'i' => stand(Look::InstrumentBox),
            b'a' => stand(Look::SnowStake),
            b'F' => stand(Look::CoatOnFence),
            b'T' => {
                let stock: [u8; TREES as usize] = match stop.land() {
                    Land::Woods => [5, 7, 0, 9, 1, 4, 8, 10, 6, 3, 5, 11],
                    Land::Waste | Land::Ice => [2, 8, 3, 1, 11, 0, 2, 9, 3, 8, 6, 11],
                    _ => [0, 10, 2, 7, 3, 11, 6, 1, 5, 9, 4, 8],
                };
                let tree = stock[trees];
                trees = (trees + 1) % stock.len();
                rich = Some((put(Look::Tree(tree)), RichKind::Tree));
            }
            b'o' if is_ice => {
                let ice = match (column * 3 + row).rem_euclid(4) as u8 {
                    0 => Frozen::Block,
                    i => Frozen::Shelf(i - 1),
                };
                stand(Look::Frozen(ice));
            }
            b'X' if is_ice => stand(Look::Frozen(Frozen::Rock((column + row * 2) as u8 % 6))),
            b'o' => stand(Look::Boulder),
            b'R' => stand(Look::Rubble),
            b'd' if is_ice => stand(Look::Frozen(Frozen::Dune { large: false })),
            b'd' => stand(Look::Drift { large: false }),
            b'S' => stand(Look::Sign),
            b'W' => {
                rich = Some((put_at(Look::Vehicle, tile + 0.5), RichKind::Wreck));
            }
            b'C' => {
                let halves = things::container(stop as u8 % 3, tile.x, tile.y).map(|mut half| {
                    if let Look::Container { front, .. } = half.look
                        && is_ice
                    {
                        half.look = Look::Frozen(Frozen::Freight { front });
                    }
                    let from_middle = project(half.at.tile - tile, 0.0);
                    let area = moved(art.bounds(half.look), from_middle);
                    (put_at(half.look, half.at.tile), from_middle, area)
                });
                let whole = halves[0].2.union(halves[1].2);
                for (half, from_middle, _) in halves {
                    // Both turn transparent together.
                    let area = moved(whole, -from_middle);
                    commands.entity(half).insert(Hides(area));
                }
            }
            b'H' => stand(Look::Tank),
            b'G' => stand(Look::SignalCabin),
            b'D' => stand(Look::Institute(Piece::SmallDish)),
            b'k' => stand(Look::Institute(Piece::Desk)),
            b'O' => {
                let tank = put(Look::Institute(Piece::Vat(Vat::Full)));
                commands.entity(tank).insert(crate::bosses::tank());
            }
            b'A' => stand(Look::ShipBow),
            b'r' => {
                let is_first = row == PIT_ENTRANCE;
                let basket = put(Look::FireBasket);
                commands.entity(basket).insert(spots::brazier(is_first));
            }
            b'M' => stand(Look::MineCart),
            b't' => stand(Look::Tram),
            b'U' => stand(Look::Bus),
            b'j' => stand(Look::TrafficLight),
            b'Z' => {
                stand(Look::Watchtower);
                tower = Some(tile);
            }
            b'V' => {
                let winch = put(Look::LogWinch);
                commands.entity(winch).insert(spots::winch());
            }
            b'f' => {
                let mast = put(Look::Floodlight);
                commands.entity(mast).insert(spots::Floodlight);
            }
            b'x' => {
                let switch = put(Look::MainsSwitch);
                commands.entity(switch).insert(spots::mains());
                if stop == Stop::Flooded {
                    commands.entity(switch).insert(spots::FloodControl);
                }
            }
            b'Y' => {
                let mast = put(Look::RadioMast);
                commands.entity(mast).insert(Soft).insert(
                    Glow::new(Vec3::new(1.0, 0.16, 0.12), 60.0, 0.25)
                        .flickers(0.8)
                        .lifted(10.0)
                        .halo(26.0, 0.7, 159.0),
                );
            }
            b'@' => {
                if let Some(kind) = boss_kind(stop) {
                    let breed = boss_breed(kind);
                    let boss = new_stranger(breed, false).hunt_at_once().branch_boss(run);
                    spawn_stranger(commands, art, tile + Vec2::Y * offset, 0.0, boss).insert((
                        AtStop,
                        BossRule {
                            kind,
                            announced: false,
                            lost: 0,
                        },
                        crate::bosses::Bout::default(),
                    ));
                }
            }
            b'L' => {
                let lamp = put(Look::LampPost);
                commands.entity(lamp).insert(
                    Glow::new(Vec3::new(1.0, 0.68, 0.36), 100.0, 0.95)
                        .flickers(0.12)
                        .lifted(6.0)
                        .halo(30.0, 0.5, 61.0),
                );
            }
            b'b' | b'B' | b'p' | b'e' => {
                let look = match symbol {
                    b'B' => Look::Bench,
                    b'p' => Look::PalletStack,
                    b'e' => Look::BrokenSledge,
                    _ => Look::SupplyCrate,
                };
                rich = Some((put(look), RichKind::Crate));
            }
            b'J' => {
                let along_x = map.at(column - 1, row) == b'#';
                rich = Some((put(Look::StuckDoor { along_x }), RichKind::Door));
            }
            b'c' => rich = Some((put(Look::CoalHeap), RichKind::Coal)),
            b's' => rich = Some((put(Look::ScrapPile), RichKind::Scrap)),
            b'w' => rich = Some((put(Look::WoodPile), RichKind::Wood)),
            b'l' | b'K' | b'P' => {
                rich = Some((put(Look::Locker), RichKind::Locker));
            }
            b'u' => stand(Look::Seat),
            b'N' => {
                stand(Look::Seat);
                seats.push(tile);
            }
            b'n' if is_warm => seats.push(tile),
            b'm' | b'n' => places.push(tile),
            b'g' => stand(Look::PlantBed {
                seed: (raster::noise(column, row * 7) * f32::from(PLANTS)) as u8,
                green: is_warm,
            }),
            b'Q' => rich = Some((put(prize_look(stop)), RichKind::Prize)),
            _ => {}
        }
        let own_cell = MAP_CORNER + cell;
        if let Some((entity, kind)) = rich {
            let (left, mut yields) = fill(run, stop, kind, symbol, &mut finds);
            if !matches!(kind, RichKind::Locker | RichKind::Prize) {
                sift(&mut yields, own_cell.as_vec2() + 0.5, run.trips);
            }
            let rich = Rich {
                kind,
                left,
                taken: 0.0,
                yields,
                cell: Some(own_cell),
            };
            if kind == RichKind::Locker {
                lockers.push((entity, rich));
            } else {
                commands.entity(entity).insert(rich);
            }
        }
        for part in footprint(own_cell, symbol) {
            blocked.insert(part);
            if matches!(
                symbol,
                b'#' | b'J'
                    | b'X'
                    | b'I'
                    | b'['
                    | b']'
                    | b'_'
                    | b'H'
                    | b'W'
                    | b'C'
                    | b'G'
                    | b'A'
                    | b't'
                    | b'U'
                    | b'O'
                    | b'&'
                    | b'*'
                    | b'+'
            ) {
                cover.insert(part);
            }
        }
    }

    // At a hard stop the best one is worth a walk.
    let door = Vec2::new(4.7, DOOR_Y).as_ivec2();
    let away = |locker: &Rich| locker.cell.map_or(0, |cell| cell.distance_squared(door));
    lockers.sort_by_key(|(_, locker)| away(locker));
    if hardship(run.trips) > 0 {
        lockers.reverse();
    }
    let drawing = run.drawing_due();
    if let Some((_, first)) = lockers.first_mut() {
        first.yields.extend(drawing.map(Loot::Drawing));
        first
            .yields
            .extend(run.guns_due().into_iter().map(Loot::Made));
    }
    for (entity, locker) in lockers {
        commands.entity(entity).insert(locker);
    }

    let mut in_line = Vec::new();
    if let Some(tower) = tower {
        spots::light_the_yard(commands, art, tower, offset);
        in_line = stand_for_roll_call(commands, art, &places, tower, run.trips, offset);
    }
    let has_a_queue = tower.is_none()
        && run
            .forks
            .iter()
            .any(|fork| fork.stop == stop && fork.has_a_queue);
    if has_a_queue {
        // They stand along the platform and look at the train.
        for index in 0..9 {
            let tile = Vec2::new(5.5, -2.5 + index as f32 * 1.9 + offset);
            let other = new_stranger(Breed::Walker, false).wait();
            spawn_stranger(commands, art, tile, 0.0, other).insert(AtStop);
        }
        return (blocked, cover);
    }
    run.rng.mix(&mut seats);
    let sleepers = (3 + run.trips as usize).min(seats.len());
    let has_sleepers = !seats.is_empty();
    for (index, seat) in seats.into_iter().take(sleepers).enumerate() {
        let breed = [Breed::Walker, Breed::Walker, Breed::Crawler][index % 3];
        let tile = seat + Vec2::Y * offset;
        let other = new_stranger(breed, false).asleep();
        let mut sleeper = spawn_stranger(commands, art, tile, 0.0, other);
        sleeper.insert((AtStop, spots::Sleeper::default()));
    }
    // Quiet works stops always have one pursuer that wakes before the other sleepers. It uses a
    // place marker instead of a seat, since the maps that have the quiet rule have no seats.
    if stop.rule() == Some(RouteRule::Quiet) {
        let tile = places
            .first()
            .copied()
            .unwrap_or(Vec2::new(8.5, DOOR_Y + 0.5));
        spawn_stranger(
            commands,
            art,
            tile + Vec2::Y * offset,
            0.0,
            new_stranger(Breed::Crawler, false).asleep(),
        )
        .insert((AtStop, spots::Sleeper::default(), spots::SoundHunter));
    }
    if run.trips == SHOWS_FLARES_AT {
        lie_in_the_light(commands, art, stop, offset);
        return (blocked, cover);
    }
    let mut crowd = crowd(&mut run.rng, stop, run.trips);
    if tower.is_some()
        || (run.tries.touring && (stop == Stop::Station || boss_kind(stop).is_some()))
    {
        // At the tower everyone is already in line. The solo preview goes
        // straight to a boss without first fighting through the patrol.
        crowd.clear();
    }
    let friends = run.players() as u32 - 1;
    if friends > 0 {
        // As the normal crowd reaches its limit, crews start meeting mixed
        // reinforcements. At most half a full crowd per additional player.
        let kinds = if run.trips >= 8 {
            &[Breed::Crawler, Breed::Walker, Breed::Shooter, Breed::Brute][..]
        } else {
            &[Breed::Crawler, Breed::Walker][..]
        };
        let more = spend(&mut run.rng, friends * (2 + run.trips.min(15)), kinds);
        crowd.extend(more);
    }
    if has_sleepers {
        // The others are in there.
        crowd.truncate(crowd.len().div_ceil(3));
    }
    run.rng.mix(&mut places);
    let ground = bounds(stop);
    let is_open = |cell: IVec2| ground.contains(cell) && !blocked.contains(&cell);
    // The station has a fire of its own that is not good for anybody.
    let fire = match stop {
        Stop::Station => None,
        _ => lying_fire::light(commands, art, run, offset, is_open, &indoors(stop)),
    };
    let mut taken: HashSet<IVec2> = fire.into_iter().chain(in_line).collect();
    for (index, breed) in crowd.into_iter().enumerate() {
        let Some(place) = places.get(index % places.len().max(1)) else {
            break;
        };
        // The place itself, and then whatever is free around it.
        let around = within_reach(place.floor().as_ivec2(), is_open);
        let Some(cell) = around.into_iter().find(|cell| !taken.contains(cell)) else {
            continue;
        };
        taken.insert(cell);
        let tile = cell.as_vec2() + 0.5 + Vec2::Y * offset;
        spawn_stranger(commands, art, tile, 0.0, new_stranger(breed, false)).insert(AtStop);
    }
    blocked.extend(fire);
    (blocked, cover)
}

/// They stand in rows and look at the tower, the row in front of the far hut first. Returns their tiles.
fn stand_for_roll_call(
    commands: &mut Commands,
    art: &Art,
    places: &[Vec2],
    tower: Vec2,
    trips: u32,
    offset: f32,
) -> Vec<IVec2> {
    let mut places = places.to_vec();
    let away = |place: &Vec2| (place.y - tower.y + 1.0).abs();
    places.sort_by(|a, b| away(a).total_cmp(&away(b)).then(b.x.total_cmp(&a.x)));
    places.truncate(4 + 2 * trips as usize);
    for (index, &place) in places.iter().enumerate() {
        let breed = if index % 4 == 3 {
            Breed::Crawler
        } else {
            Breed::Walker
        };
        let other = new_stranger(breed, false).stand_in_line(place, tower);
        spawn_stranger(commands, art, place + Vec2::Y * offset, 0.0, other).insert(AtStop);
    }
    places.iter().map(|it| it.floor().as_ivec2()).collect()
}

/// The second stop shows what a flare is good for before anybody has one: somebody has left one
/// burning, and what stands around it does not come closer.
pub const SHOWS_FLARES_AT: u32 = 1;
const FLARE_LASTS: f32 = 75.0;
const AROUND_THE_FLARE: [(Breed, Vec2); 3] = [
    (Breed::Walker, Vec2::new(5.2, -2.6)),
    (Breed::Crawler, Vec2::new(4.8, 1.6)),
    (Breed::Crawler, Vec2::new(1.0, 5.6)),
];

/// Where it burns.
fn flare_at(stop: Stop) -> Vec2 {
    match stop {
        // Beside the shed. Only the lever leads there this early.
        Stop::Halt => Vec2::new(10.0, 8.5),
        // At the head of the yellow service road.
        Stop::Station => Vec2::new(8.5, 11.6),
        // In front of the hill.
        Stop::Pit => Vec2::new(6.9, 10.9),
        // The lower platforms are walls or water. Keep the teaching flare on the dry concourse.
        Stop::Flooded => Vec2::new(14.5, 2.5),
        // In front of the entrance, where no wall is in the way.
        Stop::Laboratory | Stop::Array | Stop::Ward => Vec2::new(8.5, 10.6),
        _ => Vec2::new(8.5, 6.6),
    }
}

fn lie_in_the_light(commands: &mut Commands, art: &Art, stop: Stop, offset: f32) {
    let middle = flare_at(stop) + Vec2::Y * offset;
    light_flare(commands, art, middle, Side::Snow, FLARE_LASTS);
    commands.spawn((
        AtStop,
        Pos::at(middle + Vec2::new(0.9, -0.4), 0.0),
        Layer::NearSide,
        art.sprite(Look::CoalSack),
    ));
    for index in 0..3 {
        let aside = Vec2::from_angle(index as f32 * 2.1) * 0.5;
        lay_down(commands, art, Loot::Flare, middle + aside);
    }
    for (breed, from) in AROUND_THE_FLARE {
        let other = new_stranger(breed, false).hunt_at_once();
        spawn_stranger(commands, art, middle + from, 0.0, other).insert(AtStop);
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;
    use crate::{ground::Ground, legacy::Legacy, train::DOOR_Y};

    /// Whether a crate as high as a person turns see-through for what lies or stands right behind it.
    fn is_seen_through(behind: impl Bundle, landmark: bool) -> bool {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs(1));
        world.insert_resource(time);
        let place = Pos::at(Vec2::splat(10.0), 0.0);
        let area = Rect::new(-16.0, 0.0, 16.0, 50.0);
        let front = world.spawn((place, Hides(area), Sprite::default())).id();
        if landmark {
            world.entity_mut(front).insert(Landmark);
        }
        world.spawn((behind, Pos::at(Vec2::splat(9.5), 0.0)));
        world.run_system_once(see_through).unwrap();
        world.get::<Sprite>(front).unwrap().color.alpha() < 1.0
    }

    #[test]
    fn what_hides_somebody_does_not_give_away_who_lies_in_wait() {
        let walker = || new_stranger(Breed::Walker, false);
        assert!(is_seen_through(walker().hunt_at_once(), false));
        assert!(!is_seen_through(walker().hunt_at_once(), true));
        assert!(!is_seen_through(walker().wait(), false));
    }

    #[test]
    fn the_near_wall_reveals_the_shelf_while_reading_it() {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs(1));
        world.insert_resource(time);
        let at = Vec2::splat(11.5);
        let wall = world
            .spawn((
                Pos::at(at + Vec2::X, 0.),
                Hides(Rect::new(-12., -8., 12., 50.)),
                Sprite::default(),
            ))
            .id();
        let player = world
            .spawn((Player::default(), Pos::at(at + Vec2::new(-1.24, 1.24), 0.)))
            .id();
        world.run_system_once(see_through).unwrap();
        assert_eq!(world.get::<Sprite>(wall).unwrap().color.alpha(), 1.);
        let machine = world
            .spawn((
                Rich {
                    kind: RichKind::Salvage(Stop::Timber),
                    left: 1.,
                    taken: 0.,
                    yields: Vec::new(),
                    cell: None,
                },
                Pos::at(at, 0.),
            ))
            .id();
        world.run_system_once(see_through).unwrap();
        assert!(world.get::<Sprite>(wall).unwrap().color.alpha() < 0.5);
        world.despawn(machine);
        world.spawn((crate::expedition::Device::Cache, Pos::at(at, 0.)));
        world.run_system_once(see_through).unwrap();
        assert!(world.get::<Sprite>(wall).unwrap().color.alpha() < 0.5);
        world.get_mut::<Pos>(player).unwrap().tile = at - Vec2::X * 4.;
        world.run_system_once(see_through).unwrap();
        assert_eq!(world.get::<Sprite>(wall).unwrap().color.alpha(), 1.);
    }

    #[test]
    fn through_the_pine_the_kiln_is_visible_from_the_fire() {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs(1));
        world.insert_resource(time);
        let at = Vec2::splat(11.5);
        let pine = world
            .spawn((
                Pos::at(at + Vec2::splat(3.), 0.),
                Hides(Rect::new(-22., -8., 22., 126.)),
                Sprite::default(),
            ))
            .id();
        let player = world
            .spawn((Player::default(), Pos::at(at + Vec2::X * 3., 0.)))
            .id();
        let kiln = world
            .spawn((
                crate::expedition::shelters::frozen(districts::Shelter::Kiln),
                Pos::at(at, 0.),
                Hides(Rect::new(-34., -10., 34., 63.)),
                Sprite::default(),
            ))
            .id();
        world.run_system_once(see_through).unwrap();
        assert!(world.get::<Sprite>(pine).unwrap().color.alpha() < 0.5);
        assert_eq!(world.get::<Sprite>(kiln).unwrap().color.alpha(), 1.);
        world.get_mut::<Pos>(player).unwrap().tile = at + Vec2::X * 5.;
        world.run_system_once(see_through).unwrap();
        assert_eq!(world.get::<Sprite>(pine).unwrap().color.alpha(), 1.);
    }

    #[test]
    fn a_porch_fades_until_the_last_person_has_stepped_clear() {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_secs(1));
        world.insert_resource(time);
        let porch = world
            .spawn((
                Pos::at(Vec2::splat(10.), 0.),
                Hides(Rect::new(-32., -16., 32., 90.)),
                Nudge(3.),
                Landmark,
                Sprite::default(),
            ))
            .id();
        let here = |depth| Pos::at(Vec2::splat(depth), 0.);
        world.spawn((Player::default(), here(12.)));
        let other = world.spawn((Player::default(), here(11.))).id();
        world.run_system_once(see_through).unwrap();
        assert!(world.get::<Sprite>(porch).unwrap().color.alpha() < 0.5);
        *world.get_mut::<Pos>(other).unwrap() = here(12.);
        world.run_system_once(see_through).unwrap();
        assert_eq!(world.get::<Sprite>(porch).unwrap().color.alpha(), 1.);
    }

    #[test]
    fn nothing_around_the_first_flare_stands_in_a_wall_or_a_tree() {
        for stop in Stop::ALL {
            let map = Map::of(stop);
            let beside = AROUND_THE_FLARE.map(|(_, from)| flare_at(stop) + from);
            for at in beside.into_iter().chain([flare_at(stop)]) {
                let cell = at.floor().as_ivec2() - MAP_CORNER;
                let is_closed = |symbol: u8| b"T#IX".contains(&symbol);
                let mut there = map.cells().filter(|(other, _)| *other == cell);
                assert!(!there.any(|(_, it)| is_closed(it)), "{stop:?} at {cell}");
            }
        }
    }

    /// Whoever leans on a wall can still be seen and hit, because their middle stays out of its tile.
    #[test]
    fn nobody_gets_into_a_wall_or_through_it() {
        for stop in Stop::ALL {
            let map = Map::of(stop);
            let blocked: HashSet<IVec2> = map
                .cells()
                .flat_map(|(cell, symbol)| footprint(MAP_CORNER + cell, symbol))
                .collect();
            let ground = Ground {
                outside_blocked: blocked.clone(),
                slim: slim(stop),
                stop: Some(stop),
                ..default()
            };
            let walls = map.cells().filter(|(_, symbol)| *symbol == b'#');
            let walls: HashSet<IVec2> = walls.map(|(cell, _)| MAP_CORNER + cell).collect();
            let open = |cell: &IVec2| ground.is_open(*cell, false);
            for wall in &walls {
                for way in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
                    let from = *wall - way;
                    if !open(&from) {
                        continue;
                    }
                    for aside in [-0.2, 0.0, 0.2] {
                        let step = way.as_vec2() * 0.0625;
                        let from = from.as_vec2() + 0.5 + way.as_vec2().yx() * aside;
                        let end = (0..60).fold(from, |at, _| ground.slide(at, step, false));
                        let cell = end.floor().as_ivec2();
                        assert!(!walls.contains(&cell), "{stop:?} {from} to {end}");
                    }
                }
            }
        }
    }

    /// The wall is thinner than its tile, so whoever leans on it is close to what is behind it.
    #[test]
    fn nobody_takes_anything_through_a_wall() {
        for stop in Stop::ALL {
            let map = Map::of(stop);
            let walls = map.cells().filter(|(_, symbol)| *symbol == b'#');
            let walls: HashSet<IVec2> = walls.map(|(cell, _)| MAP_CORNER + cell).collect();
            let blocked = map
                .cells()
                .flat_map(|(cell, symbol)| footprint(MAP_CORNER + cell, symbol));
            let ground = Ground {
                outside_blocked: blocked.collect(),
                cover: walls.clone(),
                slim: slim(stop),
                stop: Some(stop),
                ..default()
            };
            for wall in &walls {
                for way in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
                    let (from, behind) = (*wall - way, *wall + way);
                    if !ground.is_open(from, false) || walls.contains(&behind) {
                        continue;
                    }
                    let step = way.as_vec2() * 0.01;
                    let from = from.as_vec2() + 0.5;
                    let leans = (0..100).fold(from, |at, _| ground.slide(at, step, false));
                    let thing = behind.as_vec2() + 0.5;
                    assert!(
                        ground.is_walled_off(leans, thing),
                        "{stop:?} {leans} {thing}"
                    );
                }
            }
        }
    }

    /// Somebody who steps out of the door gets to everything that can be hit, if they open doors.
    #[test]
    fn everything_rich_can_be_reached() {
        for stop in Stop::ALL {
            let map = Map::of(stop);
            let is_rich = |symbol: u8| b"cswlKPbBpeTWJxVQr!?%<>".contains(&symbol);
            let mut blocked = HashSet::default();
            for (cell, symbol) in map.cells() {
                for tile in footprint(MAP_CORNER + cell, symbol) {
                    assert!(blocked.insert(tile), "{stop:?} objects overlap at {tile}");
                }
            }
            // Doors can be broken down, but the space they open must be clear.
            for (cell, _) in map.cells().filter(|(_, symbol)| *symbol == b'J') {
                blocked.remove(&(MAP_CORNER + cell));
            }
            let ground = Ground {
                outside_blocked: blocked,
                stop: Some(stop),
                ..default()
            };
            let door = Vec2::new(4.7, DOOR_Y);
            for (cell, symbol) in map.cells().filter(|(_, symbol)| is_rich(*symbol)) {
                // Trees on the edge of the map only close it.
                let is_edge = symbol == b'T';
                let at = (MAP_CORNER + cell).as_vec2() + 0.5;
                let is_reached = ground.way(door, at, false).is_some();
                assert!(
                    is_edge || is_reached,
                    "{stop:?} {} at {cell}",
                    symbol as char
                );
            }
        }
    }

    #[test]
    fn every_district_connects_to_the_train_without_cutting_through_the_supply_rooms() {
        for stop in Stop::ROUTE.into_iter().filter(|s| *s != Stop::Station) {
            let map = Map::of(stop);
            let area = map.size().element_product();
            assert!(area >= 3 * map.original.element_product(), "{stop:?}");
            let blocked: HashSet<_> = map.cells().flat_map(|(c, s)| footprint(c, s)).collect();
            let open = |cell: IVec2| {
                cell.cmpge(IVec2::ZERO).all()
                    && cell.cmplt(map.size()).all()
                    && !blocked.contains(&cell)
                    && (cell.x < 2 || cell.x >= map.original.x || cell.y >= map.original.y)
            };
            let reached: HashSet<_> = within_reach(IVec2::new(0, 12), open).into_iter().collect();
            let streets = districts::side_streets(stop);
            assert_eq!(streets.len(), 2, "{stop:?}");
            for center in streets {
                let at = center.floor().as_ivec2() - MAP_CORNER;
                let faces = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];
                assert!(
                    faces
                        .into_iter()
                        .any(|side| reached.contains(&(at + side * 2))
                            && reached.contains(&(at + side * 3))),
                    "No clear throw at {stop:?} {center}"
                );
            }
            let line = districts::LINE as i32;
            for x in 2..map.size().x - 2 {
                assert!(
                    reached.contains(&IVec2::new(x, line)),
                    "Blocked road at {stop:?} column {x}"
                );
            }
            for point in b"&!?{};" {
                assert_eq!(
                    map.cells().filter(|(_, s)| s == point).count(),
                    1,
                    "{stop:?}"
                );
            }
            for (at, mark) in map.cells().filter(|(_, s)| b"!?<>%~^$}".contains(s)) {
                let beside = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];
                assert!(
                    beside.iter().any(|&side| reached.contains(&(at + side))),
                    "{stop:?} {} at {at}",
                    mark as char
                );
            }
        }
    }

    #[test]
    fn every_optional_branch_has_one_reachable_boss_and_reward_locker() {
        for stop in [
            Stop::Foundry,
            Stop::Sawmill,
            Stop::Observatory,
            Stop::Breakwater,
            Stop::Flooded,
            Stop::Skyline,
            Stop::Crevasse,
            Stop::Vault,
        ] {
            let map = Map::of(stop);
            let mut blocked = HashSet::default();
            for (cell, symbol) in map.cells() {
                for tile in footprint(MAP_CORNER + cell, symbol) {
                    blocked.insert(tile);
                }
            }
            for (cell, _) in map.cells().filter(|(_, symbol)| *symbol == b'J') {
                blocked.remove(&(MAP_CORNER + cell));
            }
            let ground = Ground {
                outside_blocked: blocked,
                stop: Some(stop),
                ..default()
            };
            let door = Vec2::new(4.7, DOOR_Y);
            let bosses: Vec<_> = map
                .cells()
                .filter(|(_, symbol)| *symbol == b'@')
                .map(|(cell, _)| (MAP_CORNER + cell).as_vec2() + 0.5)
                .collect();
            assert_eq!(bosses.len(), 1, "{stop:?}");
            assert!(
                ground.way(door, bosses[0], false).is_some(),
                "{stop:?} boss"
            );
            let locker = map
                .cells()
                .find(|(_, symbol)| matches!(*symbol, b'K' | b'P' | b'l'))
                .map(|(cell, _)| (MAP_CORNER + cell).as_vec2() + 0.5)
                .expect("optional branch locker");
            assert!(ground.way(door, locker, false).is_some(), "{stop:?} locker");
        }
    }

    #[test]
    fn every_optional_facility_has_a_blueprint_cache() {
        for (stop, symbol) in [
            (Stop::Foundry, b'K'),
            (Stop::Sawmill, b'K'),
            (Stop::Observatory, b'K'),
            (Stop::Breakwater, b'P'),
            (Stop::Skyline, b'K'),
            (Stop::Crevasse, b'K'),
            (Stop::Vault, b'K'),
        ] {
            assert!(
                Map::of(stop).cells().any(|(_, found)| found == symbol),
                "{stop:?} has no marked blueprint cache"
            );
            let run = Run::new(1, Legacy::default());
            assert!(
                facility_blueprints(&run, stop, symbol).is_some(),
                "{stop:?}"
            );
        }
        let run = Run::new(1, Legacy::default());
        assert!(facility_blueprints(&run, Stop::Flooded, b'K').is_none());
    }

    #[test]
    fn a_facility_skips_drawings_the_crew_already_knows() {
        let mut run = Run::new(1, Legacy::default());
        run.trips = 4;
        run.known.push(Recipe::Hot);
        assert_eq!(
            facility_blueprints(&run, Stop::Foundry, b'K'),
            Some((Recipe::Spike, Recipe::Barrel))
        );
        run.known.extend([Recipe::Spike, Recipe::Barrel]);
        assert!(facility_blueprints(&run, Stop::Foundry, b'K').is_none());
    }
}
