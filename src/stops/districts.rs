//! The platform maps tell the near story. A service line links the last cars to
//! a second district. Each square has its own layout and two side streets.
//! No random numbers here. The map, the ground painting and path finding on all
//! machines use the same set of cells.

mod paving;
mod squares;

use super::{Land, MAP_CORNER, Map, Stop};
use crate::art::{
    monuments::ink,
    palette::*,
    raster::{noise, tone},
};
use bevy::prelude::*;

pub fn colour(land: Land) -> Vec3 {
    match land {
        Land::Woods => Vec3::new(0.35, 1., 0.64),
        Land::Works => Vec3::new(1., 0.37, 0.1),
        Land::Waste => Vec3::new(1., 0.81, 0.32),
        Land::City => Vec3::new(1., 0.58, 0.16),
        Land::Ice => Vec3::new(0.2, 0.77, 1.),
        Land::Institute => Vec3::new(0.68, 0.42, 1.),
    }
}

// & landmark, * smaller landmark, ! control, ? strongbox, % salvage,
// + cover, : working surface, < > tram stops, ^ ~ $ sentry positions.
// I lit sign or column, [ broken foot, ] a service cabinet.
// | local signal mast, _ local cargo large enough to duck behind.
// { and } hold up the sign over the road. ( cable pole, ; post by the platform.
// The rest of the alphabet is the one beside the map of Halt 14.
struct Plan {
    square: &'static str,
    near: Shelter,
    far: Shelter,
    name: &'static str,
}

/// Two places to stop in the streets off the service line. The building and
/// its approaches belong together, including when a street appears in a new land.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Shelter {
    Forge,
    Lathe,
    ColdRoom,
    Shunter,
    Kiln,
    Apiary,
    TeaHouse,
    Kitchen,
    Kiosk,
    Baths,
    Incubator,
}

impl Shelter {
    const fn street(self) -> &'static str {
        match self {
            Self::Forge => COAL_YARD,
            Self::Lathe => MACHINE_SHOP,
            Self::ColdRoom => WAREHOUSE,
            Self::Shunter => DEPOT,
            Self::Kiln => LOGS,
            Self::Apiary => ORCHARD,
            Self::TeaHouse => LODGE,
            Self::Kitchen => TRENCH,
            Self::Kiosk => ARCADE,
            Self::Baths => LOCH,
            Self::Incubator => CLEAN_ROOM,
        }
    }
}

pub fn shelter(stop: Stop, cell: IVec2) -> Option<Shelter> {
    if cell.y < LINE as i32 + 3 {
        return None;
    }
    let p = plan(stop)?;
    Some(if cell.x < 3 + 18 { p.near } else { p.far })
}

const fn plan(stop: Stop) -> Option<Plan> {
    use Shelter::*;
    use Stop::*;
    use squares::*;
    let (square, near, far, name) = match stop {
        Halt => (FURNACES, Forge, Lathe, "The red kiln"),
        ColdStore => (THAWING, ColdRoom, Forge, "The thawing plant"),
        Yard => (ROLLING, Lathe, Shunter, "The rolling mill"),
        Pit => (HEADFRAME, Forge, Kitchen, "The smelting pit"),
        Signals => (SWITCHES, Shunter, ColdRoom, "The signal works"),
        Timber => (WOODMILL, Kiln, TeaHouse, "The frozen mill"),
        Village => (GROVE, TeaHouse, Apiary, "The sapworks"),
        Glasshouse => (NURSERY, Apiary, Kiln, "The grafting beds"),
        Lake => (FERRY, Baths, TeaHouse, "The beached ferry"),
        Post => (MOORINGS, Kitchen, Shunter, "The mooring field"),
        Express => (AIRSTRIP, Shunter, ColdRoom, "Last air mail"),
        Camp => (AERODROME, ColdRoom, Kitchen, "The polar airlift"),
        Boulevard => (CINEMA, Kiosk, Shunter, "The Lux cinema"),
        TowerBlock => (EXCHANGE, ColdRoom, Kiosk, "The terminal market"),
        Parking => (TERMINUS, Shunter, Lathe, "The high station"),
        IceShelf => (GRAVEYARD, Baths, Kitchen, "The ivory shelf"),
        Caravan => (RIBS, Kitchen, Baths, "The whale road"),
        DrillCamp => (DIG, Lathe, Baths, "The blue dig"),
        Laboratory => (ORRERY, Incubator, Lathe, "The midnight sun"),
        Array => (RECEIVER, Shunter, Incubator, "The polar lens"),
        Ward => (SLEEP, Incubator, ColdRoom, "The sleep engine"),
        _ => return None,
    };
    Some(Plan {
        square,
        near,
        far,
        name,
    })
}

pub fn name(stop: Stop) -> Option<&'static str> {
    plan(stop).map(|p| p.name)
}

/// Coordinates outside this module always include the platform offset.
pub fn point(stop: Stop, symbol: u8) -> Option<Vec2> {
    let map = Map::of(stop);
    map.cells()
        .find(|(_, s)| *s == symbol)
        .map(|(at, _)| (MAP_CORNER + at).as_vec2() + 0.5)
}

/// Locate the two burners, from the platform towards the far side.
pub fn side_streets(stop: Stop) -> Vec<Vec2> {
    let mut places: Vec<_> = Map::of(stop)
        .cells()
        .filter(|(cell, s)| *s == b'*' && shelter(stop, *cell).is_some())
        .map(|(at, _)| (MAP_CORNER + at).as_vec2() + 0.5)
        .collect();
    places.sort_by(|a, b| a.x.total_cmp(&b.x));
    places
}

pub fn marked(stop: Stop, tile: Vec2) -> bool {
    let here = tile.floor().as_ivec2() - MAP_CORNER;
    Map::of(stop).at(here.x, here.y) == b':'
}

pub fn square(stop: Stop) -> Option<Vec2> {
    Map::of(stop).square
}

pub fn look_up(stop: Stop, at: Vec2) -> Vec2 {
    let map = Map::of(stop);
    let Some(square) = map.square else {
        return Vec2::ZERO;
    };
    let delta = square - at;
    let near = ((14. - delta.length()) / 7.).clamp(0., 1.);
    let rise = match stop {
        Stop::TowerBlock | Stop::DrillCamp | Stop::Signals => 87.,
        Stop::Village | Stop::Glasshouse | Stop::Halt | Stop::Parking | Stop::Pit => 77.,
        Stop::Express | Stop::Camp | Stop::Timber | Stop::Caravan => 51.,
        _ => 66.,
    };
    let above = (rise - (delta.x + delta.y) * 2.8).clamp(0., 97.);
    crate::iso::unproject(Vec2::new((delta.x - delta.y) * 4., above) * near, 0.)
}

/// Sample the paving at the centre of a tile before the snow settles.
pub(super) fn paved(stop: Stop, from_square: Vec2) -> bool {
    paving::forecourt(stop, from_square * 16., 0.5, 0.).is_some()
}

/// Crosswise boards with worn centres and snow caught at the ends.
/// The handcar still runs on two dull rails in the City.
fn boardwalk(x: f32, across: f32, grit: f32, snow: f32, city: bool) -> u32 {
    let edge = across.abs();
    let board = (x / 8.) as i32;
    let grain = noise(board, 0);
    let along = x.rem_euclid(8.);
    if city && (edge - 7.).abs() < 1. {
        return tone(&IRON, 1.8 + grit);
    }
    // Old prints in patches of tracked-in snow. Leave a gap between heel and toe.
    let step = (x / 10.) as i32;
    let side = if step % 2 == 0 { 2.5 } else { -2.5 };
    let sole = (across - side - noise(step, 2) * 2.).abs();
    let toe = x.rem_euclid(10.);
    if sole < 1.7
        && ((1.0..3.).contains(&toe) || (4.0..8.).contains(&toe))
        && snow + grit * 0.3 > 0.64
    {
        return tone(&SNOW, 1.8 + snow);
    }
    if edge > 13. + 3. * grain || snow + edge * 0.035 > 1.07 {
        return tone(&SNOW, 0.7 + snow * 2.2);
    }
    if along < 1. || ((edge - 11.).abs() < 1. && (along - 4.).abs() < 1.) {
        return tone(&DARK_WOOD, 0.65 + grit);
    }
    let wear = (1. - edge / 11.).max(0.);
    tone(&WOOD, 1.3 + grain + wear * 0.65 + grit * 0.5)
}

/// Working tiles keep their own markings even beside the service line.
pub(super) fn surface(
    stop: Stop,
    at: Vec2,
    symbol: u8,
    grit: f32,
    square: Vec2,
    snow: f32,
) -> Option<u32> {
    let land = stop.land();
    let hue = ink(land);
    let [x, y] = at.to_array();
    let [u, v] = at.rem_euclid(Vec2::splat(16.)).to_array();
    let level = 1.55 + 0.78 * grit;
    if symbol == b':' {
        let edge = u.min(16. - u).min(v.min(16. - v));
        let (base, mark) = match land {
            Land::Works => (IRON, v % 4. < 1.6 && u > 2. && u < 14.),
            Land::Woods => (
                IRON,
                (3.0..13.).contains(&u) && (2.0..14.).contains(&v) && v % 4. < 2.,
            ),
            Land::Waste => (STONE, ((u - 8.).abs() + v - 11.).abs() < 1.6),
            Land::City => (GLASS, u % 5. < 2. && (3.0..13.0).contains(&v)),
            Land::Ice => (ICE, ((u - 8.) * 0.44 + v - 8.).abs() < 1. || grit > 0.95),
            Land::Institute => (DENIM, ((u - 8.).hypot(v - 8.) - 5.).abs() < 1.3),
        };
        return Some(if mark {
            tone(&hue, 2.4 + grit)
        } else {
            tone(&base, level - if edge < 1. { 1. } else { 0. })
        });
    }
    let across = y - LINE as f32 * 16. - 8.;
    if across.abs() < 16. {
        return Some(boardwalk(x, across, grit, snow, land == Land::City));
    }
    if matches!(symbol, b'.' | b'#' | b'=') {
        return None;
    }
    paving::forecourt(stop, at - square, grit, snow)
}

pub const LINE: usize = 27;
const DEPTH: usize = 42;
const WING: usize = 27;
const SIDE: usize = 25;

pub(super) fn extend(stop: Stop, rows: &mut Vec<Vec<u8>>) {
    let Some(plan) = plan(stop) else { return };
    let join = rows.iter().map(Vec::len).max().unwrap();
    let height = rows.len();
    let width = join + WING;
    assert!(height < LINE && join >= 21);
    rows.resize_with(DEPTH, Vec::new);
    for row in &mut *rows {
        row.resize(width, b' ');
        row[..2].fill(b'=');
        row[join] = b',';
    }
    for row in &mut rows[LINE - 1..=LINE + 1] {
        row[2..width - 2].fill(b',');
    }
    // A continuous path beside the hills. Leave all doors, including the rear
    // door, clear for arrivals and escapes. The side streets each have two exits.
    for (i, row) in rows.iter_mut().enumerate().skip(height) {
        row[2] = b',';
        if i >= LINE + 3 && i % 4 == 2 {
            row[width - 1] = match stop.land() {
                Land::Woods => b'T',
                Land::Ice => b'X',
                Land::Works | Land::City => b']',
                _ => b'a',
            };
        }
    }
    for row in &mut rows[height..LINE - 1] {
        row[6] = b',';
        row[join - 4] = b',';
    }
    if height <= LINE - 4 {
        for x in (4..join - 1).step_by(5) {
            rows[LINE - 3][x] = match stop.land() {
                Land::Woods => b'T',
                Land::City => b'j',
                Land::Ice => b'o',
                _ if x % 2 == 0 => b'a',
                _ => b'd',
            };
        }
    }
    // The line hangs over the road. Keep the centre strip clear for
    // dashes and the handcar, and leave the northbound path under the sign.
    // The poles stand on the north shoulder, clear of both crossings.
    for column in (10..join - 5).step_by(8) {
        rows[LINE - 1][column] = b'(';
    }
    rows[LINE - 1][join - 3] = b'{';
    rows[LINE - 1][join + 1] = b'}';
    rows[LINE + 1][4] = b';';
    rows[LINE + 1][width - 4] = b'L';
    if stop.land() == Land::City {
        rows[LINE - 1][4] = b'>';
        rows[LINE - 1][width - 4] = b'<';
    }
    // Keep the hill and the glazed houses confined to their original footprints.
    let mut stamp = |map: &str, x: usize, y: usize, side: usize| {
        for (dy, row) in map.lines().enumerate() {
            assert!(dy < side && row.len() <= side, "At {stop:?}, {row:?}");
            for (dx, mut tile) in row.bytes().enumerate() {
                if tile == b' ' {
                    continue;
                }
                if matches!(stop, Stop::Pit | Stop::Glasshouse) {
                    tile = match tile {
                        b'#' => b'+',
                        b'.' => b',',
                        other => other,
                    };
                }
                rows[y + dy][x + dx] = tile;
            }
        }
    };
    stamp(plan.square, join + 1, 0, SIDE);
    stamp(plan.near.street(), 3, 30, 18);
    stamp(plan.far.street(), join + 3, 30, 21);
    // Every pump sits on its own heater. The first person to turn it on
    // gets warm at the handle, before looking for grates farther afield.
    if stop.land() == Land::Woods {
        for (y, line) in plan.square.lines().enumerate() {
            if let Some(x) = line.find('!') {
                stamp(":::\n:!:\n:::", join + x, y - 1, 3);
            }
        }
    }
    // A short row of customs bays in the extra space below the wider maps.
    if join >= 25 {
        for x in (22..join - 1).step_by(3) {
            rows[32][x] = b'+';
            rows[39][x] = b'+';
            rows[35][x] = if x == 22 { b'%' } else { b'd' };
        }
    }
}

// A long hot tapping floor. The side bays let you go around each grate.
// Leave a five by five footprint around & and three by three around *.
const FURNACES: &str = "\
 [    ++        ++    I
   ,,,,,,::::::::,,,,,
   ,    ,        ,   ,
 ####..##   _    ##..###
 #s.....#       ,#....?#
 #......#       ,#.....#
 #...%..#       ,##..###
 ###..###  ^    ,   ,
   ,,,        + ,   ,   ]
  :::::   ,,,,,,,,,,,
  :::::   ,
    |     ,          [
,,,,,,,,  ,  &    ::
    +  ,  ,       ::
       ,  ,       ::  +
 ###..##  ,       ::
 #.....#  ,,,!,,,,
 #...b.#  ,     ,  ,
 #######  ,     ,     I
   o   ,,,,    ::::
       ,   ++  ::::   %
  [    ,       ::::
   ,,,,,,,,,,,,,,,,,,,,
   ,       ,       ,
 +    +    ,    +    +";

const GROVE: &str = "\
 T   o T   L    T   o  T
   ,,,,,,,,,,   ,,,,,
  T,  T      ,  ,   ,  T
   ,     ::: ,  ,   ,T
   ,  +#+::: , ,,   ,
  ,,, +?+    ,  ,   ,  o
  , ,    ,,,,,,,,,,,,,
 o, ,,,, ,      ,    ,
  ,   T  ,  ,   ,:::::
  ,   ::::  ,   ,:::   T
  ,   ::::  ,   ,    T
  ,   T    ,,,  ,,,,
  ,       ,   &    ,   |
  , T   ,,         ,,,,
  ,    ,           ,   T
  ,  ,,,           ,
  , ,  ,    ,,,,!,,,  o
  ,   ++_   ,    ,
  ,       :::   ++
  , T    ::::       %  T
  ,,,,,,,,,,,,,,,,,,,
   ,      ,      ,  ,
   ,T    T,   T  , T,  o
  ,,,,,,,,,   ,,,,,,,
 T   o   L    T  o    T";

const AERODROME: &str = "\
 i  a        a      a  i
   ,,,,,,,,,,,,,,,,,,,
   , +    ,      +   ,
   ,    % ,   ,      ,
 ##..##   ,      ##..###
 #....#   ,      #....?#
 #.s..#   ,      #.....#
 #....#   ,      ###..##
 ##..##   ,         ,,
  ,,,     ,         ,
a ::::::::::     :::::  a
  ,       ,          ,
  ,    _  ,   &      ,  |
  ,       ,          ,
  ,       ,          ,
a ::::::::::::::::::::  a
  ,        ,   !,,,,,,
  ,     +  ,    ,   ,
  ,   o    ,  , ,   ,  d
  ,      ,,,,,,,,   ,
  , +++  ,      , +++  %
  ,      ,  i       ,
  ,,,,,,,,,,,,,,,,,,,
   a       ,       a
  d     i  ,    d     a";

const TERMINUS: &str = "\
 j       |   ,   L    j
 ,,,,,,,,,,,,,,,,,,,,,,
 ,  [   I    ,  I    ],
 ,           ,        ,
 , ####..##  , ###..##,
 , #......#  , #....?#,
 , #.b....#  , #.....#,
 , ###..###  , ###..##,
 ,    ,   ,  ,    ,   ,
 ::::::::::::::::::::::
 ,    ,  ,,,       ,  ,
 ,  + ,  ,         ,  ,
 ,    ,, ,   &    ,,  ,
 ,  %  , ,         ,  ,
 ,     , ,         ,  ,
 ::::::::::::::::::::::
 ,  j  , ,,,!,,,   ,  ,
 ,     ,      ,    ,  ,
 ,  [  ,  I   ,  _ , ],
 ,     ,      ,    ,  ,
 ,,+++,,,,,,, ,,,+++,,,
 ,     ,      ,    ,  ,
 ,,,,,,,,,,,,,,,,,,,,,,
 ,   L    ,   ,  |    ,
    i     ,   ,     i";

const GRAVEYARD: &str = "\
 X   d   XX     X     X
   ,,,,,,  ,,,,,,,,,
   ,  --,  ,----o  ,   d
 o , ---,,,,------ , o
   ,--:::  , o---  +  ?X
   ,--:::  ,  --   +,  X
   ,  --   ,       ,  o
   ,,,  X  ,     , ,   d
 X   ::::  ,   +++++
   --::::  ,    ,    X
   ----    ,    ,   ---
 d , _     ,    , ------
   ,    ,,,  &    --::--
   ,    ,         --::--
   ,  | ,         ------
   ,    ,   ,,,    , --o
 X :::: ,   , !,,,,,
   :::: ,   ,      ,
  ----- ,   ,   XX ,  %
  ---o  , , ,  --- ,   X
   ,    ,   , -----,
   ,,,,,,,,,,:::---,,,,
  o    ,    ,:::    , X
       ,  o ,    d  ,
 X  d  ,    L    X    X";

const ORRERY: &str = "\
 [     L   ,    |      ]
  ,,,,,,,,,,,,,,,,,,,,,
  ,       ,      ,    ,
  , ##..###.#####..## ,
  , #....#..........# ,
  , #.?..#...k......# ,
  , ######..#####...# ,
  ,      ,,      #..# ,
  , :::  ,   ~   #..# ,
  , :::  ,       #..# ,
  , :::  ,       #..# ,
  ,      ,       #..# ,
 |,,,,,, ,   &   #..#  L
  ,  _ , ,       #..# ,
  ,    , ,       #..# ,
  ,    , ,,      #..# ,
  , $  ,  ,,!,,, #..# ,
  ,    ,       , #..# ,
  , ##..###..### #..# ,
  , #....#...%.#      ,
  , #.k..#.....# :::: ,
  , ############ :::: ,
  ,,,,,,,,,,,,,,,,,,,,,
 [     L   ,    |     I
           ,";

// The shorter streets use the same alphabet. The secondary monuments stand
// where they can be seen from the train while it is still pulling in.
const COAL_YARD: &str = "\
 I    ,    ,    I
   ,,,,    ,,,,,
   ,    +++    ,
   ,           ,
,,,  *    ,,,, ,,
   ,      ,  , ,
   ,  ++  ,  c ,
   ,      ,    ,
  ,,,,,,,,,,,,,,
 I    ,  d   ,  I
      ,      ,";
const MACHINE_SHOP: &str = "\
 ###..###   ,   I
 #......#   ,
 #..b...#  ,,,,,
 #......#  ,   ,
 ##..####  , * ,
  ,,,      ,   ,
   ,  +++  ,   ,
   ,       ,   ,
   ,,,,,,,,,,,,,
 o    i   ,    R
          ,";
const WAREHOUSE: &str = "\
 I    ,  ####..##
   ,,,,  #......#
   ,  ,  #...b..#
   ,  ,  #......#
   ,  ,  ##...###
   ,* ,     ,,,
   ,  ,+++    ,
   ,  ,       ,
   ,,,,,,,,,,,,
 I    ,      ,  I
      ,      ,";
const DEPOT: &str = "\
 +   ,   L   ,  +
  ,,,,,,,,,,,,,,
  ,  ,       , ,
  ,  ,  +++  , ,
  ,  ,  +s+  , ,
  ,  ,       , ,
  ,* ,   ,,,,  ,
  ,  ,   ,  ,  ,
 ,,,,,,,,,  ,,,,
    ,    ,  ,   i
    ,   ++  ,";
const LOGS: &str = "\
 T   ,   ,    T
    ,,  ,,,,,,,,
    ,   ,      ,
 T  ,+++,  T   ,
    ,   ,      ,
 ,,,, * ,  %   ,
 ,  ,   ,    T ,
 ,T ,   ,++    ,
 ,,,,,,,,,,,,,,,
   ,     ,    T
 T ,  o  , T";
const ORCHARD: &str = "\
 T   ,   ,     T
   ,,,,,,,,,,,
   , ::: ,   ,
  T, ::: ,   , T
   ,     , * ,
   , ::: ,   ,
   , ::: ,   , %
 T ,     ,   ,
  ,,,,,,,,,,,,,
    , o  ,   , T
    ,    ,T  ,";
const LODGE: &str = "\
 T   ,    ,     T
   ,,,,  ##..###
   ,  ,  #.....#
   ,  ,  #..w..#
   ,* ,  #.....#
   ,  ,  ###..##
   ,  ,     ,,
   ,,,,,,,,,,,,
  T   ,  d    ,
    o ,     T ,
 T    ,  o    , T";
const TRENCH: &str = "\
 a    ,        a
   ,,,,,,,,,
   ,   ,   ,  o
   , +++   ,,
   ,        ,
 ,,,,,,,    , * ,
  ,  % ,    ,   ,
  ,+++++    ,   ,
  ,,,,,,,,,,,,,,,
   ,     ,   i
 a ,     ,     a";
const ARCADE: &str = "\
 j    ,     ,  j
 ,,,,,,,,,,,,,,
 ,  I ,    , I,
 ,    ,    ,  ,
 ,  * ,    ,  ,
 ,    ,+++ ,  ,
 ,  I ,  + , I,
 ,    ,    ,  ,
 ,,,,,,,,,,,,,,
    , %     ,
 j  ,     L ,  j";
const LOCH: &str = "\
 o    ,    ,  o
    ,,,,,,,,,,
  --,  ,---- ,  d
 ---,  ,-----,
  --,  , --- ,
 o--,* , o---,  %
 --- , , ----,
  -- , ,---- ,
    ,,,,,,,,,,
  d   ,    ,  o
      ,  o ,";
const CLEAN_ROOM: &str = "\
 I    ,   ,    I
  ,,,,,,,,,,,,,,
  ,   ,  ##..##,
  ,   ,  #....#,
  , * ,  #.k..#,
  ,   ,  #...%#,
  ,   ,  ##..##,
  ,   ,    ,   ,
  ,,,,,,,,,,,,,,
      ,    ,
 I    ,    ,   I";
