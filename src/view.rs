//! Renders the world to a small canvas, lights it at the same size and then enlarges the result.

use bevy::{
    asset::{AssetEventSystems, embedded_asset},
    camera::{RenderTarget, visibility::RenderLayers},
    prelude::*,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, ShaderType, TextureFormat},
    shader::ShaderRef,
    sprite_render::{Material2d, Material2dPlugin},
    window::PrimaryWindow,
};

use crate::{
    frost::frost_image,
    iso::{project, to_pixel, unproject},
    lamps::{Figures, Lamps, MAX_FIGURES, MAX_LAMPS, choose_shades, gather_figures, gather_lamps},
    own::Own,
    relief::{MAP_SIDE, ReliefMap, look_around_lamps, map_surroundings},
    run::Run,
    sky::Sky,
    train::CARS,
};

const SCREEN: RenderLayers = RenderLayers::layer(1);
const LIGHT_TABLE: RenderLayers = RenderLayers::layer(2);
/// The canvas is about this high, so a person fills a bit under a fifth of the screen.
const CANVAS_HEIGHT: f32 = 240.0;
const CANVAS_MIN_WIDTH: f32 = 340.0;
/// The camera looks this far above the ground.
const EYES: f32 = 26.0;

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "light.wesl");
        embedded_asset!(app, "enlarge.wesl");
        app.add_plugins((
            Material2dPlugin::<LightMaterial>::default(),
            Material2dPlugin::<EnlargeMaterial>::default(),
        ))
        .add_systems(PreStartup, spawn_cameras)
        .add_systems(
            PostUpdate,
            (
                fit_canvas,
                aim_camera,
                gather_lamps,
                choose_shades,
                gather_figures,
                map_surroundings,
                look_around_lamps,
                shine,
            )
                .chain()
                .before(TransformSystems::Propagate)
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
pub const TITLE_VIEW: Vec2 = Vec2::new(6.0, -8.5);

#[derive(ShaderType, Clone, Copy, Default, Debug)]
struct Light {
    /// Position and radius in pixels of model space.
    place: Vec4,
    /// And power.
    color: Vec4,
    /// Radius and power of the halo, reach, shadow mode (0 none, 1 scenery, 2 also figures).
    halo: Vec4,
}

#[derive(ShaderType, Clone, Copy, Default, Debug)]
struct Figure {
    /// Position in model space, and the light in which it throws a shadow.
    place: Vec4,
    /// First column, and how dark the shadow is.
    corner: Vec4,
}

#[derive(ShaderType, Clone, Debug, Default)]
struct Lighting {
    fill: Vec4,
    indoors: Vec4,
    beam: Vec4,
    /// Where the beam comes from. The first two parts have a length of 1.
    beam_from: Vec4,
    /// First column of the relief map and its side.
    map: Vec4,
    /// Position of the canvas centre on the screen plane of the world, and the way to where a blow
    /// came from. Both with y down.
    camera: Vec4,
    /// Canvas width and height in pixels of the world, cold, fade.
    canvas: Vec4,
    /// Number of lights, seconds, number of figures, low warmth warning.
    count: Vec4,
    lights: [Light; MAX_LAMPS],
    figures: [Figure; MAX_FIGURES],
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct LightMaterial {
    #[uniform(0)]
    lighting: Lighting,
    #[texture(1)]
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
}

impl Material2d for LightMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://snowfear/light.wesl".into()
    }
}

/// Shows the lit canvas in the window.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct EnlargeMaterial {
    #[texture(0)]
    canvas: Handle<Image>,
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

/// The quad that shows the lit canvas in the window.
#[derive(Component)]
struct Canvas;

/// For a canvas of this many pixels of the world.
fn canvas_image(size: UVec2) -> Image {
    Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None)
}

fn spawn_cameras(
    mut commands: Commands,
    map: Res<ReliefMap>,
    figures: Res<Figures>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut light_materials: ResMut<Assets<LightMaterial>>,
    mut enlarge_materials: ResMut<Assets<EnlargeMaterial>>,
) {
    let size = UVec2::new(427, 240);
    let [canvas, lit] = [(); 2].map(|_| images.add(canvas_image(size)));
    commands.spawn((
        Camera2d,
        Camera {
            order: -2,
            clear_color: ClearColorConfig::Custom(Color::srgb_u8(60, 80, 100)),
            ..default()
        },
        RenderTarget::Image(canvas.clone().into()),
        Msaa::Off,
        WorldCamera,
    ));
    commands.spawn((
        Camera2d,
        Camera {
            order: -1,
            ..default()
        },
        RenderTarget::Image(lit.clone().into()),
        Msaa::Off,
        LightCamera,
        LIGHT_TABLE,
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
        })),
        LIGHT_TABLE,
    ));
    commands.spawn((
        Canvas,
        Mesh2d(quad),
        MeshMaterial2d(enlarge_materials.add(EnlargeMaterial { canvas: lit })),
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
fn canvas_size(window: UVec2) -> UVec2 {
    (window.as_vec2() / zoom(window) / 2.0).ceil().as_uvec2() * 2
}

/// The share of the way to the pointer that the picture moves outside, and how far at most, in pixels
/// of the world. It ends at the same place on every screen, because creatures come from beyond it.
const LEANS: f32 = 0.3;
pub const LEANS_UP_TO: Vec2 = Vec2::new(56.0, 32.0);

/// How far the picture moves for a pointer that is so many pixels of the world from its middle, in tiles.
pub fn lean(from_middle: Vec2) -> Vec2 {
    unproject((from_middle * LEANS).clamp(-LEANS_UP_TO, LEANS_UP_TO), 0.0)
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
    mut world_camera: Single<&mut RenderTarget, With<WorldCamera>>,
    mut light_camera: Single<&mut RenderTarget, (With<LightCamera>, Without<WorldCamera>)>,
    table: Single<(&mut Transform, &MeshMaterial2d<LightMaterial>), With<LightTable>>,
    canvas: Single<
        (&mut Transform, &MeshMaterial2d<EnlargeMaterial>),
        (With<Canvas>, Without<LightTable>),
    >,
    mut images: ResMut<Assets<Image>>,
    mut light_materials: ResMut<Assets<LightMaterial>>,
    mut enlarge_materials: ResMut<Assets<EnlargeMaterial>>,
    mut fitted: Local<(UVec2, f32)>,
) {
    let physical = window.physical_size();
    let wanted = (physical, window.scale_factor());
    if wanted == *fitted || physical.min_element() == 0 {
        return;
    }
    *fitted = wanted;
    let zoom = zoom(physical);
    let size = canvas_size(physical);
    let [world, lit] = [(); 2].map(|_| images.add(canvas_image(size)));
    **world_camera = RenderTarget::Image(world.clone().into());
    **light_camera = RenderTarget::Image(lit.clone().into());
    let (mut transform, material) = table.into_inner();
    if let Some(mut material) = light_materials.get_mut(&material.0) {
        material.canvas = world;
        material.frost = images.add(frost_image(size));
        material.lighting.canvas.x = size.x as f32;
        material.lighting.canvas.y = size.y as f32;
    }
    transform.scale = size.as_vec2().extend(1.0);
    let (mut transform, material) = canvas.into_inner();
    if let Some(mut material) = enlarge_materials.get_mut(&material.0) {
        material.canvas = lit;
    }
    let pixel = zoom / window.scale_factor();
    transform.scale = (size.as_vec2() * pixel).extend(1.0);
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

fn shine(
    mood: Res<Mood>,
    time: Res<Time>,
    run: Res<Run>,
    lamps: Res<Lamps>,
    figures: Res<Figures>,
    map: Res<ReliefMap>,
    camera: Single<&Transform, With<WorldCamera>>,
    mut materials: ResMut<Assets<LightMaterial>>,
) {
    let Some((_, material)) = materials.iter_mut().next() else {
        return;
    };
    let lighting = &mut material.lighting;
    let Sky {
        fill, beam, from, ..
    } = mood.sky;
    let center = camera.translation.truncate();
    lighting.fill = fill.extend(mood.lifeless);
    lighting.indoors = mood.indoors.extend(mood.revival);
    lighting.beam = beam.extend(0.0);
    lighting.beam_from = (from / from.truncate().length()).extend(0.0);
    lighting.map = map.corner.as_vec2().extend(MAP_SIDE as f32).extend(0.0);
    lighting.camera = Vec4::new(center.x, -center.y, mood.blow.x, -mood.blow.y);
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
    for (light, lamp) in lighting.lights.iter_mut().zip(&**lamps) {
        *light = Light {
            place: lamp.place.extend(lamp.radius),
            color: lamp.color.extend(lamp.power),
            halo: Vec4::new(
                lamp.halo_radius,
                lamp.halo_power,
                lamp.reach as u8 as f32,
                lamp.casts as u8 as f32,
            ),
        };
    }
    for (place, figure) in lighting.figures.iter_mut().zip(&figures.all) {
        // Most lights have no shadow of a figure, and need not look for one at each pixel.
        if figure.strength > 0.0 {
            match lighting.lights.get_mut(figure.lamp) {
                Some(light) => light.halo.w = 2.0,
                None => lighting.beam.w = 1.0,
            }
        }
        *place = Figure {
            place: figure.place.extend(figure.lamp as f32),
            corner: figure.corner.as_vec2().extend(figure.strength).extend(0.0),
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
            (UVec2::new(1280, 720), Vec2::new(428.0, 240.0)),
            (UVec2::new(1920, 1080), Vec2::new(384.0, 216.0)),
            (UVec2::new(2560, 1440), Vec2::new(428.0, 240.0)),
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
