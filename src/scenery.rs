//! The country that passes by.

pub mod wayside;

use crate::dice::Dice;
use std::ops::Range;

use bevy::{mesh::MeshTag, prelude::*, sprite::Anchor};

use crate::{
    art::{
        Art, Frozen, GROUND_CHUNK, Look, MAIN_LENGTH, MAST_SPACING, MainPart, SKYSCRAPERS,
        STREET_HOUSES, TRACK_EDGE, TREES, WIRE_PIECES, institute::Piece, raster::noise,
    },
    effects::Particle,
    fire::Notch,
    iso::{Layer, Nudge, Pos, visible_if},
    journey::{Motion, TUNNEL_LENGTH},
    relief::shape_haze,
    room::{Shown, When},
    run::{Journey, Run},
    stops::{Land, Plot},
    things::{
        Thing, coal_bridge, container, far_tower, lit_window, lonely_light, near_tower,
        numbered_block, portal, tunnel, warning_fence,
    },
    upgrades::Upgrade,
    view::{Focus, Glow},
};

const BEHIND: f32 = 60.0;
const AHEAD: f32 = -50.0;
/// The longest thing reaches this far from its place.
const HALF_LENGTH: f32 = 8.0;

/// Something that stands beside the line and goes by.
#[derive(Component)]
pub struct Passing {
    room: Room,
}

impl Passing {
    /// Once the nose is through the ice, the two edges pass like ordinary scenery.
    pub fn beside_line(layer: Layer) -> Self {
        let room = if layer == Layer::NearSide {
            Room::Stop
        } else {
            Room::Leg
        };
        Self { room }
    }
}

/// What a thing gives way to while the train is at a stop.
#[derive(Clone, Copy, PartialEq)]
enum Room {
    /// On the far side, clear of the waiting room and the leg of what crosses the track.
    Leg,
    /// Stands where the stop is.
    Stop,
    /// Hangs over the track and must not end up above the cars.
    Train,
}

/// Part of a tunnel, this far from its mouth.
#[derive(Component)]
pub struct InTunnel(f32);

/// The masts of the overhead line come back at the front again and again.
#[derive(Component)]
pub struct Recurring {
    /// Offset to the middle of this span, so all four pieces go together.
    span: Option<f32>,
}

impl Recurring {
    fn crosses(&self, y: f32, clearing: Option<f32>) -> bool {
        let Some(mid) = clearing else { return false };
        let open = |at: f32| (at - mid).abs() < 21.;
        match self.span {
            Some(offset) => open(y + offset),
            // Leave an end mast on each side of the gap.
            None => open(y - MAST_SPACING * 0.5) && open(y + MAST_SPACING * 0.5),
        }
    }
}

/// A tile of snow or track that follows the camera in whole chunks.
#[derive(Component)]
pub struct Repeating {
    cell: Vec2,
    track: bool,
}

#[derive(Component)]
pub struct Smoke {
    /// Of the fire it came from, 0 to 1.
    heat: f32,
    size: f32,
}

/// What the country looks like for a while.
#[derive(Clone, Copy, PartialEq)]
enum Scene {
    Plain,
    Wayside,
    Mains,
    Portal,
    Estate,
    Cooling,
    Boilers,
    Sidings,
    Felled,
    Checkpoint,
    Pylons,
    Forest,
    /// Somebody laid a table where the trees were.
    Clearing,
    DeadTrain,
    Stakes,
    Mirror,
    Tower,
    /// Shops wall to wall, with towers behind the gaps.
    ShoppingStreet,
    /// Nothing but towers.
    Skyline,
    Tramway,
    /// Lights that nobody waits for, and what did not get across.
    Junction,
    /// Floes that the ice has pushed up.
    Ridges,
    Spires,
    Arches,
    /// The mast of a ship, and nothing of the ship.
    FrozenMast,
    Domes,
    Dishes,
    Helipad,
}

impl Land {
    /// What one sees on the way there, between two plain stretches.
    fn sights(self) -> &'static [Scene] {
        match self {
            Land::Woods => &[Scene::Forest, Scene::Felled, Scene::Clearing],
            Land::Works => &[
                Scene::Mains,
                Scene::Cooling,
                Scene::Boilers,
                Scene::Sidings,
                Scene::Pylons,
                Scene::DeadTrain,
            ],
            Land::City => &[
                Scene::ShoppingStreet,
                Scene::Skyline,
                Scene::Tramway,
                Scene::Junction,
                Scene::Estate,
            ],
            Land::Ice => &[
                Scene::Ridges,
                Scene::Spires,
                Scene::Arches,
                Scene::FrozenMast,
            ],
            Land::Institute => &[Scene::Domes, Scene::Dishes, Scene::Helipad],
            Land::Waste => &[
                Scene::Checkpoint,
                Scene::Estate,
                Scene::Portal,
                Scene::Stakes,
                Scene::Mirror,
                Scene::Tower,
            ],
        }
    }

    /// Tiles of nothing much.
    fn plain(self) -> Range<f32> {
        match self {
            Land::Woods => 14.0..26.0,
            Land::Works => 22.0..42.0,
            // A gap between two houses, and no more.
            Land::City => 12.0..18.0,
            Land::Ice => 16.0..28.0,
            Land::Institute => 16.0..30.0,
            Land::Waste => 40.0..64.0,
        }
    }
}

#[derive(Default)]
struct Things(Vec<Thing>);

impl Things {
    fn put(&mut self, look: Look, x: f32, y: f32) {
        self.0.push(Thing::new(look, x, y));
    }

    fn row<const N: usize>(&mut self, look: Look, x: f32, all: [f32; N]) {
        self.0.extend(all.map(|y| Thing::new(look, x, y)));
    }
}

impl Scene {
    /// Everything in this scene, with y counted from its front, and its length in tiles.
    fn fill(self, land: Land, rng: &mut fastrand::Rng) -> (Vec<Thing>, f32) {
        let mut things = Things::default();
        let between = |rng: &mut fastrand::Rng, range: Range<f32>| {
            range.start + rng.f32() * (range.end - range.start)
        };
        let main_at = -5.6;
        let length = match self {
            Scene::Wayside => wayside::fill(land, &mut things),
            Scene::Plain => {
                let length = between(rng, land.plain());
                match land {
                    Land::Woods => {
                        for y in [4.0, 12.0] {
                            let x = between(rng, -11.0..-4.5);
                            things.put(Look::Tree(rng.u8(0..TREES)), x, y);
                        }
                    }
                    Land::Works => {
                        things.put(Look::Marker, -3.6, between(rng, 13.0..18.0));
                        if rng.bool() {
                            things.put(Look::Tank, between(rng, -9.5..-6.5), 17.0);
                        }
                    }
                    Land::City => {
                        things.put(Look::StreetLamp, -7.0, 3.0);
                        match rng.bool() {
                            true => things.0.extend(far_tower(rng.u8(0..SKYSCRAPERS), 8.0)),
                            false => things.put(Look::MissingBlock, -10.4, 7.0),
                        }
                    }
                    Land::Ice => {
                        for y in [3.0, 10.0] {
                            let look = Look::Frozen(Frozen::Dune { large: true });
                            things.put(look, between(rng, -11.0..-6.5), y);
                        }
                    }
                    Land::Institute => {
                        let y = between(rng, 1.0..2.5);
                        things.0.push(warning_fence(-5.0, y));
                        things.put(Look::Institute(Piece::SmallDish), -8.5, y);
                    }
                    Land::Waste => {
                        let x = between(rng, -10.0..-6.0);
                        things.put(Look::Drift { large: true }, x, 30.0);
                    }
                }
                match rng.u8(0..10) {
                    0..3 => things.0.extend(traces(rng, 7.0)),
                    3..5 if land != Land::Ice => things.0.extend(out_of_place(rng, 7.0)),
                    _ => {}
                }
                length
            }
            Scene::Mains => {
                let pieces = rng.u8(5..8);
                let burst = rng.u8(1..pieces - 2);
                for piece in 0..pieces {
                    let part = match piece {
                        _ if piece == pieces - 1 => MainPart::Torn,
                        _ if piece == burst => MainPart::Burst,
                        _ => MainPart::Whole,
                    };
                    let y = (piece as f32 + 0.5) * MAIN_LENGTH;
                    things.put(Look::HeatingMain(part), main_at, y);
                }
                pieces as f32 * MAIN_LENGTH
            }
            Scene::Portal => {
                for piece in 0..3 {
                    let part = if piece == 2 {
                        MainPart::Torn
                    } else {
                        MainPart::Whole
                    };
                    let y = (piece as f32 + 0.5) * MAIN_LENGTH;
                    things.put(Look::HeatingMain(part), main_at, y);
                }
                things.0.extend(portal(12.0));
                things.put(Look::Drift { large: true }, 12.0, 14.0);
                24.0
            }
            Scene::Estate => {
                let (blocks, apart) = (5, 13.0);
                let first = rng.u8(20..90);
                let missing = rng.u8(1..blocks);
                let open = rng.u8(0..blocks);
                for index in 0..blocks {
                    let at = Vec2::new(-7.6, 6.0 + index as f32 * apart);
                    if index == missing {
                        things.put(Look::MissingBlock, at.x, at.y);
                        continue;
                    }
                    if index == open {
                        things.put(Look::HousingBlock { open: true }, at.x, at.y);
                        continue;
                    }
                    things.0.extend(numbered_block(first + index, at));
                    if rng.u8(0..3) == 0 {
                        let bay = rng.draw([-4, -2, 1, 2]).unwrap_or(1);
                        things.0.push(lit_window(at, bay, rng.i32(1..4)));
                    }
                }
                things.put(Look::Loudspeakers, -4.0, 12.6);
                blocks as f32 * apart
            }
            Scene::Cooling => {
                things.row(Look::CoolingTower, -9.6, [8.0, 21.0, 34.0]);
                for y in [1.0, 14.5, 27.5, 40.0] {
                    let at = between(rng, -4.6..-3.6);
                    things.put(Look::Barriers, at, y);
                }
                44.0
            }
            Scene::Boilers => {
                things.put(Look::BoilerHouse, -8.2, 8.0);
                things.put(Look::Chimney, -7.6, 18.0);
                things.put(Look::Chimney, -7.6, 23.0);
                things.0.extend(coal_bridge(29.0));
                things.0.extend(container(2, -9.0, 31.0));
                36.0
            }
            Scene::Sidings => {
                let missing = rng.u8(1..4);
                for index in 0..5 {
                    let y = 6.0 + index as f32 * 11.4;
                    if index != missing {
                        things.put(Look::DeadWagon, -6.4, y);
                    }
                    if index % 2 == 0 {
                        let paint = rng.u8(0..3);
                        things.0.extend(container(paint, -12.4, y + 2.0));
                    }
                }
                57.0
            }
            Scene::Felled => {
                for index in 0..6 {
                    let y = 4.0 + index as f32 * 7.4;
                    things.put(Look::Stumps, -6.0, y);
                    things.put(Look::Stumps, -11.0, y + 2.0);
                    things.put(Look::Stumps, 11.0, y + 1.0);
                }
                let y = between(rng, 10.0..30.0);
                things.put(Look::Tree(2), -8.4, y);
                things.put(Look::Vehicle, -4.8, y + 9.0);
                46.0
            }
            Scene::Checkpoint => {
                things.row(Look::PerimeterWall, -5.0, [4.0, 12.0, 28.0, 36.0]);
                things.put(Look::Watchtower, -8.2, 17.0);
                things.put(Look::GuardBox, -4.4, 17.6);
                things.put(Look::Barriers, -4.4, 20.6);
                things.put(Look::Loudspeakers, -3.8, 23.4);
                things.put(Look::Barriers, 8.6, 20.6);
                40.0
            }
            Scene::Pylons => {
                things.row(Look::Pylon, -8.0, [8.0, 28.0, 48.0]);
                things.put(Look::Marker, -3.6, 18.0);
                56.0
            }
            Scene::Forest => {
                for index in 0..7 {
                    let y = 3.0 + index as f32 * 5.6;
                    for _ in 0..rng.u8(3..6) {
                        let (x, apart) = (between(rng, -12.0..-3.8), between(rng, -2.6..2.6));
                        things.put(Look::Tree(rng.u8(0..TREES)), x, y + apart);
                    }
                }
                things.put(Look::Tree(1), 10.0, 14.0);
                42.0
            }
            Scene::Clearing => {
                for (x, y) in [(-6.0, 4.0), (-11.5, 9.0), (-6.4, 21.0), (-11.0, 25.0)] {
                    things.put(Look::Stumps, x, y);
                }
                things.put(Look::LaidTable, -5.6, 13.0);
                // The trees that are left stand around it and look on.
                for (seed, x, y) in [
                    (1, -9.6, 1.0),
                    (0, -12.4, 14.0),
                    (2, -10.2, 18.0),
                    (0, -7.6, 29.0),
                ] {
                    things.put(Look::Tree(seed), x, y);
                }
                32.0
            }
            Scene::DeadTrain => {
                for index in 0..3 {
                    let y = 6.0 + index as f32 * 9.0;
                    things.put(Look::DeadWagon, -6.4, y);
                }
                things.put(Look::Semaphore, -4.2, 31.0);
                things.put(Look::Barriers, -7.0, 33.5);
                37.0
            }
            Scene::Stakes => {
                for index in 0..6 {
                    let y = 3.0 + index as f32 * 5.0;
                    things.put(Look::SnowStake, -4.4, y);
                    if index % 2 == 0 {
                        things.put(Look::InstrumentBox, -7.0, y + 2.5);
                        things.put(Look::InstrumentBox, -10.0, y + 2.5);
                    }
                }
                32.0
            }
            Scene::Mirror => {
                things.put(Look::SoundMirror, -8.0, 9.0);
                things.row(Look::SnowStake, -4.4, [3.0, 17.0, 22.0]);
                26.0
            }
            Scene::Tower => {
                things.put(Look::Watchtower, -9.4, 12.0);
                things.row(Look::PerimeterWall, -5.4, [4.0, 12.0, 20.0]);
                26.0
            }
            Scene::ShoppingStreet => {
                let (houses, apart) = (6, 7.8);
                let gap = rng.u8(1..houses - 1);
                for index in 0..houses {
                    let y = 4.0 + f32::from(index) * apart;
                    if index == gap {
                        things.0.extend(far_tower(rng.u8(0..SKYSCRAPERS), y));
                    } else {
                        things.put(Look::StreetHouse(rng.u8(0..STREET_HOUSES)), -8.9, y);
                    }
                    if index % 2 == 0 {
                        things.put(Look::StreetLamp, -7.0, y + 3.9);
                    }
                }
                things.put(Look::Bus, -5.4, 4.0 + f32::from(gap) * apart + 5.0);
                f32::from(houses) * apart
            }
            Scene::Skyline => {
                let mut kinds = [0, 1, 2, 3];
                rng.mix(&mut kinds);
                for (index, kind) in kinds.into_iter().enumerate() {
                    let y = 5.0 + index as f32 * 9.5;
                    things.0.extend(far_tower(kind, y));
                    things.put(Look::StreetLamp, -7.0, y + 4.6);
                }
                things.put(Look::Barriers, -5.2, between(rng, 6.0..30.0));
                39.0
            }
            Scene::Tramway => {
                let first = rng.u8(0..SKYSCRAPERS);
                things.0.extend(far_tower(first, 8.0));
                things.put(Look::StreetHouse(1), -8.9, 17.0);
                things.0.extend(far_tower((first + 1) % SKYSCRAPERS, 28.0));
                // One of them ran into the other.
                things.row(Look::Tram, -5.3, [7.0, 15.8]);
                things.put(Look::Bench, -6.8, 24.0);
                things.row(Look::StreetLamp, -7.0, [2.0, 22.0, 34.0]);
                36.0
            }
            Scene::Junction => {
                things.put(Look::StreetHouse(0), -8.9, 4.5);
                things.put(Look::StreetHouse(1), -8.9, 28.0);
                things.row(Look::TrafficLight, -6.8, [9.4, 22.6]);
                things.row(Look::TrafficLight, 8.6, [9.4, 22.6]);
                things.put(Look::Bus, -6.2, 15.4);
                things.put(Look::Vehicle, -4.8, 20.0);
                things.put(Look::Barriers, -8.8, 12.0);
                things.0.extend(far_tower(rng.u8(0..SKYSCRAPERS), 38.0));
                44.0
            }
            Scene::Ridges => {
                for index in 0..5_u8 {
                    let y = 5.0 + f32::from(index) * 8.6;
                    let x = between(rng, -8.4..-5.8);
                    things.put(Look::Frozen(Frozen::Ridge(index % 2)), x, y);
                    if index % 2 == 0 {
                        things.put(Look::Frozen(Frozen::Ridge(1)), -13.0, y + 3.0);
                    }
                }
                things.put(Look::Frozen(Frozen::Ridge(0)), 13.0, 22.0);
                46.0
            }
            Scene::Spires => {
                for index in 0..8 {
                    let y = 3.0 + index as f32 * 4.6;
                    let x = between(rng, -12.5..-4.6);
                    things.put(Look::Frozen(Frozen::Spire(rng.u8(0..4))), x, y);
                }
                things.put(Look::Frozen(Frozen::Spire(3)), 11.0, 12.0);
                things.put(Look::Frozen(Frozen::Spire(1)), 14.0, 30.0);
                40.0
            }
            Scene::Arches => {
                things.put(Look::Frozen(Frozen::Arch), -6.6, 7.0);
                things.put(Look::Frozen(Frozen::Dune { large: true }), -11.0, 13.0);
                things.put(Look::Frozen(Frozen::Arch), -9.8, 22.0);
                things.put(Look::Frozen(Frozen::Spire(3)), -5.0, 15.5);
                things.put(Look::Frozen(Frozen::Block), -4.6, 28.0);
                31.0
            }
            Scene::FrozenMast => {
                things.put(Look::Frozen(Frozen::Mast), -7.4, 10.0);
                things.put(Look::Frozen(Frozen::Dune { large: true }), -11.0, 4.0);
                things.put(Look::Frozen(Frozen::Ridge(1)), -9.0, 19.0);
                things.put(Look::Frozen(Frozen::Dune { large: false }), -4.8, 14.5);
                25.0
            }
            Scene::Domes => {
                things.row(Look::Institute(Piece::Dome), -10.0, [8.0, 22.0]);
                let gap = rng.u8(1..7);
                let posts = (0..8).filter(|post| *post != gap);
                let fence = |post| warning_fence(-5.4, 2.0 + f32::from(post) * 4.0);
                things.0.extend(posts.map(fence));
                things.put(Look::Institute(Piece::SmallDish), 11.0, 15.0);
                32.0
            }
            Scene::Dishes => {
                things.row(Look::Institute(Piece::Dish), -9.4, [6.0, 19.0, 32.0]);
                let trench = Look::Institute(Piece::Trench);
                things.row(trench, -4.6, [4.0, 12.0, 20.0, 28.0]);
                things.row(Look::Institute(Piece::SmallDish), 11.5, [8.0, 26.0]);
                38.0
            }
            Scene::Helipad => {
                things.put(Look::Institute(Piece::Helipad), -9.4, 9.0);
                things
                    .0
                    .extend([2.0, 16.0, 20.0].map(|y| warning_fence(-4.8, y)));
                things.put(Look::Institute(Piece::Trench), 10.5, 9.0);
                things.put(Look::Institute(Piece::SmallDish), -8.4, 20.0);
                26.0
            }
        };
        let drift = |large: bool| match land {
            Land::Ice => Look::Frozen(Frozen::Dune { large }),
            _ => Look::Drift { large },
        };
        // One larger thing near the camera at most, and drifts at a distance from it.
        let landmark = rng.f32() * length;
        let x = between(rng, 10.0..15.0);
        match (land, rng.u8(0..8)) {
            (Land::Works, 0) => things.0.extend(container(rng.u8(0..3), x, landmark)),
            (Land::Works, 1) | (Land::City, 0) => things.put(Look::Barriers, x, landmark),
            (Land::City, 1) => things.put(Look::Bus, 10.6, landmark),
            (Land::Works, 2) | (Land::Waste, 0) => things.put(Look::Rubble, x, landmark),
            (Land::Ice, 0..3) => {
                things.put(Look::Frozen(Frozen::Spire(3)), x, landmark);
            }
            (Land::Woods, 0) => things.put(Look::Tree(3), x, landmark),
            (Land::Woods, 1) | (Land::Waste, 1) => {
                things.put(Look::Boulder, x, landmark);
            }
            _ => {}
        }
        if land == Land::City {
            // The street goes on towards the viewer, and so do the towers.
            let first = rng.u8(0..SKYSCRAPERS);
            for index in 0..(length / 12.0) as u8 {
                let y = f32::from(index) * 12.0 + between(rng, 3.0..8.0);
                things
                    .0
                    .extend(near_tower((first + index) % SKYSCRAPERS, y));
            }
        }
        for index in 0..(length / 9.0) as u8 {
            let y = (index as f32 + rng.f32() * 0.4) * 9.0;
            if (y - landmark).abs() > 7.0 && self != Scene::Felled {
                let large = rng.bool();
                let x = between(rng, 9.5..17.0);
                things.put(drift(large), x, y);
            }
            if self == Scene::Plain && y > 22.0 {
                let large = rng.bool();
                things.put(drift(large), between(rng, -13.0..-5.5), y);
            }
        }
        (things.0, length.round())
    }
}

/// Somebody was here once.
fn traces(rng: &mut fastrand::Rng, y: f32) -> Vec<Thing> {
    match rng.u8(0..4) {
        0 => vec![Thing::new(Look::BrokenSledge, -4.4, y)],
        1 => vec![Thing::new(Look::CoatOnFence, -4.4, y)],
        2 => vec![Thing::new(Look::LaidTable, -5.6, y)],
        _ => [0.0, 5.0, 10.0]
            .map(|further| Thing::new(Look::Mounds, -6.0, y + further))
            .into(),
    }
}

/// Now and then something is not right, and it is gone before one can be sure.
fn out_of_place(rng: &mut fastrand::Rng, y: f32) -> Vec<Thing> {
    match rng.u8(0..4) {
        0 => vec![Thing::new(Look::Chair, -3.8, y)],
        1 => vec![Thing {
            glow: Some(lonely_light(61.0)),
            ..Thing::new(Look::LampPost, -7.0, y)
        }],
        2 => vec![
            Thing::new(Look::Vehicle, -6.0, y),
            Thing::new(Look::Vehicle, -5.6, y + 0.7),
        ],
        _ => vec![
            Thing::new(Look::Tree(3), -5.0, y),
            Thing::new(Look::Tree(3), -5.0, y + 1.6),
            Thing::new(Look::Tree(3), -5.0, y + 3.2),
        ],
    }
}

/// Deals out the country ahead of the train.
#[derive(Resource)]
pub struct Country {
    /// Everything behind this place has been dealt out.
    front: f32,
    was_plain: bool,
    /// The land that the ride leads to.
    land: Land,
    /// The first row of chunks in that land. It counts down, as the train drives towards smaller y.
    begins_at: f32,
    land_before: Land,
    /// Sights still to come, the next one last.
    coming: Vec<Scene>,
    /// Repeat the opening stretch on demand in the solo tour.
    pub preview: Option<Land>,
    /// The line goes underground through the border clearing.
    clearing: Option<f32>,
    rng: fastrand::Rng,
}

impl Country {
    fn next_scene(&mut self) -> Scene {
        self.was_plain = !self.was_plain;
        if self.was_plain {
            return Scene::Plain;
        }
        if self.coming.is_empty() {
            self.coming = self.land.sights().to_vec();
            self.rng.mix(&mut self.coming);
        }
        self.coming.pop().unwrap_or(Scene::Plain)
    }

    /// From here on another land lies ahead. What has been dealt out already passes by first.
    fn lead_to(&mut self, land: Land, odometer: f32) {
        if self.land != land {
            self.land_before = std::mem::replace(&mut self.land, land);
            self.begins_at = ((self.front - odometer) / GROUND_CHUNK).floor();
            self.coming.clear();
            self.coming.push(Scene::Wayside);
        }
    }

    /// Of a row of chunks, counted from where the round began.
    fn land_at(&self, row: f32) -> Land {
        if row <= self.begins_at {
            self.land
        } else {
            self.land_before
        }
    }

    fn deal(&mut self, commands: &mut Commands, art: &Art) {
        while self.front > AHEAD - HALF_LENGTH {
            let scene = self.next_scene();
            let (things, length) = scene.fill(self.land, &mut self.rng);
            self.front -= length;
            if scene == Scene::Wayside {
                self.clearing = Some(self.front + length * 0.5);
            }
            for thing in things {
                let mut at = thing.at;
                at.tile.y += self.front;
                // Places on whole pixels, so that nothing shivers against its neighbours.
                at.tile = (at.tile * 8.0).round() / 8.0;
                let passing = if thing.crosses {
                    Passing { room: Room::Train }
                } else {
                    Passing::beside_line(thing.layer)
                };
                let mut entity = commands.spawn((
                    crate::InRun,
                    passing,
                    at,
                    thing.layer,
                    Nudge(thing.nudge),
                    Visibility::default(),
                    art.sprite(thing.look),
                ));
                wayside::equip(&mut entity, thing.look, at);
                if let Some(glow) = thing.glow {
                    entity.insert(glow);
                }
            }
        }
    }
}

pub fn spawn_scenery(commands: &mut Commands, art: &Art, rng: &mut fastrand::Rng) {
    for x in -2..=2 {
        for y in -2..=2 {
            commands.spawn((
                crate::InRun,
                Repeating {
                    cell: Vec2::new(x as f32, y as f32),
                    track: false,
                },
                Pos::default(),
                Layer::Ground,
                Nudge(-30.0),
                art.sprite(Look::Snowfield(Land::Works, 0)),
            ));
        }
    }
    for y in -3..=3 {
        commands.spawn((
            crate::InRun,
            Repeating {
                cell: Vec2::new(0.0, y as f32),
                track: true,
            },
            Pos::default(),
            Layer::Ground,
            Nudge(20.0),
            art.sprite(Look::Track),
        ));
    }
    for index in 0..((BEHIND - AHEAD) / MAST_SPACING) as i32 {
        commands.spawn((
            crate::InRun,
            Recurring { span: None },
            Pos::new(-2.0, AHEAD + index as f32 * MAST_SPACING, 0.0),
            Layer::FarSide,
            art.sprite(Look::Mast),
        ));
        for piece in 0..WIRE_PIECES {
            let middle = (piece as f32 + 0.5) / WIRE_PIECES as f32;
            commands.spawn((
                crate::InRun,
                Recurring {
                    span: Some((0.5 - middle) * MAST_SPACING),
                },
                Pos::new(-2.0, AHEAD + (index as f32 + middle) * MAST_SPACING, 0.0),
                Layer::FarSide,
                // Nothing on the far side stands in front of them.
                Nudge(2.0),
                art.sprite(Look::Wires(piece)),
            ));
        }
    }
    let mut country = Country {
        front: BEHIND,
        was_plain: true,
        // The way to the first stop.
        land: Land::Works,
        land_before: Land::Works,
        begins_at: 0.0,
        coming: vec![Scene::Wayside, Scene::Estate, Scene::Mains],
        preview: None,
        clearing: None,
        rng: rng.fork(),
    };
    country.deal(commands, art);
    commands.insert_resource(country);
}

pub fn pass_by(
    mut commands: Commands,
    motion: Res<Motion>,
    art: Res<Art>,
    mut country: ResMut<Country>,
    run: Res<Run>,
    plots: Query<(&Pos, &Plot), (Without<Passing>, Without<Recurring>)>,
    mut passing: Query<(Entity, &Passing, &mut Pos, &mut Visibility)>,
    mut masts: Query<(&Recurring, &mut Pos, &mut Visibility), Without<Passing>>,
) {
    let step = motion.moved;
    // The mountain stands where all of this would be.
    let is_buried = |y: f32| {
        motion
            .tunnel
            .is_some_and(|mouth| (mouth - TUNNEL_LENGTH - 6.0..mouth + 3.0).contains(&y))
            || motion.bridge.is_some_and(|bridge| bridge.is_at(y))
    };
    let plot = plots.single().ok();
    let preview = country.preview.take();
    if let Some(land) = preview {
        country.land = land;
        country.land_before = land;
        country.front = 12.;
        country.was_plain = true;
        country.coming = vec![Scene::Wayside];
    }
    for (entity, thing, mut pos, mut visibility) in &mut passing {
        if preview.is_some() {
            commands.entity(entity).despawn();
            continue;
        }
        pos.tile.y += step;
        if pos.tile.y > BEHIND + HALF_LENGTH {
            commands.entity(entity).despawn();
        }
        // The other track lies where these stand.
        let is_in_the_way = run.rival.phase.is_some() && thing.room == Room::Stop;
        let gives_way = is_in_the_way
            || is_buried(pos.tile.y)
            || plot.is_some_and(|(start, plot)| {
                let from_start = pos.tile.y - start.tile.y;
                match thing.room {
                    Room::Leg => {
                        let bench =
                            crate::stops::WAITING_ROOM.y - crate::stops::MAP_CORNER.y as f32;
                        ((from_start - bench).abs() < HALF_LENGTH + 4. && pos.tile.x > -15.)
                            || plot
                                .crossing
                                .is_some_and(|crossing| (from_start - crossing).abs() < HALF_LENGTH)
                    }
                    Room::Stop => (-14.0..plot.length + 6.0).contains(&from_start),
                    Room::Train => (-16.0..plot.length + 20.0).contains(&from_start),
                }
            });
        visibility.set_if_neq(visible_if(!gives_way));
    }
    if let Journey::Leg { to, .. } = run.journey {
        country.lead_to(to.land(), motion.odometer);
    }
    country.front += step;
    if let Some(y) = &mut country.clearing {
        *y += step;
    }
    country.deal(&mut commands, &art);
    for (mast, mut pos, mut visibility) in &mut masts {
        pos.tile.y += step;
        if pos.tile.y > BEHIND {
            pos.tile.y += AHEAD - BEHIND;
        }
        let hidden = is_buried(pos.tile.y) || mast.crosses(pos.tile.y, country.clearing);
        visibility.set_if_neq(visible_if(!hidden));
    }
}

/// Puts the mountain there when a tunnel comes, moves it along, and takes it away.
pub fn pass_tunnel(
    mut commands: Commands,
    art: Res<Art>,
    motion: Res<Motion>,
    mut parts: Query<(Entity, &InTunnel, &mut Pos)>,
) {
    let Some(mouth) = motion.tunnel else {
        for (entity, ..) in &parts {
            commands.entity(entity).despawn();
        }
        return;
    };
    if parts.is_empty() {
        for thing in tunnel(TUNNEL_LENGTH) {
            commands.spawn((
                crate::InRun,
                InTunnel(thing.at.tile.y),
                Pos {
                    tile: thing.at.tile + Vec2::Y * mouth,
                    ..thing.at
                },
                thing.layer,
                Nudge(thing.nudge),
                art.sprite(thing.look),
            ));
        }
    }
    for (_, part, mut pos) in &mut parts {
        pos.tile.y = part.0 + mouth;
    }
}

pub fn repeat_ground(
    motion: Res<Motion>,
    focus: Res<Focus>,
    art: Res<Art>,
    country: Res<Country>,
    mut chunks: Query<(
        &Repeating,
        &mut Pos,
        &mut Sprite,
        &mut Anchor,
        &mut Visibility,
    )>,
) {
    let scroll = motion.odometer.rem_euclid(GROUND_CHUNK);
    let passed = (motion.odometer / GROUND_CHUNK).floor();
    let home = ((focus.0 - Vec2::Y * scroll) / GROUND_CHUNK).floor();
    for (chunk, mut pos, mut sprite, mut anchor, mut visibility) in &mut chunks {
        let row = chunk.cell.y + home.y;
        let begins = row * GROUND_CHUNK + scroll;
        let is_gone = motion.bridge.is_some_and(|bridge| bridge.takes(begins));
        visibility.set_if_neq(visible_if(!is_gone));
        // The snow on the near side of the gorge hides what falls into it, so it counts as a pixel higher.
        let is_before = motion.bridge.is_some_and(|bridge| bridge.is_before(begins));
        pos.height = if is_before { 1.0 } else { 0.0 };
        if chunk.track {
            pos.tile = Vec2::new(-TRACK_EDGE, begins) + pos.height / 16.0;
            continue;
        }
        let column = chunk.cell.x + home.x;
        pos.tile = Vec2::new(column * GROUND_CHUNK, begins) + pos.height / 16.0;
        let kind = match noise(column as i32, (row - passed) as i32) {
            ..0.14 => 1,
            ..0.4 => 2,
            _ => 0,
        };
        art.repaint(
            Look::Snowfield(country.land_at(row - passed), kind),
            Color::WHITE,
            &mut sprite,
            &mut anchor,
        );
    }
}

const STEAM_SECONDS: f32 = 2.4;
/// The chimney of the engine, and the pipe of the stove beside the side door.
const CHIMNEY: Pos = Pos::new(2.0, -3.9, 104.0);
pub const STOVE_PIPE: Pos = Pos::new(4.5, 5.95, 79.0);

/// The red light in the mouth of the stove pipe. White smoke alone is lost on a roof full of snow.
#[derive(Component)]
pub struct PipeMouth;

/// A good fire makes thick white smoke, a dying one a thin grey thread, and a dead one none.
pub fn smoke(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    motion: Res<Motion>,
    run: Res<Run>,
    mut next: Local<f32>,
    mut puffs: Query<(
        &Particle,
        &Smoke,
        &mut Sprite,
        &mut Transform,
        Option<&mut MeshTag>,
    )>,
    mut mouth: Query<&mut Glow, With<PipeMouth>>,
) {
    let heat = match run.journey {
        Journey::Rolling => 1.0,
        _ => run.fire.heat().min(1.5),
    };
    for mut glow in &mut mouth {
        glow.power = heat;
        if let Some(halo) = &mut glow.halo {
            halo.power = 0.7 * heat;
        }
    }
    *next -= time.delta_secs();
    if *next <= 0.0 && heat > 0.0 {
        *next = if motion.speed > 1.0 { 0.12 } else { 0.3 };
        let look = Look::Puff(((time.elapsed_secs() * 7.0) as u32 % 3) as u8);
        // Better wheels throw it further back.
        let further = match run.fire.notch {
            Notch::Full => 1.0 + 0.5 * f32::from(run.level_of(Upgrade::Wheels)),
            _ => 1.0,
        };
        let mut puff = |at: Pos, layer: Layer, size: f32| {
            let puff = Smoke {
                heat: heat.min(1.0),
                size,
            };
            let particle = Particle {
                drift: Vec2::new(-0.4, 0.4 + motion.speed * 0.7 * further),
                rise: 24.0,
                gravity: 8.0,
                left: STEAM_SECONDS,
            };
            commands
                .spawn((crate::InRun, puff, particle, at, layer, Nudge(12.0)))
                .insert(art.sprite(look))
                .id()
        };
        puff(CHIMNEY, Layer::Train, 1.0);
        let pipe = puff(STOVE_PIPE, Layer::TrainFront, 0.9);
        // From inside, the side of the car with the pipe is cut away.
        let shown = Shown::new(0, When::ClosedFromOutside { lit: true });
        commands.entity(pipe).insert((shown, Visibility::Hidden));
    }
    for (particle, smoke, mut sprite, mut transform, tag) in &mut puffs {
        let age = 1.0 - particle.left / STEAM_SECONDS;
        let size = smoke.size * (0.55 + 0.45 * smoke.heat);
        let tone = 0.35 + 0.65 * smoke.heat;
        let color = Color::srgb(tone, tone, tone);
        if sprite.color != color {
            sprite.color = color;
        }
        let size = (Vec2::new(12.0, 9.0) + age * 44.0) * size;
        let alpha = 0.85 * (1.0 - age);
        shape_haze(&mut sprite, &mut transform, tag, size, alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wires_stop_at_complete_masts_on_each_side_of_a_clearing() {
        let mast = Recurring { span: None };
        for clearing in [-13.25, 0., 8.5] {
            for i in -5..5 {
                let from = i as f32 * MAST_SPACING;
                let here = mast.crosses(from, Some(clearing));
                let next = mast.crosses(from + MAST_SPACING, Some(clearing));
                for piece in 0..WIRE_PIECES {
                    let middle = (piece as f32 + 0.5) / WIRE_PIECES as f32;
                    let wire = Recurring {
                        span: Some((0.5 - middle) * MAST_SPACING),
                    };
                    let at = from + middle * MAST_SPACING;
                    assert_eq!(wire.crosses(at, Some(clearing)), here || next);
                    assert!(!wire.crosses(at, None));
                }
            }
        }
    }
}
