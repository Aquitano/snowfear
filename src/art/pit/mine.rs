//! The coal cart of the pit in all its states, and what stands and lies around its rails.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, TAU};

use bevy::prelude::*;

use super::{STEEL, TIMBER, small_lamp};
use crate::art::{
    palette::*,
    raster::{Cut, Material, Model, Texture, cut, plain, textured},
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Mine {
    /// Full, on its wheels. 0 runs up the gallery, 4 down towards the train, and the others lie between.
    Cart(u8),
    /// On its way over, 0 to 4.
    Tumbling(u8),
    Wreck,
    /// Upright, after it has been tipped out.
    Empty,
    /// Went over long ago.
    OldWreck,
    BrokenBoards,
    /// Flat on the ground.
    FallenBoards,
    SpiltCoal,
    /// A piece of a board, turned four ways, and then the same in red. Every second one lies flat.
    Splinter(u8),
    /// Bare steel on top of the rails: along x, along y, out of the gallery, and out of the mouth.
    Gleam(u8),
    Hoist,
    ToolRack,
    Lantern {
        lit: bool,
    },
    SpareRails,
    Pipe,
    /// Bends out of the wall and ends.
    Nozzle,
}

/// Steps from one direction of the cart to the next one in a bend.
pub const TURNS: u8 = 4;
pub const TUMBLES: u8 = 5;
pub const SPLINTERS: u8 = 8;

impl Mine {
    pub fn all() -> impl Iterator<Item = Self> {
        let single = [
            Self::Wreck,
            Self::Empty,
            Self::OldWreck,
            Self::BrokenBoards,
            Self::FallenBoards,
            Self::SpiltCoal,
            Self::Hoist,
            Self::ToolRack,
            Self::Lantern { lit: false },
            Self::Lantern { lit: true },
            Self::SpareRails,
            Self::Pipe,
            Self::Nozzle,
        ];
        (0..=TURNS)
            .map(Self::Cart)
            .chain((0..TUMBLES).map(Self::Tumbling))
            .chain((0..SPLINTERS).map(Self::Splinter))
            .chain((0..4).map(Self::Gleam))
            .chain(single)
    }

    pub fn model(self) -> Model {
        match self {
            Self::Cart(turn) => {
                let turn = Quat::from_rotation_z(-f32::from(turn) * FRAC_PI_8);
                cart(&Posed::on_the_floor(turn), Load::Full, true)
            }
            Self::Empty => cart(&Posed::on_the_floor(Quat::IDENTITY), Load::None, true),
            Self::Tumbling(step) => {
                let [down, over, around] = [
                    [-16.0, 6.0, -90.0],
                    [-34.0, 22.0, -92.0],
                    [-28.0, 52.0, -96.0],
                    [-12.0, 80.0, -100.0],
                    [4.0, 88.0, -99.0],
                ][step as usize];
                let load = if step < 2 { Load::Full } else { Load::Rest };
                cart(&Posed::thrown(down, over, around), load, true)
            }
            Self::Wreck => wreck(),
            Self::OldWreck => cart(&Posed::thrown(-4.0, 74.0, -84.0), Load::None, false),
            Self::BrokenBoards => broken_boards(),
            Self::FallenBoards => fallen_boards(),
            Self::SpiltCoal => spilt_coal(),
            Self::Splinter(kind) => splinter(kind),
            Self::Gleam(piece) => gleam(piece),
            Self::Hoist => hoist(),
            Self::ToolRack => tool_rack(),
            Self::Lantern { lit } => lantern(lit),
            Self::SpareRails => spare_rails(),
            Self::Pipe => {
                let pipe = Model::new().cylinder([-8.0, 0.0, HIGH_PIPE], 0, 2.0, 16.0, plain(HULL));
                pipe.cylinder([-2.0, 0.0, HIGH_PIPE], 0, 2.8, 3.0, plain(BRASS).grimy(0.7))
            }
            Self::Nozzle => nozzle(),
        }
    }
}

const HIGH_PIPE: f32 = 40.0;

/// Something that is not in line with the tiles.
struct Posed {
    turn: Quat,
    at: Vec3,
}

const HALF: [f32; 2] = [15.5, 9.5];
const TALL: f32 = 25.0;

impl Posed {
    fn on_the_floor(turn: Quat) -> Self {
        Self {
            turn,
            at: Vec3::ZERO,
        }
    }

    /// Turned around its middle by so many degrees: its nose down, over to the side and around. It lies on
    /// whichever corner is the lowest.
    fn thrown(down: f32, over: f32, around: f32) -> Self {
        let turn = Quat::from_rotation_y(over.to_radians())
            * Quat::from_rotation_x(down.to_radians())
            * Quat::from_rotation_z(around.to_radians());
        let middle = Vec3::Z * TALL / 2.0;
        let mut posed = Self {
            turn,
            at: Vec3::ZERO,
        };
        let [long, wide] = HALF;
        let corners = corners([-long, -wide, 0.0].into(), [long, wide, TALL].into());
        let lowest = corners.map(|at| (turn * (at - middle)).z);
        let lowest = lowest.into_iter().fold(f32::MAX, f32::min);
        posed.at = Vec3::Z * -lowest - turn * middle;
        posed
    }

    fn place(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.turn * Vec3::new(x, y, z) + self.at
    }

    fn block(
        &self,
        model: Model,
        min: [f32; 3],
        max: [f32; 3],
        cuts: &[(Vec3, Vec3)],
        material: Material,
    ) -> Model {
        let (low, high) = (Vec3::from(min), Vec3::from(max));
        let placed = corners(low, high).map(|at| self.turn * at + self.at);
        let from = placed.into_iter().fold(Vec3::MAX, Vec3::min);
        let to = placed.into_iter().fold(Vec3::MIN, Vec3::max);
        let turned = |normal: Vec3, through: Vec3| -> Cut {
            let through = self.turn * through + self.at;
            cut((self.turn * normal).into(), through.into())
        };
        let sides = Vec3::AXES
            .into_iter()
            .flat_map(|axis| [(axis, high), (-axis, low)]);
        let all: Vec<_> = sides
            .chain(cuts.iter().copied())
            .map(|(normal, through)| turned(normal, through))
            .collect();
        model.carved(from.into(), to.into(), &all, material)
    }

    fn wheel(&self, model: Model, x: f32, y: f32) -> Model {
        const RADIUS: f32 = 4.0;
        let middle = Vec3::new(x, y, RADIUS);
        let edges = [0, 1, 2, 3].map(|corner| {
            let turn = FRAC_PI_4 + corner as f32 * FRAC_PI_2;
            let way = Vec3::new(turn.cos(), 0.0, turn.sin());
            (way, middle + way * RADIUS)
        });
        self.block(
            model,
            [x - RADIUS, y - 1.0, 0.0],
            [x + RADIUS, y + 1.0, 2.0 * RADIUS],
            &edges,
            plain(IRON).rusty(0.5),
        )
    }
}

fn corners(min: Vec3, max: Vec3) -> [Vec3; 8] {
    std::array::from_fn(|index| {
        let of = |axis: usize| {
            if index >> axis & 1 == 0 {
                min[axis]
            } else {
                max[axis]
            }
        };
        Vec3::new(of(0), of(1), of(2))
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Load {
    Full,
    Rest,
    None,
}

/// It runs towards -x, with a lamp at its front. Without one it has stood there for a long time.
fn cart(posed: &Posed, load: Load, has_lamp: bool) -> Model {
    let snow = if has_lamp { 0.0 } else { 0.45 };
    let iron = plain(IRON).rusty(0.5).snowed(snow);
    let side = textured(IRON, Texture::Plates(9.0, 14.0))
        .grimy(0.8)
        .rusty(0.7)
        .snowed(snow);
    let mut model = Model::new();
    for (x, y) in [(-9.0, -6.5), (9.0, -6.5), (-9.0, 6.5), (9.0, 6.5)] {
        model = posed.wheel(model, x, y);
    }
    model = posed.block(
        model,
        [-14.0, -5.5, 5.0],
        [14.0, 5.5, 8.0],
        &[],
        plain(DARK_WOOD),
    );
    // Narrower at the bottom.
    let slopes = [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y].map(|way| {
        let reach = Vec3::new(15.0, 9.0, 0.0) * way.abs();
        let through = way * reach.element_sum() + Vec3::Z * 23.0;
        (way - Vec3::Z * 0.22, through)
    });
    model = posed.block(model, [-15.0, -9.0, 8.0], [15.0, 9.0, 23.0], &slopes, side);
    let [long, wide] = HALF;
    model = posed.block(model, [-long, -wide, 22.5], [long, wide, TALL], &[], iron);
    // It is dark in there.
    model = posed.block(
        model,
        [-13.5, -7.5, TALL - 0.5],
        [13.5, 7.5, TALL + 0.3],
        &[],
        plain(COAL).grimy(0.9),
    );
    let lumps: &[([f32; 3], [f32; 3])] = match load {
        Load::Full => &[
            ([-3.0, 0.0, 24.5], [9.0, 7.0, 5.5]),
            ([6.0, 1.5, 24.5], [7.0, 5.5, 4.5]),
            ([-7.0, -3.0, 27.5], [3.0, 3.0, 2.6]),
            ([1.0, 3.0, 28.5], [3.4, 3.0, 2.6]),
            ([8.0, -2.0, 27.5], [2.8, 2.8, 2.4]),
        ],
        Load::Rest => &[
            ([-6.0, 2.0, 24.5], [5.0, 5.0, 3.6]),
            ([5.0, 4.0, 24.5], [4.0, 4.0, 3.0]),
        ],
        Load::None => &[],
    };
    for (index, ([x, y, z], radii)) in lumps.iter().enumerate() {
        let coal = plain(COAL).grimy(0.2).stained_from(index as f32 * 9.0);
        model = model.ellipsoid(posed.place(*x, *y, *z), *radii, coal);
    }
    if has_lamp {
        let glass = textured(LAMPLIGHT, Texture::Glowing);
        model = posed.block(
            model,
            [-18.5, -2.4, 13.5],
            [-14.0, 2.4, 20.0],
            &[],
            plain(BRASS).grimy(0.3),
        );
        model = model.ellipsoid(posed.place(-18.5, 0.0, 16.8), [2.0; 3], glass);
    }
    let across = posed.turn * Vec3::X;
    let radii = Vec2::new(
        13.0 + 6.0 * across.x.abs(),
        13.0 + 6.0 * across.y.abs().min(1.0),
    );
    model.shadow([0.0, 0.0], radii.into()).outlined()
}

/// On its side against the wall of the bay, with its mouth to whoever comes in, and the rail it has torn up.
fn wreck() -> Model {
    let mut model = cart(&Posed::thrown(0.0, 66.0, -97.0), Load::Rest, true);
    let steel = plain(IRON).rusty(0.2).grimy(0.1);
    let bent = [
        [12.0, -14.0, 0.6],
        [12.0, -5.0, 2.5],
        [12.6, 1.0, 8.0],
        [14.6, 4.0, 15.5],
        [18.0, 4.5, 21.0],
    ];
    for pair in bent.windows(2) {
        model = model.capsule(pair[0], pair[1], 1.1, steel);
    }
    // A wheel of it lies apart.
    model
        .cylinder([13.0, 15.0, 0.0], 2, 4.2, 2.2, plain(IRON).rusty(0.6))
        .cylinder([13.0, 15.0, 2.2], 2, 1.4, 1.0, plain(BRASS).grimy(0.8))
}

/// What is left of the boards on both sides of the gap, with fresh wood where they have split.
fn broken_boards() -> Model {
    let fresh = plain(WOOD).grimy(0.0);
    let mut model = Model::new();
    for (side, high) in [(-1.0_f32, 27.0), (1.0, 17.0)] {
        let post = [side * 8.6, 0.0, 0.0];
        let (from, to) = (post[0] - 1.6, post[0] + 1.6);
        model = model.carved(
            [from, -2.0, 0.0],
            [to, 2.0, high],
            &[cut([side * -0.9, 0.2, 0.8], [post[0], 0.0, high - 2.0])],
            TIMBER,
        );
    }
    // Stumps, each of them torn off at another length.
    for (side, z, long, lean) in [
        (-1.0_f32, 4.0, 5.5, 0.5),
        (-1.0, 13.0, 3.6, -0.6),
        (-1.0, 21.0, 5.0, 0.7),
        (1.0, 4.0, 4.4, -0.5),
        (1.0, 11.0, 5.8, 0.6),
    ] {
        let (outer, inner) = (side * 10.0, side * (10.0 - long));
        let (from, to) = (outer.min(inner), outer.max(inner));
        let through = [inner + side * 0.8, 0.0, z + 2.0];
        let cuts = [cut([-side, 0.0, lean], through)];
        model = model
            .carved([from, 1.0, z], [to, 3.0, z + 4.0], &cuts, plain(OCHRE))
            .capsule(
                [inner + side, 2.0, z + 1.5],
                [inner - side * 1.6, 2.4, z + 2.4],
                0.6,
                fresh,
            );
    }
    model.outlined()
}

fn fallen_boards() -> Model {
    let mut model = Model::new();
    for (x, y, turn, long, ramp) in [
        (-9.0, 5.0, 0.4_f32, 8.0, OCHRE),
        (7.0, 9.0, -0.7, 9.0, OCHRE),
        (1.0, -9.0, 1.2, 6.0, RED),
        (-3.0, 14.0, 2.4, 7.0, RED),
        (10.0, -4.0, 2.0, 5.0, DARK_WOOD),
    ] {
        let posed = Posed {
            turn: Quat::from_rotation_z(turn),
            at: Vec3::new(x, y, 0.0),
        };
        let split = (Vec3::new(1.0, 0.7, 0.0), Vec3::new(long - 1.0, 0.0, 0.0));
        model = posed.block(
            model,
            [-long, -2.0, 0.0],
            [long, 2.0, 1.6],
            &[split],
            plain(ramp).grimy(0.4),
        );
    }
    // Splinters between them.
    for index in 0..14 {
        let turn = index as f32 * 2.4;
        let out = Vec2::from_angle(turn) * (4.0 + (index % 5) as f32 * 3.4);
        let half = Vec2::from_angle(turn * 1.7) * (1.0 + (index % 3) as f32 * 0.7);
        let (from, to) = (out - half, out + half);
        model = model.capsule(from.extend(0.5), to.extend(0.5), 0.5, plain(WOOD));
    }
    model
}

fn spilt_coal() -> Model {
    let mut model = Model::new();
    for index in 0..34 {
        let spread = index as f32 / 34.0;
        let out = Vec2::from_angle(index as f32 * 2.4) * Vec2::new(11.0, 14.0) * spread.sqrt();
        let size = 2.6 - 1.7 * spread + (index % 3) as f32 * 0.4;
        let coal = plain(COAL).grimy(0.1).stained_from(index as f32 * 5.0);
        let radii = [size, size, size * 0.8];
        model = model.ellipsoid([out.x, out.y, size * 0.4], radii, coal);
    }
    model
}

fn splinter(kind: u8) -> Model {
    let way = kind % 4;
    let posed = Posed {
        turn: Quat::from_rotation_z(f32::from(way) * 0.9)
            * Quat::from_rotation_y([0.0, 0.9, 0.0, -0.7][way as usize]),
        at: Vec3::Z * 2.0,
    };
    let split = (Vec3::new(1.0, 0.8, 0.0), Vec3::new(5.0, 0.0, 0.0));
    let board = plain(if kind >= 4 { RED } else { OCHRE }).grimy(0.2);
    posed
        .block(
            Model::new(),
            [-7.0, -1.8, -0.8],
            [7.0, 1.8, 0.8],
            &[split],
            board,
        )
        .outlined()
}

/// Half of the way between the two rails, as `stops::rails` paints them.
const GAUGE: f32 = 4.5;

fn gleam(piece: u8) -> Model {
    let bare = textured(COLD_LIGHT, Texture::Glowing);
    let mut model = Model::new();
    for side in [-GAUGE, GAUGE] {
        let points: Vec<Vec2> = match piece {
            0 => vec![Vec2::new(-8.0, side), Vec2::new(8.0, side)],
            1 => vec![Vec2::new(side, -8.0), Vec2::new(side, 8.0)],
            _ => {
                // Seen from the corner that the bend cuts off.
                let (middle, from) = match piece {
                    2 => (Vec2::splat(16.0), TAU * 0.5),
                    _ => (Vec2::splat(-16.0), 0.0),
                };
                let on_it = |step: i32| from + step as f32 * FRAC_PI_2 / 6.0;
                (0..=6)
                    .map(|step| middle + Vec2::from_angle(on_it(step)) * (16.0 + side))
                    .collect()
            }
        };
        for pair in points.windows(2) {
            model = model.capsule(pair[0].extend(0.4), pair[1].extend(0.4), 0.55, bare);
        }
    }
    model
}

fn chain(mut model: Model, from: Vec3, to: Vec3) -> Model {
    let links = ((from.distance(to) / 3.0) as usize).max(1);
    for link in 0..links {
        let [a, b] = [link, link + 1].map(|at| from.lerp(to, at as f32 / links as f32));
        let thick = if link % 2 == 0 { 0.9 } else { 0.5 };
        model = model.capsule(a, b, thick, plain(IRON).grimy(0.2));
    }
    model
}

/// A winch on a post, with the bucket in which they sent up what the carts did not take.
fn hoist() -> Model {
    let drum = plain(DARK_WOOD).grimy(0.5);
    let mut model = Model::new()
        .cuboid([-6.5, -7.0, 0.0], [6.5, 6.5, 3.0], TIMBER)
        .cuboid([-5.0, -6.0, 3.0], [-1.0, -2.0, 52.0], TIMBER)
        .cuboid(
            [-5.0, -5.5, 47.0],
            [11.0, -2.5, 51.0],
            TIMBER.stained_from(20.0),
        )
        .capsule([-2.0, -4.0, 34.0], [5.0, -4.0, 47.0], 1.4, TIMBER)
        .cylinder([-1.0, -4.0, 16.0], 0, 4.6, 8.0, drum)
        .cylinder([-1.0, -4.0, 16.0], 0, 5.8, 1.2, STEEL)
        .cylinder([6.0, -4.0, 16.0], 0, 5.8, 1.2, STEEL)
        .capsule([7.0, -4.0, 16.0], [9.0, -4.0, 16.0], 0.9, plain(IRON))
        .capsule([9.0, -4.0, 16.0], [9.0, 0.5, 20.0], 0.9, plain(IRON))
        .capsule([9.0, 0.5, 20.0], [12.0, 0.5, 20.0], 1.1, plain(RED))
        .cylinder([9.0, -4.8, 46.0], 1, 3.0, 2.0, STEEL);
    model = chain(
        model,
        Vec3::new(3.0, -0.6, 18.0),
        Vec3::new(6.5, -3.8, 47.0),
    );
    model = chain(
        model,
        Vec3::new(9.0, -1.5, 45.0),
        Vec3::new(9.0, -1.5, 27.0),
    );
    model
        .capsule([5.2, -1.5, 22.0], [9.0, -1.5, 27.0], 0.6, plain(IRON))
        .capsule([12.8, -1.5, 22.0], [9.0, -1.5, 27.0], 0.6, plain(IRON))
        .cylinder([9.0, -1.5, 11.0], 2, 4.6, 11.0, plain(IRON).rusty(0.8))
        .cylinder([9.0, -1.5, 20.0], 2, 5.1, 1.6, STEEL)
        .shadow([0.0, 0.0], [10.0, 9.0])
        .outlined()
}

/// Against the wall behind it: two picks, a shovel and what they wore on their heads.
fn tool_rack() -> Model {
    let shaft = plain(WOOD).grimy(0.4);
    let mut model = Model::new()
        .cuboid([-9.0, -2.0, 26.0], [9.0, 0.0, 30.0], TIMBER)
        .cuboid(
            [-9.0, -2.0, 6.0],
            [9.0, 0.0, 9.0],
            TIMBER.stained_from(12.0),
        )
        .cuboid([-9.0, -2.0, 0.0], [-7.0, 0.0, 36.0], TIMBER)
        .cuboid([7.0, -2.0, 0.0], [9.0, 0.0, 36.0], TIMBER);
    for x in [-4.6, 0.4] {
        model = model
            .capsule([x, 1.6, 1.0], [x, 0.8, 25.0], 0.9, shaft)
            .capsule([x - 3.6, 0.9, 22.6], [x, 0.9, 25.5], 0.9, STEEL)
            .capsule([x, 0.9, 25.5], [x + 3.6, 0.9, 22.6], 0.9, STEEL);
    }
    model
        .capsule([5.0, 1.0, 9.0], [5.0, 0.8, 28.0], 0.8, shaft)
        .cuboid([2.8, 0.4, 0.5], [7.2, 1.8, 9.5], STEEL)
        .ellipsoid([-3.5, -0.5, 32.0], [3.6, 3.4, 3.0], plain(OCHRE).grimy(0.6))
        .ellipsoid([4.0, -0.5, 32.0], [3.6, 3.4, 3.0], plain(RED).grimy(0.6))
        .shadow([0.0, 1.0], [10.0, 3.0])
        .outlined()
}

/// Hangs from a beam, so high that a full cart gets through under it.
fn lantern(is_lit: bool) -> Model {
    let model = chain(
        Model::new(),
        Vec3::new(0.0, 0.0, 44.0),
        Vec3::new(0.0, 0.0, 51.0),
    );
    small_lamp(model, Vec3::Z * 34.0, is_lit).outlined()
}

fn spare_rails() -> Model {
    let mut model = Model::new();
    for y in [-10.0, 8.0] {
        model = model.cuboid([-6.0, y, 0.0], [6.0, y + 3.0, 2.6], TIMBER.stained_from(y));
    }
    for (x, from, to, z) in [
        (-4.0, -15.0, 13.0, 2.6),
        (0.0, -13.0, 15.0, 2.6),
        (4.0, -15.5, 12.0, 2.6),
        (-1.6, -14.0, 13.5, 5.0),
    ] {
        let steel = plain(IRON).rusty(0.6).stained_from(x * 7.0);
        model = model
            .cuboid([x - 1.6, from, z], [x + 1.6, to, z + 0.8], steel)
            .cuboid([x - 0.7, from, z + 0.8], [x + 0.7, to, z + 2.4], steel);
    }
    model.shadow([0.0, 0.0], [8.0, 16.0]).outlined()
}

fn nozzle() -> Model {
    let pipe = plain(HULL);
    let bends = [
        [-8.0, 0.0, HIGH_PIPE],
        [1.0, 0.0, HIGH_PIPE],
        [4.0, 1.0, HIGH_PIPE - 4.0],
        [4.0, 1.5, 18.0],
        [2.0, 4.0, 14.0],
        [-3.0, 9.0, 13.0],
    ];
    let mut model = Model::new();
    for pair in bends.windows(2) {
        model = model.capsule(pair[0], pair[1], 2.0, pipe);
    }
    model
        .capsule(
            [-2.0, 8.0, 13.2],
            [-4.0, 10.0, 13.0],
            2.9,
            plain(BRASS).grimy(0.6),
        )
        .cuboid([1.6, -1.0, 26.0], [6.4, 1.0, 28.0], STEEL)
}
