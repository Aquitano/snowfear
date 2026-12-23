//! The places the train can stop at. Each map lies along the near side of the train, with the first
//! column at x = 4 and the first row at y = -5.

use bevy::{platform::collections::HashSet, prelude::*};

use crate::{
    art::{
        Art, CONIFERS, Look, Ruin,
        palette::*,
        raster::{self, tone},
    },
    interact::Action,
    iso::{Layer, Nudge, Pos, project},
    player::Player,
    run::{Loot, Run},
    sledge::Sledge,
    strangers::{new_stranger, spawn_stranger},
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
            Stop::Halt => "A small station with a coal shed. The storeroom is locked.",
            Stop::Post => "Two huts under a mast. The crew left their tools.",
            Stop::ColdStore => "A big warehouse. A lot to carry and a long way out.",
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
// c coal   s scrap   l locker   b crate to smash   K, P lockers with the key and the pry bar
// T tree   o boulder   R rubble   d drift   W vehicle   C container   H tank   S sign   L lamp
// Y radio mast   m, n stranger on snow or floor   G sledge, only for two players

const HALT: &str = "\
== T       d  T    T
==               d   T
==  ##########     T
==  #l..#...K#
==  #...#....#    s
==L #...#....#
==  #.b.##J###   R
==  #....s...#
==S #........#  T
==  ##..######      C
==    ,,
==,,,,,,          m
==,,,,,,,,,,,,,,
==      ,,   #####
==           #c.c#   T
==       o   #...#
==L          #c..#    T
==    W      ##..#
==                   T
==   s    b      G   
==      b      m    T
==  H        T     R
==                    T
==T     T      d   T  ";

const POST: &str = "\
==     T    d   T   T
==                   T
==  T        #######
==           #l...P#
==  s        #.....# T
==           #..b..#
==     o     ###..##  T
==         Y
==              ,,
==L        m    ,,   T
==           ,,,,,
==,,,,,,,,,,,,,,   o
==,,,,,,,,,,         d
==    ,,
==  ##..#       L
==  #s.l#            T
==  #...#    R    b
==  #..b#          s
==  #####   m        T
==                G
==     b  o     W
==  d              T
==      T   d         T";

const COLD_STORE: &str = "\
==  T   d       T
==                   T
== ################
== #s.....l#....c.#
== #...b...#..n...#  T
== #.......#......#
== #..####....##..#
== #..#ss......#c.#
== #..#.....b.....#
== #......n.......#
== #..##..##..##..#  H
==,..............s#
==,......b........#
== #..##..##..##..#   T
== #...........G..#
== #l...b....n...l#
== ######..########  T
==
==L     ,,        o
==   W  ,,   m   s
==             b     T
==  d      C
==T              d    ";

/// Follows the scenery while the train brakes and pulls away.
#[derive(Component)]
pub struct AtStop;

/// Goes half transparent while a player is behind it. Holds the picture's area around its place.
#[derive(Component)]
pub struct Hides(pub Rect);

/// Pictures of at least this height, in pixels, can cover a person.
const HIDES_A_PERSON: f32 = 58.0;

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
        let area = Rect::from_corners(hides.0.min + place, hides.0.max + place);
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
    KeyLocker,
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
    raster::ground(size.x, size.y, |x, y| {
        let cell = |x: f32, y: f32| ((x / 16.0) as i32, (y / 16.0) as i32);
        let (column, row) = cell(x, y);
        let grit = raster::noise(x as i32, y as i32);
        let stains = raster::clouds(x / 14.0, y / 14.0);
        let snow = raster::clouds(x / 22.0 + 40.0, y / 22.0);
        let blown = |cover: f32| (snow > cover).then(|| tone(&SNOW, 0.9 + snow * 2.2));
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
                    tone(&STONE, if seam { 0.3 } else { level })
                }
            }));
        }
        // Feet have worn the paths, so their edges are ragged.
        let ragged = |phase: f32| (raster::smooth_noise(x / 6.0 + phase, y / 6.0) - 0.5) * 14.0;
        let (column, row) = cell((x + ragged(0.0)).max(0.0), (y + ragged(50.0)).max(0.0));
        let step = raster::noise((x / 4.0) as i32, (y / 4.0) as i32);
        (map.at(column, row) == b',' && step > 0.25)
            .then(|| tone(&SNOW, 0.9 + step * 0.9 + grit * 0.4))
    })
}

fn roll(run: &mut Run, kind: ContainerKind, first_visit: bool) -> Option<Loot> {
    match kind {
        ContainerKind::KeyLocker => return (!run.has_key).then_some(Loot::CarKey),
        ContainerKind::BarLocker => return None,
        _ => {}
    }
    if !first_visit && run.rng.f32() < 0.35 {
        return None;
    }
    Some(match kind {
        ContainerKind::CoalHeap => Loot::Coal,
        ContainerKind::ScrapPile => Loot::Scrap,
        _ => match run.rng.u8(0..10) {
            0..=2 => Loot::Coal,
            3..=5 => Loot::Scrap,
            6..=7 => Loot::Flare,
            8 => Loot::FireCan,
            _ => Loot::BellLine,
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
    commands.spawn((
        AtStop,
        shifted(corner, 0.0),
        Layer::Ground,
        Nudge(30.0),
        art.sprite(Look::StopGround(stop)),
    ));

    let mut strangers = Vec::new();
    for (cell, symbol) in map.cells() {
        let (column, row) = (cell.x, cell.y);
        let tile = corner + cell.as_vec2() + 0.5;
        let tree = (raster::noise(column * 3 + 1, row * 5) * CONIFERS as f32) as u8;
        let worn = (raster::noise(column * 7 + row, row * 13 + stop as i32) * 3.0) as u8;
        let mut put = |look: Look| -> Entity {
            let mut thing = commands.spawn((
                AtStop,
                shifted(tile, 0.0),
                Layer::NearSide,
                art.sprite(look),
            ));
            let area = art.bounds(look);
            if area.height() > HIDES_A_PERSON {
                thing.insert(Hides(area));
            }
            thing.id()
        };
        let mut stand = |look: Look, reach: IVec2| {
            put(look);
            for x in -reach.x..=reach.x {
                for y in -reach.y..=reach.y {
                    blocked.insert(MAP_CORNER + cell + IVec2::new(x, y));
                }
            }
        };
        let mut container = None;
        match symbol {
            b'#' => {
                let hides_room = [(-1, 0), (0, -1), (-1, -1)]
                    .iter()
                    .any(|(x, y)| map.is_indoors(column + x, row + y));
                put(Look::Wall {
                    ruin: stop.ruin(),
                    tall: !hides_room,
                    worn,
                });
            }
            b'T' => stand(Look::Conifer(tree), IVec2::ZERO),
            b'o' => stand(Look::Boulder, IVec2::ZERO),
            b'R' => stand(Look::Rubble, IVec2::ZERO),
            b'd' => stand(Look::Drift { large: false }, IVec2::ZERO),
            b'S' => stand(Look::Sign, IVec2::ZERO),
            b'W' => stand(Look::Vehicle, IVec2::Y),
            b'C' => stand(Look::Container(stop as u8), IVec2::new(1, 2)),
            b'H' => stand(Look::Tank, IVec2::ONE),
            b'Y' => {
                let mast = put(Look::RadioMast);
                commands.entity(mast).insert(Glow {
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
            b'b' => {
                let smashable = put(Look::SupplyCrate);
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
            b'l' => container = Some((put(Look::Locker { open: false }), ContainerKind::Locker)),
            b'K' => container = Some((put(Look::Locker { open: false }), ContainerKind::KeyLocker)),
            b'P' => container = Some((put(Look::Locker { open: false }), ContainerKind::BarLocker)),
            b'm' | b'n' => strangers.push(tile),
            b'G' if run.is_together() && (first_visit || run.rng.bool()) => {
                let (load, amount) = match stop {
                    Stop::Halt => (Loot::Coal, 5),
                    Stop::Post => (Loot::Scrap, 5),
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
            let loot = roll(run, kind, first_visit);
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

    // Hardly anybody is left out there, and nobody at the first two stops. Two people find one more.
    let count = match (run.trips, stop) {
        (0 | 1, _) => 0,
        (4.., Stop::ColdStore) => 2 + run.is_together() as usize,
        _ => 1 + run.is_together() as usize,
    };
    run.rng.shuffle(&mut strangers);
    for tile in strangers.into_iter().take(count) {
        let tile = tile + Vec2::Y * offset;
        let stranger = spawn_stranger(commands, art, tile, new_stranger(false));
        commands.entity(stranger).insert(AtStop);
    }
    run.visits[stop as usize] += 1;
    blocked
}
