pub mod arsenal;
pub mod bodies;
mod boiler;
pub mod bridge;
mod cars;
mod city;
pub mod creatures;
pub mod custodian;
mod district;
pub mod figures;
pub mod fliers;
pub mod grips;
mod halts;
mod hull;
mod ice;
pub mod icons;
pub mod institute;
mod leftovers;
pub mod models;
pub mod monuments;
mod pit;
pub mod reactor;
pub mod shells;
mod spots;
mod station;
pub mod trim;
mod tunnel;
pub mod upgrades;
pub mod watch;
pub mod wears;
mod wilds;
mod workshop;

use std::collections::HashMap;

use bevy::{prelude::*, sprite::Anchor, sprite::SpriteAlphaMode};
use serde::de::DeserializeOwned;

use crate::{
    arms::{Gun, Part as Fitting},
    expedition::kit::LANDS,
    fire::{Heat, Notch},
    flare::FEARED,
    iso,
    relief::Footprints,
    room::RIME,
    run::Run,
    stops::{self, Land, Stop, paint_ground},
    train::{BUILT, Compartment, FIXTURES, FOUND, FURNITURE, Kind},
    upgrades::{LEVELS, Upgrade},
    wardrobe::Skin,
};
pub use city::{
    BUS_HALF, SKYSCRAPERS, STREET_HOUSES, TRAM_HALF, lit_storeys, size_of as skyscraper_size,
};
use creatures::{Creature, Guise};
pub use district::{
    BLOCK_BAY, BLOCK_HALF, BLOCK_STOREY, BRIDGE_LEG, MAIN_LENGTH, MainPart, PORTAL_LEG, Part,
};
use figures::{Half, Legs, Pose, Sheet, Tool};
pub use halts::{TO_BACK, TO_FRONT, TO_LEFT, TO_RIGHT, WallKind};
pub use hull::raiders::phase as drive_phase;
pub use ice::{FISSURES, Frozen};
use icons::Icon;
pub use kit_look::{palette, raster};
use models::*;
use palette::*;
pub use pit::mine::{self, Mine};
use raster::{Model, Ramp, Seen, blend, clouds, ground, mix, noise, tone};
pub use spots::PLANTS;
pub use tunnel::{HALF as TUNNEL_HALF, PIECE as TUNNEL_PIECE};
pub use wilds::{BANKS, CONTAINER_HALF, WIRE_PIECES};

/// Every picture the game can show.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Look {
    /// Not in the world, only on the pages and in the corner.
    Icon(Icon),
    Chair,
    Stool,
    Table,
    SupplyCrate,
    Boots,
    Bootprint(u8),
    Skater(u8, bool),
    Bird(fliers::Bird, fliers::Wing, bool),
    Bucket,
    Lantern,
    Appliance(Land),
    HangingLamp,
    StripLamp(u8),
    Radio,
    Cactus,
    Coat,
    Clock,
    Picture,
    Portrait,
    Toy,
    Stove,
    Bunk,
    RouteTable,
    /// Where the bag is emptied.
    Stores,
    Workbench,
    CarShell(Compartment),
    CarLip,
    LastCarLip,
    BoardingSteps(Compartment),
    Bulkhead,
    BulkheadWindow,
    /// How far it stands open, 0 to 2.
    Shutter(u8),
    Gangway,
    ClosedCar {
        number: u8,
        lit: bool,
    },
    /// With a doorway at a platform or the whole side open beside a rival.
    OpenCar {
        number: u8,
        lit: bool,
        has_side: bool,
    },
    NearSide(Compartment),
    SideDoor,
    Engine {
        plough: bool,
    },
    Tree(u8),
    Stumps,
    Mast,
    /// The wires over one piece of the way from a mast to the next.
    Wires(u8),
    /// Where the land around a stop ends for people.
    Bank {
        along_x: bool,
        kind: u8,
    },
    Drift {
        large: bool,
    },
    Boulder,
    Rubble,
    Vehicle,
    /// Half a container, the one at the front or the one behind it.
    Container {
        paint: u8,
        front: bool,
    },
    DeadWagon,
    HeatingMain(MainPart),
    /// The main climbing over the track.
    Portal(Part),
    CoalBridge(Part),
    HousingBlock {
        open: bool,
    },
    MissingBlock,
    /// One of the towers of the city.
    Skyscraper(u8),
    /// Shops with flats on top of them.
    StreetHouse(u8),
    /// Bends over a road and is out.
    StreetLamp,
    TrafficLight,
    Tram,
    Bus,
    LitWindow,
    Digit(u8),
    /// The bridge on the way to the plant, and the gorge that it leads over.
    Bridge(bridge::Part),
    CoolingTower,
    Chimney,
    BoilerHouse,
    PerimeterWall,
    Watchtower,
    Pylon,
    Loudspeakers,
    Barriers,
    GuardBox,
    Marker,
    Institute(institute::Piece),
    Pillar,
    /// A rail of the given length in tiles.
    HookRail(u8),
    QueueRail,
    Bench,
    InstrumentBox,
    SnowStake,
    SoundMirror,
    Silo,
    SiloBase,
    PalletStack,
    BrokenSledge,
    CoatOnFence,
    LaidTable,
    Mounds,
    Tank,
    RadioMast,
    /// Its lamps are out.
    Floodlight,
    MainsSwitch,
    SignalCabin,
    Semaphore,
    RockFace(u8),
    ShipBow,
    ShipBridge,
    ShipMast,
    /// Lines in the ice under somebody, 0 to 2, and then the water.
    IceCrack(u8),
    IceHole,
    /// The snow splits above something that swims under it.
    Fissure(u8),
    /// What stands in the ice desert.
    Frozen(Frozen),
    Seat,
    LogWinch,
    PlantBed {
        seed: u8,
        green: bool,
    },
    /// The roof of a glasshouse of so many tiles.
    GlassRoof(u8),
    SeedCabinet,
    LemonTree,
    LampCase,
    Searchlight,
    /// The pit from outside, with its mouth.
    Hill,
    PitProps {
        along_x: bool,
    },
    FireBasket,
    BurningBasket(u8),
    MineCart,
    /// The cart that runs, and what is around its rails.
    Mine(Mine),
    MinePoints {
        to_drill: bool,
    },
    Barricade,
    IceDrill,
    MinersChest,
    PitLamp,
    /// The round patch that a searchlight throws on the ground.
    LightPatch,
    Sign,
    Wall {
        ruin: Ruin,
        arms: u8,
        kind: WallKind,
        worn: u8,
    },
    StuckDoor {
        along_x: bool,
    },
    /// What stands in the station that is on no map.
    SteelDoor {
        along_x: bool,
        is_open: bool,
        is_heavy: bool,
    },
    /// Whoever took it off, with the wheel of the gate and without it.
    DoorWheel {
        taken: bool,
    },
    CoalEngine {
        runs: bool,
    },
    CoolingPump(bool),
    Monument(Stop),
    Frontage(Stop),
    Planet(u8),
    Rotor(Stop, u8),
    Rigging(Stop),
    MineCage(bool),
    Outpost(Land),
    WaitingRoom(Land),
    PlaceName(Stop),
    Shelter(stops::districts::Shelter, bool),
    Working(stops::districts::Shelter, u8),
    FieldTool(Land),
    Street(monuments::Street),
    Sleeve(u8),
    Trade(Land),
    Freight(monuments::freight::Part),
    Wayside(Land),
    Alongside(Land, u8),
    BrokenPost,
    JunctionBox(Land),
    Activator(Land),
    Salvage(Stop),
    Roller(Land, u8, u8),
    Bloom(u8),
    Released(Stop),
    Bollard(Land, bool),
    TramStop(u8),
    Handcar,
    SeedWindow(bool),
    Airdrop,
    Strongbox(Stop, bool),
    Plant(reactor::Unit),
    /// How it stands, how much of it is broken, and where it looks.
    Custodian(custodian::Frame, u8, u8),
    Watch(watch::Kind, watch::Pose, u8),
    Shrapnel(u8),
    Pit {
        full: bool,
    },
    CoreCase,
    /// A part of its roof.
    RoofPiece(u8),
    /// What is left of the roofs of a stop. The flat pictures leave them out, or one would see nobody in there.
    Roofs(Stop),
    Vent,
    Counter,
    ControlDesk,
    Drums,
    /// Something stands in the glass, or stood.
    GlassTank {
        broken: bool,
    },
    CoalHeap,
    /// What is left of a heap once it has been searched.
    Leavings,
    Locker,
    ScrapPile,
    LampPost,
    CoalSack,
    ScrapSack,
    Planks,
    WoodPile,
    FlareStick,
    Scorch,
    /// Legs or upper body of somebody who has been drawn.
    Figure {
        skin: Skin,
        /// What it is if it only looks like somebody.
        guise: Option<Guise>,
        half: Half,
        direction: u8,
    },
    /// All of somebody who froze where they stood.
    Iced {
        skin: Skin,
        pose: Pose,
        direction: u8,
    },
    /// Something in the hands of a figure.
    Carried {
        skin: Skin,
        tool: Tool,
        pose: Pose,
        direction: u8,
    },
    Creature {
        who: Creature,
        frame: u8,
        direction: u8,
    },
    Press,
    GunStand,
    Watchdog,
    RivalEngine,
    RivalRods(u8),
    PassingCar(u8),
    DeckCar(u8),
    RedLamp,
    Chest {
        open: bool,
    },
    Lever,
    Lump,
    Cog,
    Board,
    Ember,
    RoundsBox,
    Drawing,
    Stump,
    /// Something small that is being made.
    Part,
    /// Something that fits on a gun.
    Fitting(Fitting),
    Bar,
    Tin,
    /// The far wall of a tunnel with the mountain above it, the cut near side, and its ends.
    TunnelWall(u8),
    TunnelEdge,
    TunnelMouth(Part),
    Regulator(Notch),
    SteamValve,
    /// On the board beside the stove.
    CarSwitch(Compartment, Heat),
    /// Cold iron, and the same with the heat in it.
    Radiator,
    HotRadiator,
    /// The driving wheels of the engine, how good they are and how far round.
    Wheels {
        level: u8,
        turn: u8,
    },
    TitleWheels(u8),
    /// Before a window seen from inside, bent this far, and the sheet over them.
    Bars(u8),
    Plates,
    /// The same on a whole car seen from outside.
    HullBars,
    HullPlates,
    /// The board under a window.
    Shelf,
    /// Iron around the foot of a machine of this size.
    Guard {
        size: [u8; 2],
        is_a_stove: bool,
    },
    Sickbed,
    Trolley,
    Cabinet,
    CoatStand,
    PaddedCoat,
    GunRack,
    Forge,
    Anvil,
    Moulds,
    CoalCrate,
    IceMound,
    /// Drives off at once.
    Throttle,
    /// The boards under a window.
    Panelling,
    Gun(Gun),
    /// Something that is only drawn so far.
    Plan(Planned),
    /// The bar on its way through the air, towards one of eight directions.
    Slash(u8),
    /// The same snow every time, with something different in the middle: what the land is like, and a
    /// sheet of ice or an old turning place in some of them.
    Snowfield(Land, u8),
    Track,
    Platform,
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
pub enum Planned {
    Thing(Kind),
    Gun(Gun),
    Fitting(Fitting),
    /// Something for the train itself, and which level of it.
    Upgrade(Upgrade, u8),
    Part,
}

impl Planned {
    fn all() -> impl Iterator<Item = Self> {
        BUILT
            .map(Planned::Thing)
            .into_iter()
            .chain(Gun::ALL.map(Planned::Gun))
            .chain(Fitting::ALL.map(Planned::Fitting))
            .chain(Upgrade::ALL.into_iter().flat_map(|upgrade| {
                (1..=LEVELS).map(move |level| Planned::Upgrade(upgrade, level))
            }))
            .chain([Planned::Part])
    }

    /// What it looks like once it is finished.
    pub fn look(self) -> Look {
        match self {
            Planned::Thing(kind) => kind.make().look,
            Planned::Gun(gun) => Look::Gun(gun),
            Planned::Fitting(part) => Look::Fitting(part),
            Planned::Upgrade(Upgrade::Wheels, level) => Look::Wheels { level, turn: 0 },
            Planned::Upgrade(Upgrade::Armour, 1) => Look::Bars(0),
            Planned::Upgrade(Upgrade::Armour, _) => Look::Plates,
            Planned::Upgrade(Upgrade::Shelves, _) => Look::Shelf,
            Planned::Part => Look::Part,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Ruin {
    Brick,
    Sheet,
    Concrete,
    /// The side of a ship.
    Hull,
    /// The side of a passenger car.
    Coach,
    Log,
    /// Iron and panes. One sees through it.
    Glass,
    /// Rock behind timber.
    Gallery,
    Station,
    /// Large panes with a sign over them, or what is left of both.
    Shop,
    /// White panels with a stripe.
    Institute,
}

/// Heights stay below 190, so a lower alpha is a hole in the picture.
pub use kit_look::sprites::SOLID;

pub const GROUND_CHUNK: f32 = 16.0;
/// Distance between two masts of the overhead line, in tiles.
pub const MAST_SPACING: f32 = 11.0;
/// The track bed and its soot reach this far to the left of the train, in tiles.
pub const TRACK_EDGE: f32 = 4.5;
/// From the middle of the track to a rail, in pixels. All wheels stand on this line.
pub const TO_RAIL: f32 = 28.0;
/// How high the wheels stand on the rails, in pixels.
pub const RAIL_HEIGHT: f32 = 3.0;
pub const TREES: u8 = 12;
const SNOWFIELDS: u8 = 3;

#[derive(Clone)]
pub struct Picture {
    pub image: Handle<Image>,
    pub origin: Vec2,
    /// In pixels of the world.
    pub size: Vec2,
    paint: Paint,
}

impl Picture {
    /// The sprite with its place at the entity.
    pub fn shown(&self) -> (Sprite, Anchor) {
        (
            Sprite {
                alpha_mode: match self.paint {
                    Paint::Solid => SOLID,
                    Paint::Haze => SpriteAlphaMode::Blend,
                },
                ..Sprite::from_image(self.image.clone())
            },
            iso::anchor_at(self.origin, self.size),
        )
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Paint {
    /// Its alpha holds heights.
    Solid,
    /// Clouds and specks that let the ground shine through.
    Haze,
}

/// Everything that there is a picture of.
#[cfg(test)]
fn all_looks() -> Vec<Look> {
    let flat = [
        Look::Track,
        Look::Platform,
        Look::Dot,
        Look::Streak,
        Look::LightPatch,
    ];
    let seeded = (0..3).flat_map(|seed| [Look::Puff(seed), Look::Gust(seed)]);
    let crew = Skin::ALL
        .into_iter()
        .flat_map(|skin| GUISES.map(|guise| (skin, guise)))
        .flat_map(|(skin, guise)| figure_looks(skin, guise));
    let creatures = creatures::cut_all().map(|cut| cut.look());
    let iced = Skin::ALL.into_iter().flat_map(iced_looks);
    let looks = all_models()
        .into_iter()
        .map(|(look, _)| look)
        .chain(crew)
        .chain(creatures)
        .chain(iced)
        .chain(flat)
        .chain(snowfields())
        .chain(seeded)
        .chain((0..3).map(Look::IceCrack))
        .chain([Look::IceHole])
        .chain((0..FISSURES).map(Look::Fissure))
        .chain(Gun::ALL.map(Look::Gun))
        .chain(
            icons::cut_all()
                .into_iter()
                .map(|(icon, _)| Look::Icon(icon)),
        )
        .chain((0..8).map(Look::Slash))
        .chain(Planned::all().map(Look::Plan))
        .chain(Stop::ALL.map(Look::StopGround))
        .chain(crate::station::ROOF.map(Look::RoofPiece))
        .chain([bridge::Part::Floor, bridge::Part::Lip].map(Look::Bridge));
    looks.collect()
}

#[derive(Resource)]
pub struct Art {
    pictures: HashMap<Look, Picture>,
    /// What stands in the cars that freeze, with so many steps of ice on it.
    rimed: HashMap<(Look, u8), Picture>,
}

impl Art {
    /// Gives the pictures to the game, if they have been drawn before it was there.
    #[cfg(target_arch = "wasm32")]
    pub fn move_to(
        &mut self,
        game: &mut Assets<Image>,
        drawn: &mut Assets<Image>,
        footprints: &mut Footprints,
    ) {
        // The same number means another picture in the game.
        let mut moved = Footprints::default();
        for picture in self.pictures.values_mut().chain(self.rimed.values_mut()) {
            let old = picture.image.id();
            let Some(image) = drawn.remove(old) else {
                continue;
            };
            picture.image = game.add(image);
            if let Some(footprint) = footprints.remove(&old) {
                moved.insert(picture.image.id(), footprint);
            }
        }
        *footprints = moved;
    }

    /// Pictures without anything on them, for tests.
    #[cfg(test)]
    pub fn blank() -> Self {
        // Cutting every sheet for each world, only to learn what is on it, took 40 % of the time of all tests.
        static LOOKS: std::sync::LazyLock<Vec<Look>> = std::sync::LazyLock::new(all_looks);
        let blank = Picture {
            image: Handle::default(),
            origin: Vec2::ZERO,
            size: Vec2::ONE,
            paint: Paint::Solid,
        };
        Self {
            pictures: LOOKS.iter().map(|look| (*look, blank.clone())).collect(),
            rimed: HashMap::new(),
        }
    }

    /// What is on each picture, and with how many steps of ice on it.
    pub fn looks(&self) -> impl Iterator<Item = (AssetId<Image>, (Look, u8))> {
        let bare = (self.pictures.iter()).map(|(look, it)| (it.image.id(), (*look, 0)));
        let iced = self.rimed.iter().map(|(what, it)| (it.image.id(), *what));
        bare.chain(iced)
    }

    pub fn has(&self, look: Look) -> bool {
        self.pictures.contains_key(&look)
    }

    pub fn image(&self, look: Look) -> Handle<Image> {
        self.pictures[&look].image.clone()
    }

    pub fn icon(&self, icon: Icon) -> Handle<Image> {
        self.image(Look::Icon(icon))
    }

    /// In pixels of the world.
    pub fn size(&self, look: Look) -> Vec2 {
        self.pictures[&look].size
    }

    /// The place in the picture that is put where its entity stands.
    pub fn stands_at(&self, look: Look) -> Vec2 {
        self.pictures[&look].origin
    }

    pub fn sprite(&self, look: Look) -> (Sprite, Anchor) {
        self.pictures[&look].shown()
    }

    /// The same with so many steps of ice on it.
    pub fn rimed(&self, look: Look, steps: u8) -> (Sprite, Anchor) {
        let picture = self.rimed.get(&(look, steps));
        picture.unwrap_or(&self.pictures[&look]).shown()
    }

    /// The lower part of a picture, for something that grows from the floor up.
    pub fn lower_part(&self, look: Look, share: f32) -> (Sprite, Anchor) {
        let Picture { origin, size, .. } = self.pictures[&look];
        let height = (size.y * share).round().clamp(1.0, size.y);
        let hidden = size.y - height;
        let (mut sprite, _) = self.sprite(look);
        sprite.rect = Some(Rect::new(0.0, hidden, size.x, size.y));
        sprite.custom_size = Some(Vec2::new(size.x, height));
        let anchor = iso::anchor_at(origin - Vec2::Y * hidden, Vec2::new(size.x, height));
        (sprite, anchor)
    }

    /// The area a picture covers around the place of its entity, with y upwards. Its sides are
    /// left out, since most things are narrow there.
    pub fn bounds(&self, look: Look) -> Rect {
        let Picture { origin, size, .. } = self.pictures[&look];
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

fn wall_model(look: Look) -> Option<(Look, Model)> {
    match look {
        Look::Wall {
            ruin,
            arms,
            kind,
            worn,
        } => Some((look, halts::wall(ruin, arms, kind, worn))),
        _ => None,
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
        (Look::HangingLamp, hanging_lamp()),
        (
            Look::StripLamp(0),
            strip_light(13., raster::plain(palette::GLASS)),
        ),
        (
            Look::StripLamp(1),
            strip_light(
                13.,
                raster::textured(palette::RIME, raster::Texture::Glowing),
            ),
        ),
        (
            Look::StripLamp(2),
            strip_light(
                13.,
                raster::textured(palette::FLARE, raster::Texture::Glowing),
            ),
        ),
        (Look::Radio, radio()),
        (Look::Cactus, cactus()),
        (Look::Coat, coat()),
        (Look::Clock, clock()),
        (Look::Picture, picture()),
        (Look::Stove, stove()),
        (Look::Bunk, bunk()),
        (Look::RouteTable, route_table()),
        (Look::Stores, boiler::stores()),
        (Look::Workbench, workbench()),
        (Look::CarLip, car_lip(true)),
        (Look::LastCarLip, car_lip(false)),
        (Look::Bulkhead, bulkhead(false)),
        (Look::BulkheadWindow, bulkhead(true)),
        (Look::Shutter(0), shutter(0)),
        (Look::Shutter(1), shutter(1)),
        (Look::Shutter(2), shutter(2)),
        (Look::Gangway, gangway()),
        (Look::Engine { plough: false }, hull::engine(false)),
        (Look::Engine { plough: true }, hull::engine(true)),
        (Look::Mast, wilds::mast()),
        (Look::Drift { large: false }, wilds::drift(false)),
        (Look::Drift { large: true }, wilds::drift(true)),
        (Look::Stumps, wilds::stumps()),
        (
            Look::HousingBlock { open: false },
            district::housing_block(false),
        ),
        (
            Look::HousingBlock { open: true },
            district::housing_block(true),
        ),
        (Look::MissingBlock, district::missing_block()),
        (Look::StreetLamp, city::street_lamp()),
        (Look::TrafficLight, city::traffic_light()),
        (Look::Tram, city::tram()),
        (Look::Bus, city::bus()),
        (Look::LitWindow, district::lit_window()),
        (Look::CoolingTower, district::cooling_tower()),
        (Look::Chimney, district::chimney()),
        (Look::BoilerHouse, district::boiler_house()),
        (Look::PerimeterWall, district::perimeter_wall()),
        (Look::Watchtower, district::watchtower()),
        (Look::Pylon, district::pylon()),
        (Look::Loudspeakers, district::loudspeakers()),
        (Look::Barriers, district::barriers()),
        (Look::GuardBox, district::guard_box()),
        (Look::Marker, district::marker()),
        (Look::Pillar, halts::pillar()),
        (Look::QueueRail, halts::queue_rail()),
        (Look::Bench, halts::bench()),
        (Look::InstrumentBox, halts::instrument_box()),
        (Look::SnowStake, halts::snow_stake()),
        (Look::SoundMirror, halts::sound_mirror()),
        (Look::Silo, halts::silo()),
        (Look::SiloBase, halts::silo_base()),
        (Look::PalletStack, halts::pallet_stack()),
        (Look::BrokenSledge, leftovers::sledge()),
        (Look::CoatOnFence, leftovers::coat_on_a_fence()),
        (Look::LaidTable, leftovers::laid_table()),
        (Look::Mounds, leftovers::mounds()),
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
        (Look::Locker, locker()),
        (Look::ScrapPile, scrap_pile()),
        (Look::LampPost, wilds::lamp_post()),
        (Look::Floodlight, spots::floodlight()),
        (Look::MainsSwitch, spots::mains_switch()),
        (Look::SignalCabin, spots::signal_cabin()),
        (Look::Semaphore, spots::semaphore()),
        (Look::RockFace(0), spots::rock_face(0)),
        (Look::RockFace(1), spots::rock_face(1)),
        (Look::ShipBow, spots::ship_bow()),
        (Look::ShipBridge, spots::ship_bridge()),
        (Look::ShipMast, spots::ship_mast()),
        (Look::Seat, spots::seat()),
        (Look::LogWinch, spots::log_winch()),
        (Look::SeedCabinet, spots::seed_cabinet()),
        (Look::LemonTree, spots::lemon_tree()),
        (Look::LampCase, spots::lamp_case()),
        (Look::Searchlight, spots::searchlight()),
        (Look::Hill, pit::hill()),
        (Look::PitProps { along_x: true }, pit::props(true)),
        (Look::PitProps { along_x: false }, pit::props(false)),
        (Look::FireBasket, pit::basket(None)),
        (Look::MineCart, pit::cart()),
        (Look::MinePoints { to_drill: false }, pit::points(false)),
        (Look::MinePoints { to_drill: true }, pit::points(true)),
        (Look::Barricade, pit::barricade()),
        (Look::IceDrill, pit::drill()),
        (Look::MinersChest, pit::chest()),
        (Look::PitLamp, pit::lamp()),
        (Look::CoalSack, sack(COAL)),
        (Look::ScrapSack, sack(IRON)),
        (Look::Planks, planks(3)),
        (Look::WoodPile, planks(9)),
        (Look::Portrait, portrait()),
        (Look::Toy, toy_train()),
        (Look::FlareStick, flare_stick()),
        (Look::Press, arsenal::press()),
        (Look::GunStand, arsenal::gun_stand()),
        (Look::Watchdog, arsenal::watchdog()),
        (Look::RivalEngine, hull::raiders::engine()),
        (Look::RedLamp, arsenal::red_lamp()),
        (Look::Chest { open: false }, arsenal::chest(false)),
        (Look::Chest { open: true }, arsenal::chest(true)),
        (Look::Lever, arsenal::coupling_lever()),
        (Look::Lump, arsenal::lump()),
        (Look::Cog, arsenal::cog()),
        (Look::Board, arsenal::board()),
        (Look::Ember, arsenal::ember()),
        (Look::RoundsBox, arsenal::rounds_box()),
        (Look::Drawing, arsenal::drawing()),
        (Look::Stump, arsenal::stump()),
        (Look::Part, arsenal::part()),
        (Look::TunnelWall(0), tunnel::wall(0)),
        (Look::TunnelWall(1), tunnel::wall(1)),
        (Look::TunnelEdge, tunnel::edge()),
        (Look::Bar, boiler::bar()),
        (Look::Tin, boiler::tin()),
        (Look::SteamValve, boiler::steam_valve()),
        (Look::Throttle, boiler::throttle()),
        (Look::Panelling, panelling()),
        (Look::Scorch, scorch()),
    ];
    models.extend(Notch::ALL.map(|notch| (Look::Regulator(notch), boiler::regulator(notch))));
    models.extend(LANDS.map(|land| (Look::Appliance(land), workshop::appliance(land))));
    models.extend(Fitting::ALL.map(|part| (Look::Fitting(part), boiler::fitting(part))));
    for car in Compartment::ALL {
        models.push((Look::CarShell(car), car_shell(car)));
        models.push((
            Look::BoardingSteps(car),
            boarding_steps(hull::pilot(car.car() as u8 + 1)),
        ));
        for heat in Heat::ALL {
            models.push((Look::CarSwitch(car, heat), cars::car_switch(car, heat)));
        }
    }
    models.extend([
        (Look::Radiator, cars::radiator(false)),
        (Look::HotRadiator, cars::radiator(true)),
        (Look::Sickbed, cars::sickbed()),
        (Look::Trolley, cars::trolley()),
        (Look::Cabinet, cars::cabinet()),
        (Look::CoatStand, cars::coat_stand()),
        (Look::PaddedCoat, cars::padded_coat()),
        (Look::GunRack, cars::gun_rack()),
        (Look::Forge, cars::forge(true)),
        (Look::Anvil, cars::anvil()),
        (Look::Moulds, cars::moulds()),
        (Look::CoalCrate, cars::coal_crate()),
        (Look::IceMound, cars::ice_mound()),
    ]);
    models.extend(all_upgrades());
    models.extend(bridge::Part::models().map(|(part, model)| (Look::Bridge(part), model)));
    for frame in 0..hull::raiders::FRAMES {
        models.push((Look::RivalRods(frame), hull::raiders::running_gear(frame)));
    }
    for car in 0..crate::rival::CARS as u8 {
        models.push((Look::PassingCar(car), hull::raiders::freight(car)));
        models.push((
            Look::DeckCar(car),
            hull::raiders::deck(arsenal::deck_car(), car),
        ));
    }
    for number in 1..=crate::train::CARS as u8 {
        for lit in [false, true] {
            models.push((
                Look::ClosedCar { number, lit },
                hull::closed_car(number, lit),
            ));
            models.push((
                Look::OpenCar {
                    number,
                    lit,
                    has_side: true,
                },
                hull::at_platform(number, lit),
            ));
        }
    }
    for flame in 0..3 {
        let look = Look::BurningBasket(flame);
        models.push((look, pit::basket(Some(flame))));
    }
    for seed in 0..PLANTS {
        for green in [false, true] {
            let look = Look::PlantBed { seed, green };
            models.push((look, spots::plant_bed(seed, green)));
        }
    }
    for tiles in stops::GLASS_ROOFS.map(|(_, [first, last])| (last - first + 1) as u8) {
        models.push((Look::GlassRoof(tiles), halts::glass_roof(tiles)));
    }
    models.extend((0..SKYSCRAPERS).map(|kind| (Look::Skyscraper(kind), city::skyscraper(kind))));
    models
        .extend((0..STREET_HOUSES).map(|kind| (Look::StreetHouse(kind), city::street_house(kind))));
    models.extend(Frozen::ALL.map(|piece| (Look::Frozen(piece), piece.model())));
    models.extend(Mine::all().map(|piece| (Look::Mine(piece), piece.model())));
    models.extend((0..8).map(|i| (Look::Bootprint(i), wilds::bootprint(i))));
    models.extend((0..TREES).map(|seed| (Look::Tree(seed), wilds::tree(seed))));
    for paint in 0..3 {
        for front in [false, true] {
            models.push((
                Look::Container { paint, front },
                wilds::container(paint, front),
            ));
        }
    }
    for part in Part::ALL {
        models.push((Look::Portal(part), district::portal(part)));
        models.push((Look::CoalBridge(part), district::coal_bridge(part)));
        models.push((Look::TunnelMouth(part), tunnel::mouth(part)));
    }
    models.extend((0..WIRE_PIECES).map(|piece| {
        let wires = wilds::wires(piece, MAST_SPACING * 16.0);
        (Look::Wires(piece), wires)
    }));
    models
        .extend(MainPart::ALL.map(|part| (Look::HeatingMain(part), district::heating_main(part))));
    models.extend((0..BANKS).flat_map(|kind| {
        [false, true].map(|along_x| (Look::Bank { along_x, kind }, wilds::bank(along_x, kind)))
    }));
    models.extend(institute::Piece::ALL.map(|piece| (Look::Institute(piece), piece.model())));
    models.extend((0..10).map(|digit| (Look::Digit(digit), district::digit(digit))));
    models.extend(stops::HOOK_RAILS.map(|tiles| (Look::HookRail(tiles), halts::hook_rail(tiles))));
    models.extend([
        (Look::CoreCase, station::case()),
        (Look::ControlDesk, station::control_desk()),
        (Look::Drums, station::drums()),
        (Look::Counter, station::counter()),
        (Look::Vent, station::vent()),
    ]);
    models.extend(custodian::all());
    models.extend(reactor::Unit::all().map(|unit| (Look::Plant(unit), unit.model())));
    models.extend(crate::station::outer_walls().filter_map(wall_model));
    for is_on in [false, true] {
        models.push((
            Look::GlassTank { broken: is_on },
            station::glass_tank(is_on),
        ));
        models.push((Look::DoorWheel { taken: is_on }, station::wheel(is_on)));
        models.push((Look::CoalEngine { runs: is_on }, station::engine(is_on)));
        models.push((Look::CoolingPump(is_on), station::pump(is_on)));
        models.push((Look::Pit { full: is_on }, station::pit(is_on)));
        for (along_x, is_heavy) in [(false, false), (false, true), (true, false), (true, true)] {
            let look = Look::SteelDoor {
                along_x,
                is_open: is_on,
                is_heavy,
            };
            models.push((look, station::door(along_x, is_on, is_heavy, 0.0)));
        }
    }
    monuments::include(&mut models);
    watch::include(&mut models);
    fliers::include(&mut models);
    models.extend(stops::walls().into_iter().filter_map(wall_model));
    models
}

fn all_upgrades() -> impl Iterator<Item = (Look, Model)> {
    let wheels = (0..=LEVELS).flat_map(|level| {
        (0..upgrades::TURNS).map(move |turn| {
            let look = Look::Wheels { level, turn };
            (look, upgrades::wheels(level, turn, upgrades::TURNS))
        })
    });
    let title = (0..upgrades::TITLE_TURNS).map(|turn| {
        (
            Look::TitleWheels(turn),
            upgrades::wheels(1, turn, upgrades::TITLE_TURNS),
        )
    });
    let bars = (0..=upgrades::BENDS).map(|bend| (Look::Bars(bend), upgrades::bars(bend)));
    let guard = |size: [u8; 2], is_a_stove| {
        let model = upgrades::guard(IVec2::from(size.map(i32::from)), is_a_stove);
        (Look::Guard { size, is_a_stove }, model)
    };
    let guards = [[1, 1], [1, 2], [2, 1], [2, 2]].map(|size| guard(size, false));
    wheels.chain(title).chain(bars).chain(guards).chain([
        guard([2, 1], true),
        (Look::Plates, upgrades::plate()),
        (Look::HullBars, upgrades::hull_bars()),
        (Look::HullPlates, upgrades::hull_plates()),
        (Look::Shelf, upgrades::shelf()),
    ])
}

/// Too thin or too flat against something else to stand in the light, and some of it moves, which would
/// draw the map of the shadows anew each time.
fn casts_nothing(look: Look) -> bool {
    if let Look::Bridge(part) = look {
        return !part.stands();
    }
    matches!(
        look,
        Look::Wheels { .. }
            | Look::TitleWheels(_)
            | Look::Bars(_)
            | Look::Plates
            | Look::HullBars
            | Look::HullPlates
            | Look::Shelf
            | Look::Guard { .. }
    )
}

/// Everything that can be under ice, and whether it is a thing of its own and not a part of the room.
fn all_that_rimes() -> impl Iterator<Item = (Look, bool)> {
    let rooms = Compartment::ALL.map(Look::CarShell).into_iter().chain([
        Look::CarLip,
        Look::LastCarLip,
        Look::Bulkhead,
        Look::BulkheadWindow,
        Look::Gangway,
    ]);
    let kinds = BUILT.into_iter().chain(FOUND).chain(FURNITURE);
    let things = FIXTURES
        .iter()
        .filter(|fixture| fixture.car == 1 || fixture.car > 1 && fixture.look != Look::Radiator)
        .map(|fixture| fixture.look)
        .chain(kinds.map(|kind| kind.make().look))
        .chain([
            Look::CoreCase,
            Look::CoalCrate,
            Look::HotRadiator,
            Look::Bars(0),
            Look::Plates,
            Look::Shelf,
            creatures::FROZEN,
        ]);
    rooms
        .map(|look| (look, false))
        .chain(things.map(|look| (look, true)))
}

#[cfg(test)]
const GUISES: [Option<Guise>; 3] = [None, Some(Guise::Double), Some(Guise::Driver)];

/// Every half of one of them.
fn figure_looks(skin: Skin, guise: Option<Guise>) -> impl Iterator<Item = Look> {
    Half::all().flat_map(move |half| {
        (0..8).map(move |direction| Look::Figure {
            skin,
            guise,
            half,
            direction,
        })
    })
}

/// Everything that the scenes at the stops need of somebody.
fn iced_looks(skin: Skin) -> impl Iterator<Item = Look> {
    crate::iced::everybody()
        .filter(move |look| matches!(look, Look::Iced { skin: who, .. } if *who == skin))
}

fn standing(skin: Skin, guise: Option<Guise>) -> Look {
    Look::Figure {
        skin,
        guise,
        half: Half::Legs(Legs::Stand),
        direction: 0,
    }
}

/// A change on the title page needs pictures before the next pose, even if the host starts now.
pub fn needs_crew(run: Res<Run>, art: Res<Art>) -> bool {
    run.skins()
        .into_iter()
        .flatten()
        .any(|skin| !art.has(standing(skin, None)))
        || !art.has(standing(run.skin(), Some(Guise::Double)))
}

/// Cuts out the people of this run. Nobody needs the others yet.
pub fn draw_crew(
    run: Res<Run>,
    mut art: ResMut<Art>,
    mut images: ResMut<Assets<Image>>,
    mut footprints: ResMut<Footprints>,
) {
    let mut crew = vec![
        (run.skin(), Some(Guise::Double)),
        (run.driver, Some(Guise::Driver)),
    ];
    crew.extend(run.skins().into_iter().flatten().map(|skin| (skin, None)));
    art.pictures.retain(|look, picture| {
        let keep = match look {
            Look::Figure { skin, guise, .. } => crew.contains(&(*skin, *guise)),
            Look::Carried { skin, .. } => crew.iter().any(|(other, _)| other == skin),
            _ => true,
        };
        if !keep {
            footprints.remove(&picture.image.id());
        }
        keep
    });
    for (skin, guise) in crew {
        if art.has(standing(skin, guise)) {
            continue;
        }
        let sheet = Sheet::of(skin, guise).or_else(|| Sheet::of(Skin::Lineman, guise));
        let Some(sheet) = sheet else {
            continue;
        };
        for look in figure_looks(skin, guise) {
            let Look::Figure {
                half, direction, ..
            } = look
            else {
                continue;
            };
            let Some(cut) = sheet.half(half, direction) else {
                continue;
            };
            let picture = drawn(cut, &mut images);
            match half {
                Half::Legs(_) => {
                    footprints.insert(picture.image.id(), figures::stand_in().footprint());
                }
                Half::Dead => {
                    footprints.insert(picture.image.id(), creatures::lying());
                }
                Half::Body(_) => {}
            }
            art.pictures.insert(look, picture);
        }
        if guise == Some(Guise::Double) {
            continue;
        }
        for held in figures::weapons(skin) {
            let look = Look::Carried {
                skin,
                tool: held.tool,
                pose: held.pose,
                direction: held.direction,
            };
            let picture = drawn((held.image, held.origin), &mut images);
            art.pictures.insert(look, picture);
        }
    }
}

/// `origin` counts in pixels of the picture.
fn drawn((image, origin): (Image, Vec2), images: &mut Assets<Image>) -> Picture {
    Picture {
        size: image.size_f32(),
        image: images.add(image),
        origin,
        paint: Paint::Solid,
    }
}

/// Name and content of files that the build has put into the game.
type Files = [(&'static str, &'static [u8])];

fn file(files: &Files, name: &str) -> Option<&'static [u8]> {
    let found = files.iter().find(|(other, _)| *other == name);
    found.map(|(_, bytes)| *bytes)
}

fn notes<T: DeserializeOwned>(files: &Files, name: &str) -> Option<T> {
    serde_json::from_slice(file(files, name)?)
        .inspect_err(|error| warn!("{name} does not fit: {error}"))
        .ok()
}

/// Reads what the notes say about everything that has been drawn.
pub fn take_in_figures(mut commands: Commands) {
    commands.insert_resource(figures::read_figures());
    commands.insert_resource(creatures::read_creatures());
}

pub fn draw_everything(mut images: ResMut<Assets<Image>>, mut commands: Commands) {
    let (art, footprints) = bevy::tasks::block_on(draw_in_slices(&mut images, async |_| {}));
    commands.insert_resource(art);
    commands.insert_resource(footprints);
}

/// Says after each picture which share of them is done. A browser has only one thread, and there the page
/// needs a moment now and then to show it.
pub async fn draw_in_slices(
    images: &mut Assets<Image>,
    mut pause: impl AsyncFnMut(f32),
) -> (Art, Footprints) {
    let models = all_models();
    let flat: Vec<_> = snowfields()
        .chain([Look::Track, Look::Platform, Look::IceHole])
        .chain(Stop::ALL.map(Look::StopGround))
        .chain((0..3).map(Look::IceCrack))
        .chain((0..FISSURES).map(Look::Fissure))
        .chain(crate::station::ROOF.map(Look::RoofPiece))
        .chain([bridge::Part::Floor, bridge::Part::Lip].map(Look::Bridge))
        .collect();
    let all = models.len()
        + flat.len()
        + creatures::how_many()
        + Skin::ALL.into_iter().flat_map(iced_looks).count()
        + Planned::all().count()
        + all_that_rimes().count() * usize::from(RIME);
    let mut done = 0;
    let mut next = async || {
        done += 1;
        pause(done as f32 / all as f32).await;
    };
    let mut pictures = HashMap::new();
    let mut footprints = Footprints::default();
    let mut add = |look: Look, (image, origin): (Image, Vec2)| {
        let size = image.size_f32();
        let image = images.add(image);
        let id = image.id();
        let paint = match look {
            Look::Dot
            | Look::Streak
            | Look::Puff(_)
            | Look::Gust(_)
            | Look::Slash(_)
            | Look::Bootprint(_)
            | Look::Skater(..)
            | Look::LightPatch => Paint::Haze,
            _ => Paint::Solid,
        };
        pictures.insert(
            look,
            Picture {
                image,
                origin,
                size,
                paint,
            },
        );
        id
    };
    for (look, model) in models {
        next().await;
        let picture = match look {
            Look::Bridge(part) => part.draw(&model),
            _ => model.draw(),
        };
        let id = add(look, picture);
        if casts_nothing(look) {
            continue;
        }
        // The cut that shows the inside of the train is not there for the light.
        let walls = match look {
            Look::CarShell(_)
            | Look::ClosedCar { .. }
            | Look::OpenCar { .. }
            | Look::PassingCar(_) => car_walls(),
            // Its bars are so thin that their shadows would only be dots.
            Look::Floodlight => spots::floodlight_foot(),
            _ => model,
        };
        footprints.insert(id, walls.footprint());
    }
    {
        let field = stops::Grain::new();
        for look in flat {
            next().await;
            if let Look::StopGround(stop) = look {
                add(look, field.floor(stop));
            } else if let Some(picture) = paint_flat(Seen::Slanted, look) {
                add(look, picture);
            }
        }
    }
    for seed in 0..3 {
        add(Look::Puff(seed), puff(seed));
        add(Look::Gust(seed), gust(seed));
    }
    add(Look::Dot, (raster::image(1, 1, vec![255; 4]), Vec2::ZERO));
    add(Look::Streak, streak());
    add(Look::LightPatch, spots::light_patch(FEARED));
    for gun in Gun::ALL {
        add(Look::Gun(gun), arsenal::gun(gun));
    }
    for direction in 0..8 {
        add(Look::Slash(direction), arsenal::slash(direction));
    }
    for (icon, picture) in icons::cut_all() {
        add(Look::Icon(icon), (picture, Vec2::ZERO));
    }
    for cut in creatures::cut_all() {
        next().await;
        let look = cut.look();
        let picture = drawn(cut.picture, images);
        if let Some(footprint) = cut.footprint {
            footprints.insert(picture.image.id(), footprint);
        }
        pictures.insert(look, picture);
    }
    for skin in Skin::ALL {
        let mut looks = iced_looks(skin).peekable();
        let Some(sheet) = looks.peek().and_then(|_| Sheet::of(skin, None)) else {
            continue;
        };
        for look in looks {
            next().await;
            let Look::Iced {
                pose, direction, ..
            } = look
            else {
                continue;
            };
            let Some(cut) = sheet.iced(pose, direction) else {
                continue;
            };
            let picture = drawn(cut, images);
            footprints.insert(picture.image.id(), figures::stand_in().footprint());
            pictures.insert(look, picture);
        }
    }
    for planned in Planned::all() {
        next().await;
        let whole = &pictures[&planned.look()];
        let Some(drawing) = images.get(&whole.image).map(raster::blueprint_of) else {
            continue;
        };
        let plan = Picture {
            image: images.add(drawing),
            ..whole.clone()
        };
        pictures.insert(Look::Plan(planned), plan);
    }
    let mut rimed = HashMap::new();
    // Nothing glows under the ice.
    let cold_forge = cars::forge(false).draw();
    for (look, stands_alone) in all_that_rimes() {
        let whole = &pictures[&look];
        for steps in 1..=RIME {
            next().await;
            let share = f32::from(steps) / f32::from(RIME);
            let bare = match look {
                Look::Forge => Some((&cold_forge.0, cold_forge.1)),
                _ => images.get(&whole.image).map(|image| (image, whole.origin)),
            };
            let Some(bare) = bare else { continue };
            let picture = drawn(cars::rimed(bare, share, stands_alone), images);
            if let Some(footprint) = footprints.get(&whole.image.id()).cloned() {
                footprints.insert(picture.image.id(), footprint);
            }
            rimed.insert((look, steps), picture);
        }
    }
    (Art { pictures, rimed }, footprints)
}

/// Noise that repeats every ground chunk, in patches that lie across the screen.
fn patches(wide: f32, high: f32, seed: i32, x: f32, y: f32) -> f32 {
    let period = GROUND_CHUNK * 16.0;
    let (columns, rows) = ((period / wide) as i32, (period / high) as i32);
    blend((x - y) / wide, (x + y) / high, |column, row| {
        // One chunk further along x moves by (columns, rows), along y by (-columns, rows).
        let chunks = row.div_euclid(rows);
        let column = (column - chunks * columns).rem_euclid(2 * columns);
        noise(column + seed * 97, row.rem_euclid(rows) + seed * 31)
    })
}

/// How high the snow lies, with ridges carved by the wind.
fn snow_height(x: f32, y: f32) -> f32 {
    let bend = patches(64.0, 64.0, 1, x, y) * 34.0;
    let (x, y) = (x + bend, y + bend * 0.4);
    patches(128.0, 64.0, 2, x, y) * 1.5
        + patches(64.0, 32.0, 6, x, y) * 0.9
        + patches(32.0, 16.0, 3, x, y) * 0.7
        + patches(16.0, 8.0, 4, x, y) * 0.3
        + patches(8.0, 4.0, 5, x, y) * 0.16
}

/// How bright the snow is at a place, as a level of its ramp.
fn snow_level(x: f32, y: f32) -> f32 {
    let height = snow_height(x, y);
    let slope = height - snow_height(x - 2.5, y - 2.5);
    1.45 + height * 0.38 - slope * 2.1
}

/// Snow with some share of another ground in it, in steps so that few colours are in use.
fn dirty(ramp: &Ramp, level: f32, share: f32) -> u32 {
    let share = (share.clamp(0.0, 1.0) * 4.0).round() / 4.0;
    mix(tone(&SNOW, level), tone(ramp, level), share)
}

/// Whatever lies flat and is painted without a model.
fn paint_flat(seen: Seen, look: Look) -> Option<(Image, Vec2)> {
    let side = GROUND_CHUNK * 16.0;
    Some(match look {
        Look::Snowfield(land, kind) => {
            ground(seen, side, side, |x, y| Some(snow(x, y, land, kind)))
        }
        Look::Track => ground(seen, TRACK_WIDTH, side, track),
        Look::Platform => stops::paint_platform(seen),
        Look::StopGround(stop) => paint_ground(seen, stop),
        Look::RoofPiece(piece) => crate::station::paint_roof(seen, piece),
        Look::Bridge(part) => return part.paint(seen),
        Look::IceCrack(stage) => spots::ice_crack(seen, stage),
        Look::IceHole => spots::ice_hole(seen),
        Look::Fissure(kind) => ice::fissure(seen, kind),
        _ => return None,
    })
}

fn snowfields() -> impl Iterator<Item = Look> {
    Land::ALL
        .into_iter()
        .flat_map(|land| (0..SNOWFIELDS).map(move |kind| Look::Snowfield(land, kind)))
}

/// What the land leaves on its snow. At the edge of a chunk there is nothing of it, because the next one
/// may lie in another land.
fn trace_of(land: Land, x: f32, y: f32, level: f32) -> Option<u32> {
    let side = GROUND_CHUNK * 16.0;
    let from_edge = x.min(y).min(side - x).min(side - y);
    let share = (from_edge / 56.0).min(1.0);
    let grit = noise(x as i32, y as i32);
    let patch = patches(64.0, 32.0, 14, x, y) * 0.6 + patches(16.0, 16.0, 15, x, y) * 0.4;
    match land {
        // Needles, and what is rotting under them.
        Land::Woods => {
            let is_needle = grit > 0.955 && patch > 0.4;
            let is_dark = patch * share > 0.56;
            match (is_needle && share > 0.3, is_dark) {
                (true, _) => Some(tone(&NEEDLES, 2.2)),
                (_, true) => Some(dirty(&NEEDLES, level + 0.6, (patch * share - 0.54) * 5.0)),
                _ => None,
            }
        }
        // Soot out of a hundred chimneys, and sleepers that nobody has laid.
        Land::Works => {
            let row = (x - 150.0).rem_euclid(9.0);
            let is_stack = (150.0..186.0).contains(&x) && (70.0..92.0).contains(&y);
            if is_stack && row < 5.5 && patch < 0.62 {
                let edge = if row < 1.0 { 0.9 } else { 0.0 };
                return Some(tone(&DARK_WOOD, 1.2 + edge + grit * 0.6));
            }
            let soot = (patch - 0.3) * 1.7 * share;
            (soot > 0.12).then(|| dirty(&SOOT, level - 0.1, soot + (grit - 0.5) * 0.25))
        }
        Land::City => road(x, y, patch, grit, from_edge),
        // Another kind of white altogether, up to the edge.
        Land::Ice => Some(ice::field(x, y, level, false)),
        Land::Institute => institute::trace(x, y, level, share, patch),
        // The wind has combed it.
        Land::Waste => {
            let bend = patches(64.0, 64.0, 16, x, y) * 40.0;
            let ridge = ((x * 0.35 + y + bend) / 11.0).fract();
            let crest = match ridge {
                ..0.16 => 0.85,
                0.16..0.42 => -0.75,
                _ => 0.0,
            };
            (crest != 0.0 && patch > 0.36).then(|| tone(&SNOW, level + crest * share))
        }
    }
}

/// The street beside the line, as far as the snow has left it: kerbs, two rails and what is left of the
/// paint. The snow covers all of it before the chunk ends across the street, and thinly along it.
fn road(x: f32, y: f32, patch: f32, grit: f32, from_edge: f32) -> Option<u32> {
    const KERBS: [f32; 2] = [134.0, 240.0];
    let side = GROUND_CHUNK * 16.0;
    let to_the_next = y.min(side - y);
    // Where the next chunk begins the snow is thicker, because it may lie in another land.
    let cover = patch + (1.0 - (to_the_next / 20.0).min(1.0)) * 0.45;
    if !(KERBS[0]..KERBS[1]).contains(&x) || from_edge < 3.0 {
        return None;
    }
    let from_kerb = (x - KERBS[0]).min(KERBS[1] - x);
    if from_kerb < 4.0 {
        let joint = y.rem_euclid(16.0) < 1.0;
        return (cover < 0.72).then(|| tone(&STONE, if joint { 1.0 } else { 3.0 } + grit * 0.5));
    }
    // One goes over the rails with a plough for longer than over anything else.
    let rail = [158.0, 182.0]
        .iter()
        .map(|at| (x - at).abs())
        .fold(f32::MAX, f32::min);
    if rail < 3.5 && cover < 0.86 {
        return Some(match rail {
            ..1.2 => tone(&PALE, 2.9 + grit * 0.5),
            ..2.2 => tone(&RUST, 1.0 + grit),
            _ => tone(&COAL, 1.0 + grit),
        });
    }
    if cover > 0.6 {
        return None;
    }
    let is_worn = noise((x / 3.0) as i32, (y / 3.0) as i32) > 0.72;
    let is_lane = (208.0..211.0).contains(&x) && y.rem_euclid(32.0) < 18.0;
    // Somebody was meant to cross here.
    let is_crossing = (96.0..124.0).contains(&y) && (x - 192.0).rem_euclid(9.0) < 5.0 && x > 192.0;
    if (is_lane || is_crossing) && !is_worn {
        return Some(tone(&PALE, 2.2 + grit * 0.6));
    }
    let thin = ((cover - 0.42) * 4.0).max(0.0);
    Some(dirty(&COAL, 2.5 + grit * 0.8, 1.0 - thin))
}

/// Open ground. Kind 1 has a sheet of ice in it, kind 2 an old turning place.
fn snow(x: f32, y: f32, land: Land, kind: u8) -> u32 {
    // Nothing interrupts a street, and what shows between the houses is not earth.
    let (kind, bare) = match land {
        Land::City => (0, &STONE),
        _ => (kind, &SOIL),
    };
    let level = snow_level(x, y);
    let grit = noise(x as i32, y as i32) - 0.5;
    let dirt = patches(64.0, 32.0, 7, x, y) * 0.62
        + patches(16.0, 8.0, 8, x, y) * 0.28
        + patches(8.0, 4.0, 9, x, y) * 0.1;
    let from_middle = Vec2::new(x, y) - GROUND_CHUNK * 8.0;
    let ragged = (patches(32.0, 16.0, 10, x, y) - 0.5) * 60.0;
    let away = from_middle.length() + ragged;
    if kind > 0 && land == Land::Ice {
        // The wind has swept it bare.
        return ice::field(x, y, level, true);
    }
    if kind == 1 && away < 52.0 {
        let crack = (patches(64.0, 16.0, 12, x, y) - 0.5).abs() < 0.01;
        let shine = clouds((x - y) / 40.0, (x + y) / 9.0);
        return match (away > 48.0 || shine > 0.66, crack) {
            (true, _) => tone(&SNOW, level + 0.4),
            (_, true) => tone(&ICE, 2.2),
            _ => tone(&ICE, 0.5 + shine * 1.5),
        };
    }
    if kind == 2 {
        // The ruts of something heavy that turned round here.
        let rut = |radius: f32| (from_middle.length() - radius).abs() < 3.2;
        let tread = (from_middle.to_angle() * 40.0).sin() > -0.2;
        if (rut(58.0) || rut(76.0)) && dirt < 0.6 {
            return dirty(&SOOT, level - if tread { 1.2 } else { 0.5 }, 0.75);
        }
        if away < 46.0 {
            return dirty(&SOIL, level - 0.5 + grit * 0.6, (46.0 - away) / 24.0);
        }
    }
    if let Some(trace) = trace_of(land, x, y, level) {
        return trace;
    }
    if dirt > 0.64 {
        return dirty(bare, level - 0.3 + grit * 0.7, (dirt - 0.62) * 9.0);
    }
    dirty(&SOOT, level, (dirt - 0.46) * 4.0 + grit * 0.15)
}

const TRACK_WIDTH: f32 = 224.0;

/// Ballast, half buried sleepers, rails, the banks the plough has thrown up on both sides, and
/// the soot that has settled beside them.
fn track(x: f32, y: f32) -> Option<u32> {
    let period = GROUND_CHUNK * 16.0;
    let along = |cells: f32, seed: f32| {
        let cell = period / cells;
        blend(y / cell, seed, |row, column| {
            noise(row.rem_euclid(cells as i32) + column * 53, column)
        })
    };
    let x = x - TRACK_EDGE * 16.0;
    let grit = noise(x as i32, y as i32);
    let wander = (along(8.0, 1.0) - 0.5) * 9.0 + (along(32.0, 5.0) - 0.5) * 4.0;
    let from_middle = (x - 32.0).abs();
    let bank = (from_middle + wander - 43.0) / 24.0;
    let fallout = along(32.0, x / 9.0 + 60.0) * 0.55 + along(64.0, x / 4.0 + 90.0) * 0.45;
    if bank > 1.0 {
        let thin = (from_middle - 60.0) / 52.0;
        let share = 0.6 + fallout * 0.7 - thin * 1.1;
        return (share > 0.12).then(|| dirty(&SOOT, snow_level(x, y) + grit * 0.2, share));
    }
    if bank > 0.0 {
        let inner = if x < 32.0 { 1.0 } else { -0.4 };
        let lit = (bank * std::f32::consts::PI).cos() * inner;
        let lumps = along(64.0, 9.0) - 0.5;
        let level = 2.5 + lit * (1.0 - bank * 0.6) + lumps * (1.0 - bank);
        return Some(dirty(
            &SOOT,
            level,
            0.35 + fallout * 0.9 - (bank - 0.5).abs() * 0.4,
        ));
    }
    // It is painted on flat ground, so what is this high shows this much further to the back.
    let sleeper = y.rem_euclid(16.0) < 7.0;
    let rail = |middle: f32| {
        let from_front = middle + 2.0 - x;
        match from_front {
            // The shadow beside it, the dark side, the polished top and its far edge.
            -2.0..0.0 => Some(tone(&COAL, 0.4)),
            0.0..RAIL_HEIGHT => Some(match sleeper {
                // The plate that holds it down.
                true if from_front < 1.0 => tone(&RUST, 2.4),
                _ => tone(&RUST, 0.9 + grit * 0.5),
            }),
            RAIL_HEIGHT..5.6 => Some(tone(&PALE, 3.3 + grit * 0.4)),
            5.6..6.8 => Some(tone(&IRON, 2.0)),
            _ => None,
        }
    };
    if let Some(iron) = rail(32.0 - TO_RAIL).or_else(|| rail(32.0 + TO_RAIL)) {
        return Some(iron);
    }
    let is_sleeper = sleeper && from_middle < TO_RAIL + 11.0;
    let blown = clouds(x / 9.0 + 3.0, 2.0) * 0.4 + along(16.0, x / 14.0 + 20.0) * 0.6;
    let cover = blown + (from_middle / 43.0).powi(4) * 0.2;
    if cover > if is_sleeper { 0.82 } else { 0.64 } {
        let ramp = if fallout > 0.5 { &SOOT } else { &SNOW };
        return Some(tone(ramp, 1.2 + cover * 1.3));
    }
    let oil = from_middle < 4.0 + along(16.0, 70.0) * 8.0 && along(8.0, 80.0) > 0.4;
    if oil {
        return Some(tone(&COAL, if is_sleeper { 2.2 } else { 1.2 } + grit * 0.7));
    }
    Some(if is_sleeper {
        // The light comes from behind, and the front is in the dark.
        match y.rem_euclid(16.0) {
            ..1.0 => tone(&WOOD, 2.9),
            1.0..5.0 => tone(&DARK_WOOD, 2.6 + grit * 0.7),
            _ => tone(&DARK_WOOD, 0.5),
        }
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
