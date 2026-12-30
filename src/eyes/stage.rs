//! Sets up the world a second time out of solid things, for the camera in the head. The sprites stay
//! what the rules know. Each of them has a copy here, and nothing but this file knows about the copies.

use std::sync::Arc;

use bevy::{
    asset::{AssetEventSystems, RenderAssetUsages, embedded_asset},
    camera::primitives::Aabb,
    ecs::system::SystemParam,
    mesh::{Indices, MeshTag, MeshVertexBufferLayoutRef, PrimitiveTopology},
    platform::{collections::HashMap, time::Instant},
    prelude::*,
    reflect::TypePath,
    render::{
        RenderApp,
        mesh::allocator::MeshAllocatorSettings,
        render_resource::{
            AsBindGroup, Extent3d, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
            TextureDimension, TextureFormat,
        },
        renderer::RenderAdapterInfo,
    },
    shader::ShaderRef,
    sprite_render::{Material2d, Material2dKey, Material2dPipeline, Material2dPlugin},
    tasks::{AsyncComputeTaskPool, Task, futures::check_ready},
};

use super::{
    EyeCamera, Gaze,
    burst::{Bursts, Shape},
    follow, in_space, people,
};
use crate::{
    arms::Bullet,
    art::{
        Art, Look, Mine,
        bridge::Part,
        figures::Half,
        models::PUSHED,
        monuments::freight,
        raster::{Shell, grain, upright},
        reactor::Unit,
        shells::shell_of,
    },
    body::{Above, Stance},
    bridge::OfBridge,
    effects::Cloud,
    feed::Flying,
    furnish::Ghost,
    ground::Ground,
    iso::{Layer, Nudge, Pos},
    loot::{Drop, Rich, Trembles},
    mouse::Marked,
    own::Own,
    relief::{dot_of, haze_of},
    ride::{Late, Ride},
    room::{Shown, When},
    run::Run,
    snow::Flake,
    spots::is_in_the_pit,
    station::Roof,
    steps::Clock,
    stops::Stop,
    strangers::Stranger,
    train::{CARS, car_at},
    view::{Mood, Outlook, STAGE},
};

pub struct StagePlugin;

impl Plugin for StagePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "solid.wesl");
        app.add_plugins(Material2dPlugin::<Painted>::default())
            .init_resource::<Stage>()
            .add_systems(
                PostUpdate,
                (learn_the_looks, bake, set_up)
                    .chain()
                    .run_if(resource_exists::<Art>)
                    .after(follow)
                    .before(TransformSystems::Propagate)
                    .before(AssetEventSystems),
            );
    }

    fn finish(&self, app: &mut App) {
        let Some(drawing) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        let card = drawing.world().resource::<RenderAdapterInfo>();
        if card.name.contains("Paravirtual") {
            pack_few_together(drawing.world_mut());
        }
    }
}

/// The driver of a Mac that runs inside another one only keeps the lower 16 bits of the number of the first
/// corner. Bevy packs many meshes into one buffer, and those behind that many corners came out torn.
fn pack_few_together(world: &mut World) {
    // Keep the smaller stride as the limit for other meshes sharing the allocator.
    const CORNER: u64 = size_of::<([f32; 3], [f32; 2], [f32; 2])>() as u64;
    let mut settings = world.resource_mut::<MeshAllocatorSettings>();
    settings.max_slab_size = CORNER << 16;
    settings.large_threshold = CORNER << 16;
}

/// A mesh with a picture on it, in the way that `solid.wesl` describes.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Painted {
    #[texture(0)]
    picture: Handle<Image>,
    #[texture(1)]
    grain: Handle<Image>,
}

const SHADER: &str = "embedded://snowfear/eyes/solid.wesl";

impl Material2d for Painted {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn specialize(
        _: &Material2dPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let layout = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(1),
            Mesh::ATTRIBUTE_UV_1.at_shader_location(2),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(3),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(4),
        ])?;
        descriptor.vertex.buffers = vec![layout];
        descriptor.primitive.cull_mode = Some(Face::Back);
        Ok(())
    }
}

/// How the light pass has to take a thing. The numbers are those in `solid.wesl`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Thing,
    /// Has a dark line around it.
    Person,
    /// Is as bright as it is painted.
    Glows,
    Haze,
    /// Has the light line around what would be used.
    Marked,
    /// Only drawn so far. Glows in one colour.
    Plan,
    /// The hands of the player, right before the camera.
    Hands,
    /// Its lamp or its fire is out.
    Unlit,
}

/// Whether the camera has to look through it on its way into the head, like the flat picture does.
fn is_wall(look: Look) -> bool {
    matches!(
        look,
        Look::CarShell(_)
            | Look::CarLip
            | Look::LastCarLip
            | Look::Bulkhead
            | Look::BulkheadWindow
            | Look::Gangway
            | Look::StopGround(_)
            | Look::Roofs(_)
            | Look::Skyscraper(_)
    )
}

/// How a copy differs from the others with the same mesh.
#[derive(Clone, Copy, Debug)]
pub struct Coat {
    pub color: LinearRgba,
    /// Up to which share of its height there is anything of it.
    pub grown: f32,
    /// How much of its own fire shows on somebody who has been hit. It goes where the others have `grown`.
    pub heat: f32,
    /// Steps of ice, up to 3.
    pub rime: u8,
    pub kind: Kind,
    pub is_wall: bool,
}

impl Coat {
    pub fn new(color: impl Into<LinearRgba>, kind: Kind) -> Self {
        Self {
            color: color.into(),
            grown: 1.0,
            heat: 0.0,
            rime: 0,
            kind,
            is_wall: false,
        }
    }

    /// For the shader. Dark colours have finer steps than bright ones.
    fn tag(self) -> u32 {
        let part = |value: f32| (value.max(0.0).sqrt() * 16.0).round().min(63.0) as u32;
        let share = |value: f32| (value.clamp(0.0, 1.0) * 15.0).round() as u32;
        let LinearRgba {
            red,
            green,
            blue,
            alpha,
        } = self.color;
        let grown = match self.grown {
            _ if self.kind == Kind::Person => share(self.heat),
            1.0.. => 0,
            some => share(some).max(1),
        };
        part(red)
            | part(green) << 6
            | part(blue) << 12
            | share(alpha) << 18
            | grown << 22
            | u32::from(self.rime.min(3)) << 26
            | (self.kind as u32) << 28
            | u32::from(self.is_wall) << 31
    }
}

/// Something that can be set up any number of times.
#[derive(Clone)]
pub struct Solid {
    mesh: Handle<Mesh>,
    material: Handle<Painted>,
    /// In tiles from where it stands, with y up.
    pub bounds: (Vec3, Vec3),
    /// What the crosshair can pick out. Grass and needles can still enter
    /// the picture at its edges, so only aiming uses the smaller box.
    pub aim_bounds: (Vec3, Vec3),
    /// Its corners, three to a triangle.
    pub sides: Arc<[[Vec3; 3]]>,
}

/// The same thing with left and right changed over, for what somebody has turned.
struct Baked {
    solid: Solid,
    mirrored: Solid,
}

#[derive(Resource, Default)]
pub struct Stage {
    /// What is on the picture of a sprite, and how many steps of ice.
    looks: HashMap<AssetId<Image>, (Look, u8)>,
    /// Nothing for what has no copy.
    baked: HashMap<Look, Option<Baked>>,
    in_the_oven: HashMap<Look, Task<Option<Shell>>>,
    /// Nearest sighting of each shape that still needs a mesh.
    wanted: HashMap<Look, f32>,
    /// Small shapes for whatever is no thing.
    shapes: Option<Shapes>,
    /// Whether all of what is around is there.
    pub is_set_up: bool,
}

/// Each about one tile wide.
#[derive(Clone)]
struct Shapes {
    cube: Solid,
    ball: Solid,
    slug: Solid,
    slash: Solid,
    star: Solid,
    flare: Solid,
}

impl Stage {
    /// Whether this still has to be painted. Then somebody does it soon.
    fn want(&mut self, look: Look, away: f32) -> bool {
        let is_missing = !self.baked.contains_key(&look);
        if is_missing && !self.in_the_oven.contains_key(&look) {
            let nearest = self.wanted.entry(look).or_insert(away);
            *nearest = nearest.min(away);
        }
        is_missing
    }

    fn solid_of(&self, look: Look, mirrored: bool) -> Option<&Solid> {
        let baked = self.baked.get(&look)?.as_ref()?;
        Some(if mirrored {
            &baked.mirrored
        } else {
            &baked.solid
        })
    }

    /// The thing on a sprite.
    pub fn solid_on(&self, sprite: &Sprite) -> Option<&Solid> {
        let (look, _) = self.looks.get(&sprite.image.id())?;
        self.solid_of(*look, sprite.flip_x)
    }
}

/// Lowest and highest corner.
pub fn bounds(places: &[[f32; 3]]) -> (Vec3, Vec3) {
    (places.iter()).fold((Vec3::MAX, Vec3::MIN), |(min, max), &place| {
        (min.min(place.into()), max.max(place.into()))
    })
}

pub fn sides(places: &[[f32; 3]], indices: &[u32]) -> Arc<[[Vec3; 3]]> {
    let corners = indices.as_chunks::<3>().0.iter();
    let sides = corners.map(|side| side.map(|at| Vec3::from(places[at as usize])));
    sides.collect()
}

/// Something that is painted beside the game when it is first seen, because one body takes longer than a frame may.
pub enum Baking<Raw, Baked> {
    InTheOven(Task<Option<Raw>>),
    /// Nothing for what does not exist.
    Done(Option<Baked>),
}

impl<Raw: Send + 'static, Baked> Baking<Raw, Baked> {
    pub fn begin(bake: impl FnOnce() -> Option<Raw> + Send + 'static) -> Self {
        Self::InTheOven(AsyncComputeTaskPool::get().spawn(async move { bake() }))
    }

    /// Nothing as long as it is in the oven. What comes out of it is finished here.
    pub fn look(&mut self, finish: impl FnOnce(Raw) -> Option<Baked>) -> Option<Option<&Baked>> {
        if let Self::InTheOven(task) = self {
            *self = Self::Done(check_ready(task)?.and_then(finish));
        }
        match self {
            Self::Done(baked) => Some(baked.as_ref()),
            Self::InTheOven(_) => None,
        }
    }
}

/// One picture for every model, including the ones built by the hands.
/// A separate resource would renumber the entities used for lamp flicker.
const GRAIN: Handle<Image> = bevy::asset::uuid_handle!("c8d020a8-41b6-4488-8be1-7b9df99817da");

/// Makes meshes and pictures out of shells.
#[derive(SystemParam)]
pub struct Workshop<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    images: ResMut<'w, Assets<Image>>,
    materials: ResMut<'w, Assets<Painted>>,
}

impl Workshop<'_> {
    pub fn build(&mut self, shell: &Shell) -> Option<Solid> {
        if shell.indices.is_empty() {
            return None;
        }
        let mut picture = Image::new_uninit(
            Extent3d {
                width: shell.size.x,
                height: shell.size.y,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        picture.texture_descriptor.mip_level_count = shell.sizes;
        picture.data = Some(shell.pixels.clone());
        let picture = self.images.add(picture);
        let visible = bounds(&shell.places);
        let (aim_bounds, end) = match shell.solid {
            Some((corners, end)) => (bounds(&shell.places[..corners]), end),
            None => (visible, shell.indices.len()),
        };
        Some(Solid {
            mesh: self.mesh(shell, shell.places.clone(), shell.indices.clone(), false),
            material: self.materials.add(Painted {
                picture,
                grain: GRAIN,
            }),
            bounds: visible,
            aim_bounds,
            sides: sides(&shell.places, &shell.indices[..end]),
        })
    }

    fn mirrored(&mut self, shell: &Shell, solid: &Solid) -> Solid {
        let places: Vec<_> = shell.places.iter().map(|&[x, y, z]| [z, y, x]).collect();
        let corners = shell.indices.as_chunks::<3>().0.iter();
        let indices: Vec<_> = corners.flat_map(|it| [it[0], it[2], it[1]]).collect();
        let end = shell.solid.map_or(indices.len(), |(_, end)| end);
        Solid {
            sides: sides(&places, &indices[..end]),
            mesh: self.mesh(shell, places, indices, true),
            material: solid.material.clone(),
            bounds: (solid.bounds.0.zyx(), solid.bounds.1.zyx()),
            aim_bounds: (solid.aim_bounds.0.zyx(), solid.aim_bounds.1.zyx()),
        }
    }

    fn mesh(
        &mut self,
        shell: &Shell,
        places: Vec<[f32; 3]>,
        indices: Vec<u32>,
        mirrored: bool,
    ) -> Handle<Mesh> {
        let normals = if shell.normals.is_empty() {
            vec![[0.; 3]; places.len()]
        } else if mirrored {
            shell.normals.iter().map(|&[x, y, z]| [z, y, x]).collect()
        } else {
            shell.normals.clone()
        };
        debug_assert_eq!(normals.len(), places.len());
        self.meshes.add(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, shell.uvs.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, shell.shares.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, shell.grain.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_indices(Indices::U32(indices)),
        )
    }
}

/// The people of a round get new pictures, so this has to be done again then.
fn learn_the_looks(
    art: Res<Art>,
    gaze: Res<Gaze>,
    mut stage: ResMut<Stage>,
    mut is_known: Local<bool>,
) {
    *is_known &= !art.is_changed();
    if !*is_known && gaze.is_used {
        *is_known = true;
        stage.looks = art.looks().collect();
    }
}

/// Start close to the camera. There is only one thread on the web. Give
/// several small things a turn in the same frame but stop after a costly
/// one. Neither the order nor the budget is used by the game clock.
fn bake(
    mut stage: ResMut<Stage>,
    mut workshop: Workshop,
    time: Res<Time<Real>>,
    gaze: Res<Gaze>,
    mut painting: Local<Option<Task<Image>>>,
) {
    let stage = &mut *stage;
    let mut finish = |shell: Shell| {
        let solid = workshop.build(&shell)?;
        let mirrored = workshop.mirrored(&shell, &solid);
        Some(Baked { solid, mirrored })
    };
    stage.in_the_oven.retain(|look, task| {
        let Some(shell) = check_ready(task) else {
            return true;
        };
        stage.baked.insert(*look, shell.and_then(&mut finish));
        false
    });
    let count = if cfg!(target_arch = "wasm32") {
        12
    } else {
        6usize.saturating_sub(stage.in_the_oven.len())
    };
    if count > 0 && !stage.wanted.is_empty() {
        let mut next: Vec<_> = stage
            .wanted
            .iter()
            .map(|(look, away)| (*look, *away))
            .collect();
        next.sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
        // A rigid one-model limit turns a single slow frame into many seconds
        // of waiting on mobile GPUs. Spend at most a fifth of a frame here.
        let budget = (time.delta_secs() * 0.2).clamp(0.0025, 0.035);
        let began = Instant::now();
        for (look, _) in next.into_iter().take(count) {
            stage.wanted.remove(&look);
            if cfg!(target_arch = "wasm32") {
                stage
                    .baked
                    .insert(look, shell_of(look).and_then(&mut finish));
                if began.elapsed().as_secs_f32() >= budget {
                    break;
                }
            } else {
                let task = AsyncComputeTaskPool::get().spawn(async move { shell_of(look) });
                stage.in_the_oven.insert(look, task);
            }
        }
    }
    if stage.shapes.is_none() {
        // It takes longer than a frame. Begin with the game, so that nobody waits for it at the first look. A browser
        // has only one thread, and there it would hold up everybody's start.
        if gaze.is_used || !cfg!(target_arch = "wasm32") {
            painting.get_or_insert_with(|| {
                AsyncComputeTaskPool::get().spawn(async { grain::picture() })
            });
        }
        if gaze.is_used
            && let Some(picture) = painting.as_mut().and_then(check_ready)
        {
            *painting = None;
            workshop
                .images
                .insert(GRAIN.id(), picture)
                .expect("fixed asset ID");
            stage.shapes = shapes(&mut workshop);
        }
    }
}

fn shapes(workshop: &mut Workshop) -> Option<Shapes> {
    Some(Shapes {
        cube: workshop.build(&cube())?,
        ball: workshop.build(&ball())?,
        slug: workshop.build(&slug())?,
        slash: workshop.build(&slash())?,
        star: workshop.build(&star())?,
        flare: workshop.build(&flare())?,
    })
}

/// Something without a picture.
fn white(places: Vec<[f32; 3]>, indices: Vec<u32>) -> Shell {
    Shell {
        size: UVec2::ONE,
        sizes: 1,
        pixels: vec![255; 4],
        uvs: vec![[0.5; 2]; places.len()],
        shares: vec![[0.0; 2]; places.len()],
        grain: vec![[0.; 4]; places.len()],
        places,
        indices,
        ..default()
    }
}

/// With its middle at the place where it stands.
fn cube() -> Shell {
    let (mut places, mut indices) = (Vec::new(), Vec::new());
    for (ahead, aside) in [
        (Vec3::X, Vec3::Y),
        (Vec3::Y, Vec3::Z),
        (Vec3::Z, Vec3::X),
        (Vec3::NEG_X, Vec3::Z),
        (Vec3::NEG_Y, Vec3::X),
        (Vec3::NEG_Z, Vec3::Y),
    ] {
        let up = ahead.cross(aside);
        let first = places.len() as u32;
        for (right, high) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
            places.push((ahead * 0.5 + aside * right + up * high).into());
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }
    white(places, indices)
}

/// Turn the entire dial around for the walk back, so both faces read clockwise.
fn clock_hands(hour: f32) -> [Transform; 4] {
    let front = Transform::from_translation(upright(freight::CLOCK));
    let back = front * Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI));
    let hand = |turns: f32, forward: f32, length: f32, width: f32| {
        let turn = Quat::from_rotation_x(turns.fract() * std::f32::consts::TAU);
        Transform::from_rotation(turn)
            * Transform::from_translation(upright(Vec3::new(-forward, 0., length * 0.5 - 1.)))
                .with_scale(upright(Vec3::new(0.5, width, length + 2.)))
    };
    let small = hand(hour / 12., 4.92, 5.85, 1.26);
    let big = hand(hour, 5.5, 8.67, 0.7);
    [front * small, front * big, back * small, back * big]
}

/// A cloud, with few corners like everything else.
fn ball() -> Shell {
    const RINGS: u32 = 5;
    const AROUND: u32 = 8;
    let (mut places, mut indices) = (Vec::new(), Vec::new());
    for ring in 0..=RINGS {
        let up = ring as f32 / RINGS as f32 * std::f32::consts::PI;
        for index in 0..=AROUND {
            let turn = index as f32 / AROUND as f32 * std::f32::consts::TAU;
            let flat = Vec2::from_angle(turn) * up.sin() * 0.5;
            places.push([flat.x, -up.cos() * 0.5, flat.y]);
        }
    }
    for ring in 0..RINGS {
        for index in 0..AROUND {
            let at = ring * (AROUND + 1) + index;
            let above = at + AROUND + 1;
            indices.extend([at, above + 1, at + 1, at, above, above + 1]);
        }
    }
    white(places, indices)
}

/// A shot in the air: a round tip at the place where it is, and thinner and thinner to its end at -1 along x.
fn slug() -> Shell {
    const AROUND: u32 = 8;
    const RINGS: [[f32; 2]; 6] = [
        [0.0, 0.0],
        [-0.02, 0.3],
        [-0.07, 0.46],
        [-0.16, 0.5],
        [-0.5, 0.26],
        [-1.0, 0.0],
    ];
    let (mut places, mut indices) = (Vec::new(), Vec::new());
    for [ahead, thick] in RINGS {
        for index in 0..AROUND {
            let turn = index as f32 / AROUND as f32 * std::f32::consts::TAU;
            places.push([ahead, turn.cos() * thick, turn.sin() * thick]);
        }
    }
    for ring in 0..RINGS.len() as u32 - 1 {
        for index in 0..AROUND {
            let [a, b] = [index, (index + 1) % AROUND].map(|it| ring * AROUND + it);
            let [c, d] = [a + AROUND, b + AROUND];
            indices.extend([a, d, b, a, c, d]);
        }
    }
    white(places, indices)
}

/// The trace of the bar through the air: an arc that lies flat and points along x.
fn slash() -> Shell {
    const PARTS: u32 = 10;
    let (mut places, mut indices) = (Vec::new(), Vec::new());
    for part in 0..=PARTS {
        let turn = part as f32 / PARTS as f32 * 2.0 - 1.0;
        let bow = 1.0 - turn * turn;
        let way = Vec2::from_angle(turn * 1.15);
        for (away, up) in [(1.35 - 0.34 * bow, 0.0), (1.35, 0.05)] {
            places.push([way.x * away, up, way.y * away]);
        }
    }
    for part in 0..PARTS {
        let at = part * 2;
        let quad = [at, at + 1, at + 3, at, at + 3, at + 2];
        indices.extend(quad);
        indices.extend(quad.iter().rev());
    }
    white(places, indices)
}

/// A bright core and ragged jets of gas. The colour comes from the same
/// flash that lights the room. Alpha 200 is luminous paint in solid.wesl.
fn flare() -> Shell {
    use crate::art::raster::smooth_noise;
    const SIDE: i32 = 96;
    let corners = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y];
    let places = corners.map(|uv| (uv - Vec2::splat(0.5)).extend(0.).to_array());
    let mut shell = white(places.into(), vec![0, 1, 2, 0, 2, 3]);
    shell.size = UVec2::splat(SIDE as u32);
    shell.uvs = corners.map(|uv| uv.to_array()).into();
    shell.pixels.clear();
    for row in 0..SIDE {
        for col in 0..SIDE {
            let p = (IVec2::new(col, row).as_vec2() + 0.5) * (2. / SIDE as f32) - 1.;
            let turn = p.to_angle();
            let air = smooth_noise(p.x * 9., p.y * 9.);
            let jet = (turn * 5. + 0.47 * air).cos().max(0.).powi(14);
            let spark = (turn * 13. - 0.8).cos().max(0.).powi(34);
            let rim = 0.21 + 0.47 * jet + 0.25 * spark + 0.22 * air;
            let hot = (1. - p.length() / rim + 0.08 * air).clamp(0., 1.);
            let value = (96. + hot * 188.).min(255.) as u8;
            let alpha = if hot > 0. { 200 } else { 0 };
            shell.pixels.extend([value, value, value, alpha]);
        }
    }
    shell
}

/// The flash of a blow: long and short points around a middle, towards z.
fn star() -> Shell {
    const POINTS: [f32; 7] = [0.5, 0.3, 0.42, 0.26, 0.5, 0.34, 0.38];
    let around = POINTS.len() as u32 * 2;
    let mut places = vec![[0.0; 3]];
    for (index, away) in (POINTS.iter().flat_map(|&long| [long, 0.13])).enumerate() {
        let turn = index as f32 / around as f32 * std::f32::consts::TAU;
        places.push((Vec2::from_angle(turn) * away).extend(0.0).into());
    }
    let corners = (0..around).flat_map(|index| [0, index + 1, (index + 1) % around + 1]);
    white(places, corners.collect())
}

/// Marks a copy.
#[derive(Component)]
pub struct OnStage;

struct Copy {
    entity: Entity,
    mesh: AssetId<Mesh>,
    before: Transform,
    now: Transform,
    tag: u32,
    round: u32,
}

/// All copies, by the entity they are of and which part of it they are.
#[derive(Default)]
pub struct Copies {
    all: HashMap<(Entity, u8), Copy>,
    round: u32,
    /// Of the clock, when they were last put in place.
    step: u64,
    has_stepped: bool,
    /// How far it is from the last step to the next one.
    share: f32,
}

#[derive(SystemParam)]
pub struct Hands<'w, 's> {
    commands: Commands<'w, 's>,
    copies: Query<'w, 's, (&'static mut Transform, &'static mut MeshTag), With<OnStage>>,
}

/// Something that goes farther than this in one step has not gone, but is somewhere else now.
const JUMPS: f32 = 1.5;

impl Copies {
    /// The same for what goes along with the camera and not with the steps.
    pub fn show_at_once(
        &mut self,
        hands: &mut Hands,
        key: (Entity, u8),
        solid: &Solid,
        place: Transform,
        coat: Coat,
    ) {
        if let Some(copy) = self.all.get_mut(&key) {
            (copy.before, copy.now) = (place, place);
        }
        self.show(hands, key, solid, place, coat);
    }

    /// Move an existing part. Passing no replacement keeps its last mesh
    /// and colour while the next animation frame is still being built.
    fn keep(
        &mut self,
        hands: &mut Hands,
        key: (Entity, u8),
        place: Transform,
        wanted: Option<(AssetId<Mesh>, u32)>,
    ) -> bool {
        let Some(copy) = self.all.get_mut(&key) else {
            return false;
        };
        if let Some((mesh, _)) = wanted
            && mesh != copy.mesh
        {
            return false;
        }
        if self.has_stepped {
            let has_jumped = copy.now.translation.distance(place.translation) > JUMPS;
            copy.before = if has_jumped { place } else { copy.now };
            copy.now = place;
        }
        copy.round = self.round;
        if let Ok((mut transform, mut old)) = hands.copies.get_mut(copy.entity) {
            transform.set_if_neq(between(copy.before, copy.now, self.share));
            if let Some((_, tag)) = wanted
                && copy.tag != tag
            {
                copy.tag = tag;
                *old = MeshTag::new(tag);
            }
        }
        true
    }

    /// Shows something in this frame. What nobody shows again is taken away. The game goes in steps, and
    /// between two of them everything is on its way from one to the next.
    pub fn show(
        &mut self,
        hands: &mut Hands,
        key: (Entity, u8),
        solid: &Solid,
        place: Transform,
        coat: Coat,
    ) {
        let tag = coat.tag();
        if self.keep(hands, key, place, Some((solid.mesh.id(), tag))) {
            return;
        }
        let (min, max) = solid.bounds;
        let entity = hands.commands.spawn((
            OnStage,
            Mesh2d(solid.mesh.clone()),
            MeshMaterial2d(solid.material.clone()),
            Aabb::from_min_max(min, max),
            MeshTag::new(tag),
            place,
            STAGE,
        ));
        let copy = Copy {
            entity: entity.id(),
            mesh: solid.mesh.id(),
            before: place,
            now: place,
            tag,
            round: self.round,
        };
        if let Some(old) = self.all.insert(key, copy) {
            hands.commands.entity(old.entity).despawn();
        }
    }

    fn begin(&mut self, clock: &Clock) {
        self.round = self.round.wrapping_add(1);
        self.has_stepped = self.step != clock.taken;
        self.step = clock.taken;
        self.share = clock.share();
    }

    fn end(&mut self, hands: &mut Hands) {
        let round = self.round;
        self.all.retain(|_, copy| {
            let is_shown = copy.round == round;
            if !is_shown {
                hands.commands.entity(copy.entity).despawn();
            }
            is_shown
        });
    }
}

fn between(before: Transform, now: Transform, share: f32) -> Transform {
    if before == now {
        return now;
    }
    Transform {
        translation: before.translation.lerp(now.translation, share),
        rotation: before.rotation.slerp(now.rotation, share),
        scale: before.scale.lerp(now.scale, share),
    }
}

/// The same articulated model serves all headings in a perspective view.
/// A fallen machine has only the direction saved in its sprite.
fn pivot(look: Look, facing: Option<Vec2>) -> (Look, Quat) {
    let (fixed, direction) = match look {
        Look::Custodian(frame, worn, direction) => (Look::Custodian(frame, worn, 0), direction),
        Look::Watch(kind, pose, direction) => (Look::Watch(kind, pose, 0), direction),
        Look::Roller(land, pose, direction) => (Look::Roller(land, pose, 0), direction),
        // Only from above it counts how high it is.
        Look::Bridge(Part::FallingDeck) => return (Look::Bridge(Part::Deck), Quat::IDENTITY),
        Look::Bridge(Part::FallingGirder) => return (Look::Bridge(Part::Girder), Quat::IDENTITY),
        _ => return (look, Quat::IDENTITY),
    };
    let yaw = facing
        .filter(|v| *v != Vec2::ZERO)
        .map_or_else(|| people::eighth(direction), people::yaw_of);
    (fixed, Quat::from_rotation_y(yaw))
}

/// Tiles from the eyes at which the haze has swallowed everything, and more for what is large.
const FAR: f32 = 44.0;

/// What a sprite is besides its picture.
type Traits = (
    Option<&'static Nudge>,
    Has<Late>,
    Has<Roof>,
    Option<&'static Shown>,
    Option<&'static MeshTag>,
    Option<&'static Cloud>,
    Option<&'static Bullet>,
    Has<Ghost>,
    Option<&'static Stranger>,
    Option<&'static Drop>,
    Has<Flying>,
    Option<&'static Trembles>,
    Has<Rich>,
    Has<OfBridge>,
);

/// What one picks up flies to the hip, and that is below the picture. So on the last part of its way it is seen
/// this much higher, in pixels.
const TO_THE_EYES: f32 = 13.0;

pub(super) fn set_up(
    clock: Res<Clock>,
    own: Res<Own>,
    (outlook, mood, run, ground): (Res<Outlook>, Res<Mood>, Res<Run>, Res<Ground>),
    ride: Res<Ride>,
    marked: Res<Marked>,
    (gaze, mut bursts, camera): (
        Res<Gaze>,
        ResMut<Bursts>,
        Single<(Entity, &Transform), (With<EyeCamera>, Without<OnStage>)>,
    ),
    sprites: Query<
        (
            Entity,
            &Sprite,
            &Pos,
            &Layer,
            &Visibility,
            &Transform,
            Traits,
        ),
        (
            Without<OnStage>,
            Without<Above>,
            Without<Flake>,
            Without<Stance>,
        ),
    >,
    mut stage: ResMut<Stage>,
    mut crowd: people::Crowd,
    mut copies: Local<Copies>,
    mut hands: Hands,
) {
    crowd.own_hands.watch_scattergun(&run);
    if !gaze.is_used {
        if !copies.all.is_empty() {
            stage.is_set_up = false;
            copies.begin(&clock);
            copies.end(&mut hands);
        }
        return;
    }
    let is_out = |look: Look, tile: Vec2| match look {
        Look::HangingLamp => mood.lamps[car_at(tile.y)] < 0.4,
        Look::Stove => !run.is_burning(),
        _ => false,
    };
    copies.begin(&clock);
    let mut is_set_up = true;
    let is_inside = gaze.is_aboard(&own) && outlook.0.is_none();
    // One can walk in and out there, so one also sees in.
    let is_open = |car: usize| ground.is_door_open || ground.is_open_side(car);
    let stage = &mut *stage;
    let Some(shapes) = stage.shapes.clone() else {
        return;
    };
    for (entity, sprite, pos, layer, visibility, transform, traits) in &sprites {
        let (nudge, is_late, is_roof, shown, tag, cloud, bullet, ..) = traits;
        let (.., is_ghost, stranger, drop, is_thrown, trembles, is_rich, is_of_bridge) = traits;
        // From above one looks into the cars and houses from one side, and here from everywhere.
        let car = shown.map_or(CARS, |shown| shown.car);
        let opens = shown.is_some() && is_open(car);
        let is_there = match shown.map(|shown| shown.when) {
            // The rules change sides one step before the head is through the wall.
            Some(When::Hull { lit, open }) => {
                !is_inside && lit == run.is_lit(car) && open == run.is_docked()
            }
            Some(When::InsideThisCarOrBehind) => is_inside || opens,
            Some(When::Inside) if opens => true,
            Some(When::UnderIce) if opens => car >= run.cars_open,
            _ => is_roof || *visibility != Visibility::Hidden,
        };
        if !is_there {
            continue;
        }
        let Some(&(look, rime)) = stage.looks.get(&sprite.image.id()) else {
            continue;
        };
        // The interior ceiling follows the heights of the reactor and turbine.
        // Leave the flat snow tiles and the outside dome out of the cutaway.
        if is_roof
            && *visibility == Visibility::Hidden
            && matches!(look, Look::RoofPiece(_) | Look::Plant(_))
        {
            continue;
        }
        let lies = match layer {
            // Two of them at the same height would flicker.
            Layer::Ground => {
                let apart = (entity.index_u32() % 8) as f32 * 0.0022;
                0.3 + (nudge.map_or(0.0, |nudge| nudge.0) + 30.0) * 0.018 + apart
            }
            _ => 0.0,
        };
        // From above nobody minds that the lamps hang before one's nose.
        let hangs = if look == Look::HangingLamp { 5.0 } else { 0.0 };
        let is_picked_up = drop.is_some_and(|it| it.flies_to() == Some(own.player.who));
        let nears = match is_picked_up {
            true => (1.8 - pos.tile.distance(own.tile)).clamp(0.0, 1.3) / 1.3,
            false => 0.0,
        };
        let height =
            pos.height + ride.lift(*layer, is_late) + lies + hangs + nears * nears * TO_THE_EYES;
        let at = in_space(pos.tile, height) + trembles.map_or(Vec3::ZERO, Trembles::moves);
        let away = at.distance(gaze.eyes);
        let color = sprite.color.to_linear();
        match look {
            Look::Dot | Look::Puff(_) => {
                if away > FAR {
                    continue;
                }
                let (solid, place, coat) = match (cloud, bullet) {
                    // What one breathes out oneself hangs right before the eyes.
                    (Some(_), _) if away < 1.3 => continue,
                    (Some(_), _) => haze(&shapes, at, color, transform, tag),
                    (_, Some(bullet)) => {
                        // One that comes back from a wall no longer comes out of the gun.
                        let flies_ahead =
                            in_space(bullet.way(), 0.0).dot(gaze.ahead().with_y(0.0)) > 0.0;
                        let muzzle = bursts
                            .muzzle
                            .filter(|_| flies_ahead && bullet.is_by(own.player.who));
                        let line = match muzzle {
                            Some(muzzle) => {
                                // The rules spread a load of shot only to the sides.
                                let spreads = f32::from(u8::from(bullet.is_shot()));
                                let up = ((entity.index_u32() * 7 % 11) as f32 / 10.0 - 0.5) * 0.11;
                                flies_from(muzzle, bullet, &gaze, up * spreads)
                            }
                            None => [at, at - in_space(bullet.way(), 0.0) * 0.45],
                        };
                        let [tip, trace] = shot(line, bullet.trace(), gaze.eyes);
                        copies.show(&mut hands, (entity, 1), &shapes.ball, tip.0, tip.1);
                        (&shapes.slug, trace.0, trace.1)
                    }
                    _ => {
                        let dot = dot_of(sprite, transform, tag);
                        speck(&shapes, at, dot, *layer == Layer::Ground, away)
                    }
                };
                copies.show(&mut hands, (entity, 0), solid, place, coat);
            }
            // Around a closed car are its own bellows.
            Look::Gangway if !is_inside && !opens => {}
            // On a direct hit the sleeve comes down around the camera. Leave
            // the hot rod in the floor, the sparks and the warning in sight.
            Look::Plant(Unit::Plunger)
                if at.y < gaze.eyes.y + 0.5 && at.xz().distance(gaze.eyes.xz()) < 0.8 => {}
            // It is in the own hands.
            Look::CoreCase if run.carries_the_core() && away < 2.6 => {}
            // One sees the own bar itself.
            Look::Slash(_) if away < 1.4 => {}
            Look::Slash(direction) => {
                let turn = -f32::from(direction) * std::f32::consts::FRAC_PI_4;
                let place =
                    Transform::from_translation(at).with_rotation(Quat::from_rotation_y(turn));
                let coat = Coat::new(LinearRgba::new(0.8, 0.86, 0.9, 0.6), Kind::Glows);
                copies.show(&mut hands, (entity, 0), &shapes.slash, place, coat);
            }
            Look::Creature {
                who,
                frame,
                direction,
            } => {
                // From above the largest of them goes half away before whoever is behind it. Only the snow
                // hides somebody from close by as well.
                let is_whole =
                    stranger.is_some() && who != crate::art::creatures::Creature::Drifter;
                let alpha = if is_whole { 1.0 } else { color.alpha };
                let (color, heat) = people::flushed(color);
                let coat = Coat {
                    rime,
                    heat,
                    ..Coat::new(color.with_alpha(alpha), Kind::Person)
                };
                if away < FAR {
                    let seen = (who, frame, direction);
                    crowd.show_beast(&mut copies, &mut hands, entity, seen, at, coat);
                }
            }
            // Whoever has just died. The others have a stance.
            Look::Figure {
                skin,
                guise,
                half: Half::Dead,
                direction,
            } => {
                let coat = Coat::new(color, Kind::Person);
                let body = (skin, guise, direction);
                crowd.show_dead(&mut copies, &mut hands, entity, body, at, coat);
            }
            Look::Iced {
                skin,
                pose,
                direction,
            } => {
                let coat = Coat::new(color, Kind::Person);
                let body = (skin, pose, direction);
                crowd.show_iced(&mut copies, &mut hands, entity, body, at, coat);
            }
            Look::Figure { .. } | Look::Carried { .. } | Look::Icon(_) => {}
            _ => {
                let look = match look {
                    Look::ClosedCar { number, lit } if opens => {
                        let has_side = !ground.is_open_side(car);
                        let open = Look::OpenCar {
                            number,
                            lit,
                            has_side,
                        };
                        // It stays shut until the other one is there.
                        if stage.want(open, away) { look } else { open }
                    }
                    _ => look,
                };
                let (look, rotation) = pivot(look, stranger.map(|s| s.facing));
                let pose = Transform::from_translation(at).with_rotation(rotation);
                // The folded machine descends several seconds before it walks.
                // Give the shapes of the attack warnings a head start.
                // And those of its next phase as well, long before it breaks.
                let next = match look {
                    Look::Plant(Unit::Folded) => Some(0),
                    Look::Custodian(_, worn @ 0..2, _) => Some(worn + 1),
                    _ => None,
                };
                if let Some(worn) = next.filter(|_| away < 22.) {
                    for frame in crate::art::custodian::FRAMES {
                        stage.want(Look::Custodian(frame, worn, 0), away + 10.);
                    }
                }
                // It takes a new shape every few steps once it runs.
                if look == Look::Mine(Mine::Cart(0)) && away < 22. {
                    for piece in Mine::all() {
                        stage.want(Look::Mine(piece), away + 10.);
                    }
                }
                let Some(solid) = stage.solid_of(look, sprite.flip_x) else {
                    // The platform and the ground are anchored at a corner,
                    // many tiles from the player. Keep them ahead of props.
                    let distance = if matches!(look, Look::StopGround(_) | Look::Platform) {
                        0.
                    } else {
                        away
                    };
                    // The initial dive covers the same area as the overhead
                    // view. Finish its foreground first and let distant
                    // streets continue to bake as the lens opens.
                    let needed = if matches!(
                        look,
                        Look::Monument(_)
                            | Look::Frontage(_)
                            | Look::Freight(crate::art::monuments::freight::Part::Office(_))
                            | Look::Plant(_)
                            | Look::Wall { .. }
                    ) {
                        30.
                    } else {
                        21.
                    };
                    let pending = stage.want(look, distance);
                    if pending
                        && matches!(
                            look,
                            Look::Custodian(..)
                                | Look::Watch(..)
                                | Look::Bloom(_)
                                | Look::Roller(..)
                                | Look::Rotor(..)
                                | Look::Skater(..)
                                | Look::MineCage(_)
                                | Look::Mine(_)
                                | Look::RivalRods(_)
                                | Look::Working(..)
                                | Look::Shelter(..)
                                | Look::Strongbox(..)
                                | Look::Plant(_)
                        )
                        && copies.keep(&mut hands, (entity, 0), pose, None)
                    {
                        continue;
                    }
                    is_set_up &= !pending || distance > needed;
                    continue;
                };
                let (min, max) = solid.bounds;
                if away > FAR + (max - min).length() {
                    continue;
                }
                let is_plan = matches!(look, Look::Plan(_));
                let is_marked = marked.0 == Some(entity);
                let color = match is_plan {
                    true if is_marked => dimmed(color).mix(&LinearRgba::WHITE, 0.6),
                    true => dimmed(color),
                    false => color,
                };
                let kind = match is_marked {
                    // A line around each of its holes would be too much.
                    _ if is_plan => Kind::Plan,
                    true => Kind::Marked,
                    _ if matches!(look, Look::Custodian(..)) => Kind::Person,
                    _ if is_out(look, pos.tile) => Kind::Unlit,
                    _ => Kind::Thing,
                };
                // From above some things go half away when somebody is behind them.
                let alpha = match is_plan || is_ghost {
                    true => color.alpha * 0.55,
                    false if color.alpha > 0.0 => 1.0,
                    false => 0.0,
                };
                if alpha == 0.0 {
                    continue;
                }
                let grown = match (sprite.rect, sprite.custom_size) {
                    (Some(part), _) => part.height() / part.max.y,
                    _ => 1.0,
                };
                let coat = Coat {
                    grown,
                    rime,
                    is_wall: is_wall(look),
                    ..Coat::new(color.with_alpha(alpha), kind)
                };
                // What gives way under the blows sinks and leans over.
                let place = match is_rich || is_of_bridge {
                    true => Transform {
                        translation: at,
                        rotation: transform.rotation,
                        scale: transform.scale.xyx(),
                    },
                    false => pose,
                };
                // Right before the eyes a piece of coal would hide the stove it is for.
                let size = match is_thrown || is_picked_up {
                    true => (away * 0.45).clamp(0.25, 1.0),
                    false => 1.0,
                };
                let place = place.with_scale(place.scale * size);
                copies.show(&mut hands, (entity, 0), solid, place, coat);
                if matches!(look, Look::Freight(freight::Part::Office(_))) {
                    let black = LinearRgba::rgb(0.016, 0.012, 0.008).with_alpha(alpha);
                    for (key, hand) in (1..).zip(clock_hands(run.hour)) {
                        copies.show(
                            &mut hands,
                            (entity, key),
                            &shapes.cube,
                            place * hand,
                            Coat::new(black, Kind::Glows),
                        );
                    }
                }
                let parts = match look {
                    // From outside these belong to the hull.
                    Look::CarShell(room) if is_inside && !ground.is_open_side(car) => {
                        let mut door = place;
                        if ground.is_door_open {
                            door.translation += in_space(PUSHED / 16.0, 0.0);
                        }
                        [
                            Some((Look::NearSide(room), place)),
                            Some((Look::SideDoor, door)),
                        ]
                    }
                    Look::StopGround(stop) => [Some((Look::Roofs(stop), place)), None],
                    _ => [None, None],
                };
                // From outside the hill lies over it, and is lower at its foot.
                let is_covered =
                    look == Look::StopGround(Stop::Pit) && !is_in_the_pit(&own, &ground);
                for (key, (part, place)) in (1..).zip(parts.into_iter().flatten()) {
                    match stage.solid_of(part, false) {
                        Some(_) if is_covered => {}
                        Some(solid) => copies.show(&mut hands, (entity, key), solid, place, coat),
                        None => is_set_up &= !stage.want(part, 0.),
                    }
                }
            }
        }
    }
    // On its way into the head the camera would come close enough to look at the own back and legs.
    let is_watched = outlook.0.is_some() || gaze.away > 9.0;
    let (camera, place) = *camera;
    crowd.show_people(&mut copies, &mut hands, place, (&run, &ride), is_watched);
    bursts.muzzle = crowd.own_hands.muzzle;
    bursts.is_back = crowd.own_hands.strikes_back();
    for (slot, shape, at, coat) in bursts.shown(place) {
        let solid = match shape {
            Shape::Shard => &shapes.cube,
            Shape::Star => &shapes.star,
            Shape::Flare => &shapes.flare,
            Shape::Slash => &shapes.slash,
        };
        copies.show_at_once(&mut hands, (camera, slot), solid, at, coat);
    }
    stage.is_set_up = crowd.forget() && is_set_up;
    copies.end(&mut hands);
}

/// The light pass dims the flat picture, so there a plan is painted far brighter than it is seen.
fn dimmed(color: LinearRgba) -> LinearRgba {
    let part = |value: f32| value / (1.0 + value);
    LinearRgba {
        red: part(color.red),
        green: part(color.green),
        blue: part(color.blue),
        alpha: color.alpha,
    }
}

/// Pixels of the world on the flat picture to a tile, across it.
const ACROSS: f32 = 22.6;

/// Steam, smoke and breath.
fn haze<'a>(
    shapes: &'a Shapes,
    at: Vec3,
    tint: LinearRgba,
    transform: &Transform,
    tag: Option<&MeshTag>,
) -> (&'a Solid, Transform, Coat) {
    let (size, alpha) = haze_of(transform, tag);
    // Its edges are frayed, so it has to be larger to look as large. `cloud` in `solid.wesl` tears it up more
    // and more while it gets thinner.
    let size = size / ACROSS * 1.25;
    let place = Transform::from_translation(at).with_scale(size.xyx());
    // Dark smoke is still smoke and not a black ball.
    let [red, green, blue] = tint.to_f32_array_no_alpha().map(|it| it.max(0.25));
    let color = LinearRgba::rgb(0.55 * red, 0.64 * green, 0.7 * blue);
    let color = color.with_alpha((alpha * 1.5).min(1.0));
    (&shapes.ball, place, Coat::new(color, Kind::Haze))
}

/// The bright bullet of a shot, and the glow that it draws behind it.
fn shot([tip, end]: [Vec3; 2], color: Vec3, eyes: Vec3) -> [(Transform, Coat); 2] {
    let long = tip.distance(end).max(0.05);
    let way = (tip - end).normalize_or(Vec3::X);
    // Seen from behind it must not hide what it flies to.
    let thick = (0.022 * tip.distance(eyes)).clamp(0.02, 0.14);
    let place = |at: Vec3, size: Vec3| {
        Transform::from_translation(at)
            .with_rotation(Quat::from_rotation_arc(Vec3::X, way))
            .with_scale(size)
    };
    let core = LinearRgba::from_vec3(color.lerp(Vec3::ONE, 0.55) * 1.2);
    let color = LinearRgba::from_vec3(color);
    let shape = Vec3::new((thick * 2.4).min(long), thick * 0.6, thick * 0.6);
    [
        (
            place(tip - way * shape.x * 0.3, shape),
            Coat::new(core, Kind::Glows),
        ),
        (
            place(tip, Vec3::new(long, thick, thick)),
            Coat::new(color, Kind::Glows),
        ),
    ]
}

/// The own shots leave the gun that one sees in the hands, and go to where one looks.
fn flies_from(muzzle: Vec3, bullet: &Bullet, gaze: &Gaze, up: f32) -> [Vec3; 2] {
    /// Tiles after which it is in the line of sight.
    const MEETS: f32 = 4.0;
    let (tile, gone) = bullet.flown();
    let long = 1.1 + 0.4 * bullet.pierces() as f32;
    let way = in_space(bullet.way(), 0.0);
    let look = gaze.ahead();
    let climbs = look.y / look.xz().length().max(0.35) + up;
    let sight = |gone_there: f32| {
        let at = in_space(tile, 0.0) - way * (gone - gone_there);
        let far = at.xz().distance(gaze.eyes.xz());
        at.with_y((gaze.eyes.y + climbs * far).max(0.2))
    };
    let from = (muzzle - gaze.eyes).dot(way).max(0.1);
    let beside = muzzle - sight(from);
    // Closer to the muzzle there is only its flash.
    [gone.max(from + 0.35), (gone - long).max(from + 0.05)].map(|gone_there| {
        let still = 1.0 - (gone_there - from) / MEETS;
        sight(gone_there) + beside * still.clamp(0.0, 1.0)
    })
}

/// Sparks, splinters, drops, and footprints in the snow.
fn speck(
    shapes: &Shapes,
    at: Vec3,
    (size, color): (Vec2, LinearRgba),
    is_flat: bool,
    away: f32,
) -> (&Solid, Transform, Coat) {
    // Right before the eyes a drop would be as large as a head.
    let size = size / ACROSS * (away * 0.25).clamp(0.1, 0.75);
    let scale = match is_flat {
        true => Vec3::new(size.x, 0.01, size.x),
        // What is drawn as a stroke is a stroke along the way of the wind, and no slab.
        false if size.x > size.y => Vec3::new(size.x, size.y * 0.6, size.y * 0.6),
        false => Vec3::new(size.x, size.y, size.x),
    };
    // Whatever is brighter than white has been cut off on its way here, see `squeezed`. What is left of the red of
    // an ember is yellow, so it gets its colour back.
    let is_ember = color.red >= 1.0 && color.blue < 0.4;
    let is_hot = is_ember || color.red.max(color.green).max(color.blue) > 1.0;
    let kind = if is_hot { Kind::Glows } else { Kind::Thing };
    let color = match is_ember {
        true => LinearRgba {
            green: color.green * color.green * 0.42,
            blue: color.blue * 0.4,
            ..color
        },
        false => color,
    };
    let place = Transform::from_translation(at).with_scale(scale);
    (&shapes.cube, place, Coat::new(color, kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needles_stay_visible_after_the_trunk_leaves_the_picture() {
        use bevy::{camera::primitives::MeshAabb, ecs::system::RunSystemOnce};

        let mut world = World::new();
        world.init_resource::<Assets<Mesh>>();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Assets<Painted>>();
        world
            .run_system_once(|mut workshop: Workshop, mut hands: Hands| {
                let shell = shell_of(Look::Tree(1)).unwrap();
                let tree = workshop.build(&shell).unwrap();
                let mirror = workshop.mirrored(&shell, &tree);
                let mut copies = Copies::default();
                for (key, solid) in [(0, tree), (1, mirror)] {
                    assert_ne!(solid.bounds, solid.aim_bounds);
                    copies.show(
                        &mut hands,
                        (Entity::PLACEHOLDER, key),
                        &solid,
                        Transform::IDENTITY,
                        Coat::new(LinearRgba::WHITE, Kind::Thing),
                    );
                }
            })
            .unwrap();
        let mut visible = world.query::<(&Mesh2d, &Aabb)>();
        let meshes = world.resource::<Assets<Mesh>>();
        assert_eq!(visible.iter(&world).count(), 2);
        for (mesh, shown) in visible.iter(&world) {
            assert_eq!(Some(*shown), meshes.get(&mesh.0).unwrap().get_aabb());
        }
    }

    #[test]
    fn a_single_mesh_turns_freely_in_first_person() {
        use crate::art::{
            custodian::Frame,
            watch::{Kind, Pose},
        };
        for eighth in 0..8 {
            let axis = Vec2::from_angle(f32::from(eighth) * std::f32::consts::FRAC_PI_4);
            for (look, canonical) in [
                (
                    Look::Roller(crate::stops::Land::Works, 2, eighth),
                    Look::Roller(crate::stops::Land::Works, 2, 0),
                ),
                (
                    Look::Custodian(Frame::Pressure, 1, eighth),
                    Look::Custodian(Frame::Pressure, 1, 0),
                ),
                (
                    Look::Watch(Kind::Ballista, Pose::Wind, eighth),
                    Look::Watch(Kind::Ballista, Pose::Wind, 0),
                ),
            ] {
                for facing in [None, Some(Vec2::ZERO), Some(Vec2::from_angle(0.317))] {
                    let (mesh, rotation) = pivot(look, facing);
                    assert_eq!(mesh, canonical);
                    let wanted = facing.filter(|v| *v != Vec2::ZERO).unwrap_or(axis);
                    assert!((rotation * Vec3::X).distance(in_space(wanted, 0.)) < 0.00001);
                }
            }
        }
    }

    #[test]
    fn a_coat_goes_into_the_tag_as_the_shader_reads_it() {
        let coat = Coat {
            color: LinearRgba::new(1.0, 0.25, 4.0, 1.0),
            grown: 0.4,
            heat: 0.0,
            rime: 2,
            kind: Kind::Marked,
            is_wall: true,
        };
        let tag = coat.tag();
        let part = |from: u32| ((tag >> from & 63) as f32 / 16.0).powi(2);
        assert_eq!([part(0), part(6), part(12)], [1.0, 0.25, 4.0]);
        assert_eq!(
            [
                tag >> 18 & 15,
                tag >> 22 & 15,
                tag >> 26 & 3,
                tag >> 28 & 7,
                tag >> 31,
            ],
            [15, 6, 2, 4, 1]
        );
        let whole = Coat::new(LinearRgba::WHITE, Kind::Thing).tag();
        assert_eq!(whole >> 22 & 15, 0, "nothing is cut off");
    }
}
