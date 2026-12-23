//! World space is measured in tiles: +x runs to the lower right of the screen, +y to the lower left.
//! The train lies along y with its nose at y = 0, so it drives towards the upper right.

use std::cmp::Ordering;

use bevy::{mesh::MeshTag, prelude::*, sprite::Anchor};

use crate::{
    journey::Motion,
    player::Player,
    relief::GHOST,
    ride::{Late, Ride},
};

pub const HALF_TILE: Vec2 = Vec2::new(16.0, 8.0);

/// Tile position of an entity, plus its height above the ground in pixels.
#[derive(Component, Clone, Copy, Default, Debug)]
pub struct Pos {
    pub tile: Vec2,
    pub height: f32,
}

impl Pos {
    pub const fn new(x: f32, y: f32, height: f32) -> Self {
        Self {
            tile: Vec2::new(x, y),
            height,
        }
    }
}

/// An order that is the same on every computer. The one in which a query gives its entities is not: it
/// depends on what has been played before and on how many pictures a second there are. So where a
/// rule draws a lot for each entity or takes the first one that fits, it has to ask for this one.
pub fn by_place(a: &Pos, b: &Pos) -> Ordering {
    let [(ax, ay), (bx, by)] = [a, b].map(|pos| pos.tile.into());
    f32::total_cmp(&ax, &bx).then(f32::total_cmp(&ay, &by))
}

/// Draw order groups. Nothing behind the train ever overlaps something in front of it, so each side
/// sorts on its own.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Ground,
    FarSide,
    Train,
    TrainFront,
    NearSide,
}

/// Added to the sort depth, in tiles.
#[derive(Component, Clone, Copy, Default)]
pub struct Nudge(pub f32);

pub fn project(tile: Vec2, height: f32) -> Vec2 {
    Vec2::new(
        (tile.x - tile.y) * HALF_TILE.x,
        height - (tile.x + tile.y) * HALF_TILE.y,
    )
}

/// The tile that shows at a place on the screen plane, for ground at this height.
pub fn unproject(at: Vec2, height: f32) -> Vec2 {
    let across = at.x / HALF_TILE.x;
    let down = (height - at.y) / HALF_TILE.y;
    Vec2::new(down + across, down - across) / 2.0
}

/// Turns a screen direction (x right, y up) into the tile direction that moves the same way.
pub fn screen_to_tile_direction(screen: Vec2) -> Vec2 {
    Vec2::new(screen.x - screen.y, -screen.x - screen.y).normalize_or_zero()
}

fn depth(tile: Vec2, layer: Layer, nudge: f32) -> f32 {
    let base = match layer {
        Layer::Ground => 0.0,
        Layer::FarSide => 100.0,
        Layer::Train => 200.0,
        Layer::TrainFront => 300.0,
        Layer::NearSide => 400.0,
    };
    base + (tile.x + tile.y + nudge + 60.0) * 0.5
}

pub fn place_sprites(
    ride: Res<Ride>,
    motion: Res<Motion>,
    mut sprites: Query<(
        &Pos,
        &Layer,
        Option<&Nudge>,
        Has<Late>,
        Has<Player>,
        &mut Transform,
        Option<&mut Mesh2d>,
        Option<&mut MeshTag>,
    )>,
) {
    // The land scrolls in one piece. Rounded one by one, its parts would shiver against each other.
    let scroll = project(Vec2::Y * motion.odometer, 0.0);
    let scroll_rest = scroll - scroll.round();
    for (pos, layer, nudge, late, is_player, mut transform, mut mesh, tag) in &mut sprites {
        let shift = match layer {
            Layer::Train | Layer::TrainFront => Vec2::Y * ride.lift(*layer, late),
            _ if is_player => Vec2::ZERO,
            _ => -scroll_rest,
        };
        let at = (project(pos.tile, pos.height) + shift).round();
        let nudge = nudge.map_or(0.0, |nudge| nudge.0);
        let target = at.extend(depth(pos.tile, *layer, nudge));
        set_place(&mut transform, mesh.as_mut(), target);
        if let Some(mut tag) = tag {
            tag.set_if_neq(MeshTag::new(
                **tag & GHOST | pos.height.max(0.0).round() as u32,
            ));
        }
    }
}

/// Moves a sprite and keeps its draw order right. Bevy 0.20 sorts a sprite again only when its mesh
/// or material changes, so a new depth has to mark the mesh.
pub fn set_place(transform: &mut Mut<Transform>, mesh: Option<&mut Mut<Mesh2d>>, target: Vec3) {
    if transform.translation == target {
        return;
    }
    if transform.translation.z != target.z
        && let Some(mesh) = mesh
    {
        mesh.set_changed();
    }
    transform.translation = target;
}

/// Anchor that puts `origin` (pixels from the top left of the image) on the entity position.
pub fn anchor_at(origin: Vec2, size: Vec2) -> Anchor {
    Anchor(Vec2::new(origin.x / size.x - 0.5, 0.5 - origin.y / size.y))
}
