//! A small model for every place, and what fills the lands between them. (0, 0) is the place on the line,
//! and each piece stands so many columns and rows beside it.

use super::*;
use crate::{
    art::raster::{Cut, Material, Texture, cut, noise, plain, textured},
    stops::{Land, Stop},
};

type Pieces = Vec<([f32; 2], Model)>;

const LOGS: Material = textured(WOOD, Texture::Planks(2, 3.0))
    .grimy(0.6)
    .snowed(0.2);
const TIMBER: Material = textured(DARK_WOOD, Texture::Planks(2, 3.0))
    .grimy(0.7)
    .snowed(0.2);
const LOG: Material = plain(WOOD).grimy(0.5).snowed(0.3);
const COVER: Material = plain(SNOW).grimy(0.3);
const OLD_ROOF: Material = textured(RUST, Texture::Plates(5.0, 4.0))
    .grimy(0.7)
    .snowed(0.65);
const BRICKS: Material = textured(BRICK, Texture::Bricks).grimy(0.7).snowed(0.1);
const IRONWORK: Material = plain(IRON).grimy(0.7).rusty(0.45).snowed(0.2);
const PANELS: Material = textured(PANEL, Texture::Plates(7.0, 6.0))
    .grimy(0.7)
    .snowed(0.12);
const SLABS: Material = textured(STONE, Texture::Plates(6.0, 7.0))
    .grimy(0.8)
    .snowed(0.1);
const WHITE: Material = textured(PALE, Texture::Plates(9.0, 9.0))
    .grimy(0.35)
    .snowed(0.3);
const RUSTY: Material = textured(RUST, Texture::Plates(7.0, 6.0))
    .grimy(0.8)
    .rusty(0.5)
    .snowed(0.3);
const TEALS: Material = textured(TEAL, Texture::Plates(7.0, 6.0))
    .grimy(0.7)
    .rusty(0.4)
    .snowed(0.3);
const YELLOW: Material = textured(OCHRE, Texture::Plates(6.0, 6.0))
    .grimy(0.7)
    .rusty(0.4)
    .snowed(0.35);
const CONCRETE: Material = textured(STONE, Texture::Plates(8.0, 9.0))
    .grimy(0.8)
    .snowed(0.3);
const COOLING: Material = textured(PANEL, Texture::Plates(14.0, 11.0))
    .grimy(0.8)
    .rusty(0.06);
const CLEAR_ICE: Material = plain(ICE).grimy(0.3).snowed(0.1);
const SIGNAL_RED: Material = plain(RED).grimy(0.4);
const DARK: Material = plain(COAL);
const PANE: Material = plain(GLASS).grimy(0.2);

const WARM: Material = textured(LAMPLIGHT, Texture::Glowing);
const COLD: Material = textured(COLD_LIGHT, Texture::Glowing);
const HOT: Material = textured(EMBER, Texture::Glowing);
/// What marks a boss, and the plant.
const RED_LIGHT: Material = textured(FLARE, Texture::Glowing);
const BLUE_LIGHT: Material = textured(MAP_LIGHT, Texture::Glowing);

/// A box from one corner to the other, turned around the upright line through (0, 0).
pub fn slab(model: Model, from: [f32; 3], to: [f32; 3], turn: f32, material: Material) -> Model {
    let (from, to) = (Vec3::from(from), Vec3::from(to));
    let (half, middle) = (
        ((to - from) / 2.0).truncate(),
        ((from + to) / 2.0).truncate(),
    );
    let ahead = Vec2::from_angle(turn);
    let aside = ahead.perp();
    let middle = ahead * middle.x + aside * middle.y;
    let sides = [
        (ahead, half.x),
        (-ahead, half.x),
        (aside, half.y),
        (-aside, half.y),
    ];
    let cuts = sides.map(|(way, reach)| {
        let on_it = middle + way * reach;
        // No side may lie exactly along the view.
        cut([way.x + 1e-4, way.y + 1e-4, 0.0], [on_it.x, on_it.y, 0.0])
    });
    let reach = Vec2::splat(half.length());
    let (low, high) = (middle - reach, middle + reach);
    model.carved(
        low.extend(from.z).into(),
        high.extend(to.z).into(),
        &cuts,
        material,
    )
}

trait Builds: Sized {
    /// A box whose upper half ends in a ridge along y.
    fn gabled(self, half: [f32; 2], high: f32, wall: Material, roof: (Material, f32)) -> Self;
    /// Lit windows in a row on the side that faces x.
    fn windows(self, x: f32, from: f32, to: f32, every: f32, up: f32, light: Material) -> Self;
    /// A box with snow on it.
    fn block(self, from: [f32; 3], to: [f32; 3], material: Material) -> Self;
}

impl Builds for Model {
    fn gabled(self, [a, b]: [f32; 2], high: f32, wall: Material, roof: (Material, f32)) -> Self {
        let (cover, rise) = roof;
        let top = high + rise;
        let slope = rise / (a + 1.0);
        let eaves = |side: f32| cut([side * slope, 0.0, 1.0], [side * (a + 1.0), 0.0, high]);
        self.cuboid([-a, -b, -2.0], [a, b, high], wall).carved(
            [-a - 1.0, -b - 1.0, high - 0.6],
            [a + 1.0, b + 1.0, top + 0.6],
            &[eaves(1.0), eaves(-1.0)],
            cover,
        )
    }

    fn windows(self, x: f32, from: f32, to: f32, every: f32, up: f32, light: Material) -> Self {
        let count = ((to - from) / every).max(0.0) as i32 + 1;
        (0..count).fold(self, |model, index| {
            let y = from + index as f32 * every;
            model.cuboid([x, y, up], [x + 0.3, y + 1.8, up + 2.2], light)
        })
    }

    fn block(self, from: [f32; 3], to: [f32; 3], material: Material) -> Self {
        self.cuboid(from, to, material).cuboid(
            [from[0] - 0.4, from[1] - 0.4, to[2]],
            [to[0] + 0.4, to[1] + 0.4, to[2] + 1.2],
            COVER,
        )
    }
}

fn house(half: [f32; 2], high: f32, wall: Material, is_lit: bool) -> Model {
    let model = Model::new().gabled(half, high, wall, (COVER, 5.0));
    match is_lit {
        true => model.windows(
            half[0],
            -half[1] + 2.0,
            half[1] - 2.0,
            4.0,
            high * 0.38,
            WARM,
        ),
        false => model,
    }
}

fn mast(high: f32) -> Model {
    Model::new().cylinder([0.0; 3], 2, 0.6, high, IRONWORK)
}

/// The model of a place.
fn model(stop: Stop) -> Pieces {
    match stop {
        Stop::Timber => timber_camp(),
        Stop::Glasshouse => vec![([2.0, -14.0], glasshouse())],
        Stop::Lake => vec![([2.0, -15.0], ship())],
        Stop::Village => village(),
        Stop::Sawmill => sawmill(),
        Stop::Breakwater => breakwater(),
        Stop::Halt => halt(),
        Stop::Yard => yard(),
        Stop::ColdStore => vec![([5.0, -13.0], cold_store())],
        Stop::Signals => signal_box(),
        Stop::Pit => vec![([2.0, -17.0], pit())],
        Stop::Foundry => vec![([-4.0, -10.0], foundry())],
        Stop::Flooded => flooded(),
        Stop::Boulevard => vec![([6.0, -12.0], boulevard())],
        Stop::TowerBlock => vec![
            ([-14.0, -11.0], tower([5.0, 6.0], 30.0, PANELS, 3)),
            ([2.0, -17.0], tower([5.0, 5.0], 44.0, SLABS, 4)),
            ([17.0, -9.0], tower([4.5, 5.0], 24.0, PANELS, 5)),
        ],
        Stop::Parking => vec![([5.0, -11.0], parking())],
        Stop::Skyline => vec![([6.0, -10.0], skyline())],
        Stop::Post => post(),
        Stop::Express => express(),
        Stop::Camp => camp(),
        Stop::Observatory => observatory(),
        Stop::Caravan => caravan(),
        Stop::DrillCamp => drill_camp(),
        Stop::IceShelf => vec![
            ([0.0, -18.0], needle(5.0, 26.0, 0.0)),
            ([-12.0, -14.0], needle(4.0, 17.0, 0.3)),
            ([12.0, -14.0], needle(4.0, 18.0, -0.3)),
            ([-6.0, -9.0], needle(3.0, 11.0, 0.1)),
            ([6.0, -8.0], needle(3.0, 12.0, -0.1)),
        ],
        Stop::Crevasse => {
            let light = Model::new().ellipsoid([0.0, 0.0, -1.0], [7.0, 7.0, 2.0], RED_LIGHT);
            vec![
                ([-12.0, -6.0], needle(4.0, 20.0, 0.5)),
                ([12.0, -7.0], needle(4.5, 22.0, -0.5)),
                ([4.0, -12.0], needle(5.0, 29.0, 0.1)),
                ([-8.0, -12.0], needle(5.0, 26.0, -0.1)),
                ([0.0, -4.0], light),
            ]
        }
        Stop::Laboratory => vec![([-4.0, -11.0], laboratory())],
        Stop::Array => vec![
            ([-12.0, -12.0], dish(6.5)),
            ([5.0, -17.0], dish(7.5)),
            ([20.0, -10.0], dish(5.5)),
        ],
        Stop::Ward => vec![([6.0, -11.0], ward())],
        Stop::Vault => vec![([8.0, -10.0], vault())],
        Stop::Station => plant(),
    }
}

fn timber_camp() -> Pieces {
    let hut = house([5.0, 6.0], 6.0, LOGS, true).cylinder([-3.0, -4.0, 8.0], 2, 1.2, 8.0, IRONWORK);
    let mut pile = Model::new();
    for (across, up) in [
        (-3.0, 1.2),
        (-0.6, 1.2),
        (1.8, 1.2),
        (-1.8, 3.2),
        (0.6, 3.2),
    ] {
        pile = pile.cylinder([across, -6.0, up], 1, 1.2, 12.0, LOG);
    }
    vec![([-2.0, -13.0], hut), ([18.0, -6.0], pile)]
}

/// The ship that the ice has kept.
fn ship() -> Model {
    let hull = textured(RED, Texture::Plates(9.0, 5.0))
        .grimy(0.8)
        .rusty(0.5)
        .snowed(0.25);
    let cuts = [
        cut([1.0, 0.0, -1.4], [5.0, 0.0, 4.0]),
        cut([-1.0, 0.0, -1.4], [-5.0, 0.0, 4.0]),
        cut([0.0, 1.0, -0.5], [0.0, 12.0, 4.0]),
        cut([1.0, 1.0, -0.2], [5.0, 8.0, 4.0]),
        cut([-1.0, 1.001, -0.2], [-5.0, 8.0, 4.0]),
    ];
    Model::new()
        .carved([-5.0, -15.0, 0.0], [5.0, 13.0, 7.0], &cuts, hull)
        .cuboid([-4.0, -14.0, 7.0], [4.0, 6.0, 8.0], COVER)
        .cuboid([-3.0, -12.0, 8.0], [3.0, -4.0, 14.0], WHITE)
        .windows(3.0, -11.0, -5.0, 3.0, 10.5, WARM)
        .cylinder([0.0, -1.0, 8.0], 2, 1.4, 8.0, plain(RUST).snowed(0.2))
        .cylinder([0.0, 6.0, 7.0], 2, 0.5, 11.0, IRONWORK)
}

fn glasshouse() -> Model {
    let green = textured(LEAF, Texture::Glowing);
    let rib = plain(PALE).grimy(0.4).snowed(0.3);
    let model = Model::new()
        .cuboid([-6.0, -9.0, -2.0], [6.0, 9.0, 3.0], CONCRETE)
        .cylinder([0.0, -9.0, 3.0], 1, 6.0, 18.0, green);
    (0..7)
        .fold(model, |model, index| {
            let y = -9.35 + index as f32 * 3.0;
            model.cylinder([0.0, y, 3.0], 1, 6.4, 0.7, rib)
        })
        .cuboid([-0.5, -9.0, 9.0], [0.5, 9.0, 9.7], COVER)
}

/// Log houses in the trees, and the winch that everybody comes for.
fn village() -> Pieces {
    let cabin = |half: [f32; 2], high: f32, is_lit| {
        house(half, high, TIMBER, is_lit).cuboid(
            [-half[0] + 1.0, -1.2, high],
            [-half[0] + 3.4, 1.2, high + 7.5],
            BRICKS,
        )
    };
    let drum = Model::new()
        .cuboid([-4.0, -5.0, -1.0], [4.0, 5.0, 1.0], TIMBER)
        .capsule([-3.0, -4.6, 1.0], [0.0, -4.6, 9.0], 0.8, LOGS)
        .capsule([3.0, -4.6, 1.0], [0.0, -4.6, 9.0], 0.8, LOGS)
        .capsule([-3.0, 4.6, 1.0], [0.0, 4.6, 9.0], 0.8, LOGS)
        .capsule([3.0, 4.6, 1.0], [0.0, 4.6, 9.0], 0.8, LOGS)
        .cylinder(
            [0.0, -4.0, 5.0],
            1,
            2.6,
            8.0,
            plain(RED).grimy(0.5).rusty(0.4),
        )
        .cylinder([0.0, -5.2, 5.0], 1, 3.6, 1.0, IRONWORK)
        .cylinder([0.0, 4.2, 5.0], 1, 3.6, 1.0, IRONWORK);
    let log = Model::new().cylinder([0.0, -7.0, 1.4], 1, 1.4, 14.0, LOG);
    vec![
        ([-13.0, -17.0], cabin([5.0, 6.0], 6.5, true)),
        ([5.0, -21.0], cabin([5.0, 7.0], 7.0, false)),
        ([21.0, -14.0], cabin([4.5, 5.0], 6.0, true)),
        ([2.0, -9.0], drum),
        ([-16.0, -6.0], log),
    ]
}

fn sawmill() -> Pieces {
    let shed = Model::new()
        .gabled([8.0, 9.0], 10.0, TIMBER, (OLD_ROOF, 7.0))
        .cuboid([8.0, -6.0, 0.0], [8.3, 5.0, 7.0], RED_LIGHT);
    let blade = plain(PALE).grimy(0.3).rusty(0.3);
    let saw = Model::new()
        .cuboid([-6.0, -2.0, 0.0], [6.0, 2.0, 3.0], TIMBER)
        .cylinder([0.0, -0.5, 4.0], 1, 5.0, 1.0, blade);
    vec![([6.0, -8.0], shed), ([-14.0, 5.0], saw)]
}

/// Two barges that the ice holds, behind a wall of blocks, with a small light on its end.
fn breakwater() -> Pieces {
    let hull = |paint: Material, turn: f32| {
        let mut model = Model::new();
        model = slab(model, [-9.0, -4.0, -2.0], [9.0, 4.0, 3.4], turn, paint);
        model = slab(model, [-8.0, -3.0, 3.4], [4.0, 3.0, 4.2], turn, COVER);
        slab(model, [5.0, -2.4, 3.4], [8.0, 2.4, 8.0], turn, WHITE)
    };
    let block = |index: i32| {
        let shift = noise(index, 4) * 1.4;
        let top = 3.0 + noise(index, 9) * 2.0;
        Model::new().block(
            [-2.6, -2.6 + shift, -2.0],
            [2.6, 2.6 + shift, top],
            CONCRETE,
        )
    };
    let light = Model::new()
        .cylinder([0.0; 3], 2, 2.4, 9.0, plain(PALE).grimy(0.5).snowed(0.2))
        .cylinder([0.0, 0.0, 3.0], 2, 2.6, 2.6, SIGNAL_RED)
        .cylinder([0.0, 0.0, 9.0], 2, 1.6, 2.6, RED_LIGHT)
        .cylinder([0.0, 0.0, 11.6], 2, 2.4, 1.0, IRONWORK);
    let mut pieces = vec![
        ([0.0, -9.0], hull(RUSTY, -0.5)),
        ([19.0, -13.0], hull(TEALS, -0.95)),
    ];
    pieces.extend((0..5).map(|index| {
        let along = index as f32;
        (
            [-19.0 + along * 7.5, -19.0 + (along - 2.0).abs() * 0.8],
            block(index),
        )
    }));
    pieces.push(([36.0, -5.0], light));
    pieces
}

fn halt() -> Pieces {
    let mut platform = Model::new()
        .cuboid([-3.0, -9.0, -1.0], [3.0, 9.0, 1.6], CONCRETE)
        .cuboid([-3.0, -8.0, 8.0], [3.5, 8.0, 9.2], COVER)
        .cuboid([1.0, -2.0, 6.0], [1.3, 2.0, 7.6], WARM);
    for y in [-7.0, 0.0, 7.0] {
        platform = platform.cylinder([0.0, y, 1.0], 2, 0.5, 7.0, IRONWORK);
    }
    let shed = Model::new().gabled([4.0, 4.5], 5.5, TIMBER, (OLD_ROOF, 3.5));
    let coal = Model::new().ellipsoid([0.0; 3], [5.0, 5.0, 5.0], DARK.grimy(0.4).snowed(0.25));
    vec![
        ([6.0, -10.0], platform),
        ([-9.0, -17.0], shed),
        ([-12.0, -8.0], coal),
    ]
}

fn yard() -> Pieces {
    let truck = |paint| {
        Model::new()
            .cuboid([-2.0, -4.0, 0.0], [2.0, 4.0, 3.0], paint)
            .cuboid([-2.0, 1.0, 3.0], [2.0, 4.0, 5.5], paint)
    };
    let crane = Model::new()
        .cylinder([0.0; 3], 2, 1.6, 20.0, IRONWORK)
        .capsule([0.0, 0.0, 20.0], [-8.0, 8.0, 24.0], 1.0, YELLOW)
        .capsule([-8.0, 8.0, 24.0], [-8.0, 8.0, 14.0], 0.4, IRONWORK)
        .capsule([0.0, 0.0, 20.0], [5.0, -5.0, 22.0], 1.0, YELLOW);
    vec![
        ([-12.0, -16.0], truck(YELLOW)),
        ([-3.0, -13.0], truck(TEALS)),
        ([5.0, -18.0], truck(RUSTY)),
        ([13.0, -21.0], crane),
    ]
}

fn cold_store() -> Model {
    Model::new()
        .block([-7.0, -9.0, -2.0], [7.0, 9.0, 13.0], PANELS)
        .cuboid(
            [7.0, -5.0, 1.0],
            [7.3, 1.0, 8.0],
            textured(HULL, Texture::Folds(1.6)),
        )
        .cylinder([-1.0, -3.0, 14.0], 2, 3.0, 3.0, IRONWORK)
        .cuboid([7.0, 4.0, 8.0], [7.4, 6.0, 10.0], COLD)
}

fn signal_box() -> Pieces {
    let cabin = Model::new()
        .cuboid([-4.0, -5.0, -1.0], [4.0, 5.0, 11.0], BRICKS)
        .cuboid([-5.0, -6.0, 11.0], [5.0, 6.0, 17.0], WHITE)
        .cuboid([5.0, -5.0, 12.4], [5.3, 5.0, 15.4], PANE)
        .cuboid([-6.0, -7.0, 17.0], [6.0, 7.0, 18.6], COVER);
    let semaphore = || {
        mast(22.0)
            .cuboid([-1.6, -1.6, 15.0], [1.6, 1.6, 22.0], IRONWORK)
            .cuboid([1.6, -5.0, 19.0], [2.0, 1.0, 21.0], SIGNAL_RED)
    };
    vec![
        ([4.0, -15.0], cabin),
        ([-16.0, -10.0], semaphore()),
        ([24.0, -12.0], semaphore()),
    ]
}

fn pit() -> Model {
    let rock = textured(STONE, Texture::Creased).grimy(1.0).snowed(0.3);
    Model::new()
        .cuboid([-9.0, -9.0, -3.0], [7.0, 9.0, 13.0], rock)
        .cuboid([7.0, -5.0, -2.0], [7.4, 5.0, 9.0], DARK)
        .cuboid([7.0, -6.4, -2.0], [8.4, -5.0, 10.0], LOGS)
        .cuboid([7.0, 5.0, -2.0], [8.4, 6.4, 10.0], LOGS)
        .cuboid([7.0, -6.4, 9.0], [8.6, 6.4, 11.0], LOGS)
        .cuboid([7.5, -0.8, 6.6], [8.0, 0.8, 8.0], WARM)
        .capsule([-4.0, -4.0, 13.0], [-1.0, -1.5, 30.0], 0.8, IRONWORK)
        .capsule([-4.0, 4.0, 13.0], [-1.0, 1.5, 30.0], 0.8, IRONWORK)
        .cylinder([-1.6, -1.0, 30.0], 0, 4.0, 2.0, IRONWORK)
}

fn foundry() -> Model {
    let stack = plain(IRON).rusty(0.6).grimy(0.5);
    Model::new()
        .cuboid([-7.0, -9.0, -2.0], [6.0, 8.0, 11.0], BRICKS.grimy(1.0))
        .cuboid(
            [-7.5, -9.5, 11.0],
            [6.5, 8.5, 12.2],
            plain(RUST).snowed(0.6),
        )
        .cuboid([6.0, -4.0, 0.0], [6.3, 3.0, 8.0], RED_LIGHT)
        .cylinder([-3.0, -5.0, 12.0], 2, 2.4, 15.0, stack)
        .cylinder([-3.0, 2.0, 12.0], 2, 2.4, 11.0, stack)
}

/// The roof of a station and its clock stand out of the black water, and a red pump beside them.
fn flooded() -> Pieces {
    let mut roof = Model::new()
        .cuboid([-3.5, -11.0, 5.5], [3.5, 11.0, 6.6], IRONWORK)
        .cuboid([-3.8, -11.3, 6.6], [3.8, 11.3, 7.8], COVER);
    for y in [-9.0, 0.0, 9.0] {
        roof = roof.cylinder([0.0, y, -2.0], 2, 0.7, 8.0, IRONWORK);
    }
    let hall = Model::new()
        .block([-5.0, -6.0, -2.0], [5.0, 6.0, 7.0], BRICKS)
        .windows(5.0, -4.6, 4.0, 3.4, 2.4, PANE)
        .cuboid([-3.0, -2.6, 8.0], [2.2, 2.6, 17.0], BRICKS)
        .cylinder([2.2, 0.0, 13.6], 0, 2.0, 0.4, COLD)
        .cuboid([-3.6, -3.2, 17.0], [2.8, 3.2, 18.4], COVER);
    let pump = Model::new()
        .cylinder([0.0, 0.0, -1.0], 2, 3.0, 5.0, SIGNAL_RED)
        .cylinder([0.0, 0.0, 4.0], 2, 1.0, 6.0, IRONWORK)
        .cuboid([-1.0, -1.0, 10.0], [1.0, 1.0, 12.0], RED_LIGHT)
        .capsule([0.0, 0.0, 2.0], [-6.0, 6.0, 1.0], 1.0, IRONWORK);
    vec![
        ([14.0, -14.0], hall),
        ([-4.0, -11.0], roof),
        ([26.0, -5.0], pump),
    ]
}

fn boulevard() -> Model {
    let mut shops = Model::new().block([-4.0, -10.0, -1.0], [4.0, 10.0, 8.0], BRICKS);
    for (index, paint) in [RED, TEAL, OCHRE, RED, TEAL].into_iter().enumerate() {
        let y = -9.6 + index as f32 * 4.0;
        let awning = plain(paint).grimy(0.5).snowed(0.2);
        shops = shops
            .cuboid([4.0, y, 1.5], [4.3, y + 3.0, 5.0], WARM)
            .cuboid([4.0, y - 0.3, 5.0], [6.5, y + 3.3, 5.8], awning);
    }
    shops
}

/// Homes on top of each other. Behind most of the windows nobody is left.
fn tower(half: [f32; 2], high: f32, wall: Material, seed: i32) -> Model {
    let [a, b] = half;
    let mut model = Model::new()
        .cuboid([-a, -b, -3.0], [a, b, high], wall)
        .cuboid(
            [-a - 0.5, -b - 0.5, high],
            [a + 0.5, b + 0.5, high + 1.5],
            COVER,
        )
        .cuboid(
            [-a + 1.0, -b + 1.0, high + 1.5],
            [-a + 4.0, -b + 4.0, high + 5.0],
            IRONWORK,
        );
    let floors = ((high - 6.0) / 4.0) as i32;
    for floor in 0..=floors {
        let up = 4.0 + floor as f32 * 4.0;
        for (side, reach) in [(0, b), (1, a)] {
            let count = ((reach * 2.0 - 2.2) / 2.8).ceil() as i32;
            for index in 0..count {
                let from = -reach + 1.2 + index as f32 * 2.8;
                let is_home = noise(seed * 31 + floor * 7 + side, index * 5 + seed) > 0.70;
                let light = if is_home { WARM } else { PANE };
                model = match side {
                    0 => model.cuboid([a, from, up], [a + 0.25, from + 1.5, up + 2.0], light),
                    _ => model.cuboid([from, b, up], [from + 1.5, b + 0.25, up + 2.0], light),
                };
            }
        }
    }
    model
}

fn parking() -> Model {
    let mut model = Model::new();
    for level in 0..3 {
        let up = level as f32 * 4.0;
        let floor = CONCRETE.snowed(if level < 2 { 0.2 } else { 0.8 });
        model = model.cuboid([-7.0, -8.0, up - 1.0], [7.0, 8.0, up + 0.6], floor);
        if level < 2 {
            for (x, y) in [-6.5, 5.5]
                .into_iter()
                .flat_map(|x| [-7.5, 0.0, 6.5].map(|y| (x, y)))
            {
                model = model.cuboid([x, y, up], [x + 1.0, y + 1.0, up + 3.0], CONCRETE);
            }
        }
    }
    model
        .cuboid([-3.0, -6.0, 8.6], [0.0, -1.0, 11.0], YELLOW)
        .cuboid([2.0, 1.0, 8.6], [5.0, 6.0, 11.0], TEALS)
}

fn skyline() -> Model {
    let wall = textured(HULL, Texture::Plates(6.0, 5.0))
        .grimy(0.6)
        .snowed(0.1);
    let mut model = Model::new()
        .cuboid([-6.0, -6.0, -3.0], [6.0, 6.0, 52.0], wall)
        .cuboid([-6.5, -6.5, 51.0], [6.5, 6.5, 52.5], COVER)
        .cuboid([-4.0, -4.0, 52.0], [4.0, 4.0, 59.0], wall)
        .cylinder([0.0, 0.0, 59.0], 2, 0.6, 12.0, IRONWORK)
        .cuboid([-1.0, -1.0, 70.0], [1.0, 1.0, 72.0], RED_LIGHT);
    for floor in 0..12 {
        let up = 5.0 + floor as f32 * 4.0;
        model = model.cuboid([6.0, -4.0, up], [6.3, 4.0, up + 1.6], RED_LIGHT);
    }
    model
}

fn post() -> Pieces {
    let vane = mast(27.0)
        .capsule([-4.0, 0.0, 25.0], [4.0, 0.0, 25.0], 0.5, IRONWORK)
        .capsule([0.0, -4.0, 22.0], [0.0, 4.0, 22.0], 0.5, IRONWORK)
        .cuboid([-4.8, -0.8, 24.4], [-3.4, 0.8, 26.0], SIGNAL_RED);
    vec![
        ([-9.0, -15.0], house([4.0, 5.0], 5.0, TEALS, true)),
        ([11.0, -13.0], house([4.0, 5.0], 5.0, TEALS, false)),
        ([1.0, -22.0], vane),
    ]
}

fn express() -> Pieces {
    let coach = |paint: Material, turn: f32| {
        let mut model = Model::new();
        model = slab(model, [-7.4, -3.0, 0.0], [7.4, 3.0, 7.4], turn, paint);
        model = slab(model, [-7.0, -2.4, 7.4], [7.0, 2.4, 8.6], turn, COVER);
        for window in [-5.0, -1.6, 1.8, 4.8] {
            let (from, to) = ([window, -3.15, 3.8], [window + 1.9, 3.15, 5.8]);
            model = slab(model, from, to, turn, PANE);
        }
        model
    };
    let green = textured(GREEN, Texture::Plates(6.0, 5.0))
        .grimy(0.8)
        .rusty(0.5)
        .snowed(0.4);
    vec![
        ([-24.0, -13.0], coach(green, -0.785)),
        ([-1.0, -14.5], coach(green.rusty(0.7).snowed(0.55), -0.835)),
        ([22.0, -13.0], coach(RUSTY, -0.625)),
    ]
}

fn camp() -> Pieces {
    let mut watch = Model::new()
        .block([-4.0, -4.0, 24.0], [4.0, 4.0, 30.0], LOGS)
        .cuboid([4.0, -1.6, 25.4], [5.0, 1.6, 28.6], WARM);
    for (x, y) in [(-4.0, -4.0), (4.0, -4.0), (4.0, 4.0), (-4.0, 4.0)] {
        watch = watch.capsule([x, y, 0.0], [x * 0.6, y * 0.6, 24.0], 0.7, TIMBER);
    }
    let hut = || house([3.4, 6.0], 4.0, TIMBER, false);
    vec![
        ([4.0, -18.0], watch),
        ([-18.0, -12.0], hut()),
        ([24.0, -12.0], hut()),
    ]
}

fn observatory() -> Pieces {
    let brass = plain(BRASS).grimy(0.5).rusty(0.2);
    let dome = Model::new()
        .cylinder([0.0, 0.0, -1.0], 2, 8.0, 9.0, WHITE)
        .ellipsoid([0.0, 0.0, 8.0], [8.0, 8.0, 8.0], brass)
        .cuboid([-1.4, -1.4, 9.0], [9.4, 1.4, 17.0], DARK)
        .capsule(
            [2.0, 0.0, 12.0],
            [11.0, 0.0, 20.0],
            1.5,
            plain(BRASS).grimy(0.3),
        )
        .cuboid([8.1, -2.0, 1.0], [8.5, 2.0, 5.0], RED_LIGHT);
    let vane = mast(19.0)
        .capsule([-3.0, 3.0, 19.0], [3.0, -3.0, 19.0], 0.5, IRONWORK)
        .capsule([-3.0, -3.0, 17.0], [3.0, 3.0, 17.0], 0.5, IRONWORK);
    vec![([4.0, -13.0], dome), ([-17.0, -10.0], vane)]
}

fn caravan() -> Pieces {
    let sledge = |load: Material| {
        Model::new()
            .cuboid([1.5, -4.0, 0.0], [2.2, 4.0, 0.9], TIMBER)
            .block([-2.0, -3.0, 1.2], [2.0, 3.0, 4.6], load)
    };
    let mut pieces: Pieces = [
        RUSTY,
        YELLOW,
        plain(PALE).snowed(0.3),
        plain(GREEN).snowed(0.3),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, load)| {
        let along = index as f32;
        ([-14.0 + along * 11.0, -9.0 - along * 1.6], sledge(load))
    })
    .collect();
    let flag = Model::new()
        .cylinder([0.0; 3], 2, 0.5, 13.0, TIMBER)
        .cuboid([0.0, 0.0, 9.0], [0.6, 5.0, 12.5], SIGNAL_RED);
    pieces.push(([-24.0, -5.0], flag));
    pieces
}

fn drill_camp() -> Pieces {
    let corners = [(-6.0, -6.0), (6.0, -6.0), (6.0, 6.0), (-6.0, 6.0)];
    let steel = YELLOW.snowed(0.1);
    let mut rig = Model::new()
        .capsule([0.0; 3], [0.0, 0.0, 34.0], 0.7, IRONWORK)
        .cuboid([-1.0, -1.0, 36.0], [1.0, 1.0, 38.5], WARM);
    for (x, y) in corners {
        rig = rig.capsule([x, y, 0.0], [x * 0.15, y * 0.15, 36.0], 0.8, steel);
    }
    for up in [9.0, 18.0, 26.0] {
        let share = 1.0 - up / 36.0 * 0.85;
        for index in 0..4 {
            let [(ax, ay), (bx, by)] = [corners[index], corners[(index + 1) % 4]];
            let (from, to) = ([ax * share, ay * share, up], [bx * share, by * share, up]);
            rig = rig.capsule(from, to, 0.55, steel);
        }
    }
    let hut = || {
        Model::new()
            .cylinder(
                [0.0, -5.0, 0.0],
                1,
                4.0,
                10.0,
                plain(RED).grimy(0.5).snowed(0.5),
            )
            .cuboid([3.2, -1.0, 1.0], [4.2, 1.0, 4.0], WARM)
    };
    vec![
        ([0.0, -13.0], rig),
        ([-18.0, -6.0], hut()),
        ([-12.0, -15.0], hut()),
        ([17.0, -9.0], hut()),
    ]
}

/// A piece of ice that stands upright and ends in a point.
fn needle(half: f32, high: f32, leans: f32) -> Model {
    let cuts: [Cut; 3] = [
        cut([1.0, 0.2, 0.36], [half * 0.2, 0.0, high]),
        cut([0.2, 1.0, 0.33], [0.0, half * 0.2, high]),
        cut([-1.0, 0.3, 0.3 + leans * 0.2], [-half * 0.4, 0.0, high]),
    ];
    Model::new().carved([-half, -half, -2.0], [half, half, high], &cuts, CLEAR_ICE)
}

fn laboratory() -> Model {
    Model::new()
        .block([-6.0, -10.0, -1.0], [6.0, 10.0, 8.0], WHITE)
        .cuboid([6.0, -9.0, 3.4], [6.3, 9.0, 5.4], COLD)
        .block([-8.0, -4.0, -1.0], [2.0, 4.0, 13.0], WHITE)
}

fn dish(radius: f32) -> Model {
    let way = Vec3::new(0.75, 0.1, 0.65).normalize();
    let middle = Vec3::Z * 11.0;
    let bowl = plain(PALE).grimy(0.3);
    let model = Model::new().cylinder([0.0; 3], 2, 1.2, 9.0, CONCRETE);
    // Rings of a shallow bowl that opens towards the same spot in the sky.
    let model = (0..5).fold(model, |model, ring| {
        let share = 1.0 - ring as f32 * 0.17;
        let deep = middle - way * (ring as f32 * 0.7);
        let half = radius * share;
        model.ellipsoid(deep, [half * 0.72, half, half * 0.9], bowl)
    });
    model
        .capsule(middle, middle + way * radius * 1.3, 0.45, IRONWORK)
        .ellipsoid(middle + way * radius * 1.4, [1.0; 3], COLD)
}

fn ward() -> Model {
    let mut model = Model::new();
    for from in [-7.0, 1.0] {
        model = model
            .block([from, -9.0, -1.0], [from + 5.0, 9.0, 6.0], WHITE)
            .windows(from + 5.0, -7.6, 6.0, 4.2, 2.0, COLD);
    }
    model.cuboid([-7.0, -1.5, -1.0], [6.0, 1.5, 4.5], WHITE)
}

fn vault() -> Model {
    let mut model = Model::new()
        .cylinder([0.0, 0.0, -1.0], 2, 9.0, 6.0, CONCRETE)
        .ellipsoid([0.0, 0.0, 5.0], [8.6, 8.6, 7.0], WHITE)
        .cuboid([7.0, -2.5, 0.0], [9.6, 2.5, 6.0], IRONWORK)
        .cuboid([9.6, -1.6, 0.0], [9.9, 1.6, 5.0], RED_LIGHT);
    for index in 0..8 {
        let way = Vec2::from_angle(index as f32 * std::f32::consts::FRAC_PI_4) * 9.5;
        model = model.cylinder([way.x, way.y, -1.0], 2, 1.0, 9.0, IRONWORK);
    }
    model
}

fn cooling_tower(radius: f32, high: f32) -> Model {
    let waist = radius * 0.6;
    let at = |up: f32| {
        let away = (high * 0.76 - up) * (0.8 * radius / (high * 0.76));
        (waist * waist + away * away).sqrt()
    };
    let foot = 8.0;
    let rings: Vec<[f32; 3]> = (0..=16)
        .map(|step| {
            let up = foot + (high - foot) * step as f32 / 16.0;
            [at(up), at(up), up]
        })
        .collect();
    let mut model = Model::new()
        .cylinder([0.0; 3], 2, radius * 1.14, 2.0, CONCRETE.snowed(0.9))
        .cylinder([0.0; 3], 2, radius * 0.86, foot, DARK)
        .turned([0.0; 3], &rings, COOLING)
        .cylinder(
            [0.0, 0.0, high],
            2,
            at(high) + 1.0,
            2.5,
            CONCRETE.snowed(0.7),
        )
        .cylinder([0.0, 0.0, high + 2.5], 2, at(high) - 1.6, 0.3, BLUE_LIGHT);
    for index in 0..44 {
        let turn = |step: f32| Vec2::from_angle(step / 22.0 * std::f32::consts::TAU);
        let low = turn((index / 2 + index % 2) as f32) * radius * 1.06;
        let top = turn((index / 2) as f32 + 0.5) * at(foot);
        model = model.capsule(low.extend(1.0), top.extend(foot), 0.7, CONCRETE);
    }
    model
}

/// The nuclear facility, counted from the gate, and what the one who has built all this has left lying
/// beside it.
fn plant() -> Pieces {
    let wall = textured(PANEL, Texture::Plates(9.0, 14.0))
        .grimy(1.0)
        .rusty(0.1)
        .snowed(0.15);
    let mut hall = Model::new()
        .cuboid([-13.0, -16.0, -2.0], [-8.0, 12.0, 30.0], wall)
        .cuboid([8.0, -16.0, -2.0], [15.0, 12.0, 30.0], wall)
        .cuboid([-13.0, -16.0, 25.0], [15.0, 12.0, 46.0], wall)
        .cuboid([-13.0, -16.0, -2.0], [15.0, -6.0, 46.0], wall)
        .cuboid([-8.0, -6.0, -1.0], [8.0, -5.0, 25.0], BLUE_LIGHT)
        .cuboid([-13.6, -16.6, 46.0], [15.6, 12.6, 48.0], COVER)
        .block([-9.0, -12.0, 48.0], [9.0, 6.0, 54.0], wall)
        .cuboid([-9.0, 12.0, 25.0], [9.4, 13.4, 27.5], YELLOW)
        .cylinder([5.0, -8.0, 54.0], 2, 3.2, 3.0, CONCRETE)
        .cuboid([4.0, -9.0, 88.0], [6.0, -7.0, 90.0], RED_LIGHT);
    for x in [-13.0, -9.6, 8.4, 13.6] {
        hall = hall.cuboid([x, 12.0, -2.0], [x + 1.4, 13.6, 46.0], CONCRETE);
    }
    for x in [-6.0, -1.2, 3.6] {
        hall = hall.cuboid([x, 12.0, 32.0], [x + 2.4, 12.3, 43.0], BLUE_LIGHT);
    }
    for y in [-13.0, -8.0, -3.0, 2.0, 7.0] {
        hall = hall.cuboid([15.0, y, 8.0], [15.3, y + 2.6, 40.0], BLUE_LIGHT);
        for bar in 0..7 {
            let up = 12.0 + bar as f32 * 4.0;
            hall = hall.cuboid([15.3, y, up], [15.7, y + 2.6, up + 0.8], IRONWORK);
        }
    }
    for ring in 0..9 {
        let up = 54.0 + ring as f32 * 4.0;
        let paint = if ring / 2 % 2 == 0 { PALE } else { RED };
        let paint = plain(paint).grimy(0.6);
        hall = hall.cylinder([5.0, -8.0, up], 2, 2.8 - ring as f32 * 0.08, 4.0, paint);
    }
    let lagging = textured(LAGGING, Texture::Planks(1, 6.0))
        .grimy(0.7)
        .snowed(0.35);
    let mut pipes = Model::new();
    for x in [-20.0, -16.0] {
        pipes = pipes.cylinder([x, -12.0, 7.0], 1, 1.7, 34.0, lagging);
    }
    for y in [-8.0, 4.0, 16.0] {
        pipes = pipes.cuboid([-21.0, y, 0.0], [-14.6, y + 1.5, 6.0], CONCRETE);
    }
    let tank = Model::new()
        .cylinder([0.0, 0.0, -1.0], 2, 8.0, 11.0, TEALS)
        .cylinder([0.0, 0.0, 10.0], 2, 8.4, 1.0, COVER);
    let pier = || {
        Model::new()
            .cuboid([-2.0, -2.0, -30.0], [2.0, 2.0, 15.0], CONCRETE)
            .cuboid([-2.4, -2.4, 15.0], [2.4, 2.4, 16.4], COVER)
            .cuboid([-1.0, -1.0, 16.4], [1.0, 1.0, 18.6], RED_LIGHT)
    };
    let enamel = plain(RED).grimy(0.3);
    let mut mug = Model::new()
        .cylinder([0.0; 3], 2, 7.2, 15.0, enamel)
        .cylinder([0.0, 0.0, 15.0], 2, 7.5, 0.8, plain(PALE).grimy(0.2))
        .cylinder([0.0, 0.0, 15.6], 2, 6.3, 0.3, DARK);
    for index in 0..9 {
        let at = |step: i32| {
            let way = Vec2::from_angle(-1.3 + step as f32 * 0.3) * 4.5;
            [7.0 + way.x, -3.0, 8.0 + way.y]
        };
        mug = mug.capsule(at(index), at(index + 1), 1.0, enamel);
    }
    let paint_pot = Model::new()
        .cylinder([0.0; 3], 2, 4.0, 6.0, plain(PALE).grimy(0.6).rusty(0.3))
        .cylinder([0.0, 0.0, 6.0], 2, 3.3, 0.4, plain(GREEN).grimy(0.3))
        .capsule(
            [0.0, 0.0, 6.0],
            [7.0, -9.0, 17.0],
            0.8,
            plain(WOOD).grimy(0.3),
        );
    vec![
        ([44.0, -49.0], cooling_tower(25.0, 92.0)),
        ([-6.0, -61.0], cooling_tower(18.0, 66.0)),
        ([24.0, -12.0], hall),
        ([58.0, -1.0], pipes),
        ([50.0, 35.0], tank),
        ([-75.0, -10.0], pier()),
        ([-75.0, 3.0], pier()),
        ([60.0, 75.0], mug),
        ([26.0, 80.0], paint_pot),
    ]
}

fn fir(high: f32, radius: f32, kind: usize) -> Model {
    let needles = [
        plain(NEEDLES).grimy(0.9).snowed(0.18),
        plain(GREEN).grimy(1.0).snowed(0.12),
        plain(NEEDLES).grimy(0.8).snowed(0.5),
    ][kind % 3];
    let tiers = if high > 11.0 { 3 } else { 2 };
    let mut model = Model::new().cylinder([0.0, 0.0, -1.0], 2, 0.7, 3.0, TIMBER);
    for tier in 0..tiers {
        let share = tier as f32 / tiers as f32;
        let up = 1.5 + (high - 2.0) * share * 0.85;
        let wide = radius * (1.0 - share * 0.72);
        let tip = if tier + 1 < tiers { 0.62 } else { 1.0 };
        let rings = [[wide, wide, up], [0.05, 0.05, up + (high - up) * tip]];
        model = model.turned([0.0; 3], &rings, needles);
    }
    let cap = [
        [radius * 0.34, radius * 0.34, high * 0.62],
        [0.05, 0.05, high + 0.4],
    ];
    match kind % 2 {
        0 => model.turned([-0.4, -0.4, 0.0], &cap, COVER.grimy(0.4)),
        _ => model,
    }
}

fn dead_tree(high: f32, seed: i32) -> Model {
    let bark = plain(DARK_WOOD).grimy(0.8).snowed(0.3);
    let model = Model::new().capsule([0.0; 3], [0.0, 0.0, high], 0.8, bark);
    (0..4).fold(model, |model, branch| {
        let up = high * (0.45 + branch as f32 * 0.165);
        let long = (high - up) * 0.5 + 2.0;
        let way = Vec2::from_angle(noise(seed, branch * 3) * std::f32::consts::TAU) * long;
        model.capsule([0.0, 0.0, up], way.extend(up + long * 0.6), 0.45, bark)
    })
}

fn chimney(high: f32) -> Model {
    let rings = (high / 2.0) as i32;
    let model = (0..rings).fold(Model::new(), |model, ring| {
        let up = ring as f32 * 2.0;
        let paint = if ring / 3 % 4 == 0 { PALE } else { BRICK };
        let paint = textured(paint, Texture::Bricks).grimy(0.7);
        model.cylinder([0.0, 0.0, up], 2, 2.2 - up / high * 0.8, 2.0, paint)
    });
    model.cylinder([0.0, 0.0, rings as f32 * 2.0], 2, 1.7, 1.2, IRONWORK)
}

/// A hall with a saw-tooth roof.
fn hall() -> Model {
    let mut model = Model::new().cuboid([-5.0, -8.0, -2.0], [5.0, 8.0, 8.0], BRICKS);
    for bay in 0..4 {
        let y = -8.0 + bay as f32 * 4.0;
        let slope = [cut([0.0, 1.0, 1.0], [0.0, y + 4.0, 8.0])];
        model = model
            .carved([-5.0, y, 8.0], [5.0, y + 4.0, 11.5], &slope, OLD_ROOF)
            .cuboid([5.0, y + 1.5, 2.4], [5.3, y + 3.2, 5.4], HOT);
    }
    model
}

fn low_house(high: f32, is_brick: bool) -> Model {
    let wall = if is_brick { BRICKS } else { SLABS };
    Model::new()
        .block([-4.0, -4.0, -2.0], [4.0, 4.0, high], wall)
        .cuboid([4.0, -2.0, high * 0.4], [4.3, 0.0, high * 0.4 + 2.0], WARM)
}

/// Chooses spots for what fills a land, and keeps the places, the bosses and the line free.
struct Filler {
    rng: fastrand::Rng,
    taken: Vec<(Vec2, f32)>,
}

impl Filler {
    fn new(land: Land) -> Self {
        let places = Stop::ALL.into_iter().filter(|stop| *stop != Stop::Station);
        let mut taken: Vec<(Vec2, f32)> = places
            .clone()
            .map(|stop| {
                let reach = match stop {
                    Stop::Lake | Stop::Breakwater | Stop::Flooded => 34.0,
                    _ => 25.0,
                };
                (
                    super::super::at(stop).as_vec2() + Vec2::new(3.0, -13.0),
                    reach,
                )
            })
            .collect();
        for there in places.filter_map(pieces::boss_at) {
            taken.extend([-14.0, -3.0, 12.0].map(|row| (there + Vec2::Y * row, 16.0)));
        }
        Self {
            rng: fastrand::Rng::with_seed(5 + land as u64),
            taken,
        }
    }

    fn between(&mut self, from: f32, to: f32) -> f32 {
        from + (to - from) * self.rng.f32()
    }

    /// Tries so many spots. Everything on them needs this much room.
    fn spread(
        &mut self,
        sheet: &mut Sheet,
        land: Land,
        tries: usize,
        room: f32,
        mut what: impl FnMut(&mut Self, &mut Sheet, Vec2),
    ) {
        let (column, is_in_front) = super::super::spot_of(land);
        let rows = if is_in_front {
            (194.0, 286.0)
        } else {
            (112.0, 204.0)
        };
        let (from, to) = (
            COLUMNS[column] as f32 - 14.0,
            COLUMNS[column + 1] as f32 + 14.0,
        );
        let mut mine: Vec<Vec2> = Vec::new();
        for _ in 0..tries {
            let at = Vec2::new(self.between(from, to), self.between(rows.0, rows.1));
            let is_on_the_table = (LEFT as f32 + 5.0..GAP[0] as f32 - 8.0).contains(&at.x)
                && (BACK as f32 + 4.0..FRONT as f32 - 5.0).contains(&at.y);
            let is_free = is_on_the_table
                && ground::land_at(at.x, at.y) == is_in(land)
                && sheet.ground.beside_track(at) > 9.0 + room * 0.6
                && self
                    .taken
                    .iter()
                    .all(|(there, reach)| far(*there, at) > reach + room * 0.5)
                && mine.iter().all(|there| far(*there, at) > room);
            if is_free {
                mine.push(at);
                what(self, sheet, at);
            }
        }
        // The next kind keeps off these.
        self.taken
            .extend(mine.into_iter().map(|at| (at, room * 0.5)));
    }
}

fn fill(sheet: &mut Sheet, land: Land) {
    let filler = &mut Filler::new(land);
    // There are many of them, and only a few that differ.
    let firs: Vec<Faces> = (0..9)
        .map(|kind| fir(9.0 + kind as f32 * 0.9, 3.4 + (kind % 3) as f32 * 0.2, kind).faces())
        .collect();
    let plant_firs = |filler: &mut Filler, sheet: &mut Sheet, tries, room| {
        filler.spread(sheet, land, tries, room, |filler, sheet, at| {
            let height = sheet.ground.height(at);
            let kind = filler.rng.usize(..firs.len());
            sheet.put(&firs[kind], at, height);
        });
    };
    let corner = COLUMNS[super::super::spot_of(land).0] as f32;
    let set = |filler: &mut Filler, sheet: &mut Sheet, x: f32, y: f32, model: &Model| {
        let at = Vec2::new(corner + x, y);
        sheet.stand(model, at);
        filler.taken.push((at, 10.0));
    };
    match land {
        Land::Woods => plant_firs(filler, sheet, 2600, 6.4),
        Land::Works => {
            for (x, y) in [(108.0, 209.0), (214.0, 207.0)] {
                set(filler, sheet, x, y, &hall());
            }
            for (x, y, high) in [
                (92.0, 211.0, 26.0),
                (124.0, 210.0, 31.0),
                (196.0, 210.0, 27.0),
                (62.0, 256.0, 30.0),
                (292.0, 236.0, 26.0),
            ] {
                set(filler, sheet, x, y, &chimney(high));
                let at = Vec2::new(corner + x, y);
                let top = at.y - sheet.ground.height(at) - high - 2.0;
                sheet.chimneys.push(Vec2::new(at.x, top));
            }
            filler.spread(sheet, land, 90, 20.0, |filler, sheet, at| {
                let paint = if filler.rng.f32() < 0.6 { COAL } else { RUST };
                let heap = plain(paint).grimy(0.5).snowed(0.3);
                sheet.stand(&Model::new().ellipsoid([0.0; 3], [4.0, 4.0, 3.4], heap), at);
            });
            plant_dead_trees(filler, sheet, land, 60, 14.0);
            plant_firs(filler, sheet, 60, 16.0);
        }
        Land::City => {
            for (index, (x, y, half, high, wall)) in [
                (30.0, 134.0, [5.0, 5.0], 24.0, SLABS),
                (50.0, 125.0, [5.0, 6.0], 36.0, PANELS),
                (76.0, 121.0, [5.0, 5.0], 28.0, SLABS),
                (100.0, 118.0, [5.0, 6.0], 40.0, PANELS),
                (166.0, 119.0, [5.0, 6.0], 34.0, SLABS),
                (186.0, 125.0, [5.0, 5.0], 22.0, PANELS),
                (208.0, 117.0, [5.0, 5.0], 38.0, PANELS),
                (16.0, 162.0, [4.0, 5.0], 17.0, BRICKS),
            ]
            .into_iter()
            .enumerate()
            {
                set(
                    filler,
                    sheet,
                    x,
                    y,
                    &tower(half, high, wall, index as i32 + 11),
                );
            }
            filler.spread(sheet, land, 90, 19.0, |filler, sheet, at| {
                let house = low_house(filler.between(6.0, 11.0), filler.rng.bool());
                sheet.stand(&house, at);
            });
            plant_firs(filler, sheet, 60, 16.0);
        }
        Land::Waste => {
            plant_dead_trees(filler, sheet, land, 160, 17.0);
            filler.spread(sheet, land, 60, 26.0, |_, sheet, at| {
                let box_ = Model::new().cuboid([-3.0, -3.0, -1.0], [3.0, 3.0, 3.0], RUSTY);
                sheet.stand(&box_, at);
            });
            plant_firs(filler, sheet, 40, 16.0);
        }
        Land::Ice => filler.spread(sheet, land, 130, 19.0, |filler, sheet, at| {
            let (half, high) = (filler.between(2.0, 3.4), filler.between(6.0, 14.0));
            sheet.stand(&needle(half, high, 0.0), at);
        }),
        Land::Institute => {
            filler.spread(sheet, land, 46, 25.0, |filler, sheet, at| {
                let high = filler.between(4.0, 7.0);
                let store = Model::new()
                    .block([-4.0, -6.0, -1.0], [4.0, 6.0, high], WHITE)
                    .cuboid([4.0, -4.0, high * 0.4], [4.3, 4.0, high * 0.4 + 1.4], COLD);
                sheet.stand(&store, at);
            });
            plant_firs(filler, sheet, 60, 15.0);
        }
    }
}

fn plant_dead_trees(filler: &mut Filler, sheet: &mut Sheet, land: Land, tries: usize, room: f32) {
    filler.spread(sheet, land, tries, room, |filler, sheet, at| {
        let tree = dead_tree(filler.between(8.0, 13.0), filler.rng.i32(0..1000));
        sheet.stand(&tree, at);
    });
}

pub(super) fn plan(later: &mut VecDeque<Job>) {
    for stop in Stop::ALL {
        let at = super::super::at(stop).as_vec2();
        for (aside, model) in model(stop) {
            later.push_back(Box::new(move |sheet| {
                let at = at + Vec2::from(aside);
                let faces = model.faces();
                let height = sheet.ground.height(at);
                sheet
                    .tops
                    .push((stop, (at.y - height) as i32 - faces.origin.y));
                sheet.put(&faces, at, height);
            }));
        }
    }
    for land in Land::ALL {
        later.push_back(Box::new(move |sheet| fill(sheet, land)));
    }
    // Poles along the line.
    later.push_back(Box::new(|sheet| {
        let filler = Filler::new(Land::Works);
        let pole = Model::new()
            .cylinder([0.0; 3], 2, 0.5, 11.0, TIMBER)
            .cuboid([-0.4, -3.0, 9.0], [0.4, 3.0, 9.8], TIMBER)
            .faces();
        for track in &LINE.tracks {
            for (at, along) in track.points.iter().skip(44).step_by(84) {
                let at = *at - Vec2::Y * 7.0;
                let is_free = filler
                    .taken
                    .iter()
                    .all(|(there, reach)| far(*there, at) > *reach);
                if along + 17.0 < track.length() && at.x < GAP[0] as f32 - 20.0 && is_free {
                    let height = sheet.ground.height(at);
                    sheet.put(&pole, at, height);
                }
            }
        }
    }));
}
