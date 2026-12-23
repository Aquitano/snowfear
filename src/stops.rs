//! The places the train can stop at. Each map lies along the near side of the train, with the first
//! column at x = 4 and the first row at y = -5.

use bevy::{platform::collections::HashSet, prelude::*};

use crate::{
    art::{
        Art, Look, Ruin, TO_BACK, TO_FRONT, TO_LEFT, TO_RIGHT, TREES, WallKind,
        palette::*,
        raster::{self, DIGITS, tone},
    },
    guest::spawn_guest,
    interact::Action,
    iso::{Layer, Nudge, Pos, project},
    lamps::Soft,
    player::Player,
    run::{Loot, Run},
    sledge::Sledge,
    strangers::{new_stranger, spawn_stranger},
    things::{self, Thing, coal_bridge, lit_window, numbered_block, portal},
    train::Kind,
    view::{Glow, Halo},
};

pub const MAP_CORNER: IVec2 = IVec2::new(4, -5);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Stop {
    Halt,
    Post,
    ColdStore,
}

impl Stop {
    pub const ALL: [Stop; 3] = [Stop::Halt, Stop::Post, Stop::ColdStore];

    pub fn name(self) -> &'static str {
        match self {
            Stop::Halt => "Halt 14",
            Stop::Post => "Weather post",
            Stop::ColdStore => "Cold store",
        }
    }

    pub fn coal(self) -> u32 {
        match self {
            Stop::Halt => 1,
            Stop::Post => 2,
            Stop::ColdStore => 3,
        }
    }

    /// How long the train takes to get there, on the clock.
    pub fn hours(self) -> f32 {
        match self {
            Stop::Halt => 2.0,
            Stop::Post => 3.0,
            Stop::ColdStore => 4.0,
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Stop::Halt => "A coal shed. Something is locked away.",
            Stop::Post => "Two huts. The crew left their tools.",
            Stop::ColdStore => "A big warehouse. Heavy loads, long walk.",
        }
    }

    fn ruin(self) -> Ruin {
        match self {
            Stop::Halt => Ruin::Brick,
            Stop::Post => Ruin::Sheet,
            Stop::ColdStore => Ruin::Concrete,
        }
    }

    fn map(self) -> &'static str {
        match self {
            Stop::Halt => HALT,
            Stop::Post => POST,
            Stop::ColdStore => COLD_STORE,
        }
    }
}

// = platform   . floor   , trodden snow   # wall   J jammed door
// c coal   s scrap   w wood   l locker   b crate to smash   K, P lockers with keepsakes and the pry bar
// T tree   o boulder   R rubble   d drift   W vehicle   C container   H tank   S sign   L lamp
// q queue rail   B bench   h loudspeakers   i instrument box   a snow stake   I pillar   p pallets
// e broken sledge   F fence with a coat
// Y radio mast   m, n stranger on snow or floor   G sledge, only for two players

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
==,,,,,,,,,,,,,,
==      ,,   #####
==           #c.c#   T
==B      q   #...#
==L          #c..#    T
==    W    m ##..#
==h                  T
==   s    b      G   
==      b      m    T
==  H        T     o
==                    T
==T     T  w   d   T  ";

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
==                G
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
== #...........G..#
== #l...b....n...l#
== ######..########  T
==
==L w   ,,    w   p
==   W  ,,   m   s
==             b     T
==  p      C
==T              p    ";

/// Lengths of the rails between the pillars of the cold store, in tiles.
pub const HOOK_RAILS: [u8; 2] = [3, 4];

/// What stands beyond the edges of the map, where nobody can go.
fn backdrop(stop: Stop) -> Vec<Thing> {
    let place = |(look, x, y): (Look, f32, f32)| Thing::new(look, x, y);
    match stop {
        Stop::Halt => {
            let mut things: Vec<Thing> = [
                (Look::MissingBlock, 25.5, -11.6),
                (Look::LaidTable, 27.5, 1.5),
                (Look::Stumps, 30.0, 6.5),
                (Look::Stumps, 30.0, 12.0),
                (Look::Tree(3), 28.0, 9.5),
                (Look::GuardBox, 27.5, -3.5),
                (Look::Barriers, 27.0, 17.0),
                (Look::Stumps, 18.0, 23.5),
                (Look::Tree(2), 11.5, 21.5),
            ]
            .map(place)
            .into();
            things.extend(portal(-8.0));
            for (x, number) in [(13.5, 11), (19.5, 12), (31.5, 14)] {
                things.extend(numbered_block(number, Vec2::new(x, -11.6)));
            }
            things.push(lit_window(Vec2::new(19.5, -11.6), 2, 1));
            things
        }
        Stop::Post => {
            let mut things: Vec<Thing> = [
                (Look::SoundMirror, 12.0, -7.0),
                (Look::SnowStake, 6.5, -8.0),
                (Look::SnowStake, 22.0, -8.0),
                (Look::Tree(2), 24.0, -9.0),
                (Look::SnowStake, 14.0, 21.0),
                (Look::Drift { large: true }, 20.0, 23.0),
            ]
            .map(place)
            .into();
            for row in 0..8 {
                for column in 0..4 {
                    if !matches!((column, row), (1, 2) | (0, 5) | (2, 5)) {
                        let (x, y) = (column as f32 * 3.0, row as f32 * 3.0);
                        things.push(Thing::new(Look::InstrumentBox, 27.5 + x, y - 4.0));
                    }
                }
            }
            things
        }
        Stop::ColdStore => {
            let mut things: Vec<Thing> = [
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
            ]
            .map(place)
            .into();
            things.extend(coal_bridge(-7.0));
            things
        }
    }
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

/// Goes half transparent while a player is behind it. Holds the picture's area around its place.
#[derive(Component)]
pub struct Hides(pub Rect);

const FIND_IN_A_LOCKER: f32 = 0.55;

/// Pictures of at least this height, in pixels, can cover a person.
const HIDES_A_PERSON: f32 = 58.0;

fn moved(area: Rect, by: Vec2) -> Rect {
    Rect::from_corners(area.min + by, area.max + by)
}

pub fn see_through(
    time: Res<Time>,
    players: Query<&Pos, With<Player>>,
    mut things: Query<(&Pos, &Hides, &mut Sprite)>,
) {
    let bodies: Vec<(f32, Rect)> = players
        .iter()
        .map(|at| {
            let feet = project(at.tile, at.height);
            let body = Rect::from_corners(feet + Vec2::new(-6.0, 6.0), feet + Vec2::new(6.0, 40.0));
            (at.tile.element_sum(), body)
        })
        .collect();
    for (pos, hides, mut sprite) in &mut things {
        let place = project(pos.tile, pos.height);
        let area = moved(hides.0, place);
        let covers = bodies.iter().any(|(depth, body)| {
            pos.tile.element_sum() > depth + 0.3 && !area.intersect(*body).is_empty()
        });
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

#[derive(Component)]
pub struct Container {
    pub loot: Option<Loot>,
    pub kind: ContainerKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContainerKind {
    CoalHeap,
    ScrapPile,
    Locker,
    WoodPile,
    /// Always has something for the train in it, as long as there is something left.
    Keepsakes,
    BarLocker,
}

#[derive(Component)]
pub struct Smashable;

#[derive(Component)]
pub struct StuckDoor {
    pub cell: IVec2,
}

struct Map {
    rows: Vec<&'static [u8]>,
}

impl Map {
    fn of(stop: Stop) -> Self {
        Self {
            rows: stop.map().lines().map(str::as_bytes).collect(),
        }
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
            _ if arms.count_ones() < 2 => WallKind::Broken,
            _ if !is_straight => WallKind::Plain,
            (Ruin::Concrete, at) if at % 5 != 0 => WallKind::Coils,
            (Ruin::Brick | Ruin::Sheet, at) if at % 3 == 1 => WallKind::Window,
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
        matches!(self.at(column, row), b'#' | b'I')
            && (-1..=1).any(|x| (-1..=1).any(|y| self.is_indoors(column + x, row + y)))
    }

    /// Objects stand on whatever their neighbours stand on.
    fn is_indoors(&self, column: i32, row: i32) -> bool {
        match self.at(column, row) {
            b'.' | b'n' | b'J' | b'K' | b'P' | b'l' => true,
            b'c' | b's' | b'b' | b'G' => [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(x, y)| matches!(self.at(column + x, row + y), b'.' | b'n')),
            _ => false,
        }
    }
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
    let map = Map::of(stop);
    IRect::from_corners(
        MAP_CORNER,
        MAP_CORNER + IVec2::new(map.width(), map.rows.len() as i32) - 1,
    )
}

/// Platform, floors and paths of a stop as one picture.
pub fn paint_ground(stop: Stop) -> (Image, Vec2) {
    let map = Map::of(stop);
    let size = Vec2::new(map.width() as f32, map.rows.len() as f32) * 16.0;
    let middles = |wanted: u8| -> Vec<Vec2> {
        map.cells()
            .filter(|(_, symbol)| *symbol == wanted)
            .map(|(cell, _)| cell.as_vec2() * 16.0 + 8.0)
            .collect()
    };
    let (coal, vehicles) = (middles(b'c'), middles(b'W'));
    raster::ground(size.x, size.y, |x, y| {
        let here = Vec2::new(x, y);
        let cell = |x: f32, y: f32| ((x / 16.0) as i32, (y / 16.0) as i32);
        let (column, row) = cell(x, y);
        let grit = raster::noise(x as i32, y as i32);
        let stains = raster::clouds(x / 14.0, y / 14.0);
        let snow = raster::clouds(x / 22.0 + 40.0, y / 22.0);
        let blown = |cover: f32| (snow > cover).then(|| tone(&SNOW, 0.7 + snow * 2.2));
        if column < 2 {
            let seam = x.rem_euclid(16.0) < 1.0 || y.rem_euclid(32.0) < 1.0;
            let crack = (raster::clouds(x / 30.0, y / 30.0 + 9.0) - 0.5).abs() < 0.006;
            let edge = x > 30.0;
            let line = (5.0..8.0).contains(&x) && stains < 0.55;
            let level = 1.1 + stains * 1.5 + grit * 0.25;
            return blown(0.6 - (x / 32.0).powi(3) * 0.12).or(Some(match (seam || crack, edge) {
                (true, _) => tone(&STONE, 0.6),
                (_, true) => tone(&STONE, level + 1.0),
                _ if line => tone(&OCHRE, level + 0.4),
                _ => tone(&STONE, level),
            }));
        }
        if map.is_indoors(column, row) {
            let level = 0.5 + stains * 1.7 + grit * 0.3;
            return blown(0.63).or(Some(match stop {
                Stop::Post => {
                    let gap = y.rem_euclid(5.0) < 1.0;
                    tone(&WOOD, if gap { 0.4 } else { level })
                }
                Stop::Halt => {
                    let tile = (x / 8.0) as i32 + (y / 8.0) as i32;
                    let missing = raster::noise((x / 8.0) as i32, (y / 8.0) as i32) > 0.84;
                    match (missing, tile % 2 == 0) {
                        (true, _) => tone(&STONE, level * 0.6),
                        (_, true) => tone(&BRICK, level),
                        _ => tone(&LINING, level),
                    }
                }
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
            }));
        }
        if map.is_footing(column, row) {
            return blown(0.56).or(Some(tone(&STONE, 0.5 + stains * 1.3 + grit * 0.3)));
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
            let from = here - vehicle;
            (-120.0..0.0).contains(&from.y)
                && ((from.x + wander).abs() - 10.0).abs() < 4.0
                && stains < 0.6
        });
        if is_rut {
            let tread = y.rem_euclid(4.0) < 2.0;
            return Some(tone(&SOOT, if tread { 1.2 } else { 2.1 } + grit * 0.4));
        }
        // Feet have worn the paths, so their edges are ragged.
        let ragged = |phase: f32| (raster::smooth_noise(x / 6.0 + phase, y / 6.0) - 0.5) * 14.0;
        let (column, row) = cell((x + ragged(0.0)).max(0.0), (y + ragged(50.0)).max(0.0));
        let step = raster::noise((x / 4.0) as i32, (y / 4.0) as i32);
        (map.at(column, row) == b',' && step > 0.2)
            .then(|| tone(&SOOT, 1.3 + step * 1.0 + grit * 0.4))
    })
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

/// What is in it. `finds` are the things that nobody has found yet, in the order they turn up.
fn roll(
    run: &mut Run,
    kind: ContainerKind,
    first_visit: bool,
    finds: &mut Vec<Kind>,
) -> Option<Loot> {
    match kind {
        ContainerKind::Keepsakes => return finds.pop().map(Loot::Find),
        ContainerKind::BarLocker if !run.has_bar => return None,
        _ => {}
    }
    let is_locker = matches!(kind, ContainerKind::Locker | ContainerKind::BarLocker);
    if is_locker
        && run.rng.f32() < FIND_IN_A_LOCKER
        && let Some(find) = finds.pop()
    {
        return Some(Loot::Find(find));
    }
    if !first_visit && run.rng.f32() < 0.35 {
        return None;
    }
    Some(match kind {
        ContainerKind::CoalHeap => Loot::Coal,
        ContainerKind::ScrapPile => Loot::Scrap,
        ContainerKind::WoodPile => Loot::Wood,
        _ => match run.rng.u8(0..10) {
            0..=2 => Loot::Coal,
            3..=5 => Loot::Scrap,
            6..=7 => Loot::Flare,
            _ => Loot::FireCan,
        },
    })
}

/// Tiles of a stop that lie inside its buildings.
pub fn indoors(stop: Stop) -> HashSet<IVec2> {
    let map = Map::of(stop);
    map.cells()
        .filter(|(cell, _)| map.is_indoors(cell.x, cell.y))
        .map(|(cell, _)| MAP_CORNER + cell)
        .collect()
}

/// Builds the stop and returns the tiles nobody can walk on.
pub fn spawn_stop(
    commands: &mut Commands,
    art: &Art,
    run: &mut Run,
    stop: Stop,
    offset: f32,
) -> HashSet<IVec2> {
    let map = Map::of(stop);
    let first_visit = run.visits[stop as usize] == 0;
    let mut blocked = HashSet::default();
    let shifted = |tile: Vec2, height: f32| Pos {
        tile: tile + Vec2::Y * offset,
        height,
    };
    let corner = MAP_CORNER.as_vec2();
    let scene = backdrop(stop);
    commands.spawn((
        AtStop,
        Plot {
            length: map.rows.len() as f32,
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

    for thing in scene {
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
    }

    let mut finds = run.still_out_there();
    run.rng.shuffle(&mut finds);
    // What is known from the last run turns up first, but not at once.
    if let Some(known) = run.from_last_train.filter(|_| run.trips > 0)
        && let Some(index) = finds.iter().position(|kind| *kind == known)
    {
        finds.remove(index);
        finds.push(known);
    }
    let mut strangers = Vec::new();
    for (cell, symbol) in map.cells() {
        let (column, row) = (cell.x, cell.y);
        let tile = corner + cell.as_vec2() + 0.5;
        let tree = (raster::noise(column * 3 + 1, row * 5) * TREES as f32) as u8;
        let mut put_at = |look: Look, tile: Vec2| -> Entity {
            let mut thing = commands.spawn((
                AtStop,
                shifted(tile, 0.0),
                Layer::NearSide,
                // A tank is so wide that a tree at its corner would tie with it.
                Nudge(if look == Look::Tank { -0.5 } else { 0.0 }),
                art.sprite(look),
            ));
            let area = art.bounds(look);
            if area.height() > HIDES_A_PERSON {
                thing.insert(Hides(area));
            }
            thing.id()
        };
        let mut block = |reach: IVec2| {
            for x in -reach.x..=reach.x {
                for y in -reach.y..=reach.y {
                    blocked.insert(MAP_CORNER + cell + IVec2::new(x, y));
                }
            }
        };
        let mut put = |look: Look| put_at(look, tile);
        let mut stand = |look: Look, reach: IVec2| {
            put(look);
            block(reach);
        };
        let mut container = None;
        match symbol {
            b'#' => {
                if let Some(wall) = map.wall(stop, column, row) {
                    put(wall);
                }
            }
            b'I' => stand(Look::Pillar, IVec2::ZERO),
            b'q' => stand(Look::QueueRail, IVec2::ZERO),
            b'h' => stand(Look::Loudspeakers, IVec2::ZERO),
            b'i' => stand(Look::InstrumentBox, IVec2::ZERO),
            b'a' => stand(Look::SnowStake, IVec2::ZERO),
            b'F' => stand(Look::CoatOnFence, IVec2::ZERO),
            b'T' => stand(Look::Tree(tree), IVec2::ZERO),
            b'o' => stand(Look::Boulder, IVec2::ZERO),
            b'R' => stand(Look::Rubble, IVec2::ZERO),
            b'd' => stand(Look::Drift { large: false }, IVec2::ZERO),
            b'S' => stand(Look::Sign, IVec2::ZERO),
            b'W' => stand(Look::Vehicle, IVec2::Y),
            b'C' => {
                block(IVec2::new(1, 2));
                let halves = things::container(stop as u8, tile.x, tile.y).map(|half| {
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
            b'H' => stand(Look::Tank, IVec2::ONE),
            b'Y' => {
                let mast = put(Look::RadioMast);
                commands.entity(mast).insert(Soft).insert(Glow {
                    color: Vec3::new(1.0, 0.16, 0.12),
                    radius: 60.0,
                    power: 0.25,
                    flicker: 0.8,
                    lift: 10.0,
                    in_train: false,
                    halo: Some(Halo {
                        radius: 26.0,
                        power: 0.7,
                        lift: 159.0,
                    }),
                });
            }
            b'L' => {
                let lamp = put(Look::LampPost);
                commands.entity(lamp).insert(Glow {
                    color: Vec3::new(1.0, 0.68, 0.36),
                    radius: 100.0,
                    power: 0.95,
                    flicker: 0.12,
                    lift: 6.0,
                    in_train: false,
                    halo: Some(Halo {
                        radius: 30.0,
                        power: 0.5,
                        lift: 61.0,
                    }),
                });
            }
            b'b' | b'B' | b'p' | b'e' => {
                let smashable = put(match symbol {
                    b'B' => Look::Bench,
                    b'p' => Look::PalletStack,
                    b'e' => Look::BrokenSledge,
                    _ => Look::SupplyCrate,
                });
                commands
                    .entity(smashable)
                    .insert((Smashable, Action::Smash));
            }
            b'J' if !run.storeroom_open => {
                let along_x = map.at(column - 1, row) == b'#';
                let door = put(Look::StuckDoor { along_x });
                commands.entity(door).insert((
                    Action::StuckDoor,
                    StuckDoor {
                        cell: MAP_CORNER + cell,
                    },
                ));
            }
            b'c' => container = Some((put(Look::CoalHeap), ContainerKind::CoalHeap)),
            b's' => container = Some((put(Look::ScrapPile), ContainerKind::ScrapPile)),
            b'w' => container = Some((put(Look::WoodPile), ContainerKind::WoodPile)),
            b'l' => container = Some((put(Look::Locker { open: false }), ContainerKind::Locker)),
            b'K' => container = Some((put(Look::Locker { open: false }), ContainerKind::Keepsakes)),
            b'P' => container = Some((put(Look::Locker { open: false }), ContainerKind::BarLocker)),
            b'm' | b'n' => strangers.push(tile),
            b'G' if run.is_together() && (first_visit || run.rng.bool()) => {
                let (load, amount) = match stop {
                    Stop::Halt => (Loot::Coal, 5),
                    Stop::Post => (Loot::Wood, 6),
                    Stop::ColdStore => (Loot::Coal, 8),
                };
                let sledge = Sledge {
                    load,
                    amount,
                    along_x: true,
                };
                let entity = put(sledge.look());
                commands.entity(entity).insert((Action::Sledge, sledge));
            }
            _ => {}
        }
        if let Some((entity, kind)) = container {
            let loot = roll(run, kind, first_visit, &mut finds);
            commands
                .entity(entity)
                .insert((Action::Search, Container { loot, kind }));
        }
        let is_open = matches!(symbol, b' ' | b'=' | b',' | b'.' | b'm' | b'n' | b'G')
            || (symbol == b'J' && run.storeroom_open);
        if !is_open {
            blocked.insert(MAP_CORNER + cell);
        }
    }

    // Nobody is there on the first trip. After that there are more and more, and one more for two.
    let count = match run.trips {
        0 => 0,
        1 => 1,
        2..=5 => 2,
        _ => 3,
    } + (run.trips > 0 && run.is_together()) as usize;
    run.rng.shuffle(&mut strangers);
    for tile in strangers.into_iter().take(count) {
        let tile = tile + Vec2::Y * offset;
        let stranger = spawn_stranger(commands, art, tile, new_stranger(false));
        commands.entity(stranger).insert(AtStop);
    }
    spawn_guest(commands, art, run, stop, offset);
    run.visits[stop as usize] += 1;
    blocked
}
