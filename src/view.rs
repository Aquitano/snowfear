//! Renders the world to a small canvas, then lights and enlarges it in one shader pass. For two
//! players who are far apart there are two canvases, and each covers one side of a line.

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
    ride::{Late, Ride},
};

const SCREEN: RenderLayers = RenderLayers::layer(1);
/// Things on layer 0 are in both views. Each view also has a layer of its own.
const OWN_LAYER: [usize; 2] = [2, 3];
/// The canvas is about this high, so a person fills a bit under a fifth of the screen.
const CANVAS_HEIGHT: f32 = 240.0;
const CANVAS_MIN_WIDTH: f32 = 340.0;
const MAX_LIGHTS: usize = 24;
/// The camera looks at the middle of a person, not at their feet.
const EYE_HEIGHT: f32 = 26.0;
/// Of the line between two views, in canvas pixels.
const LINE_WIDTH: f32 = 3.0;

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "light.wesl");
        app.add_plugins(Material2dPlugin::<LightMaterial>::default())
            .init_resource::<Mood>()
            .init_resource::<Views>()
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
    /// 1 = every lamp in the train is out.
    pub tunnel: f32,
    /// 1 = black screen.
    pub fade: f32,
    pub shake: f32,
}

impl Default for Mood {
    fn default() -> Self {
        Self {
            tunnel: 0.0,
            fade: 1.0,
            shake: 0.0,
        }
    }
}

/// What one player sees, or both while they are close to each other.
#[derive(Clone, Copy)]
pub struct Eye {
    /// Where the camera looks, in canvas pixels.
    pub center: Vec2,
    /// Where the player is.
    pub player: Vec2,
    pub ambient: Vec3,
    /// Frost creeping in from the screen edges, 0 to 1.
    pub cold: f32,
    /// The train is cut open.
    pub aboard: bool,
}

#[derive(Resource)]
pub struct Views {
    pub eyes: [Eye; 2],
    /// The second eye is in use and covers its side of the screen.
    pub split: bool,
    /// Direction on the screen from the first to the second player, y up.
    pub toward_second: Vec2,
    /// Size of a canvas in pixels.
    pub size: Vec2,
}

impl Default for Views {
    fn default() -> Self {
        let eye = Eye {
            center: Vec2::ZERO,
            player: Vec2::ZERO,
            ambient: Vec3::ONE,
            cold: 0.0,
            aboard: false,
        };
        Self {
            eyes: [eye; 2],
            split: false,
            toward_second: Vec2::X,
            size: Vec2::new(427.0, 240.0),
        }
    }
}

/// How far apart the two pictures are when each has all of its own light, in canvas pixels.
const OWN_LIGHT_AT: f32 = 60.0;

impl Views {
    /// Decides whether one picture is enough. Then it has to do for both players.
    pub fn settle(&mut self, two_players: bool) {
        let gap = self.gap();
        self.split = two_players && gap > 1.0;
        if !two_players {
            return;
        }
        let [first, second] = self.eyes;
        let ambient = first.ambient.lerp(second.ambient, 0.5);
        let cold = first.cold.max(second.cold);
        if self.split {
            // Each half gets its own light and frost while the two move apart, not in one frame.
            let own = (gap / OWN_LIGHT_AT).min(1.0);
            for eye in &mut self.eyes {
                eye.ambient = ambient.lerp(eye.ambient, own);
                eye.cold = cold.lerp(eye.cold, own);
            }
            return;
        }
        self.eyes[0] = Eye {
            ambient,
            cold,
            aboard: first.aboard || second.aboard,
            ..first
        };
    }

    fn gap(&self) -> f32 {
        self.eyes[0].center.distance(self.eyes[1].center)
    }

    /// Where the picture of a player is. The first one is at home on the left, unless they have
    /// gone to the right of the other one.
    pub fn is_on_the_left(&self, who: usize) -> bool {
        let swapped = self.split && self.toward_second.x < 0.0;
        (who == 0) != swapped
    }

    pub fn middle(&self) -> Vec2 {
        match self.split {
            true => self.eyes[0].center.midpoint(self.eyes[1].center),
            false => self.eyes[0].center,
        }
    }
}

pub struct Framing {
    pub centers: [Vec2; 2],
    pub toward_second: Vec2,
}

/// Where two cameras have to look so that both players are in the picture. Up to a certain distance
/// both look at the same place. Beyond it each player stays where they are on the screen, so the
/// picture comes apart and closes again without a jump.
pub fn frame_two(first: Vec2, second: Vec2, canvas: Vec2) -> Framing {
    let apart = second - first;
    let toward_second = apart.normalize_or(Vec2::X);
    let room = canvas * Vec2::new(0.3, 0.24);
    let farthest = (toward_second / room).length().recip();
    let offset = toward_second * (apart.length() / 2.0).min(farthest);
    Framing {
        centers: [first + offset, second - offset],
        toward_second,
    }
}

/// The layers for something that only shows up in some views.
pub fn layers_for([first, second]: [bool; 2]) -> RenderLayers {
    match (first, second) {
        (true, true) => RenderLayers::layer(0),
        (true, false) => RenderLayers::layer(OWN_LAYER[0]),
        (false, true) => RenderLayers::layer(OWN_LAYER[1]),
        (false, false) => RenderLayers::none(),
    }
}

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
    /// Direction towards the second view with y up, half the width of the line, and which view this
    /// is: 0 for the only one, else 1 or 2.
    split: Vec4,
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

/// Draws the view with this number.
#[derive(Component)]
pub struct WorldCamera(pub usize);

#[derive(Component)]
pub struct Canvas(usize);

fn canvas_image(size: UVec2) -> Image {
    Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None)
}

fn spawn_cameras(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<LightMaterial>>,
) {
    let frost = images.add(frost_image(UVec2::splat(2)));
    for (view, own_layer) in OWN_LAYER.into_iter().enumerate() {
        let canvas = images.add(canvas_image(UVec2::new(427, 240)));
        commands.spawn((
            Camera2d,
            Camera {
                order: -1 - view as isize,
                is_active: view == 0,
                clear_color: ClearColorConfig::Custom(Color::srgb_u8(60, 80, 100)),
                ..default()
            },
            RenderTarget::Image(canvas.clone().into()),
            Msaa::Off,
            WorldCamera(view),
            RenderLayers::from_layers(&[0, own_layer]),
        ));
        commands.spawn((
            Canvas(view),
            Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
            MeshMaterial2d(materials.add(LightMaterial {
                lighting: Lighting::default(),
                canvas,
                frost: frost.clone(),
            })),
            Transform::from_xyz(0.0, 0.0, view as f32),
            Visibility::default(),
            SCREEN,
        ));
    }
    commands.spawn((Camera2d, Msaa::Off, IsDefaultUiCamera, SCREEN));
}

/// Screen pixels for each pixel of the canvas.
pub fn zoom(window: UVec2) -> f32 {
    let by_height = (window.y as f32 / CANVAS_HEIGHT).round();
    let by_width = (window.x as f32 / CANVAS_MIN_WIDTH).floor();
    by_height.min(by_width).max(1.0)
}

fn fit_canvas(
    window: Single<&Window, With<PrimaryWindow>>,
    mut world_cameras: Query<(&WorldCamera, &mut RenderTarget)>,
    mut canvases: Query<(&Canvas, &mut Transform, &MeshMaterial2d<LightMaterial>)>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<LightMaterial>>,
    mut views: ResMut<Views>,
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
    let pixel = zoom / window.scale_factor();
    let frost = images.add(frost_image(size));
    for (canvas, mut transform, material) in &mut canvases {
        let image = images.add(canvas_image(size));
        for (camera, mut target) in &mut world_cameras {
            if camera.0 == canvas.0 {
                *target = RenderTarget::Image(image.clone().into());
            }
        }
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.canvas = image;
            material.frost = frost.clone();
            material.lighting.canvas.x = size.x as f32;
            material.lighting.canvas.y = size.y as f32;
        }
        transform.scale = (size.as_vec2() * pixel).extend(1.0);
    }
    views.size = size.as_vec2();
}

pub fn aim_camera(
    views: Res<Views>,
    mood: Res<Mood>,
    time: Res<Time>,
    mut cameras: Query<(&WorldCamera, &mut Camera, &mut Transform)>,
    mut canvases: Query<(&Canvas, &mut Visibility)>,
    mut ahead: Local<[Vec2; 2]>,
) {
    let jolt = Vec2::new(
        (time.elapsed_secs() * 71.0).sin(),
        (time.elapsed_secs() * 57.0).cos(),
    ) * mood.shake;
    let in_use = |view: usize| view == 0 || views.split;
    for (view, mut camera, mut transform) in &mut cameras {
        if camera.is_active != in_use(view.0) {
            camera.is_active = in_use(view.0);
        }
        // The camera steps in the same frames as the player, or the player would shiver on the
        // screen.
        let eye = &views.eyes[view.0];
        let ahead = &mut ahead[view.0];
        let wanted = eye.center - eye.player;
        if wanted.distance(*ahead) > 0.8 {
            *ahead = wanted.round();
        }
        let target = (eye.player + Vec2::Y * EYE_HEIGHT).round() + *ahead + jolt.round();
        transform.translation = target.extend(transform.translation.z);
    }
    for (canvas, mut visibility) in &mut canvases {
        visibility.set_if_neq(if in_use(canvas.0) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

fn shine(
    mood: Res<Mood>,
    views: Res<Views>,
    time: Res<Time>,
    ride: Res<Ride>,
    cameras: Query<(&WorldCamera, &Transform, &RenderLayers)>,
    canvases: Query<(&Canvas, &MeshMaterial2d<LightMaterial>)>,
    glows: Query<(
        Entity,
        &Pos,
        &Glow,
        &InheritedVisibility,
        Option<&RenderLayers>,
        Option<&Layer>,
        Has<Late>,
    )>,
    mut materials: ResMut<Assets<LightMaterial>>,
) {
    let seconds = time.elapsed_secs();
    for (view, camera, seen) in &cameras {
        if !(view.0 == 0 || views.split) {
            continue;
        }
        let Some(mut material) = canvases
            .iter()
            .find(|(canvas, _)| canvas.0 == view.0)
            .and_then(|(_, material)| materials.get_mut(&material.0))
        else {
            continue;
        };
        let eye = &views.eyes[view.0];
        let lighting = &mut material.lighting;
        let center = lighting.canvas.xy() / 2.0;
        let mut lights: Vec<Light> = glows
            .iter()
            .filter(|(_, _, _, visible, layers, ..)| {
                visible.get() && layers.unwrap_or_default().intersects(seen)
            })
            .filter_map(|(entity, pos, glow, _, _, layer, late)| {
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
        lighting.ambient = eye.ambient.extend(1.0);
        lighting.canvas.z = eye.cold;
        lighting.canvas.w = mood.fade;
        lighting.count = Vec4::new(lights.len() as f32, seconds, 0.0, 0.0);
        lighting.split = match views.split {
            true => {
                let line = (views.gap() / 24.0).min(1.0) * LINE_WIDTH / 2.0;
                views.toward_second.extend(line).extend(view.0 as f32 + 1.0)
            }
            false => Vec4::ZERO,
        };
        lighting.lights = [Light::default(); MAX_LIGHTS];
        lighting.lights[..lights.len()].copy_from_slice(&lights);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANVAS: Vec2 = Vec2::new(427.0, 240.0);

    #[test]
    fn close_players_share_one_picture() {
        let (first, second) = (Vec2::new(10.0, 0.0), Vec2::new(110.0, -40.0));
        let [a, b] = frame_two(first, second, CANVAS).centers;
        assert!(a.distance(b) < 0.01);
        assert!(a.distance(first.midpoint(second)) < 0.01);
    }

    #[test]
    fn far_players_stay_on_their_side_of_the_line() {
        for angle in 0..16 {
            let way = Vec2::from_angle(angle as f32 * std::f32::consts::PI / 8.0);
            let (first, second) = (Vec2::new(5.0, 7.0), Vec2::new(5.0, 7.0) + way * 500.0);
            let framing = frame_two(first, second, CANVAS);
            for (index, player) in [first, second].into_iter().enumerate() {
                let on_screen = player - framing.centers[index];
                let side = on_screen.dot(framing.toward_second);
                assert!(if index == 0 {
                    side < -40.0
                } else {
                    side > 40.0
                });
                assert!(on_screen.abs().cmplt(CANVAS / 2.0 - 40.0).all());
            }
        }
    }

    #[test]
    fn each_player_has_a_side() {
        let mut views = Views {
            toward_second: Vec2::new(-1.0, 0.2),
            ..default()
        };
        assert_eq!([0, 1].map(|who| views.is_on_the_left(who)), [true, false]);
        views.split = true;
        assert_eq!([0, 1].map(|who| views.is_on_the_left(who)), [false, true]);
    }

    #[test]
    fn the_light_does_not_jump_when_the_picture_comes_apart() {
        let mut last: Option<[Vec3; 2]> = None;
        for gap in 0..200 {
            let mut views = Views::default();
            views.eyes[0].ambient = Vec3::splat(0.1);
            views.eyes[1].ambient = Vec3::splat(0.6);
            views.eyes[1].center = Vec2::X * gap as f32;
            views.settle(true);
            let eyes = views.eyes;
            let now = [eyes[0].ambient, eyes[usize::from(views.split)].ambient];
            for (now, last) in now.iter().zip(last.unwrap_or(now)) {
                assert!(now.distance(last) < 0.02, "at {gap}");
            }
            last = Some(now);
        }
        assert_eq!(last, Some([Vec3::splat(0.1), Vec3::splat(0.6)]));
    }

    #[test]
    fn the_picture_does_not_jump_when_it_comes_apart() {
        let mut last = frame_two(Vec2::ZERO, Vec2::ZERO, CANVAS).centers;
        for step in 1..600 {
            let centers = frame_two(Vec2::ZERO, Vec2::X * step as f32, CANVAS).centers;
            assert!(centers[0].distance(last[0]) <= 1.01);
            assert!(centers[1].distance(last[1]) <= 1.01);
            last = centers;
        }
    }
}
