mod hull;
pub mod models;
pub mod palette;
pub mod raster;
mod wilds;

use std::collections::HashMap;

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    iso,
    stops::{Stop, paint_ground},
    train::TRAIN_CARS,
};
use models::*;
use palette::*;
use raster::{Model, blend, clouds, ground, noise, tone};

/// Every picture the game can show.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Look {
    Chair,
    Stool,
    Table,
    SupplyCrate,
    Boots,
    Bucket,
    Lantern,
    Radio,
    Cactus,
    Coat,
    Clock,
    Picture,
    Stove,
    Bunk,
    RouteTable,
    Workbench,
    PloughLever,
    CarDoor,
    Frost,
    CarShell,
    CarLip,
    LastCarLip,
    Bulkhead,
    BulkheadWindow,
    Gangway,
    ClosedCar {
        number: u8,
        lit: bool,
    },
    LockedCar,
    Engine {
        plough: bool,
    },
    Conifer(u8),
    Mast,
    Drift {
        large: bool,
    },
    Boulder,
    Rubble,
    Vehicle,
    Container(u8),
    DeadWagon,
    Tower(u8),
    Tank,
    RadioMast,
    Sign,
    Wall {
        ruin: Ruin,
        tall: bool,
        worn: u8,
    },
    StuckDoor {
        along_x: bool,
    },
    CoalHeap,
    /// What is left of a heap once it has been searched.
    Leavings,
    Locker {
        open: bool,
    },
    ScrapPile,
    LampPost,
    CoalSack,
    ScrapSack,
    CarKey,
    FlareStick,
    FireCan {
        lit: bool,
    },
    /// A fire can that has gone out.
    BurntCan,
    /// A bell line rolled up, as it hangs on the belt.
    BellLine,
    /// A bell line between its pegs. The direction is that of the wire, 0 to 3.
    BellWire {
        direction: u8,
        state: WireState,
    },
    Scorch,
    Survivor {
        /// Which player.
        coat: u8,
        direction: u8,
        frame: u8,
        load: u8,
        bar: bool,
    },
    /// A player who lies in the snow.
    Fallen {
        coat: u8,
        direction: u8,
    },
    Stranger {
        direction: u8,
        frame: u8,
    },
    Sledge {
        coal: bool,
        along_x: bool,
    },
    Snowfield,
    Track,
    StopGround(Stop),
    Dot,
    /// A flake in a strong wind.
    Streak,
    /// A soft cloud of steam or blown snow.
    Puff(u8),
    /// A long veil of snow blown over the ground.
    Gust(u8),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Ruin {
    Brick,
    Sheet,
    Concrete,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WireState {
    Set,
    SwingsBack,
    SwingsForth,
    Broken,
}

pub const GROUND_CHUNK: f32 = 16.0;
/// Distance between two masts of the overhead line, in tiles.
pub const MAST_SPACING: f32 = 11.0;
/// The track bed reaches this far to the left of the train, in tiles.
pub const TRACK_EDGE: f32 = 2.5;
pub const CONIFERS: u8 = 4;

#[derive(Clone)]
pub struct Picture {
    pub image: Handle<Image>,
    pub origin: Vec2,
    pub size: Vec2,
}

#[derive(Resource)]
pub struct Art(HashMap<Look, Picture>);

impl Art {
    /// Pictures without anything on them, for tests.
    #[cfg(test)]
    pub fn blank() -> Self {
        let flat = [Look::Snowfield, Look::Track, Look::Dot, Look::Streak];
        let seeded = (0..3).flat_map(|seed| [Look::Puff(seed), Look::Gust(seed)]);
        let looks = all_models()
            .into_iter()
            .chain((0..2).flat_map(survivor_models))
            .map(|(look, _)| look)
            .chain(flat)
            .chain(seeded)
            .chain(Stop::ALL.map(Look::StopGround));
        let blank = Picture {
            image: Handle::default(),
            origin: Vec2::ZERO,
            size: Vec2::ONE,
        };
        Self(looks.map(|look| (look, blank.clone())).collect())
    }

    pub fn image(&self, look: Look) -> Handle<Image> {
        self.0[&look].image.clone()
    }

    pub fn sprite(&self, look: Look) -> (Sprite, Anchor) {
        let picture = &self.0[&look];
        (
            Sprite::from_image(picture.image.clone()),
            iso::anchor_at(picture.origin, picture.size),
        )
    }

    /// The area a picture covers around the place of its entity, with y upwards. Its sides are
    /// left out, since most things are narrow there.
    pub fn bounds(&self, look: Look) -> Rect {
        let Picture { origin, size, .. } = self.0[&look];
        let margin = size.x * 0.18;
        Rect::new(
            margin - origin.x,
            origin.y - size.y,
            size.x - margin - origin.x,
            origin.y,
        )
    }

    /// Swaps what an entity looks like, and leaves it untouched if it already looks that way.
    pub fn repaint(
        &self,
        look: Look,
        color: Color,
        sprite: &mut Mut<Sprite>,
        anchor: &mut Mut<Anchor>,
    ) {
        let (mut wanted, wanted_anchor) = self.sprite(look);
        if sprite.image != wanted.image || sprite.color != color {
            wanted.color = color;
            **sprite = wanted;
            **anchor = wanted_anchor;
        }
    }
}

fn all_models() -> Vec<(Look, Model)> {
    let mut models = vec![
        (Look::Chair, chair()),
        (Look::Stool, stool()),
        (Look::Table, table()),
        (Look::SupplyCrate, supply_crate()),
        (Look::Boots, boots()),
        (Look::Bucket, bucket()),
        (Look::Lantern, lantern()),
        (Look::Radio, radio()),
        (Look::Cactus, cactus()),
        (Look::Coat, coat()),
        (Look::Clock, clock()),
        (Look::Picture, picture()),
        (Look::Stove, stove()),
        (Look::Bunk, bunk()),
        (Look::RouteTable, route_table()),
        (Look::Workbench, workbench()),
        (Look::PloughLever, plough_lever()),
        (Look::CarDoor, car_door()),
        (Look::Frost, frost()),
        (Look::CarShell, car_shell()),
        (Look::CarLip, car_lip(true)),
        (Look::LastCarLip, car_lip(false)),
        (Look::Bulkhead, bulkhead(false)),
        (Look::BulkheadWindow, bulkhead(true)),
        (Look::Gangway, gangway()),
        (Look::LockedCar, hull::locked_car()),
        (Look::Engine { plough: false }, hull::engine(false)),
        (Look::Engine { plough: true }, hull::engine(true)),
        (Look::Mast, wilds::mast(MAST_SPACING * 16.0)),
        (Look::Drift { large: false }, wilds::drift(false)),
        (Look::Drift { large: true }, wilds::drift(true)),
        (Look::Boulder, wilds::boulder()),
        (Look::Rubble, wilds::rubble()),
        (Look::Vehicle, wilds::vehicle()),
        (Look::DeadWagon, wilds::dead_wagon()),
        (Look::Tank, wilds::tank()),
        (Look::RadioMast, wilds::radio_mast()),
        (Look::Sign, wilds::sign()),
        (Look::StuckDoor { along_x: true }, stuck_door(true)),
        (Look::StuckDoor { along_x: false }, stuck_door(false)),
        (Look::CoalHeap, coal_heap()),
        (Look::Leavings, leavings()),
        (Look::Locker { open: false }, locker(false)),
        (Look::Locker { open: true }, locker(true)),
        (Look::ScrapPile, scrap_pile()),
        (Look::LampPost, wilds::lamp_post()),
        (Look::CoalSack, sack(COAL)),
        (Look::ScrapSack, sack(IRON)),
        (Look::CarKey, sack(BRASS)),
        (Look::FlareStick, flare_stick()),
        (Look::FireCan { lit: false }, fire_can(COAL)),
        (Look::FireCan { lit: true }, burning_can()),
        (Look::BurntCan, fire_can(STONE)),
        (Look::BellLine, bell_coil()),
        (Look::Scorch, scorch()),
    ];
    for number in 1..=TRAIN_CARS {
        for lit in [false, true] {
            models.push((
                Look::ClosedCar { number, lit },
                hull::closed_car(number, lit),
            ));
        }
    }
    models.extend((0..CONIFERS).map(|seed| (Look::Conifer(seed), wilds::conifer(seed))));
    models.extend((0..3).map(|paint| (Look::Container(paint), wilds::container(paint))));
    models.extend([4, 6].map(|storeys| (Look::Tower(storeys), wilds::tower(storeys))));
    for ruin in [Ruin::Brick, Ruin::Sheet, Ruin::Concrete] {
        for tall in [false, true] {
            for worn in 0..3 {
                models.push((
                    Look::Wall { ruin, tall, worn },
                    wilds::ruin_wall(ruin, tall, worn),
                ));
            }
        }
    }
    for coal in [false, true] {
        for along_x in [false, true] {
            models.push((Look::Sledge { coal, along_x }, sledge(coal, along_x)));
        }
    }
    for direction in 0..4 {
        for state in [
            WireState::Set,
            WireState::SwingsBack,
            WireState::SwingsForth,
            WireState::Broken,
        ] {
            models.push((
                Look::BellWire { direction, state },
                bell_wire(direction, state),
            ));
        }
    }
    for direction in 0..8 {
        for frame in 0..5 {
            models.push((
                Look::Stranger { direction, frame },
                stranger(direction, frame),
            ));
        }
        models
            .extend((0..2).map(|coat| (Look::Fallen { coat, direction }, fallen(coat, direction))));
    }
    models
}

/// Every pose of one player.
fn survivor_models(coat: u8) -> Vec<(Look, Model)> {
    let mut models = Vec::new();
    for direction in 0..8 {
        for frame in 0..5 {
            for load in 0..3 {
                for bar in [false, true] {
                    let look = Look::Survivor {
                        coat,
                        direction,
                        frame,
                        load,
                        bar,
                    };
                    models.push((look, survivor(coat, direction, frame, load, bar)));
                }
            }
        }
    }
    models
}

pub fn draw_everything(mut images: ResMut<Assets<Image>>, mut commands: Commands) {
    let mut pictures = HashMap::new();
    let mut add = |look: Look, (image, origin): (Image, Vec2)| {
        let size = image.size_f32();
        let image = images.add(image);
        pictures.insert(
            look,
            Picture {
                image,
                origin,
                size,
            },
        );
    };
    for (look, model) in all_models() {
        add(look, model.draw());
    }
    for (look, model) in (0..2).flat_map(survivor_models) {
        add(look, model.draw());
    }
    let chunk = GROUND_CHUNK * 16.0;
    add(
        Look::Snowfield,
        ground(chunk, chunk, |x, y| Some(snow(x, y))),
    );
    add(Look::Track, ground(TRACK_WIDTH, chunk, track));
    for seed in 0..3 {
        add(Look::Puff(seed), puff(seed));
        add(Look::Gust(seed), gust(seed));
    }
    for stop in Stop::ALL {
        add(Look::StopGround(stop), paint_ground(stop));
    }
    add(Look::Dot, (raster::image(1, 1, vec![255; 4]), Vec2::ZERO));
    add(Look::Streak, streak());
    commands.insert_resource(Art(pictures));
}

/// How high the snow lies. Repeats every ground chunk, with ridges carved across the screen.
fn snow_height(x: f32, y: f32) -> f32 {
    let period = GROUND_CHUNK * 16.0;
    let layer = |wide: f32, high: f32, seed: i32, x: f32, y: f32| {
        let (columns, rows) = ((period / wide) as i32, (period / high) as i32);
        blend((x - y) / wide, (x + y) / high, |column, row| {
            // One chunk further along x moves by (columns, rows), along y by (-columns, rows).
            let chunks = row.div_euclid(rows);
            let column = (column - chunks * columns).rem_euclid(2 * columns);
            noise(column + seed * 97, row.rem_euclid(rows) + seed * 31)
        })
    };
    let bend = layer(64.0, 64.0, 1, x, y) * 34.0;
    let (x, y) = (x + bend, y + bend * 0.4);
    layer(128.0, 64.0, 2, x, y) * 1.5
        + layer(64.0, 32.0, 6, x, y) * 0.9
        + layer(32.0, 16.0, 3, x, y) * 0.7
        + layer(16.0, 8.0, 4, x, y) * 0.3
        + layer(8.0, 4.0, 5, x, y) * 0.16
}

pub fn snow(x: f32, y: f32) -> u32 {
    let height = snow_height(x, y);
    let slope = height - snow_height(x - 2.5, y - 2.5);
    tone(&SNOW, 1.5 + height * 0.38 - slope * 1.9)
}

const TRACK_WIDTH: f32 = 160.0;

/// Ballast, half buried sleepers, rails, and the banks the plough has thrown up on both sides.
fn track(x: f32, y: f32) -> Option<u32> {
    let period = GROUND_CHUNK * 16.0;
    let along = |cells: f32, seed: f32| {
        let cell = period / cells;
        blend(y / cell, seed, |row, column| {
            noise(row.rem_euclid(cells as i32) + column * 53, column)
        })
    };
    let x = x - TRACK_EDGE * 16.0;
    let wander = (along(8.0, 1.0) - 0.5) * 9.0 + (along(32.0, 5.0) - 0.5) * 4.0;
    let from_middle = (x - 32.0).abs();
    let bank = (from_middle + wander - 43.0) / 24.0;
    if bank > 1.0 {
        return None;
    }
    if bank > 0.0 {
        let inner = if x < 32.0 { 1.0 } else { -0.4 };
        let lit = (bank * std::f32::consts::PI).cos() * inner;
        let lumps = along(64.0, 9.0) - 0.5;
        let level = 2.5 + lit * 1.0 * (1.0 - bank * 0.6) + lumps * (1.0 - bank);
        return Some(tone(&SNOW, level));
    }
    let rail = (from_middle - 18.0).abs();
    if rail < 1.8 {
        return Some(tone(&IRON, if rail < 0.8 { 3.4 } else { 1.2 }));
    }
    let blown = clouds(x / 9.0 + 3.0, 2.0) * 0.4 + along(16.0, x / 14.0 + 20.0) * 0.6;
    let cover = blown + (from_middle / 43.0).powi(4) * 0.5;
    let sleeper = y.rem_euclid(16.0) < 7.0 && from_middle < 30.0;
    if cover > if sleeper { 0.66 } else { 0.5 } {
        return Some(tone(&SNOW, 1.2 + cover * 1.3));
    }
    let grit = noise(x as i32, y as i32);
    Some(if sleeper {
        let edge = y.rem_euclid(16.0) < 1.0;
        tone(&STONE, if edge { 2.7 } else { 1.6 + grit * 0.5 })
    } else {
        tone(&STONE, 0.3 + grit * 1.1)
    })
}

fn streak() -> (Image, Vec2) {
    let rows = ["......###", "...####..", "###......"];
    let pixels = rows
        .iter()
        .flat_map(|row| row.bytes())
        .flat_map(|cell| [255, 255, 255, if cell == b'#' { 255 } else { 0 }])
        .collect();
    (raster::image(9, 3, pixels), Vec2::new(4.0, 1.0))
}

fn puff(seed: u8) -> (Image, Vec2) {
    veil(Vec2::new(46.0, 34.0), 0.0, seed, Vec2::splat(9.0), 0.8)
}

fn gust(seed: u8) -> (Image, Vec2) {
    veil(
        Vec2::new(260.0, 50.0),
        0.5,
        seed,
        Vec2::new(44.0, 7.0),
        0.55,
    )
}

/// An oval of drifting white, thickest in the middle. `lean` tilts it the way the train runs.
fn veil(size: Vec2, lean: f32, seed: u8, grain: Vec2, thickness: f32) -> (Image, Vec2) {
    let lean_height = size.x * lean;
    let height = size.y + lean_height;
    let mut pixels = Vec::new();
    for row in 0..height as i32 {
        for column in 0..size.x as i32 {
            let at = Vec2::new(
                column as f32,
                row as f32 + column as f32 * lean - lean_height,
            );
            let middle = 1.0 - ((at / size - 0.5) * 2.0).length();
            let density = clouds(at.x / grain.x + seed as f32 * 13.0, at.y / grain.y) - 0.3;
            let alpha = (middle.max(0.0) * density.max(0.0) * 4.0).min(1.0) * thickness;
            let alpha = (alpha * 9.0).round() / 9.0;
            pixels.extend([206, 222, 230, (alpha * 255.0) as u8]);
        }
    }
    (
        raster::image(size.x as u32, height as u32, pixels),
        Vec2::new(size.x, height) / 2.0,
    )
}
