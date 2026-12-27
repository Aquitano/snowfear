//! The platform maps tell the near story. A service line links the last cars to
//! a second district. Its square can face four ways and it has two side streets.
//! No random numbers here. The map, the ground painting and path finding on all
//! machines use the same set of cells.

use super::{Land, MAP_CORNER, Map, Stop};
use crate::art::{monuments::ink, palette::*, raster::tone};
use bevy::prelude::*;

pub fn colour(land: Land) -> Vec3 {
    match land {
        Land::Woods => Vec3::new(0.35, 1., 0.64),
        Land::Works => Vec3::new(1., 0.37, 0.1),
        Land::Waste => Vec3::new(1., 0.81, 0.32),
        Land::City => Vec3::new(1., 0.2, 0.28),
        Land::Ice => Vec3::new(0.2, 0.77, 1.),
        Land::Institute => Vec3::new(0.68, 0.42, 1.),
    }
}

// & landmark, * smaller landmark, ! control, ? strongbox, % breakable battery,
// + cover, : working surface, < > tram stops, ^ ~ $ sentry positions.
// The rest of the alphabet is the one beside the map of Halt 14.
struct Plan {
    square: &'static str,
    turns: usize,
    near: &'static str,
    far: &'static str,
    name: &'static str,
}

const fn plan(stop: Stop) -> Option<Plan> {
    use Stop::*;
    let (square, turns, near, far, name) = match stop {
        Halt => (FURNACES, 0, COAL_YARD, MACHINE_SHOP, "The red kiln"),
        ColdStore => (FURNACES, 1, WAREHOUSE, COAL_YARD, "The thawing plant"),
        Yard => (FURNACES, 2, MACHINE_SHOP, DEPOT, "The rolling mill"),
        Pit => (FURNACES, 3, COAL_YARD, TRENCH, "The smelting pit"),
        Signals => (FURNACES, 0, DEPOT, WAREHOUSE, "The signal works"),
        Timber => (GROVE, 2, LOGS, LODGE, "The ironwood"),
        Village => (GROVE, 0, LODGE, ORCHARD, "The sapworks"),
        Glasshouse => (GROVE, 1, ORCHARD, LOGS, "The grafting beds"),
        Lake => (GROVE, 3, LOCH, LODGE, "The sunken grove"),
        Post => (AERODROME, 1, TRENCH, DEPOT, "The mooring field"),
        Express => (AERODROME, 3, DEPOT, WAREHOUSE, "Last air mail"),
        Camp => (AERODROME, 0, WAREHOUSE, TRENCH, "The polar airlift"),
        Boulevard => (TERMINUS, 2, ARCADE, DEPOT, "The midnight line"),
        TowerBlock => (TERMINUS, 3, WAREHOUSE, ARCADE, "The terminal market"),
        Parking => (TERMINUS, 0, DEPOT, MACHINE_SHOP, "The high station"),
        IceShelf => (GRAVEYARD, 0, LOCH, TRENCH, "The ivory shelf"),
        Caravan => (GRAVEYARD, 3, TRENCH, LOCH, "The whale road"),
        DrillCamp => (GRAVEYARD, 1, MACHINE_SHOP, LOCH, "The blue dig"),
        Laboratory => (ORRERY, 0, CLEAN_ROOM, MACHINE_SHOP, "The midnight sun"),
        Array => (ORRERY, 2, DEPOT, CLEAN_ROOM, "The polar lens"),
        Ward => (ORRERY, 1, CLEAN_ROOM, WAREHOUSE, "The sleep engine"),
        _ => return None,
    };
    Some(Plan {
        square,
        turns,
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
    let rise = match stop.land() {
        Land::City => 75.,
        Land::Woods | Land::Works => 73.,
        Land::Ice | Land::Institute => 63.,
        Land::Waste => 50.,
    };
    let above = (rise - (delta.x + delta.y) * 2.8).clamp(0., 88.);
    crate::iso::unproject(Vec2::new((delta.x - delta.y) * 4., above) * near, 0.)
}

/// A band on the service line is visible in the snow. At the square the
/// same colour picks out the equipment and the edge of its working floor.
pub(super) fn surface(land: Land, at: Vec2, symbol: u8, grit: f32, square: Vec2) -> Option<u32> {
    let hue = ink(land);
    let [x, y] = at.to_array();
    let [u, v] = at.rem_euclid(Vec2::splat(16.)).to_array();
    let level = 1.55 + 0.78 * grit;
    let line = (y - LINE as f32 * 16. - 8.).abs();
    if line < 16. {
        let edge = (line - 13.).abs() < 1.;
        let arrow = (x.rem_euclid(48.) + line - 24.).abs() < 1.7 && line < 6.;
        let metal = if land == Land::City {
            (line - 7.).abs() < 1.6
        } else {
            line > 14.
        };
        let worn = if grit > 0.95 { -1.15 } else { 0. };
        let colour = if edge || arrow {
            tone(&hue, 2.45 + grit + worn)
        } else if metal {
            tone(&PANEL, level + 0.75)
        } else {
            let sleeper = x.rem_euclid(9.) < 2.;
            let floor = match land {
                Land::Woods => WOOD,
                Land::Ice => ICE,
                Land::City | Land::Works => HULL,
                Land::Waste | Land::Institute => STONE,
            };
            tone(&floor, level - if sleeper { 0.7 } else { 0. })
        };
        return Some(colour);
    }
    if symbol == b':' {
        let edge = u.min(16. - u).min(v.min(16. - v));
        let (base, mark) = match land {
            Land::Works => (IRON, v % 4. < 1.6 && u > 2. && u < 14.),
            Land::Woods => (NEEDLES, (u - 8.).abs() + (v - 8.).abs() < 4. || grit > 0.91),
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
    let apart = at - square;
    if apart.abs().max_element() > 99.
        || !matches!(symbol, b' ' | b',' | b'&' | b'!' | b'^' | b'~' | b'$')
    {
        return None;
    }
    let ring = match land {
        Land::City | Land::Works => apart.abs().max_element(),
        Land::Institute | Land::Woods | Land::Ice | Land::Waste => apart.length(),
    };
    if ring < 79. + grit * 3. {
        let flag = (ring - 65.).abs() < 1.7 || (ring - 72.).abs() < 0.8;
        if flag && grit < 0.89 {
            return Some(tone(&hue, 2.3 + grit));
        }
        let base = match land {
            Land::Woods => WOOD,
            Land::Works => BRICK,
            Land::Waste => STONE,
            Land::City => HULL,
            Land::Ice => ICE,
            Land::Institute => PANEL,
        };
        let seam = u < 1. || v < 1.;
        return Some(tone(&base, level - if seam { 0.68 } else { 0. }));
    }
    None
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
                Land::Works | Land::City => b'I',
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
    for x in [4, join, width - 4] {
        rows[LINE + 1][x] = b'L';
    }
    if stop.land() == Land::City {
        rows[LINE - 1][4] = b'>';
        rows[LINE - 1][width - 4] = b'<';
    }
    // Keep the hill and the glazed houses confined to their original footprints.
    let mut stamp = |map: &str, x: usize, y: usize, side: usize, turns: usize| {
        for (dy, row) in map.lines().enumerate() {
            assert!(dy < side && row.len() <= side, "At {stop:?}, {row:?}");
            for (dx, mut tile) in row.bytes().enumerate() {
                if tile == b' ' {
                    continue;
                }
                let (mut u, mut v) = (dx, dy);
                for _ in 0..turns {
                    (u, v) = (side - 1 - v, u);
                }
                if matches!(stop, Stop::Pit | Stop::Glasshouse) {
                    tile = match tile {
                        b'#' => b'+',
                        b'.' => b',',
                        other => other,
                    };
                }
                rows[y + v][x + u] = tile;
            }
        }
    };
    stamp(plan.square, join + 1, 0, SIDE, plan.turns);
    stamp(plan.near, 3, 30, 18, 0);
    stamp(plan.far, join + 3, 30, 21, 0);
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
 I    ++        ++    I
   ,,,,,,::::::::,,,,,
   ,    ,        ,   ,
 ####..##   I    ##..###
 #s.....#       ,#....?#
 #......#       ,#.....#
 #...%..#       ,##..###
 ###..###  ^    ,   ,
   ,,,        + ,   ,   I
  :::::   ,,,,,,,,,,,
  :::::   ,
    L     ,          I
,,,,,,,,  ,  &    ::
    +  ,  ,       ::
       ,  ,       ::  +
 ###..##  ,       ::
 #.....#  ,,,!,,,,
 #...b.#  ,     ,  ~
 #######  ,     ,     I
   o   ,,,,    ::::
       ,   ++  ::::   %
  I    ,       ::::
   ,,,,,,,,,,,,,,,,,,,,
   ,       ,       ,
 +    +    ,    +    +";

const GROVE: &str = "\
 T   o T   L    T   o  T
   ,,,,,,,,,,   ,,,,,
  T,  T      ,  ,   ,  T
   ,     ::: ,  ,   ,T
   ,  +#+::: , ~,   ,
  ,,, +?+    ,  ,   ,  o
  , ,    ,,,,,,,,,,,,,
 o, ,,,, ,      ,    ,
  ,   T  ,  ,   ,:::::
  ,   ::::  ,   ,:::   T
  ,   ::::  ,   ,    T
  ,   T    ,,,  ,,,,
  ,       ,   &    ,   L
  , T   ,,         ,,,,
  ,    ,           ,   T
  ,  ,,,           ,
  , $  ,    ,,,,!,,,  o
  ,   +++   ,    ,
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
   ,    % ,   ^      ,
 ##..##   ,      ##..###
 #....#   ,      #....?#
 #.s..#   ,      #.....#
 #....#   ,      ###..##
 ##..##   ,         ,,
  ,,,     ,         ,
a ::::::::::     :::::  a
  ,       ,          ,
  ,    +  ,   &      ,  L
  ,       ,          ,
  ,       ,          ,
a ::::::::::::::::::::  a
  ,        ,   !,,,,,,
  ,     +  ,    ,   ,
  ,   o    ,  ~ ,   ,  d
  ,      ,,,,,,,,   ,
  , +++  ,      , +++  %
  ,      ,  i       ,
  ,,,,,,,,,,,,,,,,,,,
   a       ,       a
  d     i  ,    d     a";

const TERMINUS: &str = "\
 j       L   ,   L    j
 ,,,,,,,,,,,,,,,,,,,,,,
 ,  I   I    ,  I    I,
 ,           ,        ,
 , ####..##  , ###..##,
 , #......#  , #....?#,
 , #.b....#  , #.....#,
 , ###..###  , ###..##,
 ,    ,   $  ,    ,   ,
 ::::::::::::::::::::::
 ,    ,  ,,,       ,  ,
 ,  + ,  ,         ,  ,
 ,    ,, ,   &    ~,  ,
 ,  %  , ,         ,  ,
 ,     , ,         ,  ,
 ::::::::::::::::::::::
 ,  j  , ,,,!,,,   ,  ,
 ,     ,      ,    ,  ,
 ,  I  ,  I   ,  I , I,
 ,     ,      ,    ,  ,
 ,,+++,,,,,,, ,,,+++,,,
 ,     ,      ,    ,  ,
 ,,,,,,,,,,,,,,,,,,,,,,
 ,   L    ,   ,  L    ,
    i     ,   ,     i";

const GRAVEYARD: &str = "\
 X   d   XX     X     X
   ,,,,,,  ,,,,,,,,,
   ,  --,  ,----o  ,   d
 o , ---,,,,------ , o
   ,--:::  , o---  +  ?X
   ,--:::  ,  --   +,  X
   ,  --   ,       ,  o
   ,,,  X  ,     ^ ,   d
 X   ::::  ,   +++++
   --::::  ,    ,    X
   ----    ,    ,   ---
 d , o     ,    , ------
   ,    ,,,  &    --::--
   ,    ,         --::--
   ,  L ,         ------
   ,    ,   ,,,    , --o
 X :::: ,   , !,,,,,
   :::: ,   ,      ,
  ----- ,   ,   XX ,  %
  ---o  , ~ ,  --- ,   X
   ,    ,   , -----,
   ,,,,,,,,,,:::---,,,,
  o    ,    ,:::    , X
       ,  o ,    d  ,
 X  d  ,    L    X    X";

const ORRERY: &str = "\
 I     L   ,    L      I
  ,,,,,,,,,,,,,,,,,,,,,
  ,       ,      ,    ,
  , ##..###.#####..## ,
  , #....#..........# ,
  , #.?..#...k......# ,
  , ######..#####...# ,
  ,      ,,      #..# ,
  , :::  ,   ^   #..# ,
  , :::  ,       #..# ,
  , :::  ,       #..# ,
  ,      ,       #..# ,
 L,,,,,, ,   &   #..#  L
  ,  I , ,       #..# ,
  ,    , ,       #..# ,
  ,    , ,,      #..# ,
  , $  ,  ,,!,,, #..# ,
  ,    ,       , #..# ,
  , ##..###..### #..# ,
  , #....#...%.#      ,
  , #.k..#.....# :::: ,
  , ############ :::: ,
  ,,,,,,,,,,,,,,,,,,,,,
 I     L   ,    L     I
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
