//! World space is measured in tiles: +x runs to the lower right of the screen, +y to the lower left.
//! The train lies along y with its nose at y = 0, so it drives towards the upper right.

use std::{
    cmp::Ordering,
    sync::atomic::{AtomicU32, Ordering::Relaxed},
};

use bevy::{mesh::MeshTag, prelude::*, sprite::Anchor};

use crate::{
    body::Above,
    journey::Motion,
    player::Player,
    relief::{COLUMNS_PER_TILE, FLOOR_OF},
    ride::{Late, Ride},
};

pub const HALF_TILE: Vec2 = Vec2::new(16.0, 8.0);

/// Tile position of an entity, plus its height above the ground in pixels.
#[derive(Component, Clone, Copy, Default, Debug)]
#[require(Born = Born::now())]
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

    pub const fn at(tile: Vec2, height: f32) -> Self {
        Self { tile, height }
    }
}

/// An order that is the same on every computer. The one in which a query gives its entities is not: it
/// depends on what has been played before and on how many pictures a second there are. So where a
/// rule draws a lot for each entity or takes the first one that fits, it has to ask for this one.
pub fn by_place(a: &Pos, b: &Pos) -> Ordering {
    let [(ax, ay), (bx, by)] = [a, b].map(|pos| pos.tile.into());
    f32::total_cmp(&ax, &bx).then(f32::total_cmp(&ay, &by))
}

/// Rises with everything that gets a place. Each computer counts its own sparks too, so the number is
/// not the same everywhere, but of two that the rules have made the same one is older.
#[derive(Component, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Born(u32);

impl Born {
    fn now() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        Self(COUNT.fetch_add(1, Relaxed))
    }
}

/// `by_place`, and for two in the very same one the older first. Creatures, shot and what they drop
/// often begin in one place, and the first of them can change what the next one finds.
pub fn by_turn((a, one): &(&Pos, &Born), (b, other): &(&Pos, &Born)) -> Ordering {
    by_place(a, b).then(one.cmp(other))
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
    /// The player behind an opaque roof.
    Silhouette,
}

impl Layer {
    pub fn is_train(self) -> bool {
        matches!(self, Layer::Train | Layer::TrainFront)
    }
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

/// The nearest whole pixels. Halves always go up, so that things that move together also do so when
/// they pass zero.
pub fn to_pixel(at: Vec2) -> Vec2 {
    (at + 0.5).floor()
}

/// The tile at which something has been drawn. It is a little beside its exact place, because
/// pictures are on whole pixels. Its light has to come from here, or shadows slide under the feet.
pub fn drawn_tile(transform: &Transform, pos: &Pos, lift: f32) -> Vec2 {
    unproject(
        transform.translation.truncate(),
        pos.height.max(0.0).round() + lift,
    )
}

pub fn visible_if(is_seen: bool) -> Visibility {
    if is_seen {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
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
        // The relief shader draws everything above 550 in front of the scenery.
        Layer::Silhouette => 550.0,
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
        Option<&Above>,
        Has<Player>,
        &mut Transform,
        Option<&mut Mesh2d>,
        Option<&mut MeshTag>,
    )>,
    players: Query<(), With<Player>>,
) {
    // The land scrolls in one piece. Rounded one by one, its parts would shiver against each other.
    // It moves on by whole columns, so that the light pass sees it the same way after every step.
    let columns = motion.odometer * COLUMNS_PER_TILE;
    let scroll_rest = project(
        Vec2::Y * (columns - columns.round()) / COLUMNS_PER_TILE,
        0.0,
    );
    for (pos, layer, nudge, late, above, is_legs, mut transform, mut mesh, tag) in &mut sprites {
        let is_player = is_legs || above.is_some_and(|above| players.contains(above.of));
        let shift = match layer {
            _ if layer.is_train() => Vec2::Y * ride.lift(*layer, late),
            _ if is_player => Vec2::ZERO,
            _ => -scroll_rest,
        };
        let at = to_pixel(project(pos.tile, pos.height) + shift);
        let nudge = nudge.map_or(0.0, |nudge| nudge.0);
        let target = at.extend(depth(pos.tile, *layer, nudge));
        set_place(&mut transform, mesh.as_mut(), target);
        if let Some(mut tag) = tag {
            tag.set_if_neq(MeshTag::new(
                **tag & !FLOOR_OF | pos.height.max(0.0).round() as u32,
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
