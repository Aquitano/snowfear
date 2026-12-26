//! Where things are in space, for the light pass: the height of every pixel on the canvas, and a map
//! of what stands around the camera, seen from above.

use std::cmp::Ordering;

use bevy::{
    asset::{embedded_asset, uuid_handle},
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
        Art, Look, SOLID,
        raster::{COLUMN, Footprint, add_stretch, passing_image},
    },
    body::Above,
    effects::Particle,
    feed::Flying,
    iso::{Layer, Pos, drawn_tile},
    lamps::{Lamps, MAX_LAMPS, Reach, Shade},
    loot::Drop,
    ride::{Late, Ride},
    rival::OnRival,
    steps::run_steps,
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
        // Before Bevy looks at the sprites. Otherwise whatever gets a new sprite in every step, like a thing
        // that is carried, is solid in one frame and see-through in the next.
        app.add_systems(
            Update,
            (tag_dots, keep_ghosts_flat).chain().after(run_steps),
        );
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
    patches: Vec<Patch>,
    /// The patches that are different since `ways` has been drawn, and its texels and lamps.
    stale: Vec<bool>,
    found: Vec<u8>,
    lamps: Vec<Option<Caster>>,
}

impl FromWorld for ReliefMap {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        Self {
            solids: images.add(Image::default()),
            floors: images.add(Image::default()),
            ways: images.add(Image::default()),
            corner: IVec2::ZERO,
            patches: vec![Patch::default(); (PATCHES * PATCHES) as usize],
            stale: vec![true; (PATCHES * PATCHES) as usize],
            found: vec![0; (WAYS.x * WAYS.y * 2) as usize],
            lamps: Vec::new(),
        }
    }
}

/// Set in the tag of a sprite that is blended although its picture holds heights.
pub const GHOST: u32 = 1 << 8;
/// The part of the tag that holds the height of the floor.
pub const FLOOR_OF: u32 = 0xff;
/// From this bit on the tag says how much of a blended sprite is gone, in 255ths.
const GONE_FROM: u32 = 16;

/// The color of a dot in the bits of the tag that nothing else uses, 5 for each part: the upper 7 from
/// this one on, and the lower 8 from the other one. Nothing in them leaves the color of the sprite.
const COLOR_FROM: [u32; 2] = [9, 24];

/// Squeezes a color into 15 bits, with more steps for dark ones. Whatever is brighter than white is white,
/// as it would be on the canvas.
fn squeezed(color: LinearRgba) -> u32 {
    let part = |part: f32| (part.clamp(0.0, 1.0).sqrt() * 31.0).round() as u32;
    // Black would be nothing.
    let bits = part(color.red) << 10 | part(color.green) << 5 | part(color.blue);
    let bits = bits.max(1);
    (bits >> 8) << COLOR_FROM[0] | (bits & 0xff) << COLOR_FROM[1]
}

/// All particles are the same dot in many sizes and colors. Bevy would make a new material for each of
/// them, about 30 in the one frame in which something bursts, and that is the frame in which an older
/// computer stops. So all dots share one, and carry their size and color themselves.
fn tag_dots(
    art: Option<Res<Art>>,
    mut sprites: Query<(&mut Sprite, &mut Transform, &mut MeshTag), Changed<Sprite>>,
) {
    let Some(dot) = art.map(|art| art.sprite(Look::Dot).0.image) else {
        return;
    };
    for (mut sprite, mut transform, mut tag) in &mut sprites {
        if sprite.image != dot {
            continue;
        }
        if let Some(size) = sprite.custom_size.filter(|size| *size != Vec2::ONE) {
            transform.scale = size.extend(1.0);
            sprite.custom_size = Some(Vec2::ONE);
        }
        let plain = Color::WHITE.with_alpha(sprite.color.alpha());
        if sprite.color != plain {
            let others = FLOOR_OF | GHOST | 0xff << GONE_FROM;
            tag.set_if_neq(MeshTag::new(**tag & others | squeezed(sprite.color.into())));
            sprite.color = plain;
        }
    }
}

/// Changes the size of something blended in whole pixels, and how solid it is. Bevy makes a new material
/// for each size and each colour of a sprite, which costs far too much for what does so in every frame. So
/// the sprite stays as it is, one pixel large and solid, and these two go another way.
pub fn shape_haze(
    sprite: &mut Mut<Sprite>,
    transform: &mut Mut<Transform>,
    tag: Option<Mut<MeshTag>>,
    size: Vec2,
    alpha: f32,
) {
    if sprite.custom_size != Some(Vec2::ONE) || sprite.color.alpha() != 1.0 {
        sprite.custom_size = Some(Vec2::ONE);
        sprite.color.set_alpha(1.0);
    }
    let scale = size.round().extend(1.0);
    if transform.scale != scale {
        transform.scale = scale;
    }
    if let Some(mut tag) = tag {
        let gone = ((1.0 - alpha.clamp(0.0, 1.0)) * 255.0).round() as u32;
        tag.set_if_neq(MeshTag::new(
            **tag & !(0xff << GONE_FROM) | gone << GONE_FROM,
        ));
    }
}

/// The size and the color of a dot, wherever they are by now.
pub fn dot_of(sprite: &Sprite, transform: &Transform, tag: Option<&MeshTag>) -> (Vec2, LinearRgba) {
    let color = sprite.color.to_linear();
    let bits = tag.map_or(0, |tag| {
        (**tag >> COLOR_FROM[0] & 0x7f) << 8 | **tag >> COLOR_FROM[1]
    });
    if bits == 0 {
        return (sprite.custom_size.unwrap_or(Vec2::ONE), color);
    }
    let part = |from: u32| ((bits >> from & 31) as f32 / 31.0).powi(2);
    let color = LinearRgba::new(part(10), part(5), part(0), color.alpha);
    (transform.scale.truncate(), color)
}

/// How large a cloud is that has been given a shape like this, and how much there is of it.
pub fn haze_of(transform: &Transform, tag: Option<&MeshTag>) -> (Vec2, f32) {
    let gone = tag.map_or(0, |tag| **tag >> GONE_FROM & 0xff);
    (transform.scale.truncate(), 1.0 - gone as f32 / 255.0)
}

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
            Has<OnRival>,
            &InheritedVisibility,
        ),
        (Without<Shade>, Without<Above>, IsFixed),
    >,
    // This train, the other one, and the land.
    mut sheets: Local<[Sheet; 3]>,
    mut drawn: Local<Vec3>,
) {
    let from = mood.sky.from;
    let sunward = from.truncate().normalize_or_zero() * SUNWARD;
    let middle = ((focus.0 * COLUMNS_PER_TILE + sunward) / BLOCK as f32)
        .round()
        .as_ivec2()
        * BLOCK;
    let corner = middle - MAP_SIDE / 2;
    let mut stamps = [(); 3].map(|_| Vec::new());
    for (pos, transform, sprite, layer, late, on_rival, visible) in &things {
        let look = sprite.image.id();
        let Some(footprint) = footprints.get(&look).filter(|_| visible.get()) else {
            continue;
        };
        let tile = drawn_tile(transform, pos, ride.lift(*layer, late));
        let place = (tile * COLUMNS_PER_TILE + 0.5).floor().as_ivec2() - corner;
        let stamp = Stamp {
            look,
            corner: place + turned(footprint.corner, sprite.flip_x),
            floor: pos.height.max(0.0).round() as u8,
            mirrored: sprite.flip_x,
        };
        let (from, to) = stamp.area(&footprints);
        if from.cmplt(to).all() {
            let sheet = match () {
                () if layer.is_train() => 0,
                () if on_rival => 1,
                () => 2,
            };
            stamps[sheet].push(stamp);
        }
    }
    let mut is_same = *drawn == from && map.corner == corner;
    for (sheet, stamps) in sheets.iter_mut().zip(stamps) {
        is_same &= !sheet.show(&footprints, stamps);
    }
    if is_same {
        return;
    }
    *drawn = from;
    let whole = lay_together(&sheets[..], from);
    map.take_in(corner, whole.patches);
    for (handle, texels) in [(&map.solids, whole.solids), (&map.floors, whole.floors)] {
        let side = UVec2::splat(MAP_SIDE as u32);
        // The map keeps the handle alive, so this cannot fail.
        let _ = images.insert(
            handle.id(),
            passing_image(side, texels.into_flattened(), TextureFormat::Rgba8Unorm),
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
        lamp.casts.then_some(Caster {
            place: lamp.place,
            radius: lamp.radius,
            is_indoors: lamp.reach == Reach::Indoors,
        })
    });
    map.look_around(&mut images, casting.collect());
}

/// A lamp that throws shadows, in model space.
#[derive(Clone, Copy, PartialEq)]
struct Caster {
    place: Vec3,
    radius: f32,
    is_indoors: bool,
}

/// A small square of the map.
#[derive(Clone, Copy, Default, PartialEq)]
struct Patch {
    /// The lowest place on it.
    low: u8,
    /// The highest top on it and right around it, without roofs.
    high: u8,
    is_roofed: bool,
}

const PATCHES: i32 = MAP_SIDE / PATCH;
/// Texels of `ReliefMap::ways`.
const WAYS: IVec2 = IVec2::new(PATCHES * 2, PATCHES * MAX_LAMPS.div_ceil(2) as i32);
const PATCH_PIXELS: f32 = PATCH as f32 * COLUMN;

impl ReliefMap {
    /// Remembers which patches are different now.
    fn take_in(&mut self, corner: IVec2, patches: Vec<Patch>) {
        let has_moved = self.corner != corner;
        for (index, patch) in patches.iter().enumerate() {
            self.stale[index] |= has_moved || self.patches[index] != *patch;
        }
        self.corner = corner;
        self.patches = patches;
    }

    fn look_around(&mut self, images: &mut Assets<Image>, lamps: Vec<Option<Caster>>) {
        let mut is_same = true;
        for (index, lamp) in lamps.iter().enumerate() {
            let Some(lamp) = lamp else { continue };
            let (from, to) = self.reach_of(lamp);
            // What stands in between is in this square too.
            let middle = self.in_patches(lamp.place).floor().as_ivec2();
            let (low, high) = (
                from.min(middle),
                to.max(middle + 1).min(IVec2::splat(PATCHES)),
            );
            let low = low.max(IVec2::ZERO);
            let is_stale = || {
                (low.y..high.y).any(|y| {
                    let mut row = (low.x..high.x).map(|x| (y * PATCHES + x) as usize);
                    row.any(|patch| self.stale[patch])
                })
            };
            let is_known = self.lamps.get(index) == Some(&Some(*lamp));
            if is_known && !is_stale() {
                continue;
            }
            is_same = false;
            self.look_around_one(index as i32, lamp, from, to);
        }
        self.stale.fill(false);
        self.lamps = lamps;
        if is_same {
            return;
        }
        // The map keeps the handle alive, so this cannot fail.
        let _ = images.insert(
            self.ways.id(),
            passing_image(WAYS.as_uvec2(), self.found.clone(), TextureFormat::Rg8Unorm),
        );
    }

    /// Where a lamp reaches, in patches. One inside only shines on what is under a roof.
    fn reach_of(&self, lamp: &Caster) -> (IVec2, IVec2) {
        let middle = self.in_patches(lamp.place);
        let reach = (lamp.radius / PATCH_PIXELS).ceil() + 1.0;
        let from = (middle - reach).floor().as_ivec2().max(IVec2::ZERO);
        let to = (middle + reach)
            .ceil()
            .as_ivec2()
            .min(IVec2::splat(PATCHES));
        if !lamp.is_indoors {
            return (from, to);
        }
        let mut roofed = (IVec2::splat(PATCHES), IVec2::ZERO);
        for y in from.y..to.y {
            for x in from.x..to.x {
                if self.patches[(y * PATCHES + x) as usize].is_roofed {
                    let at = IVec2::new(x, y);
                    roofed = (roofed.0.min(at), roofed.1.max(at + 1));
                }
            }
        }
        roofed
    }

    fn in_patches(&self, place: Vec3) -> Vec2 {
        (place.xy() - self.corner.as_vec2() * COLUMN) / PATCH_PIXELS
    }

    fn look_around_one(&mut self, index: i32, lamp: &Caster, from: IVec2, to: IVec2) {
        let square = IVec2::new(index % 2, index / 2) * PATCHES;
        for y in 0..PATCHES {
            let row = (((square.y + y) * WAYS.x + square.x) * 2) as usize;
            self.found[row..row + PATCHES as usize * 2].fill(0);
        }
        let middle = self.in_patches(lamp.place);
        // Light from a patch's edge starts a little closer to the lamp than its middle.
        let reach = lamp.radius / PATCH_PIXELS + 1.5;
        for y in from.y..to.y {
            for x in from.x..to.x {
                let here = self.patches[(y * PATCHES + x) as usize];
                if lamp.is_indoors && !here.is_roofed {
                    continue;
                }
                let patch = Vec2::new(x as f32, y as f32) + 0.5;
                if patch.distance_squared(middle) > reach * reach {
                    continue;
                }
                let (start, end) = self.blockers(patch, here.low as f32, middle, lamp.place.z);
                let way = ((square.y + y) * WAYS.x + square.x + x) as usize;
                self.found[way * 2..][..2].copy_from_slice(&[start as u8, end as u8]);
            }
        }
    }

    fn blockers(&self, patch: Vec2, low: f32, lamp: Vec2, lamp_height: f32) -> (f32, f32) {
        let away = patch.distance(lamp);
        let long = away.max(1.0);
        let one_on = (lamp - patch) / long;
        // The shader only needs the first and last possible blocker. In a crowded
        // car they are often right at the two ends, with many walls in between.
        let mut blockers = (0..=away as i32).filter_map(|step| {
            let on = step as f32;
            let at = patch + one_on * on;
            if !is_on_a_square(at, PATCHES) {
                return None;
            }
            let high = self.patches[at.y as usize * PATCHES as usize + at.x as usize].high as f32;
            let (near, far) = ((on - 1.5).max(0.0), on + 1.5);
            let distance = if lamp_height >= low { near } else { far };
            let height = low + (lamp_height - low) * (distance / long).min(1.0);
            let blur = 2.0 + far * 0.7;
            (high > height - blur).then_some((near, far))
        });
        let Some((start, end)) = blockers.next() else {
            return (0.0, 0.0);
        };
        let end = blockers.next_back().map_or(end, |(_, far)| far);
        (start * PATCH_PIXELS, end * PATCH_PIXELS)
    }
}

/// What is on it is not negative, so a cast rounds it down. `floor` is a slow call on most computers.
fn is_on_a_square(at: Vec2, side: i32) -> bool {
    let side = side as f32;
    at.x >= 0.0 && at.y >= 0.0 && at.x < side && at.y < side
}

fn turned(v: IVec2, mirrored: bool) -> IVec2 {
    if mirrored { v.yx() } else { v }
}

const BLOCKS: i32 = MAP_SIDE / BLOCK;
/// Pixels of model space along one side of a block.
const BLOCK_PIXELS: f32 = BLOCK as f32 * COLUMN;

/// A thing on the map.
#[derive(Clone, Copy, PartialEq)]
struct Stamp {
    look: AssetId<Image>,
    /// Its first column.
    corner: IVec2,
    /// The height of its floor.
    floor: u8,
    mirrored: bool,
}

impl Stamp {
    /// Stays the same when all of them move by as much. Where things lie on each other, it counts which
    /// of them comes first.
    fn order(&self, other: &Self) -> Ordering {
        let key = |it: &Self| (it.corner.y, it.corner.x, it.floor, it.mirrored, it.look);
        key(self).cmp(&key(other))
    }

    /// The part of the map that it covers.
    fn area(&self, footprints: &Footprints) -> (IVec2, IVec2) {
        let end = self.corner + turned(footprints[&self.look].size, self.mirrored);
        (
            self.corner.max(IVec2::ZERO),
            end.min(IVec2::splat(MAP_SIDE)),
        )
    }
}

type Texel = [u8; 4];

/// The blocks that an area touches, and none if it is empty.
fn blocks_in((from, to): (IVec2, IVec2)) -> impl Iterator<Item = usize> {
    let (low, high) = match from.cmplt(to).all() {
        true => (from / BLOCK, (to - 1) / BLOCK),
        false => (IVec2::ONE, IVec2::ZERO),
    };
    (low.y..=high.y).flat_map(move |y| (low.x..=high.x).map(move |x| (y * BLOCKS + x) as usize))
}

/// Everything on the map that moves together. From step to step most of it either stays or moves on in
/// one piece, so what has been drawn is pushed along, and only the rest is drawn again.
pub struct Sheet {
    stamps: Vec<Stamp>,
    /// Like `ReliefMap::solids`.
    solids: Vec<Texel>,
    /// Like `ReliefMap::floors`, but with the highest top without roofs in its alpha.
    floors: Vec<Texel>,
    /// The blocks that have something on them, and those that have to be drawn again.
    filled: Vec<bool>,
    stale: Vec<bool>,
}

impl Default for Sheet {
    fn default() -> Self {
        let blocks = (BLOCKS * BLOCKS) as usize;
        let columns = (MAP_SIDE * MAP_SIDE) as usize;
        Self {
            stamps: Vec::new(),
            solids: vec![[0; 4]; columns],
            floors: vec![[0; 4]; columns],
            filled: vec![false; blocks],
            stale: vec![false; blocks],
        }
    }
}

impl Sheet {
    /// Returns whether something is different now.
    fn show(&mut self, footprints: &Footprints, mut wanted: Vec<Stamp>) -> bool {
        wanted.sort_unstable_by(Stamp::order);
        if self.stamps == wanted {
            return false;
        }
        let mut before = std::mem::replace(&mut self.stamps, wanted);
        let way = most_common_way(&before, &self.stamps);
        self.push(way);
        before.iter_mut().for_each(|stamp| stamp.corner += way);
        self.find_stale(footprints, &before);
        self.draw_stale(footprints);
        true
    }

    /// Moves everything by so many columns. What comes in over the edges is stale.
    fn push(&mut self, way: IVec2) {
        if way == IVec2::ZERO {
            return;
        }
        let whole = IVec2::splat(MAP_SIDE);
        let long = whole - way.abs();
        if long.min_element() <= 0 {
            self.stale.fill(true);
            return;
        }
        let (from, to) = ((-way).max(IVec2::ZERO), way.max(IVec2::ZERO));
        let mut move_row = |row: i32| {
            let start = ((from.y + row) * MAP_SIDE + from.x) as usize;
            let end = ((to.y + row) * MAP_SIDE + to.x) as usize;
            for texels in [&mut self.solids, &mut self.floors] {
                texels.copy_within(start..start + long.x as usize, end);
            }
        };
        // No row may be written before it has been read.
        match way.y > 0 {
            true => (0..long.y).rev().for_each(&mut move_row),
            false => (0..long.y).for_each(&mut move_row),
        }
        let edges = [
            (IVec2::ZERO, IVec2::new(to.x, MAP_SIDE)),
            (IVec2::ZERO, IVec2::new(MAP_SIDE, to.y)),
            (IVec2::new(MAP_SIDE - from.x, 0), whole),
            (IVec2::new(0, MAP_SIDE - from.y), whole),
        ];
        for block in edges.into_iter().flat_map(blocks_in) {
            self.stale[block] = true;
        }
    }

    /// Goes through both lists side by side. What is only in one of them has to be drawn again.
    fn find_stale(&mut self, footprints: &Footprints, before: &[Stamp]) {
        let (mut old, mut new) = (before.iter().peekable(), self.stamps.iter().peekable());
        loop {
            let first = match (old.peek(), new.peek()) {
                (Some(a), Some(b)) => a.order(b),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => return,
            };
            let changed = match first {
                Ordering::Equal => {
                    old.next();
                    new.next();
                    continue;
                }
                Ordering::Less => old.next(),
                Ordering::Greater => new.next(),
            };
            for block in changed
                .into_iter()
                .flat_map(|it| blocks_in(it.area(footprints)))
            {
                self.stale[block] = true;
            }
        }
    }

    fn draw_stale(&mut self, footprints: &Footprints) {
        for block in (0..self.stale.len()).filter(|&block| self.stale[block]) {
            let start = block_corner(block);
            for row in start.y..start.y + BLOCK {
                let row = (row * MAP_SIDE + start.x) as usize;
                self.solids[row..row + BLOCK as usize].fill([0; 4]);
                self.floors[row..row + BLOCK as usize].fill([0; 4]);
            }
        }
        self.filled.fill(false);
        for stamp in std::mem::take(&mut self.stamps) {
            let (from, to) = stamp.area(footprints);
            for block in blocks_in((from, to)) {
                self.filled[block] = true;
                if self.stale[block] {
                    let start = block_corner(block);
                    let part = (from.max(start), to.min(start + BLOCK));
                    self.press(&footprints[&stamp.look], &stamp, part);
                }
            }
            self.stamps.push(stamp);
        }
        self.stale.fill(false);
    }

    /// Draws a part of a thing.
    fn press(&mut self, footprint: &Footprint, stamp: &Stamp, (from, to): (IVec2, IVec2)) {
        for y in from.y..to.y {
            for x in from.x..to.x {
                let cell = turned(IVec2::new(x, y) - stamp.corner, stamp.mirrored);
                let column = &footprint.columns[(cell.y * footprint.size.x + cell.x) as usize];
                if column.contact == 0 && column.solid[0][1] == 0 {
                    continue;
                }
                let lifted = |height: u8| height.saturating_add(stamp.floor);
                let texel = (y * MAP_SIDE + x) as usize;
                let solid = &mut self.solids[texel];
                let mut here = [[solid[0], solid[1]], [solid[2], solid[3]]];
                for [bottom, top] in column.solid {
                    if top > 0 {
                        add_stretch(&mut here, [lifted(bottom), lifted(top)]);
                    }
                }
                *solid = [here[0][0], here[0][1], here[1][0], here[1][1]];
                let walls = column.walls();
                let floor = &mut self.floors[texel];
                if column.contact > floor[0] {
                    (floor[0], floor[1]) = (column.contact, stamp.floor);
                }
                if column.roofed {
                    floor[2] = 255;
                }
                floor[3] = floor[3].max(lifted(walls[0][1].max(walls[1][1])));
            }
        }
    }
}

fn block_corner(block: usize) -> IVec2 {
    IVec2::new(block as i32 % BLOCKS, block as i32 / BLOCKS) * BLOCK
}

/// How far most of the things have moved, in columns.
fn most_common_way(before: &[Stamp], after: &[Stamp]) -> IVec2 {
    let is_same =
        |a: &Stamp, b: &Stamp| (a.look, a.floor, a.mirrored) == (b.look, b.floor, b.mirrored);
    let pairs = before.iter().zip(after).filter(|(a, b)| is_same(a, b));
    let mut ways: Vec<[i32; 2]> = pairs
        .map(|(a, b)| (b.corner - a.corner).to_array())
        .collect();
    ways.sort_unstable();
    let runs = ways.chunk_by(|a, b| a == b);
    let most = runs.max_by_key(|run| run.len());
    most.map_or(IVec2::ZERO, |run| run[0].into())
}

/// What all sheets show together.
struct Whole {
    solids: Vec<Texel>,
    floors: Vec<Texel>,
    patches: Vec<Patch>,
}

/// Lays the sheets on each other and writes down how high things are, so that the light pass can skip
/// what is below its rays. `from` is where the sun or the moon stands.
fn lay_together(sheets: &[Sheet], from: Vec3) -> Whole {
    let columns = (MAP_SIDE * MAP_SIDE) as usize;
    let (mut solids, mut floors) = (vec![[0; 4]; columns], vec![[0; 4]; columns]);
    let mut patches = vec![Patch::default(); (PATCHES * PATCHES) as usize];
    let mut roofs = vec![0; (BLOCKS * BLOCKS) as usize];
    for (block, roof) in roofs.iter_mut().enumerate() {
        let start = block_corner(block);
        let mut is_empty = true;
        for sheet in sheets.iter().filter(|sheet| sheet.filled[block]) {
            for y in start.y..start.y + BLOCK {
                let row = (y * MAP_SIDE + start.x) as usize;
                let row = row..row + BLOCK as usize;
                let (solids, floors) = (&mut solids[row.clone()], &mut floors[row.clone()]);
                let (own_solids, own_floors) = (&sheet.solids[row.clone()], &sheet.floors[row]);
                if is_empty {
                    solids.copy_from_slice(own_solids);
                    floors.copy_from_slice(own_floors);
                    continue;
                }
                let own = own_solids.iter().zip(own_floors);
                for ((solid, floor), (own_solid, own_floor)) in
                    solids.iter_mut().zip(floors).zip(own)
                {
                    lay_on(solid, floor, *own_solid, *own_floor);
                }
            }
            is_empty = false;
        }
        if is_empty {
            continue;
        }
        let mut walls = 0;
        for patch in 0..4 {
            let start = start + IVec2::new(patch % 2, patch / 2) * PATCH;
            let (mut low, mut wall, mut top, mut is_roofed) = (u8::MAX, 0, 0, false);
            for y in start.y..start.y + PATCH {
                let row = (y * MAP_SIDE + start.x) as usize;
                let row = row..row + PATCH as usize;
                for (solid, floor) in solids[row.clone()].iter().zip(&mut floors[row]) {
                    low = low.min(solid[1]);
                    top = top.max(solid[1]).max(solid[3]);
                    wall = wall.max(std::mem::take(&mut floor[3]));
                    is_roofed |= floor[2] > 0;
                }
            }
            let below = ((start.y + 1) * MAP_SIDE + start.x) as usize;
            floors[below][3] = wall;
            floors[below + 1][3] = top;
            let at = start / PATCH;
            patches[(at.y * PATCHES + at.x) as usize] = Patch {
                low,
                high: wall,
                is_roofed,
            };
            (walls, *roof) = (wall.max(walls), top.max(*roof));
        }
        note(&mut floors, block, Note::Highest, walls);
        note(&mut floors, block, Note::HighestWithRoofs, *roof);
    }
    find_beam_blockers(&mut floors, &roofs, from);
    look_beside(&mut patches);
    Whole {
        solids,
        floors,
        patches,
    }
}

fn lay_on(solid: &mut Texel, floor: &mut Texel, own_solid: Texel, own_floor: Texel) {
    if solid[1] == 0 {
        *solid = own_solid;
    } else if own_solid[1] > 0 {
        let mut here = [[solid[0], solid[1]], [solid[2], solid[3]]];
        add_stretch(&mut here, [own_solid[0], own_solid[1]]);
        add_stretch(&mut here, [own_solid[2], own_solid[3]]);
        *solid = [here[0][0], here[0][1], here[1][0], here[1][1]];
    }
    if own_floor[0] > floor[0] {
        (floor[0], floor[1]) = (own_floor[0], own_floor[1]);
    }
    (floor[2], floor[3]) = (floor[2].max(own_floor[2]), floor[3].max(own_floor[3]));
}

/// Where in the alpha of a block each of its numbers is.
#[derive(Clone, Copy)]
enum Note {
    /// Without roofs.
    Highest,
    HighestWithRoofs,
    /// Tallest possible blocker towards the beam and how far to look, in columns.
    BeamTop,
    BlockedTo,
}

fn note(floors: &mut [Texel], block: usize, note: Note, number: u8) {
    let corner = block_corner(block);
    floors[(corner.y * MAP_SIDE + corner.x + note as i32) as usize][3] = number;
}

/// Whoever stands at the edge of a patch may have something right beside them.
fn look_beside(patches: &mut [Patch]) {
    let tops: Vec<u8> = patches.iter().map(|patch| patch.high).collect();
    for (patch, high) in patches
        .iter_mut()
        .zip(highest_around(&tops, PATCHES as usize))
    {
        patch.high = high;
    }
}

/// For each field of a square the highest number in it and in the eight around it.
fn highest_around(numbers: &[u8], side: usize) -> Vec<u8> {
    let raise = |to: &mut [u8], by: &[u8]| {
        for (to, by) in to.iter_mut().zip(by) {
            *to = (*to).max(*by);
        }
    };
    let mut across = numbers.to_vec();
    for (to, row) in across.chunks_mut(side).zip(numbers.chunks(side)) {
        raise(&mut to[1..], row);
        raise(to, &row[1..]);
    }
    let mut around = across.clone();
    raise(&mut around[side..], &across);
    raise(&mut around, &across[side..]);
    around
}

/// Most of the snow lies in full light. This finds out where, so that the light pass only has to
/// look for shadows in the rest, and only at the right distance.
fn find_beam_blockers(floors: &mut [Texel], tops: &[u8], from: Vec3) {
    let (way, rise) = (from.truncate(), from.z / from.truncate().length());
    let way = way.normalize();
    let around = highest_around(tops, BLOCKS as usize);
    let steps = (0..=(BEAM_REACH / BLOCK_PIXELS) as i32).map(|step| {
        let nearest = (step as f32 * BLOCK_PIXELS - 24.0).max(0.0);
        // The edge of a shadow is as wide as `blur` in the light pass says.
        let passes_at = nearest * rise - (nearest + 48.0) * 0.06 - 1.0;
        (way * step as f32, nearest, passes_at)
    });
    let steps: Vec<(Vec2, f32, f32)> = steps.collect();
    for y in 0..BLOCKS {
        for x in 0..BLOCKS {
            let mut highest = 0;
            let mut end = 0.0;
            for (on, nearest, passes_at) in &steps {
                let at = Vec2::new(x as f32, y as f32) + 0.5 + on;
                if !is_on_a_square(at, BLOCKS) {
                    break;
                }
                let top = around[at.y as usize * BLOCKS as usize + at.x as usize];
                if top > 0 && top as f32 > *passes_at {
                    highest = highest.max(top);
                    end = nearest + 48.0;
                }
            }
            let block = (y * BLOCKS + x) as usize;
            note(floors, block, Note::BeamTop, highest);
            note(floors, block, Note::BlockedTo, (end / COLUMN) as u8);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::raster::Column;

    #[test]
    fn beam_bounds_cover_near_and_far_roofs_and_skip_empty_snow() {
        let mut floors = vec![[0; 4]; (MAP_SIDE * MAP_SIDE) as usize];
        let mut tops = vec![0; (BLOCKS * BLOCKS) as usize];
        tops[1] = 12;
        tops[6] = 68;
        find_beam_blockers(&mut floors, &tops, Vec3::new(1.0, 0.0, 0.5));

        assert_eq!(floors[Note::BeamTop as usize][3], 68);
        assert!(floors[Note::BlockedTo as usize][3] as i32 >= 7 * BLOCK);
        let clear = (BLOCK * MAP_SIDE * 2) as usize;
        assert_eq!(floors[clear + Note::BeamTop as usize][3], 0);
        assert_eq!(floors[clear + Note::BlockedTo as usize][3], 0);
    }

    /// Boxes with a gap, a roof or only a shadow, of different sizes.
    fn some_footprints() -> (Footprints, Vec<AssetId<Image>>) {
        let images = Assets::<Image>::default();
        let mut footprints = Footprints::default();
        let sizes = [(5, 9), (40, 12), (70, 90), (3, 3)];
        for (index, (x, y)) in sizes.into_iter().enumerate() {
            let column = |at: i32| Column {
                solid: match at % 7 {
                    0 => [[0; 2]; 2],
                    rest => [[0, 4 + rest as u8], [30, 40 + index as u8]],
                },
                contact: if at % 3 == 0 { 70 } else { 0 },
                roofed: index == 2 && at % 7 != 0,
            };
            let footprint = Footprint {
                corner: IVec2::new(-x / 2, -y / 2),
                size: IVec2::new(x, y),
                columns: (0..x * y).map(column).collect(),
            };
            footprints.insert(images.reserve_handle().id(), footprint);
        }
        let mut looks: Vec<_> = footprints.keys().copied().collect();
        looks.sort();
        (footprints, looks)
    }

    #[test]
    fn a_map_that_is_pushed_along_looks_like_one_that_is_drawn_anew() {
        let (footprints, looks) = some_footprints();
        let mut rng = fastrand::Rng::with_seed(5);
        let stamp = |rng: &mut fastrand::Rng| Stamp {
            look: looks[rng.usize(..looks.len())],
            corner: IVec2::new(rng.i32(-60..MAP_SIDE), rng.i32(-60..MAP_SIDE)),
            floor: rng.u8(0..12),
            mirrored: rng.bool(),
        };
        let mut things: Vec<Stamp> = (0..60).map(|_| stamp(&mut rng)).collect();
        let mut sheet = Sheet::default();
        let ways = [(0, 1), (0, 0), (8, 0), (-8, 3), (0, -5), (400, 0), (0, 0)];
        for (round, way) in ways.into_iter().cycle().take(40).enumerate() {
            things
                .iter_mut()
                .for_each(|it| it.corner += IVec2::from(way));
            // Somebody moves on their own, something goes and something comes.
            things[round].corner.x += 2;
            things.swap_remove(round / 2);
            things.push(stamp(&mut rng));
            let is_near = |it: &&Stamp| {
                let (from, to) = it.area(&footprints);
                from.cmplt(to).all()
            };
            let near: Vec<Stamp> = things.iter().filter(is_near).copied().collect();
            sheet.show(&footprints, near.clone());
            let mut anew = Sheet::default();
            anew.show(&footprints, near);
            assert!(sheet.solids == anew.solids, "round {round}");
            assert!(sheet.floors == anew.floors, "round {round}");
            assert!(sheet.filled == anew.filled, "round {round}");
        }
    }
}
