//! Renders the world to a small canvas, lights it at the same size and then enlarges the result. The view
//! through one's own eyes goes the same way with a canvas and a camera of its own.

mod range;
mod warnings;

use bevy::{
    asset::{AssetEventSystems, embedded_asset},
    camera::{
        CameraUpdateSystems, RenderTarget,
        visibility::{RenderLayers, VisibilitySystems},
    },
    image::ImageSampler,
    prelude::*,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, ShaderType, TextureFormat},
    shader::ShaderRef,
    sprite_render::{Material2d, Material2dPlugin},
    tasks::{AsyncComputeTaskPool, Task, futures::check_ready},
    window::PrimaryWindow,
};

use crate::{
    art::bridge::DEEP,
    eyes::{EyeCamera, Eyes, Gaze, NEAR, follow},
    frost::frost_image,
    ground::Ground,
    iso::{project, to_pixel, unproject},
    journey::Motion,
    lamps::{
        Figures, Lamps, MAX_FIGURES, MAX_LAMPS, Reach, choose_shades, gather_figures, gather_lamps,
    },
    own::Own,
    relief::{MAP_SIDE, ReliefMap, look_around_lamps, map_surroundings},
    route_table::ShownTable,
    run::Run,
    sky::Sky,
    snow::STORM,
    stops::Stop,
    train::CARS,
};

const SCREEN: RenderLayers = RenderLayers::layer(1);
pub const LIGHT_TABLE: RenderLayers = RenderLayers::layer(2);
const GLOW_PREFILTER_TABLE: RenderLayers = RenderLayers::layer(4);
const GLOW_TABLE: RenderLayers = RenderLayers::layer(5);
/// What only the camera in the head sees.
pub const STAGE: RenderLayers = RenderLayers::layer(3);
/// Keep room over the player's head for tall structures and telegraphed attacks.
const CANVAS_HEIGHT: f32 = 342.0;
const CANVAS_MIN_WIDTH: f32 = 430.0;
/// The camera looks this far above the ground.
const EYES: f32 = 26.0;

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "light.wesl");
        embedded_asset!(app, "glow_prefilter.wesl");
        embedded_asset!(app, "glow.wesl");
        embedded_asset!(app, "enlarge.wesl");
        app.add_plugins((
            Material2dPlugin::<LightMaterial>::default(),
            Material2dPlugin::<GlowPrefilterMaterial>::default(),
            Material2dPlugin::<GlowMaterial>::default(),
            Material2dPlugin::<EnlargeMaterial>::default(),
        ))
        .add_systems(PreStartup, spawn_cameras)
        .add_systems(
            PostUpdate,
            (fit_canvas, aim_camera, follow)
                .chain()
                .before(CameraUpdateSystems)
                .before(TransformSystems::Propagate)
                .before(AssetEventSystems),
        )
        .add_systems(
            PostUpdate,
            // The hull can be gone this frame and the inside visible.
            // Read inherited visibility after Bevy propagates that change,
            // so the light and shadow maps match the sprites on the sill.
            (
                gather_lamps,
                choose_shades,
                gather_figures,
                map_surroundings,
                look_around_lamps,
                shine,
            )
                .chain()
                .after(VisibilitySystems::VisibilityPropagate)
                .before(AssetEventSystems),
        );
    }
}

/// A light source at an entity's position.
#[derive(Component, Clone, Copy)]
pub struct Glow {
    pub color: Vec3,
    /// In canvas pixels.
    pub radius: f32,
    pub power: f32,
    pub flicker: f32,
    /// Height above the entity in pixels, for lights without a halo.
    pub lift: f32,
    /// Gets its light from the boiler, like the car it is in.
    pub in_train: bool,
    /// Lit air around the lamp itself.
    pub halo: Option<Halo>,
}

impl Glow {
    /// Steady, at the entity itself, and without a halo.
    pub const fn new(color: Vec3, radius: f32, power: f32) -> Self {
        Self {
            color,
            radius,
            power,
            flicker: 0.0,
            lift: 0.0,
            in_train: false,
            halo: None,
        }
    }

    pub const fn flickers(self, flicker: f32) -> Self {
        Self { flicker, ..self }
    }

    pub const fn lifted(self, lift: f32) -> Self {
        Self { lift, ..self }
    }

    pub const fn in_train(self) -> Self {
        Self {
            in_train: true,
            ..self
        }
    }

    pub const fn halo(self, radius: f32, power: f32, lift: f32) -> Self {
        let halo = Some(Halo {
            radius,
            power,
            lift,
        });
        Self { halo, ..self }
    }
}

#[derive(Clone, Copy)]
pub struct Halo {
    pub radius: f32,
    pub power: f32,
    /// Height of the lamp above the entity in pixels. The light of the lamp comes from there too.
    pub lift: f32,
}

#[derive(Resource, Default)]
pub struct Mood {
    pub sky: Sky,
    pub aurora: f32,
    /// Light without a source in roofed places.
    pub indoors: Vec3,
    /// How far into a tunnel the train is.
    pub tunnel: f32,
    /// How dark a roof over the player makes it, 0 to 1.
    pub roofed: f32,
    /// How bright the lamps of each car are, 0 to 1.
    pub lamps: [f32; CARS],
    /// Frost creeping in from the screen edges, 0 to 1.
    pub cold: f32,
    /// How far the colours have gone out of the picture because one lies there, 0 to 1.
    pub lifeless: f32,
    /// How much of the warmth still runs through it after one has got up again, 1 to 0.
    pub revival: f32,
    /// 1 = black screen.
    pub fade: f32,
    pub shake: f32,
    /// The picture is pushed this far, in pixels.
    pub push: Vec2,
    /// The edge of the picture is red on this side, y up. The length says how far, up to 1.
    pub blow: Vec2,
}

/// Where the camera looks, in tiles.
#[derive(Resource, Default)]
pub struct Focus(pub Vec2);

/// A place outside the train that is looked at instead of the player.
#[derive(Resource, Default, PartialEq)]
pub struct Outlook(pub Option<Vec2>);

/// Beside the engine.
pub const TITLE_VIEW: Vec2 = Vec2::new(9.85, -10.0);

#[derive(ShaderType, Clone, Copy, Default, Debug)]
struct Light {
    /// Position and radius in pixels of model space.
    place: Vec4,
    /// And power.
    color: Vec4,
    /// Radius and power of the halo, reach, shadow mode (0 none, 1 scenery, 2 also figures).
    halo: Vec4,
    /// From the source to the focus, then the radius there. Zero for a bare bulb.
    cone: Vec4,
}

#[derive(ShaderType, Clone, Copy, Default, Debug)]
struct Figure {
    /// Position in model space, and the light in which it throws a shadow.
    place: Vec4,
    /// First column, how dark the shadow is, and how far it goes from its place with 128 times its height.
    corner: Vec4,
}

#[derive(ShaderType, Clone, Debug, Default)]
struct Lighting {
    fill: Vec4,
    indoors: Vec4,
    beam: Vec4,
    /// Where the beam comes from. The first two parts have a length of 1.
    beam_from: Vec4,
    /// First column of the relief map, its side and the northern light.
    map: Vec4,
    /// Position of the canvas centre on the screen plane of the world, and the way to where a blow
    /// came from. Both with y down.
    camera: Vec4,
    /// Canvas width and height in pixels of the world, cold, fade.
    canvas: Vec4,
    /// Number of lights, seconds, number of figures, low warmth warning.
    count: Vec4,
    /// Through one's own eyes: the camera, and the picture in front of it. See `light.wesl`.
    eye: Vec4,
    ahead: Vec4,
    aside: Vec4,
    above: Vec4,
    /// How far the wind has gone along both axes, how hard it blows at the moment, and the storm.
    wind: Vec4,
    /// The gorge under the bridge: where its far and its near edge are along the line, and how deep it is. And
    /// how much of the mist outside one sees out of the train, 0 to 1.
    gorge: Vec4,
    /// The numbers of the lamps whose light can show: outside, under a roof, and those with a halo.
    shown: [Vec4; MAX_LAMPS],
    /// Three lamp counts and the number of people at the front of the figure sheet.
    shown_count: Vec4,
    lights: [Light; MAX_LAMPS],
    figures: [Figure; MAX_FIGURES],
    warnings: warnings::Floor,
    glaze: crate::stops::glaze::Glaze,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct LightMaterial {
    #[uniform(0)]
    lighting: Lighting,
    #[texture(1, filterable = false)]
    canvas: Handle<Image>,
    #[texture(2)]
    solids: Handle<Image>,
    #[texture(3)]
    frost: Handle<Image>,
    #[texture(4)]
    floors: Handle<Image>,
    #[texture(5)]
    ways: Handle<Image>,
    #[texture(6)]
    figures: Handle<Image>,
    #[texture(7)]
    mountains: Handle<Image>,
}

impl Material2d for LightMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://snowfear/light.wesl".into()
    }
}

/// What shines in the lit canvas, averaged in four-by-four blocks.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct GlowPrefilterMaterial {
    #[texture(0, filterable = false)]
    canvas: Handle<Image>,
}

impl Material2d for GlowPrefilterMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://snowfear/glow_prefilter.wesl".into()
    }
}

/// What shines in the prefiltered canvas, washed out and much smaller.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct GlowMaterial {
    #[texture(0)]
    canvas: Handle<Image>,
}

impl Material2d for GlowMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://snowfear/glow.wesl".into()
    }
}

/// Shows the lit canvas in the window, and the glow over it.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct EnlargeMaterial {
    #[texture(0)]
    canvas: Handle<Image>,
    #[texture(1)]
    #[sampler(2)]
    glow: Handle<Image>,
}

impl Material2d for EnlargeMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://snowfear/enlarge.wesl".into()
    }
}

#[derive(Component)]
pub struct WorldCamera;

#[derive(Component)]
struct LightCamera;

/// The quad on which the light pass is drawn.
#[derive(Component)]
struct LightTable;

#[derive(Component)]
struct GlowPrefilterCamera;

/// The quad on which the glow prefilter is drawn.
#[derive(Component)]
struct GlowPrefilterTable;

#[derive(Component)]
struct GlowCamera;

/// The quad on which the glow is drawn.
#[derive(Component)]
struct GlowTable;

/// The quad that shows the lit canvas in the window.
#[derive(Component)]
struct Canvas;

/// For a canvas of this many pixels of the world.
fn canvas_image(size: UVec2) -> Image {
    Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None)
}

/// Through one's own eyes there are so many samples along each side of a pixel. Whatever is thinner than a pixel would
/// otherwise be hit in one place and missed in the next, and flicker with every step. `SAMPLES` in light.wesl.
const SAMPLES: u32 = 2;

/// The canvas through one's own eyes. Alpha gives the distance, RGB carries both the
/// paint and the direction and gloss of its surface. See `enamel` in eyes/solid.wesl.
fn deep_canvas_image(size: UVec2) -> Image {
    Image::new_target_texture(size.x, size.y, TextureFormat::Rgba32Float, None)
}

/// Pixels of model space that the snow on the ground goes each second where nothing blows, and in the storm.
const CALM_AND_STORM: [f32; 2] = [26.0, 150.0];

/// Each pixel of it stands for a square with this side in the lit canvas.
const GLOW_SCALE: u32 = 8;
/// The prefilter averages this many pixels of the lit canvas into one pixel.
const GLOW_PREFILTER_SCALE: u32 = 4;

fn glow_image(size: UVec2) -> Image {
    Image {
        sampler: ImageSampler::linear(),
        ..canvas_image(size)
    }
}

fn spawn_cameras(
    mut commands: Commands,
    map: Res<ReliefMap>,
    figures: Res<Figures>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut light_materials: ResMut<Assets<LightMaterial>>,
    mut glow_prefilter_materials: ResMut<Assets<GlowPrefilterMaterial>>,
    mut glow_materials: ResMut<Assets<GlowMaterial>>,
    mut enlarge_materials: ResMut<Assets<EnlargeMaterial>>,
) {
    let size = UVec2::new(427, 240);
    let [canvas, lit] = [(); 2].map(|_| images.add(canvas_image(size)));
    let glow_prefilter = images.add(glow_image(UVec2::splat(2)));
    let glow = images.add(glow_image(UVec2::splat(2)));
    commands.spawn((
        Camera2d,
        Camera {
            order: -4,
            clear_color: ClearColorConfig::Custom(Color::srgb_u8(60, 80, 100)),
            ..default()
        },
        RenderTarget::Image(canvas.clone().into()),
        Msaa::Off,
        WorldCamera,
    ));
    // The 2D pipeline draws whatever a camera sees, so that Bevy's whole renderer for 3D can stay out.
    commands.spawn((
        Camera2d,
        Camera {
            order: -5,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            near: NEAR,
            far: 120.0,
            ..default()
        }),
        RenderTarget::Image(images.add(deep_canvas_image(UVec2::splat(2))).into()),
        Msaa::Off,
        EyeCamera,
        STAGE,
    ));
    commands.spawn((
        Camera2d,
        Camera {
            order: -3,
            ..default()
        },
        RenderTarget::Image(lit.clone().into()),
        Msaa::Off,
        LightCamera,
        LIGHT_TABLE,
    ));
    commands.spawn((
        Camera2d,
        Camera {
            order: -2,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        RenderTarget::Image(glow_prefilter.clone().into()),
        Msaa::Off,
        GlowPrefilterCamera,
        GLOW_PREFILTER_TABLE,
    ));
    commands.spawn((
        Camera2d,
        Camera {
            order: -1,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        RenderTarget::Image(glow.clone().into()),
        Msaa::Off,
        GlowCamera,
        GLOW_TABLE,
    ));
    commands.spawn((Camera2d, Msaa::Off, IsDefaultUiCamera, SCREEN));
    let quad = meshes.add(Rectangle::new(1.0, 1.0));
    commands.spawn((
        LightTable,
        Mesh2d(quad.clone()),
        MeshMaterial2d(light_materials.add(LightMaterial {
            lighting: Lighting::default(),
            canvas,
            solids: map.solids.clone(),
            frost: images.add(frost_image(UVec2::splat(2))),
            floors: map.floors.clone(),
            ways: map.ways.clone(),
            figures: figures.columns.clone(),
            mountains: default(),
        })),
        LIGHT_TABLE,
    ));
    commands.spawn((
        GlowPrefilterTable,
        Mesh2d(quad.clone()),
        MeshMaterial2d(glow_prefilter_materials.add(GlowPrefilterMaterial {
            canvas: lit.clone(),
        })),
        GLOW_PREFILTER_TABLE,
    ));
    commands.spawn((
        GlowTable,
        Mesh2d(quad.clone()),
        MeshMaterial2d(glow_materials.add(GlowMaterial {
            canvas: lit.clone(),
        })),
        GLOW_TABLE,
    ));
    commands.spawn((
        Canvas,
        Mesh2d(quad),
        MeshMaterial2d(enlarge_materials.add(EnlargeMaterial { canvas: lit, glow })),
        SCREEN,
    ));
}

/// Screen pixels for each pixel of the world.
pub fn zoom(window: UVec2) -> f32 {
    let by_height = (window.y as f32 / CANVAS_HEIGHT).round();
    let by_width = (window.x as f32 / CANVAS_MIN_WIDTH).floor();
    by_height.min(by_width).max(1.0)
}

/// Pixels of the world that a window shows. An even canvas keeps the world camera on whole pixels.
pub fn canvas_size(window: UVec2) -> UVec2 {
    canvas_at(window, zoom(window))
}

fn canvas_at(window: UVec2, zoom: f32) -> UVec2 {
    (window.as_vec2() / zoom / 2.0).ceil().as_uvec2() * 2
}

/// The share of the way to the pointer that the picture moves outside, and how far at most, in pixels
/// of the world. It ends at the same place on every screen, because creatures come from beyond it.
const LEANS: f32 = 0.3;
pub const LEANS_UP_TO: Vec2 = Vec2::new(56.0, 32.0);

/// How far the picture moves for a pointer that is so many pixels of the world from its middle, in tiles.
pub fn lean(from_middle: Vec2) -> Vec2 {
    unproject((from_middle * LEANS).clamp(-LEANS_UP_TO, LEANS_UP_TO), 0.0)
}

/// Screen pixels for each pixel of the canvas through one's own eyes. It is about this many pixels high, so its
/// edges have small steps like the paint, and a large screen costs no more than a small one.
fn deep_zoom(window: UVec2) -> u32 {
    const HEIGHT: f32 = 540.0;
    // Never each pixel of its own: then a small window would cost more than a large one.
    (window.y as f32 / HEIGHT).round().max(2.0) as u32
}

/// How high a person or a creature is, in pixels of the world.
const FIGURE: f32 = 50.0;

/// Whether nothing shows of somebody who stands there, wherever the player points.
pub fn is_out_of_the_picture(tile: Vec2, player: Vec2, window: UVec2) -> bool {
    let away = (project(tile, 0.0) - project(player, EYES)).abs();
    let edge = canvas_size(window).as_vec2() / 2.0 + LEANS_UP_TO + FIGURE;
    away.x > edge.x || away.y > edge.y
}

/// The place of the world camera's plane that shows under a cursor, both in physical pixels of the
/// window and with the canvas around its middle.
pub fn under_cursor(cursor: Vec2, window: &Window, camera: &Transform) -> Vec2 {
    let size = window.physical_size();
    let from_middle = (cursor - size.as_vec2() / 2.0) / zoom(size);
    camera.translation.truncate() + Vec2::new(from_middle.x, -from_middle.y)
}

fn fit_canvas(
    window: Single<&Window, With<PrimaryWindow>>,
    (eyes, gaze, route_table, run): (Res<Eyes>, Res<Gaze>, Res<ShownTable>, Res<Run>),
    mut world_camera: Single<(&mut RenderTarget, &mut Projection, &mut Camera), With<WorldCamera>>,
    mut deep_camera: Single<
        (&mut RenderTarget, &mut Camera),
        (With<EyeCamera>, Without<WorldCamera>),
    >,
    mut light_camera: Single<
        (&mut RenderTarget, &mut Projection),
        (
            With<LightCamera>,
            Without<WorldCamera>,
            Without<EyeCamera>,
            Without<GlowPrefilterCamera>,
            Without<GlowCamera>,
        ),
    >,
    mut glow_prefilter_camera: Single<
        (&mut RenderTarget, &mut Projection, &mut Camera),
        (
            With<GlowPrefilterCamera>,
            Without<WorldCamera>,
            Without<EyeCamera>,
            Without<GlowCamera>,
        ),
    >,
    mut glow_camera: Single<
        (&mut RenderTarget, &mut Projection, &mut Camera),
        (With<GlowCamera>, Without<WorldCamera>, Without<EyeCamera>),
    >,
    (table, glow_prefilter_table, glow_table, canvas): (
        Single<
            (
                &mut Transform,
                &mut Visibility,
                &MeshMaterial2d<LightMaterial>,
            ),
            With<LightTable>,
        >,
        Single<
            (&mut Transform, &MeshMaterial2d<GlowPrefilterMaterial>),
            (With<GlowPrefilterTable>, Without<LightTable>),
        >,
        Single<
            (&mut Transform, &MeshMaterial2d<GlowMaterial>),
            (
                With<GlowTable>,
                Without<LightTable>,
                Without<GlowPrefilterTable>,
            ),
        >,
        Single<
            (&mut Transform, &MeshMaterial2d<EnlargeMaterial>),
            (
                With<Canvas>,
                Without<LightTable>,
                Without<GlowPrefilterTable>,
                Without<GlowTable>,
            ),
        >,
    ),
    mut images: ResMut<Assets<Image>>,
    (
        mut light_materials,
        mut glow_prefilter_materials,
        mut glow_materials,
        mut enlarge_materials,
    ): (
        ResMut<Assets<LightMaterial>>,
        ResMut<Assets<GlowPrefilterMaterial>>,
        ResMut<Assets<GlowMaterial>>,
        ResMut<Assets<EnlargeMaterial>>,
    ),
    mut painting: Local<Option<Task<Image>>>,
    (mut fitted, mut deep_fitted, mut frosted): (
        Local<(UVec2, f32, Eyes, bool, f32)>,
        Local<UVec2>,
        Local<UVec2>,
    ),
) {
    let physical = window.physical_size();
    let zoom = match run.tries.flying && run.tries.wide {
        true => (zoom(physical) / 3.0).round().max(1.0),
        false => zoom(physical),
    };
    let deep_zoom = deep_zoom(physical);
    let deep_size = physical.map(|side| side.div_ceil(deep_zoom).next_multiple_of(2));
    // It draws before anybody sees it, see `WARMS_UP`.
    // The route table takes the place of the world, and then nobody has to draw that.
    let has_table = route_table.is_on();
    let is_used = gaze.is_used && physical.min_element() > 0 && !has_table;
    let (deep_target, camera) = &mut *deep_camera;
    if camera.is_active != is_used {
        camera.is_active = is_used;
    }
    if is_used && *deep_fitted != physical {
        *deep_fitted = physical;
        **deep_target =
            RenderTarget::Image(images.add(deep_canvas_image(deep_size * SAMPLES)).into());
    }
    if let Some(mut material) = light_materials.get_mut(&table.2.0)
        && material.mountains == Handle::default()
    {
        // Paint it while the game starts, and only hand it to the graphics card if somebody looks. A browser has only
        // one thread, so there it waits for that too.
        if is_used || !cfg!(target_arch = "wasm32") {
            painting.get_or_insert_with(|| {
                AsyncComputeTaskPool::get().spawn(async { range::picture() })
            });
        }
        if is_used && let Some(range) = painting.as_mut().and_then(check_ready) {
            material.mountains = images.add(range);
            *painting = None;
        }
    }
    let wanted = (physical, window.scale_factor(), *eyes, has_table, zoom);
    if wanted == *fitted || physical.min_element() == 0 {
        return;
    }
    *fitted = wanted;
    let is_deep = *eyes == Eyes::Own && !has_table;
    let size = canvas_at(physical, zoom);
    let (target, lens, camera) = &mut *world_camera;
    let world = images.add(canvas_image(size));
    **target = RenderTarget::Image(world.clone().into());
    // Otherwise Bevy finds out one frame later how large the new canvas is.
    lens.set_changed();
    camera.is_active = !is_deep && !has_table;
    let (seen, lit_size, zoom) = match &**deep_target {
        RenderTarget::Image(seen) if is_deep => (seen.handle.clone(), deep_size, deep_zoom as f32),
        _ => (world, size, zoom),
    };
    let lit = images.add(canvas_image(lit_size));
    let (target, lens) = &mut *light_camera;
    **target = RenderTarget::Image(lit.clone().into());
    lens.set_changed();
    let (mut transform, mut visibility, material) = table.into_inner();
    *visibility = match has_table {
        true => Visibility::Hidden,
        false => Visibility::Inherited,
    };
    if let Some(mut material) = light_materials.get_mut(&material.0) {
        material.canvas = seen;
        if *frosted != size {
            *frosted = size;
            material.frost = images.add(frost_image(size));
        }
        material.lighting.canvas.x = size.x as f32;
        material.lighting.canvas.y = size.y as f32;
    }
    transform.scale = lit_size.as_vec2().extend(1.0);
    // From above the lamps have their halos, and nothing is as bright as to need more.
    let (target, lens, camera) = &mut *glow_prefilter_camera;
    let is_washed = is_deep || has_table;
    camera.is_active = is_washed;
    let prefilter_size = match is_washed {
        true => lit_size.map(|side| side.div_ceil(GLOW_PREFILTER_SCALE)),
        false => UVec2::splat(2),
    };
    let glow_prefilter = images.add(glow_image(prefilter_size));
    **target = RenderTarget::Image(glow_prefilter.clone().into());
    lens.set_changed();
    let (mut transform, material) = glow_prefilter_table.into_inner();
    if let Some(mut material) = glow_prefilter_materials.get_mut(&material.0) {
        material.canvas = lit.clone();
    }
    transform.scale = prefilter_size.as_vec2().extend(1.0);
    let (target, lens, camera) = &mut *glow_camera;
    camera.is_active = true;
    let glow_size = lit_size.map(|side| side.div_ceil(GLOW_SCALE));
    let glow = images.add(glow_image(glow_size));
    **target = RenderTarget::Image(glow.clone().into());
    lens.set_changed();
    let (mut transform, material) = glow_table.into_inner();
    if let Some(mut material) = glow_materials.get_mut(&material.0) {
        material.canvas = glow_prefilter;
    }
    transform.scale = glow_size.as_vec2().extend(1.0);
    let (mut transform, material) = canvas.into_inner();
    if let Some(mut material) = enlarge_materials.get_mut(&material.0) {
        material.canvas = lit;
        material.glow = glow;
    }
    let pixel = zoom / window.scale_factor();
    transform.scale = (lit_size.as_vec2() * pixel).extend(1.0);
}

pub fn aim_camera(
    focus: Res<Focus>,
    mood: Res<Mood>,
    time: Res<Time>,
    own: Res<Own>,
    mut camera: Single<&mut Transform, With<WorldCamera>>,
    mut ahead: Local<Vec2>,
) {
    let jolt = Vec2::new(
        (time.elapsed_secs() * 71.0).sin(),
        (time.elapsed_secs() * 57.0).cos(),
    ) * mood.shake
        + mood.push;
    // The camera steps in the same frames as the player, or the player would shiver on the screen.
    let at = project(own.tile, EYES);
    let wanted = project(focus.0, EYES) - at;
    if wanted.distance(*ahead) > 0.8 {
        *ahead = wanted.round();
    }
    let target = to_pixel(at) + *ahead + jolt.round();
    camera.translation = target.extend(camera.translation.z);
}

/// Whether anything so close to a place, in pixels of model space, can be in the picture through one's own eyes.
fn can_show(camera: &Transform, lens: &PerspectiveProjection, place: Vec3, radius: f32) -> bool {
    let at = camera.rotation.inverse() * (place.xzy() / 16.0 - camera.translation);
    let radius = radius / 16.0;
    let half = (lens.fov / 2.0).tan();
    // How far it is outside of one side of the picture. All of them go through the camera.
    let outside = |across: f32, half: f32| (across.abs() + at.z * half) / half.hypot(1.0);
    at.z < radius
        && outside(at.x, half * lens.aspect_ratio) < radius
        && outside(at.y, half) < radius
}

fn shine(
    mood: Res<Mood>,
    time: Res<Time>,
    run: Res<Run>,
    lamps: Res<Lamps>,
    figures: Res<Figures>,
    signals: warnings::Signals,
    map: Res<ReliefMap>,
    eyes: Res<Eyes>,
    (motion, gaze, own, ground): (Res<Motion>, Res<Gaze>, Res<Own>, Res<Ground>),
    camera: Single<&Transform, With<WorldCamera>>,
    deep_camera: Single<(&Transform, &Projection), (With<EyeCamera>, Without<WorldCamera>)>,
    mut materials: ResMut<Assets<LightMaterial>>,
    (mut used_to_the_dark, mut weather_open, mut mist_inside, mut drift): (
        Local<f32>,
        Local<f32>,
        Local<f32>,
        Local<Vec2>,
    ),
) {
    /// Seconds until one sees in a house what there is.
    const GETS_USED: f32 = 0.7;
    // The gallery of the pit is as dark as it is meant to be, and a house of glass is not.
    let is_dim = ground
        .stop
        .is_some_and(|stop| !matches!(stop, Stop::Pit | Stop::Glasshouse))
        && !own.player.aboard
        && ground.indoors.contains(&own.tile.floor().as_ivec2());
    let step = time.delta_secs() / GETS_USED;
    let wanted = if is_dim { 1.0 } else { 0.0 };
    *used_to_the_dark += (wanted - *used_to_the_dark).clamp(-step, step);
    let weather_wanted = if ground.indoors.contains(&own.tile.floor().as_ivec2()) {
        0.0
    } else {
        1.0
    };
    let weather_step = time.delta_secs() / 0.4;
    *weather_open += (weather_wanted - *weather_open).clamp(-weather_step, weather_step);
    let Some((_, material)) = materials.iter_mut().next() else {
        return;
    };
    let lighting = &mut material.lighting;
    lighting.warnings.gather(&ground, signals);
    lighting.glaze.bring_along(ground.stop, motion.stop_offset);
    let mist_wanted = f32::from(u8::from(ground.is_door_open));
    let mist_step = time.delta_secs() / 1.5;
    *mist_inside += (mist_wanted - *mist_inside).clamp(-mist_step, mist_step);
    lighting.gorge = motion.bridge.map_or(Vec4::ZERO, |bridge| {
        Vec4::new(bridge.far_end() * 16.0, bridge.y * 16.0, DEEP, 0.0)
    });
    lighting.gorge.w = *mist_inside;
    let Sky {
        fill, beam, from, ..
    } = mood.sky;
    let center = camera.translation.truncate();
    lighting.fill = fill.extend(mood.lifeless);
    lighting.indoors = mood.indoors.extend(mood.revival);
    lighting.beam = beam.extend(0.0);
    lighting.beam_from = (from / from.truncate().length()).extend(0.0);
    // Weather eases out while the player's tile is under a roof.
    lighting.beam_from.w = *weather_open;
    lighting.map = map
        .corner
        .as_vec2()
        .extend(MAP_SIDE as f32)
        .extend(mood.aurora);
    // Ahead is the upper edge, whichever way the head is turned.
    let blow = match *eyes {
        Eyes::Above => mood.blow,
        Eyes::Own => gaze.sees(mood.blow),
    };
    lighting.camera = Vec4::new(center.x, -center.y, blow.x, -blow.y);
    lighting.canvas.z = mood.cold;
    lighting.canvas.w = mood.fade;
    // From freezing to numb. Give way to the greyscale picture when the player falls.
    let warning = ((35.0 - run.warmth_share()) / 20.0).clamp(0.0, 1.0);
    lighting.count = Vec4::new(
        lamps.len() as f32,
        time.elapsed_secs(),
        figures.all.len() as f32,
        warning * (1.0 - mood.lifeless),
    );
    // From above only the first part counts: whether the train is cut open.
    lighting.eye = Vec4::new(own.player.aboard as u8 as f32, 0.0, 0.0, 0.0);
    lighting.above.w = (fill.y * 3.0).min(1.0);
    let mut own_view = None;
    if let (Eyes::Own, (place, Projection::Perspective(lens))) = (*eyes, *deep_camera) {
        own_view = Some((place, lens));
        // Model space has z up.
        let turned = |way: Vec3| way.xzy();
        let half = (lens.fov / 2.0).tan();
        // The land ends not much farther out, and a storm swallows it long before.
        let ends =
            Vec2::new(210.0, 610.0).lerp(Vec2::new(40.0, 260.0), motion.storm) + gaze.away * 16.0;
        lighting.eye = (turned(place.translation) * 16.0).extend(1.0 + *used_to_the_dark);
        lighting.ahead = turned(*place.forward()).extend(ends.x);
        lighting.aside = (turned(*place.right()) * half * lens.aspect_ratio).extend(ends.y);
        lighting.above = (turned(*place.up()) * half).extend((fill.y * 3.0).min(1.0));
    }
    // The land goes by the other way.
    let blows =
        unproject(STORM, 0.0).normalize() * CALM_AND_STORM[0].lerp(CALM_AND_STORM[1], motion.storm);
    *drift += (blows + Vec2::Y * motion.speed * 16.0) * time.delta_secs();
    // Two waves that seldom meet, so that nobody hears the beat in it.
    let gust = [0.31_f32, 0.83].map(|pace| (time.elapsed_secs() * pace).sin() * 0.5 + 0.5);
    lighting.wind = drift.extend(gust[0] * gust[1]).extend(motion.storm);
    let shows = |place: Vec3, radius: f32| {
        own_view.is_none_or(|(camera, lens)| can_show(camera, lens, place, radius))
    };
    let mut counts = [0; 3];
    for (index, lamp) in lamps.iter().enumerate() {
        // Below a lamp its light goes on to the ground.
        let is_shown = shows(lamp.place, lamp.radius.hypot(lamp.place.z));
        let has_halo = lamp.halo_power > 0.0 && shows(lamp.place, lamp.halo_radius);
        let list = usize::from(lamp.reach == Reach::Indoors);
        for (list, is_in) in [(list, is_shown), (2, has_halo)] {
            if is_in {
                lighting.shown[counts[list]][list] = index as f32;
                counts[list] += 1;
            }
        }
    }
    lighting.shown_count = Vec3::from(counts.map(|count| count as f32)).extend(figures.crew as f32);
    for (light, lamp) in lighting.lights.iter_mut().zip(&**lamps) {
        *light = Light {
            place: lamp.place.extend(lamp.radius),
            color: lamp.color.extend(lamp.power),
            cone: lamp.spot.axis.extend(lamp.spot.radius),
            halo: Vec4::new(
                lamp.halo_radius,
                lamp.halo_power,
                lamp.reach as u8 as f32,
                match lamp.casts {
                    true if *eyes == Eyes::Own => 2.0,
                    casts => casts as u8 as f32,
                },
            ),
        };
    }
    for (place, figure) in lighting.figures.iter_mut().zip(&figures.all) {
        // Through one's own eyes a figure throws one in each light, see `past_figures`.
        if *eyes == Eyes::Own {
            lighting.beam.w = 1.0;
        }
        // Most lights have no shadow of a figure, and need not look for one at each pixel.
        if figure.strength > 0.0 {
            match lighting.lights.get_mut(figure.lamp) {
                Some(light) => light.halo.w = 2.0,
                None => lighting.beam.w = 1.0,
            }
        }
        *place = Figure {
            place: figure.place.extend(figure.lamp as f32),
            corner: figure
                .corner
                .as_vec2()
                .extend(figure.strength)
                .extend(figure.reach + 128.0 * f32::from(figure.top)),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_figure_is_out_of_the_picture_at_its_edge_on_every_screen() {
        let focus = Vec2::new(12.0, 8.0);
        for (window, canvas) in [
            (UVec2::new(1280, 720), Vec2::new(640.0, 360.0)),
            (UVec2::new(1920, 1080), Vec2::new(640.0, 360.0)),
            (UVec2::new(2560, 1440), Vec2::new(640.0, 360.0)),
            (UVec2::new(1366, 768), Vec2::new(684.0, 384.0)),
            (UVec2::new(1080, 1920), Vec2::new(540.0, 960.0)),
        ] {
            let edge = canvas / 2.0 + LEANS_UP_TO + FIGURE;
            for side in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                let is_out = |pixels: f32| {
                    let at = project(focus, EYES) + side * (edge + pixels);
                    is_out_of_the_picture(unproject(at, 0.0), focus, window)
                };
                assert!(is_out(1.0) && !is_out(-1.0), "{window} {side}");
            }
        }
    }
}
