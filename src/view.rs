//! Renders the world to a small canvas, lights it at the same size and then enlarges the result. The view
//! through one's own eyes goes the same way with a canvas and a camera of its own.

mod warnings;

use bevy::{
    asset::AssetEventSystems,
    camera::{CameraUpdateSystems, visibility::VisibilitySystems},
    prelude::*,
};
use kit_look::light::{
    Canvases, EyeCamera, Figure, Framing, Light, LightMaterial, LightPlugin, spawn_cameras,
};
pub use kit_look::light::{LIGHT_TABLE, STAGE, WorldCamera, canvas_size, zoom};

use crate::{
    art::bridge::DEEP,
    eyes::{Eyes, Gaze, follow},
    ground::Ground,
    iso::{project, to_pixel, unproject},
    journey::Motion,
    lamps::{Figures, Lamps, Reach, choose_shades, gather_figures, gather_lamps},
    own::Own,
    relief::{MAP_SIDE, ReliefMap, look_around_lamps, map_surroundings},
    route_table::ShownTable,
    run::Run,
    sky::Sky,
    snow::STORM,
    stops::{Stop, glaze},
    train::CARS,
};

/// The camera looks this far above the ground.
const EYES: f32 = 26.0;

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(LightPlugin)
            .add_systems(PreStartup, figure_sheet.pipe(spawn_cameras))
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

/// Pixels of model space that the snow on the ground goes each second where nothing blows, and in the storm.
const CALM_AND_STORM: [f32; 2] = [26.0, 150.0];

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

/// For the light pass, from the moment it is there.
fn figure_sheet(figures: Res<Figures>) -> Handle<Image> {
    figures.columns.clone()
}

fn fit_canvas(
    (eyes, gaze, route_table, run): (Res<Eyes>, Res<Gaze>, Res<ShownTable>, Res<Run>),
    mut canvases: Canvases,
) {
    canvases.fit(Framing {
        is_deep: *eyes == Eyes::Own,
        // It draws before anybody sees it, see `WARMS_UP`.
        is_deep_used: gaze.is_used,
        // The route table takes the place of the world.
        is_covered: route_table.is_on(),
        is_wide: run.tries.flying && run.tries.wide,
    });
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
    warnings::gather(&mut lighting.warnings, &ground, signals);
    lighting.can_mark = 1;
    glaze::bring_along(&mut lighting.glaze, ground.stop, motion.stop_offset);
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
