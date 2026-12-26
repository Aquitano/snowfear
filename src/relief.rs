//! Where things are in space, for the light pass: the height of every pixel on the canvas, and a map
//! of what stands around the camera, seen from above.

use bevy::{
    asset::{AssetEventSystems, embedded_asset, uuid_handle},
    mesh::{MeshTag, MeshVertexBufferLayoutRef},
    platform::collections::HashMap,
    prelude::*,
    reflect::TypePath,
    render::render_resource::{
        AsBindGroup, BlendComponent, BlendFactor, BlendOperation, RenderPipelineDescriptor,
        SpecializedMeshPipelineError, TextureFormat,
    },
    shader::ShaderRef,
    sprite::SpriteAlphaMode,
    sprite_render::{
        Material2dKey, Material2dPipeline, MaterialExtension2d, SpriteMaterial,
        SpriteMaterialPlugin,
    },
};

use crate::{
    art::{
        SOLID,
        raster::{COLUMN, Footprint, add_stretch, image_of},
    },
    body::Above,
    effects::Particle,
    feed::Flying,
    iso::{Layer, Pos, drawn_tile},
    lamps::{Lamps, MAX_LAMPS, Shade},
    loot::Drop,
    ride::{Late, Ride},
    view::{Focus, Mood},
};

/// Columns along one side of the map. It has to reach past the corners of the screen by `BEAM_REACH`
/// towards the sun, and by the radius of a lamp on the other sides. If not, the shadow of something
/// out of sight comes and goes when the map moves on.
pub const MAP_SIDE: i32 = 384;
/// How far the middle of the map is from the middle of the screen, in columns towards the sun.
const SUNWARD: f32 = 32.0;
pub const COLUMNS_PER_TILE: f32 = 8.0;
/// Columns along one side of a block. The light pass jumps over blocks with nothing tall in them.
const BLOCK: i32 = 8;
/// A finer square inside a block, for places that are full of things.
const PATCH: i32 = 4;
/// How far away something can still stand in the sun, in pixels of model space. The light pass lets
/// longer shadows fade out before.
const BEAM_REACH: f32 = 176.0;

pub struct ReliefPlugin;

impl Plugin for ReliefPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "relief.wesl");
        app.add_plugins(SpriteMaterialPlugin::<Relief>::default())
            .init_resource::<Footprints>()
            .init_resource::<ReliefMap>();
        app.world_mut()
            .resource_mut::<Assets<Relief>>()
            .insert(RELIEF.id(), Relief {})
            .expect("the id is not in use yet");
        app.register_required_components::<Sprite, MeshTag>();
        app.register_required_components_with::<Sprite, _>(|| SpriteMaterial(RELIEF));
        // After Bevy has looked at the sprites. So what is carried around, whose sprite is a new one in
        // every frame, is drawn solid.
        app.add_systems(PostUpdate, keep_ghosts_flat.after(AssetEventSystems));
    }
}

const RELIEF: Handle<Relief> = uuid_handle!("0b0e6d0c-6a4e-4b52-9a43-9e1a5d1f7c21");

/// Draws solid sprites with their height in the alpha channel, and all others without touching it.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Relief {}

impl MaterialExtension2d for Relief {
    fn fragment_shader() -> Option<ShaderRef> {
        Some("embedded://snowfear/relief.wesl".into())
    }

    fn specialize(
        _: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let targets = descriptor.fragment.iter_mut().flat_map(|f| &mut f.targets);
        for blend in targets.flatten().filter_map(|target| target.blend.as_mut()) {
            blend.alpha = BlendComponent {
                src_factor: BlendFactor::Zero,
                dst_factor: BlendFactor::One,
                operation: BlendOperation::Add,
            };
        }
        Ok(())
    }
}

/// What each picture covers on the ground.
#[derive(Resource, Default, Deref, DerefMut)]
pub struct Footprints(HashMap<AssetId<Image>, Footprint>);

#[derive(Resource)]
pub struct ReliefMap {
    /// Bottom and top of up to two solid stretches above each column of ground.
    pub solids: Handle<Image>,
    /// Red is the dark right around things and green the height it lies at. Blue is set under a
    /// roof. The alpha of the first texels of each block holds what `Note` lists, and one row
    /// further down the first two of them for each patch.
    pub floors: Handle<Image>,
    /// Between which distances from a patch, in pixels, something may stand between it and a lamp.
    /// Every lamp has a square of its own, two of them side by side. The size never changes, because
    /// a new texture could reach the light pass a frame after the lamps it belongs to.
    pub ways: Handle<Image>,
    /// The column in the first texel.
    pub corner: IVec2,
    /// For each patch the lowest place on it, and the highest top on it and right around it.
    patches: Vec<(u8, u8)>,
    lamps: Vec<Vec4>,
}

impl FromWorld for ReliefMap {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        Self {
            solids: images.add(Image::default()),
            floors: images.add(Image::default()),
            ways: images.add(Image::default()),
            corner: IVec2::ZERO,
            patches: Vec::new(),
            lamps: Vec::new(),
        }
    }
}

/// Set in the tag of a sprite that is blended although its picture holds heights.
pub const GHOST: u32 = 1 << 8;

/// A thing that has gone half transparent leaves the heights of what is behind it alone.
fn keep_ghosts_flat(mut sprites: Query<(&mut Sprite, &mut MeshTag), Changed<Sprite>>) {
    for (mut sprite, mut tag) in &mut sprites {
        if sprite.alpha_mode != SOLID && **tag & GHOST == 0 {
            continue;
        }
        let (wanted, ghost) = if sprite.color.alpha() < 1.0 {
            (SpriteAlphaMode::Blend, GHOST)
        } else {
            (SOLID, 0)
        };
        tag.set_if_neq(MeshTag::new(**tag & !GHOST | ghost));
        if sprite.alpha_mode != wanted {
            sprite.alpha_mode = wanted;
        }
    }
}

/// A thing on the map: its picture, its first column, the height of its floor, and whether it is
/// mirrored.
type Stamp = (AssetId<Image>, IVec2, u8, bool);

/// Small things that fly, hop and bob. The map would be drawn again with every step they take, and that
/// takes too long at the very moment when many of them fly.
type IsFixed = (Without<Drop>, Without<Flying>, Without<Particle>);

/// Draws the map again whenever something on it has moved. People are not on it, they have their own
/// place in `Figures`, and neither is what is loose.
pub fn map_surroundings(
    focus: Res<Focus>,
    ride: Res<Ride>,
    mood: Res<Mood>,
    footprints: Res<Footprints>,
    mut map: ResMut<ReliefMap>,
    mut images: ResMut<Assets<Image>>,
    things: Query<
        (
            &Pos,
            &Transform,
            &Sprite,
            &Layer,
            Has<Late>,
            &InheritedVisibility,
        ),
        (Without<Shade>, Without<Above>, IsFixed),
    >,
    mut drawn: Local<(Vec<Stamp>, Vec3)>,
) {
    let sunward = mood.sky.from.truncate().normalize_or_zero() * SUNWARD;
    let middle = ((focus.0 * COLUMNS_PER_TILE + sunward) / BLOCK as f32)
        .round()
        .as_ivec2()
        * BLOCK;
    map.corner = middle - MAP_SIDE / 2;
    let stamps: Vec<Stamp> = things
        .iter()
        .filter(|(.., visible)| visible.get())
        .filter_map(|(pos, transform, sprite, layer, late, _)| {
            let id = sprite.image.id();
            let footprint = footprints.get(&id)?;
            let tile = drawn_tile(transform, pos, ride.lift(*layer, late));
            let place = (tile * COLUMNS_PER_TILE + 0.5).floor().as_ivec2() - map.corner;
            let corner = place + turned(footprint.corner, sprite.flip_x);
            let end = corner + turned(footprint.size, sprite.flip_x);
            let is_near =
                end.cmpgt(IVec2::ZERO).all() && corner.cmplt(IVec2::splat(MAP_SIDE)).all();
            let floor = pos.height.max(0.0).round() as u8;
            is_near.then_some((id, corner, floor, sprite.flip_x))
        })
        .collect();
    let wanted = (stamps, mood.sky.from);
    if *drawn == wanted {
        return;
    }
    *drawn = wanted;

    let mut sheet = Sheet::new();
    for &(id, corner, floor, mirrored) in &drawn.0 {
        sheet.stamp(&footprints[&id], corner, floor, mirrored);
    }
    sheet.find_beam_blockers(mood.sky.from);
    map.patches = sheet.patches();
    map.lamps.clear();
    for (handle, pixels) in [(&map.solids, sheet.solids), (&map.floors, sheet.floors)] {
        let side = MAP_SIDE as u32;
        // The map keeps the handle alive, so this cannot fail.
        let _ = images.insert(
            handle.id(),
            image_of(side, side, pixels, TextureFormat::Rgba8Unorm),
        );
    }
}

/// Lets the light pass skip most of the floor, where nothing can stand in the light of a lamp.
pub fn look_around_lamps(
    lamps: Res<Lamps>,
    mut map: ResMut<ReliefMap>,
    mut images: ResMut<Assets<Image>>,
) {
    let casting = lamps.iter().map(|lamp| {
        // Only these are on the map, so it stays as it is while a spark or a flash moves.
        match lamp.casts {
            true => lamp.place.extend(lamp.radius),
            false => Vec4::ZERO,
        }
    });
    map.look_around(&mut images, casting.collect());
}

const PATCHES: i32 = MAP_SIDE / PATCH;
/// Texels of `ReliefMap::ways`.
const WAYS: IVec2 = IVec2::new(PATCHES * 2, PATCHES * MAX_LAMPS.div_ceil(2) as i32);
const PATCH_PIXELS: f32 = PATCH as f32 * COLUMN;

impl ReliefMap {
    /// Takes positions in model space and how far the shadows of each lamp reach.
    fn look_around(&mut self, images: &mut Assets<Image>, lamps: Vec<Vec4>) {
        if self.lamps == lamps {
            return;
        }
        self.lamps = lamps;
        let mut ways = vec![0; (WAYS.x * WAYS.y * 2) as usize];
        let corner = self.corner.as_vec2() * COLUMN;
        for (index, lamp) in self
            .lamps
            .iter()
            .enumerate()
            .filter(|(_, lamp)| lamp.w > 0.0)
        {
            let square = IVec2::new(index as i32 % 2, index as i32 / 2) * PATCHES;
            let middle = (lamp.xy() - corner) / PATCH_PIXELS;
            let reach = (lamp.w / PATCH_PIXELS).ceil() + 1.0;
            let from = (middle - reach).floor().as_ivec2().max(IVec2::ZERO);
            let to = (middle + reach)
                .ceil()
                .as_ivec2()
                .min(IVec2::splat(PATCHES));
            for y in from.y..to.y {
                for x in from.x..to.x {
                    let patch = Vec2::new(x as f32, y as f32) + 0.5;
                    let texel = (y * PATCHES + x) as usize;
                    let low = self.patches[texel].0 as f32;
                    let (start, end) = self.blockers(patch, low, middle, lamp.z);
                    let way = ((square.y + y) * WAYS.x + square.x + x) as usize;
                    ways[way * 2..][..2].copy_from_slice(&[start as u8, end as u8]);
                }
            }
        }
        // The map keeps the handle alive, so this cannot fail.
        let _ = images.insert(
            self.ways.id(),
            image_of(WAYS.x as u32, WAYS.y as u32, ways, TextureFormat::Rg8Unorm),
        );
    }

    fn blockers(&self, patch: Vec2, low: f32, lamp: Vec2, lamp_height: f32) -> (f32, f32) {
        let away = patch.distance(lamp);
        let mut blocked: Option<(f32, f32)> = None;
        for step in 0..=away as i32 {
            let at = patch
                .lerp(lamp, step as f32 / away.max(1.0))
                .floor()
                .as_ivec2();
            if at.cmplt(IVec2::ZERO).any() || at.cmpge(IVec2::splat(PATCHES)).any() {
                continue;
            }
            let (nearest, farthest) = ((step as f32 - 1.5).max(0.0), step as f32 + 1.5);
            let height = |distance: f32| low.lerp(lamp_height, (distance / away.max(1.0)).min(1.0));
            let blur = 2.0 + farthest * 0.7;
            let passes_at = height(nearest).min(height(farthest)) - blur;
            if self.patches[(at.y * PATCHES + at.x) as usize].1 as f32 > passes_at {
                let start = blocked.map_or(nearest, |(start, _)| start);
                blocked = Some((start, farthest));
            }
        }
        let (start, end) = blocked.unwrap_or_default();
        (start * PATCH_PIXELS, end * PATCH_PIXELS)
    }
}

fn turned(v: IVec2, mirrored: bool) -> IVec2 {
    if mirrored { v.yx() } else { v }
}

const BLOCKS: i32 = MAP_SIDE / BLOCK;
/// Pixels of model space along one side of a block.
const BLOCK_PIXELS: f32 = BLOCK as f32 * COLUMN;

/// The two images of the map while they are drawn.
struct Sheet {
    solids: Vec<u8>,
    floors: Vec<u8>,
}

/// Where in the alpha of a block each of its numbers is.
#[derive(Clone, Copy)]
enum Note {
    /// Without roofs.
    Highest,
    HighestWithRoofs,
    /// Between these distances, in columns, something may stand between the block and the beam.
    BlockedFrom,
    BlockedTo,
}

impl Sheet {
    fn new() -> Self {
        let bytes = (MAP_SIDE * MAP_SIDE * 4) as usize;
        Self {
            solids: vec![0; bytes],
            floors: vec![0; bytes],
        }
    }

    fn note(&mut self, block: IVec2, note: Note) -> &mut u8 {
        let texel = block.y * BLOCK * MAP_SIDE + block.x * BLOCK + note as i32;
        &mut self.floors[texel as usize * 4 + 3]
    }

    fn stamp(&mut self, footprint: &Footprint, corner: IVec2, floor: u8, mirrored: bool) {
        let from = (-corner).max(IVec2::ZERO);
        let to = turned(footprint.size, mirrored).min(MAP_SIDE - corner);
        for y in from.y..to.y {
            for x in from.x..to.x {
                let cell = turned(IVec2::new(x, y), mirrored);
                let column = &footprint.columns[(cell.y * footprint.size.x + cell.x) as usize];
                if column.contact == 0 && column.solid[0][1] == 0 {
                    continue;
                }
                let at = corner + IVec2::new(x, y);
                let texel = (at.y * MAP_SIDE + at.x) as usize * 4;
                let solid = &mut self.solids[texel..texel + 4];
                let mut here = [[solid[0], solid[1]], [solid[2], solid[3]]];
                for [bottom, top] in column.solid {
                    if top > 0 {
                        add_stretch(
                            &mut here,
                            [bottom.saturating_add(floor), top.saturating_add(floor)],
                        );
                    }
                }
                solid.copy_from_slice(here.as_flattened());
                if column.contact > self.floors[texel] {
                    self.floors[texel] = column.contact;
                    self.floors[texel + 1] = floor;
                }
                if column.roofed {
                    self.floors[texel + 2] = 255;
                }
                let highest =
                    |solid: [[u8; 2]; 2]| solid[0][1].max(solid[1][1]).saturating_add(floor);
                for (note, top) in [
                    (Note::Highest, highest(column.walls())),
                    (Note::HighestWithRoofs, highest(column.solid)),
                ] {
                    let of_patch = at / PATCH * PATCH + IVec2::new(note as i32, 1);
                    let of_patch = (of_patch.y * MAP_SIDE + of_patch.x) as usize * 4 + 3;
                    self.floors[of_patch] = self.floors[of_patch].max(top);
                    let of_block = self.note(at / BLOCK, note);
                    *of_block = (*of_block).max(top);
                }
            }
        }
    }

    fn patches(&self) -> Vec<(u8, u8)> {
        let last = IVec2::splat(PATCHES - 1);
        let cells = || (0..PATCHES * PATCHES).map(|at| IVec2::new(at % PATCHES, at / PATCHES));
        let texel = |at: IVec2| (at.y * MAP_SIDE + at.x) as usize * 4;
        let mut lows = vec![u8::MAX; (PATCHES * PATCHES) as usize];
        let (columns, _) = self.solids.as_chunks::<4>();
        for (y, row) in columns.chunks(MAP_SIDE as usize).enumerate() {
            let lows = &mut lows[y / PATCH as usize * PATCHES as usize..];
            for (low, columns) in lows.iter_mut().zip(row.chunks(PATCH as usize)) {
                *low = columns.iter().fold(*low, |low, column| low.min(column[1]));
            }
        }
        let tops: Vec<u8> = cells()
            .map(|patch| self.floors[texel(patch * PATCH + IVec2::Y) + 3])
            .collect();
        cells()
            .map(|patch| {
                let (from, to) = ((patch - 1).max(IVec2::ZERO), (patch + 1).min(last));
                let high = (from.y..=to.y)
                    .flat_map(|y| (from.x..=to.x).map(move |x| (y * PATCHES + x) as usize))
                    .map(|at| tops[at])
                    .max();
                (
                    lows[(patch.y * PATCHES + patch.x) as usize],
                    high.unwrap_or(0),
                )
            })
            .collect()
    }

    /// Most of the snow lies in full light. This finds out where, so that the light pass only has to
    /// look for shadows in the rest, and only at the right distance.
    fn find_beam_blockers(&mut self, from: Vec3) {
        let (way, rise) = (from.truncate(), from.z / from.truncate().length());
        let way = way.normalize();
        let tops: Vec<u8> = (0..BLOCKS * BLOCKS)
            .map(|block| {
                let block = IVec2::new(block % BLOCKS, block / BLOCKS);
                *self.note(block, Note::HighestWithRoofs)
            })
            .collect();
        let top = |block: IVec2| tops[(block.y * BLOCKS + block.x) as usize] as f32;
        let last = IVec2::splat(BLOCKS - 1);
        let around: Vec<f32> = (0..BLOCKS * BLOCKS)
            .map(|block| {
                let block = IVec2::new(block % BLOCKS, block / BLOCKS);
                let (low, high) = ((block - 1).max(IVec2::ZERO), (block + 1).min(last));
                (low.y..=high.y)
                    .flat_map(|y| (low.x..=high.x).map(move |x| IVec2::new(x, y)))
                    .map(top)
                    .fold(0.0, f32::max)
            })
            .collect();
        for y in 0..BLOCKS {
            for x in 0..BLOCKS {
                let mut blocked: Option<(f32, f32)> = None;
                for step in 0..=(BEAM_REACH / BLOCK_PIXELS) as i32 {
                    let at = Vec2::new(x as f32, y as f32) + 0.5 + way * step as f32;
                    let block = at.floor().as_ivec2();
                    if block.cmplt(IVec2::ZERO).any() || block.cmpgt(last).any() {
                        break;
                    }
                    let nearest = (step as f32 * BLOCK_PIXELS - 24.0).max(0.0);
                    // The edge of a shadow is as wide as `blur` in the light pass says.
                    let passes_at = nearest * rise - (nearest + 48.0) * 0.06 - 1.0;
                    if around[(block.y * BLOCKS + block.x) as usize] > passes_at {
                        let start = blocked.map_or(nearest, |(start, _)| start);
                        blocked = Some((start, nearest + 48.0));
                    }
                }
                let (start, end) = blocked.unwrap_or_default();
                let block = IVec2::new(x, y);
                *self.note(block, Note::BlockedFrom) = (start / COLUMN) as u8;
                *self.note(block, Note::BlockedTo) = (end / COLUMN) as u8;
            }
        }
    }
}
