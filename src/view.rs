//! Renders the world to a small canvas, then lights and enlarges it in one shader pass.

use bevy::{
    asset::embedded_asset,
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
    iso::{Layer, Pos, project},
    player::Player,
    ride::{Late, Ride},
};

const SCREEN: RenderLayers = RenderLayers::layer(1);
/// The canvas is about this high, so a person fills a bit under a fifth of the screen.
const CANVAS_HEIGHT: f32 = 240.0;
const CANVAS_MIN_WIDTH: f32 = 340.0;
const MAX_LIGHTS: usize = 24;

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "light.wesl");
        app.add_plugins(Material2dPlugin::<LightMaterial>::default())
            .init_resource::<Mood>()
            .init_resource::<Focus>()
            .init_resource::<Outlook>()
            .add_systems(PreStartup, spawn_cameras)
            .add_systems(PostUpdate, (fit_canvas, aim_camera, shine).chain());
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
    /// Height above the entity in pixels.
    pub lift: f32,
    /// Goes out in tunnels.
    pub in_train: bool,
    /// Lit air around the lamp itself.
    pub halo: Option<Halo>,
}

#[derive(Clone, Copy)]
pub struct Halo {
    pub radius: f32,
    pub power: f32,
    /// Height of the lamp above the entity in pixels.
    pub lift: f32,
}

#[derive(Resource)]
pub struct Mood {
    pub ambient: Vec3,
    /// 1 = every lamp in the train is out.
    pub tunnel: f32,
    /// Frost creeping in from the screen edges, 0 to 1.
    pub cold: f32,
    /// 1 = black screen.
    pub fade: f32,
    pub shake: f32,
}

impl Default for Mood {
    fn default() -> Self {
        Self {
            ambient: Vec3::ONE,
            tunnel: 0.0,
            cold: 0.0,
            fade: 1.0,
            shake: 0.0,
        }
    }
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
    place: Vec4,
    color: Vec4,
    halo: Vec4,
}

#[derive(ShaderType, Clone, Debug, Default)]
struct Lighting {
    ambient: Vec4,
    /// Canvas width and height, cold, fade.
    canvas: Vec4,
    /// Number of lights, seconds.
    count: Vec4,
    lights: [Light; MAX_LIGHTS],
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct LightMaterial {
    #[uniform(0)]
    lighting: Lighting,
    #[texture(1)]
    #[sampler(2)]
    canvas: Handle<Image>,
    #[texture(3)]
    frost: Handle<Image>,
}

impl Material2d for LightMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://snowfear/light.wesl".into()
    }
}

#[derive(Component)]
pub struct WorldCamera;

#[derive(Component)]
struct Canvas;

fn canvas_image(size: UVec2) -> Image {
    Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None)
}

fn spawn_cameras(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<LightMaterial>>,
) {
    let canvas = images.add(canvas_image(UVec2::new(427, 240)));
    commands.spawn((
        Camera2d,
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(Color::srgb_u8(60, 80, 100)),
            ..default()
        },
        RenderTarget::Image(canvas.clone().into()),
        Msaa::Off,
        WorldCamera,
    ));
    commands.spawn((Camera2d, Msaa::Off, IsDefaultUiCamera, SCREEN));
    commands.spawn((
        Canvas,
        Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial2d(materials.add(LightMaterial {
            lighting: Lighting::default(),
            canvas,
            frost: images.add(frost_image(UVec2::splat(2))),
        })),
        SCREEN,
    ));
}

/// Screen pixels for each pixel of the canvas.
pub fn zoom(window: UVec2) -> f32 {
    let by_height = (window.y as f32 / CANVAS_HEIGHT).round();
    let by_width = (window.x as f32 / CANVAS_MIN_WIDTH).floor();
    by_height.min(by_width).max(1.0)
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
    canvas: Single<(&mut Transform, &MeshMaterial2d<LightMaterial>), With<Canvas>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<LightMaterial>>,
    mut fitted: Local<(UVec2, f32)>,
) {
    let physical = window.physical_size();
    let wanted = (physical, window.scale_factor());
    if wanted == *fitted || physical.min_element() == 0 {
        return;
    }
    *fitted = wanted;
    let zoom = zoom(physical);
    // An even canvas keeps the world camera on whole pixels.
    let size = (physical.as_vec2() / zoom / 2.0).ceil().as_uvec2() * 2;
    let image = images.add(canvas_image(size));
    **world_camera = RenderTarget::Image(image.clone().into());
    let (mut transform, material) = canvas.into_inner();
    if let Some(mut material) = materials.get_mut(&material.0) {
        material.canvas = image;
        material.frost = images.add(frost_image(size));
        material.lighting.canvas.x = size.x as f32;
        material.lighting.canvas.y = size.y as f32;
    }
    let pixel = zoom / window.scale_factor();
    transform.scale = (size.as_vec2() * pixel).extend(1.0);
}

pub fn aim_camera(
    focus: Res<Focus>,
    mood: Res<Mood>,
    time: Res<Time>,
    player: Option<Single<&Pos, With<Player>>>,
    mut camera: Single<&mut Transform, With<WorldCamera>>,
    mut ahead: Local<Vec2>,
) {
    let jolt = Vec2::new(
        (time.elapsed_secs() * 71.0).sin(),
        (time.elapsed_secs() * 57.0).cos(),
    ) * mood.shake;
    let Some(player) = player else { return };
    // The camera steps in the same frames as the player, or the player would shiver on the screen.
    let at = project(player.tile, 26.0);
    let wanted = project(focus.0, 26.0) - at;
    if wanted.distance(*ahead) > 0.8 {
        *ahead = wanted.round();
    }
    let target = at.round() + *ahead + jolt.round();
    camera.translation = target.extend(camera.translation.z);
}

fn shine(
    mood: Res<Mood>,
    time: Res<Time>,
    camera: Single<&Transform, With<WorldCamera>>,
    ride: Res<Ride>,
    glows: Query<(
        Entity,
        &Pos,
        &Glow,
        &InheritedVisibility,
        Option<&Layer>,
        Has<Late>,
    )>,
    mut materials: ResMut<Assets<LightMaterial>>,
) {
    let Some((_, material)) = materials.iter_mut().next() else {
        return;
    };
    let seconds = time.elapsed_secs();
    let lighting = &mut material.lighting;
    let center = lighting.canvas.xy() / 2.0;
    let mut lights: Vec<Light> = glows
        .iter()
        .filter(|(_, _, _, visible, ..)| visible.get())
        .filter_map(|(entity, pos, glow, _, layer, late)| {
            let lifted = pos.height + layer.map_or(0.0, |layer| ride.lift(*layer, late));
            let offset = project(pos.tile, lifted + glow.lift) - camera.translation.truncate();
            let at = Vec2::new(center.x + offset.x, center.y - offset.y);
            let phase = entity.index_u32() as f32 * 1.7;
            let flicker =
                ((seconds * 9.0 + phase).sin() + (seconds * 23.0 + phase * 2.0).sin()) * 0.5;
            let dimmed = if glow.in_train {
                1.0 - mood.tunnel
            } else {
                1.0
            };
            let power = glow.power * (1.0 + flicker * glow.flicker) * dimmed;
            let on_screen = at.cmpge(-Vec2::splat(glow.radius)).all()
                && at.cmple(center * 2.0 + glow.radius).all();
            let halo = glow.halo.map_or(Vec4::new(0.0, 0.0, 1.0, 0.0), |halo| {
                let lift = halo.lift - glow.lift;
                Vec4::new(at.x, at.y - lift, halo.radius, halo.power * dimmed)
            });
            (on_screen && power > 0.01).then(|| Light {
                place: Vec4::new(at.x, at.y, glow.radius, power),
                color: glow.color.extend(0.0),
                halo,
            })
        })
        .collect();
    lights.sort_by(|a, b| {
        let distance = |light: &Light| light.place.xy().distance(center) - light.place.z;
        distance(a).total_cmp(&distance(b))
    });
    lights.truncate(MAX_LIGHTS);
    lighting.ambient = mood.ambient.extend(1.0);
    lighting.canvas.z = mood.cold;
    lighting.canvas.w = mood.fade;
    lighting.count = Vec4::new(lights.len() as f32, seconds, 0.0, 0.0);
    lighting.lights = [Light::default(); MAX_LIGHTS];
    lighting.lights[..lights.len()].copy_from_slice(&lights);
}
