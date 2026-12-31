//! The view through one's own eyes: the same world, seen by a camera in the head of the player.
//!
//! No rule knows about it. The camera only decides which way is ahead for the feet, and what lies in the
//! middle of the picture. That place is handed on as the place of the pointer on the flat picture, so
//! everything that aims, strikes, uses and builds goes on as it is, and in a round with friends each can
//! look at it in their own way.

mod aim;
mod burst;
mod flakes;
mod hands;
mod jolt;
mod neck;
mod people;
pub mod stage;

use bevy::{
    input::{InputSystems, mouse::AccumulatedMouseMotion},
    prelude::*,
    window::PrimaryWindow,
};

use crate::{
    choices::Begin,
    effects::Effects,
    iso::project,
    menu::Menu,
    own::Own,
    ride::Ride,
    run::{Run, Screen},
    settings::Settings,
    steps::{Clock, SECONDS},
    train::TRAIN_WIDTH,
    view::{Mood, Outlook, WorldCamera, canvas_size},
    volume::Volume,
};

/// From where one looks at the world.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Eyes {
    /// The flat picture, at a slant from above.
    #[default]
    Above,
    /// Out of the head of the player.
    Own,
}

/// Marks the camera.
#[derive(Component)]
pub struct EyeCamera;

/// Where somebody looks.
#[derive(Resource)]
pub struct Gaze {
    /// Around the upright axis, and up.
    yaw: f32,
    pitch: f32,
    /// How far through two steps the feet are, in turns, and how much of a step they take now.
    pub gait: f32,
    pub strides: f32,
    paces: neck::Paces,
    neck: neck::Neck,
    /// The next step of the clock is one in which everything holds still.
    is_frozen: bool,
    /// How far they have fallen over, 0 to 1.
    fallen: f32,
    /// The head at the last two steps of the clock, and when that was.
    head: [Vec3; 2],
    step: u64,
    /// Whether the player wants to look out of the head, and how far the camera has come on its way there,
    /// 0 to 1.
    is_wanted: bool,
    dive: f32,
    /// Whether the world has to be there a second time, seen or not yet.
    pub is_used: bool,
    /// Seconds in which its picture has been drawn without being shown.
    warm: f32,
    /// Where the eyes are now, and how far behind them the camera still is, in tiles.
    pub eyes: Vec3,
    pub away: f32,
    /// What blows do to the head.
    jolt: jolt::Jolt,
}

/// The way of the flat picture, so that whoever changes over goes on in the same direction.
const FLAT_YAW: f32 = std::f32::consts::FRAC_PI_4;

impl Gaze {
    fn turn(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0)
    }

    /// Where something is that lies this way on the flat picture: to the right, and ahead.
    pub fn sees(&self, way: Vec2) -> Vec2 {
        neck::seen_from(self.yaw, way)
    }

    /// A bounded mouse step for the optional recording of the crane descent.
    #[cfg(all(test, feature = "measure", not(target_arch = "wasm32")))]
    pub fn pan_toward(&self, point: Vec3) -> bevy::input::mouse::MouseMotion {
        let v = point - self.eyes;
        let yaw = (-v.x).atan2(-v.z) - self.yaw;
        let pitch = v.y.atan2(v.xz().length()) - self.pitch;
        let angles = Vec2::new(yaw.sin().atan2(yaw.cos()), pitch);
        bevy::input::mouse::MouseMotion {
            delta: angles.clamp_length_max(0.085) * (-1. / TURNS),
        }
    }

    /// Whether the head is in the train. In a side door it comes after the body, and what one sees must not change
    /// before it is through the wall.
    pub fn is_aboard(&self, own: &Own) -> bool {
        let beyond = self.eyes.x - TRAIN_WIDTH;
        match self.away == 0.0 && beyond.abs() < 0.8 && own.player.leap.is_none() {
            true => beyond < 0.15,
            false => own.player.aboard,
        }
    }

    /// Where one looks, whatever a blow does to the head.
    fn ahead(&self) -> Vec3 {
        self.turn() * Vec3::NEG_Z
    }
}

impl Default for Gaze {
    fn default() -> Self {
        Self {
            yaw: FLAT_YAW,
            pitch: LEVEL,
            gait: 0.0,
            strides: 0.0,
            paces: default(),
            neck: default(),
            is_frozen: false,
            fallen: 0.0,
            head: [Vec3::ZERO; 2],
            step: 0,
            is_wanted: false,
            dive: 0.0,
            is_used: false,
            warm: 0.0,
            eyes: Vec3::ZERO,
            away: 0.0,
            jolt: default(),
        }
    }
}

/// Which way is ahead, in 256ths of a turn from the way of the flat picture. It goes to the other computers
/// like this, so all of them walk the same way.
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Heading(pub u8);

impl Heading {
    fn of(yaw: f32) -> Self {
        let share = (yaw - FLAT_YAW) / std::f32::consts::TAU;
        Self((share * 256.0).round().rem_euclid(256.0) as u8)
    }

    /// Turns a direction on the screen into the one that goes the same way on the flat picture.
    pub fn turn(self, walk: Vec2) -> Vec2 {
        use bevy::math::ops;
        if self.0 == 0 {
            return walk;
        }
        let angle = f32::from(self.0) / 256.0 * std::f32::consts::TAU;
        let (sin, cos) = (ops::sin(angle), ops::cos(angle));
        Vec2::new(walk.x * cos - walk.y * sin, walk.x * sin + walk.y * cos)
    }
}

/// How high the eyes are above the feet, in tiles.
const HEAD: f32 = 2.1;
/// Radians for each pixel of the mouse.
const TURNS: f32 = 0.0022;
const STEEPEST: f32 = 1.4;
/// Whoever begins looks a little down, where most things stand.
const LEVEL: f32 = -0.12;
/// The angle from the lower to the upper edge of the picture.
const LENS: f32 = 1.18;
/// Seconds from the flat picture into the head.
const DIVE: f32 = 1.2;
/// Seconds that a graphics card gets for its new programs, before anybody sees the first picture out of them.
const WARMS_UP: f32 = 0.25;
/// All rays of the flat picture go the same way. A lens this narrow, by half of its height one tile ahead, does
/// nearly the same from far away.
const NARROW: f32 = 0.04;
/// Tiles from the left to the right edge of a tile on the flat picture, for each of its pixels.
const PIXEL: f32 = 1.0 / 22.6;
/// Before the camera, in tiles.
pub const NEAR: f32 = 0.05;

pub struct EyesPlugin;

impl Plugin for EyesPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((stage::StagePlugin, flakes::FlakesPlugin))
            .init_resource::<Gaze>()
            .init_resource::<burst::Bursts>()
            .add_systems(
                PreUpdate,
                (change_over, look_around, aim::aim)
                    .chain()
                    .after(InputSystems)
                    .after(crate::mouse::read_cursor),
            )
            .add_systems(
                PostUpdate,
                (
                    hold_the_mouse,
                    burst::burst.after(follow).before(stage::set_up),
                ),
            );
    }
}

/// V changes over in the middle of the game. The title always is the flat picture, and so is whatever begins
/// there.
fn change_over(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    (screen, menu): (Res<State<Screen>>, Res<Menu>),
    stage: Res<stage::Stage>,
    mut gaze: ResMut<Gaze>,
    mut eyes: ResMut<Eyes>,
    begin: Option<Res<Begin>>,
) {
    let is_title = *screen.get() == Screen::Title;
    let dt = time.delta_secs().min(0.05);
    // Whoever plays again only passes the title with the next round already on its way, and stays in the head.
    if is_title && begin.is_none() {
        gaze.is_wanted = false;
    }
    if !is_title && !menu.is_open() && keys.just_pressed(KeyCode::KeyV) {
        gaze.is_wanted = !gaze.is_wanted;
    }
    let goes_in = gaze.is_wanted && !is_title;
    gaze.is_used = goes_in || *eyes == Eyes::Own;
    if goes_in && *eyes == Eyes::Above {
        if stage.is_set_up {
            gaze.warm += dt;
        }
        if !stage.is_set_up || gaze.warm < WARMS_UP {
            return;
        }
    }
    let part = dt / DIVE;
    gaze.dive = match goes_in {
        _ if is_title => 0.0,
        true => (gaze.dive + part).min(1.0),
        false => (gaze.dive - part).max(0.0),
    };
    gaze.is_used = goes_in || gaze.dive > 0.0;
    eyes.set_if_neq(match gaze.is_used {
        true => Eyes::Own,
        false => Eyes::Above,
    });
}

/// Whether somebody walks around and no page is open.
fn is_out_there(screen: &State<Screen>, menu: &Menu, outlook: &Outlook) -> bool {
    *screen.get() == Screen::Playing && !menu.is_open() && outlook.0.is_none()
}

fn look_around(
    eyes: Res<Eyes>,
    mouse: Res<AccumulatedMouseMotion>,
    (screen, menu, outlook): (Res<State<Screen>>, Res<Menu>, Res<Outlook>),
    (own, settings): (Res<Own>, Res<Settings>),
    mut gaze: ResMut<Gaze>,
    mut heading: ResMut<Heading>,
) {
    if *eyes == Eyes::Above {
        heading.set_if_neq(Heading::default());
        return;
    }
    if eyes.is_changed() {
        // Whoever changes over sees what they have looked at before.
        let way = own.player.facing;
        gaze.yaw = (-way.x).atan2(-way.y);
        gaze.pitch = LEVEL;
    }
    if is_out_there(&screen, &menu, &outlook) {
        let turns = TURNS * settings.speed();
        let up = if settings.is_inverted { -turns } else { turns };
        gaze.yaw = (gaze.yaw - mouse.delta.x * turns).rem_euclid(std::f32::consts::TAU);
        gaze.pitch = (gaze.pitch - mouse.delta.y * up).clamp(-STEEPEST, STEEPEST);
    }
    heading.set_if_neq(Heading::of(gaze.yaw));
}

/// The mouse turns the head, so it must not leave the window. On a page it points again.
#[cfg(not(target_arch = "wasm32"))]
fn hold_the_mouse(
    eyes: Res<Eyes>,
    (screen, menu, outlook): (Res<State<Screen>>, Res<Menu>, Res<Outlook>),
    buttons: Res<ButtonInput<MouseButton>>,
    window: Single<(&Window, &mut bevy::window::CursorOptions), With<PrimaryWindow>>,
) {
    use bevy::window::CursorGrabMode;
    let (window, mut cursor) = window.into_inner();
    let is_held = *eyes == Eyes::Own && window.focused && is_out_there(&screen, &menu, &outlook);
    let wanted = if is_held {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
    if cursor.grab_mode != wanted || cursor.visible == is_held {
        cursor.grab_mode = wanted;
        cursor.visible = !is_held;
    } else if is_held && buttons.get_just_pressed().len() > 0 {
        cursor.set_changed();
    }
}

/// A slow first change of view can outlast the browser's user gesture. The
/// page owns pointer lock so it can request it inside a click and eat that
/// click before it fires a shot. Native windows keep the normal grab above.
#[cfg(target_arch = "wasm32")]
fn hold_the_mouse(
    eyes: Res<Eyes>,
    (screen, menu, outlook): (Res<State<Screen>>, Res<Menu>, Res<Outlook>),
    window: Single<&Window, With<PrimaryWindow>>,
    mut held: Local<bool>,
) {
    let looking = *eyes == Eyes::Own && window.focused && is_out_there(&screen, &menu, &outlook);
    if looking != *held {
        *held = looking;
        let name = if looking {
            "snowfear-look"
        } else {
            "snowfear-point"
        };
        if let Some(page) = web_sys::window()
            && let Ok(event) = web_sys::Event::new(name)
        {
            let _ = page.dispatch_event(&event);
        }
    }
}

/// Nearer to a goal by the same share in the same time, whatever the frames are.
fn eased(rate: f32, dt: f32) -> f32 {
    1.0 - (-rate * dt).exp()
}

/// A place of the game in the space of the camera, in tiles with y up.
pub fn in_space(tile: Vec2, height: f32) -> Vec3 {
    Vec3::new(tile.x, height / 16.0, tile.y)
}

/// Puts the camera into the head, or beside the train while there is something to look at.
pub fn follow(
    time: Res<Time>,
    clock: Res<Clock>,
    run: Res<Run>,
    (own, ride, effects): (Res<Own>, Res<Ride>, Res<Effects>),
    (outlook, settings): (Res<Outlook>, Res<Settings>),
    (mood, bursts, volume): (Res<Mood>, Res<burst::Bursts>, Res<Volume>),
    flat: Single<&Transform, (With<WorldCamera>, Without<EyeCamera>)>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut gaze: ResMut<Gaze>,
    mut camera: Single<(&mut Transform, &mut Projection), With<EyeCamera>>,
) {
    if !gaze.is_used {
        return;
    }
    let (place, lens) = &mut *camera;
    let Projection::Perspective(lens) = &mut **lens else {
        return;
    };
    if let Some(at) = outlook.0 {
        // It lies behind the train, so one looks along the last car and back over the track.
        let from = in_space(at, 0.0) + Vec3::new(1.2, 4.4, -7.0);
        let to = in_space(at, 0.0) + Vec3::new(-2.0, 1.2, 9.0);
        **place = Transform::from_translation(from).looking_at(to, Vec3::Y);
        (lens.fov, lens.near) = (LENS, NEAR);
        (gaze.eyes, gaze.away) = (from, 0.0);
        return;
    }
    let gaze = &mut *gaze;
    let dt = time.delta_secs().min(0.05);
    // The game goes in steps. In between the head is on its way from one to the next.
    if gaze.step != clock.taken {
        // Whoever comes back into the head after a while has nothing to get over.
        if clock.taken > gaze.step + 30 {
            gaze.neck = neck::Neck::of(&own);
        }
        let passed = (clock.taken - gaze.step).min(6) as f32 * SECONDS;
        gaze.step = clock.taken;
        // The lamps swing with the car, and so does whoever stands in it.
        let sways = if own.player.aboard { ride.sway } else { 0.0 };
        let now = in_space(own.tile, own.height) + Vec3::new(sways * 0.06, HEAD, 0.0);
        let gone = now - gaze.head[1];
        let has_jumped = gaze.neck.goes_through_a_door(&own, gone) || gone.length() > 1.5;
        gaze.head = [if has_jumped { now } else { gaze.head[1] }, now];
        // A heavy blow holds the feet still for a few steps, and they go on as if nothing had been.
        let is_frozen = std::mem::replace(&mut gaze.is_frozen, effects.freeze > 0);
        if is_frozen {
            gaze.paces.wait();
        } else {
            let speed = if has_jumped {
                Vec3::ZERO
            } else {
                gone / passed
            };
            let after = (dt - clock.share() * SECONDS).max(0.0);
            gaze.neck.keeps_going(speed, has_jumped, after);
            let walks = own.player.stride > 0.0 && !has_jumped;
            gaze.paces.go_on(own.player.stride);
            gaze.strides += (f32::from(walks) - gaze.strides) * 0.16;
        }
    }
    gaze.gait = gaze.paces.at(clock.share());
    // Whoever wants a still picture is neither shoved by a blow nor shivers. The rest of the head stays as it is.
    let (blow, warmth) = match volume.shakes {
        true => (mood.blow, run.warmth_share()),
        false => (Vec2::ZERO, 100.0),
    };
    gaze.neck.feel(&own, &ride, gaze.yaw, blow, dt);
    let held = gaze.neck.held(warmth, time.elapsed_secs());
    // Whoever has been left behind looks out of the eyes of somebody else.
    let is_down = run.is_down() && !run.is_gone(own.player.who);
    let falls = if is_down { 2.2 * dt } else { -1.4 * dt };
    gaze.fallen = (gaze.fallen + falls).clamp(0.0, 1.0);
    let down = gaze.fallen * gaze.fallen;

    let yaw = gaze.yaw;
    let jolt = (gaze.jolt).go_on(&mood, &own, bursts.is_back, yaw, time.elapsed_secs(), dt);
    let turn = gaze.turn() * held.tilt * jolt.turn * Quat::from_rotation_z(down * 1.1);
    // Twice up and down in two steps, and once from one foot to the other. It is lowest when a foot comes down.
    let around = gaze.gait * std::f32::consts::TAU;
    let steps = Vec2::new(around.sin() * 0.022, -(around * 2.0).cos() * 0.03) * gaze.strides;
    let breath = (time.elapsed_secs() * 1.8).sin() * 0.006 * (1.0 - gaze.strides);
    let moved = steps + Vec2::Y * breath + jolt.moved;
    let at = gaze.head[0].lerp(gaze.head[1], clock.share());
    let at = at - Vec3::Y * down * (HEAD - 0.5);
    let at = at + held.behind + turn * (moved.extend(0.0) + held.shift);

    // From the flat picture the camera comes closer while its lens opens, so what is around the player only
    // gets deeper at first.
    let share = gaze.dive * gaze.dive * (3.0 - 2.0 * gaze.dive);
    let wide = (settings.lens() / 2.0).tan();
    let half = NARROW.lerp(wide, share);
    let high = canvas_size(window.physical_size()).y as f32 / 2.0 * PIXEL;
    let slant = Quat::from_euler(EulerRot::YXZ, FLAT_YAW, -std::f32::consts::FRAC_PI_6, 0.0);
    let turn = slant.slerp(turn, share);
    let beside = flat.translation.xy() - project(own.tile, own.height + HEAD * 16.0);
    let at = at + turn * (beside * PIXEL * (1.0 - share)).extend(0.0);
    gaze.eyes = at;
    gaze.away = high / (wide - NARROW) * (wide / half - 1.0);
    lens.fov = 2.0 * (half * (1.0 + jolt.wider)).atan() * (1.0 + 0.08 * held.rush * share);
    // Nothing up to half of the way belongs into the picture. `solid.wesl` finds out from this how far it is.
    lens.near = NEAR + gaze.away / 2.0;
    lens.far = 120.0 + gaze.away;
    lens.aspect_ratio = window.width() / window.height().max(1.0);
    **place = Transform::from_translation(at + turn * Vec3::Z * gaze.away).with_rotation(turn);
}

/// Where a place of the world is in the picture through one's own eyes, from the middle and with y down. Both go
/// from -1 to 1 at its edges. What is behind lies far below them.
pub fn in_the_picture(at: Vec3, camera: &Transform, lens: &Projection) -> Vec2 {
    let Projection::Perspective(lens) = lens else {
        return Vec2::ZERO;
    };
    let from = camera.rotation.inverse() * (at - camera.translation);
    let half = (lens.fov / 2.0).tan();
    let flat = Vec2::new(from.x / lens.aspect_ratio, -from.y) / half;
    if from.z < -0.05 {
        return flat / -from.z;
    }
    let aside = flat.normalize_or(Vec2::Y);
    Vec2::new(aside.x, aside.y.abs().max(0.5)) * 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::iso::screen_to_tile_direction;

    #[test]
    fn the_feet_go_where_the_camera_looks() {
        for step in 0..32 {
            let yaw = step as f32 / 32.0 * std::f32::consts::TAU;
            let turn = Quat::from_rotation_y(yaw);
            for (keys, way) in [(Vec2::Y, Vec3::NEG_Z), (Vec2::X, Vec3::X)] {
                let seen = (turn * way).xz();
                let walked = screen_to_tile_direction(Heading::of(yaw).turn(keys));
                assert!(walked.dot(seen) > 0.999, "{yaw}: {walked} and not {seen}");
            }
        }
    }

    #[test]
    fn a_place_lies_where_the_camera_sees_it() {
        let lens = Projection::Perspective(PerspectiveProjection {
            fov: LENS,
            aspect_ratio: 1.6,
            ..default()
        });
        let camera =
            Transform::from_xyz(3.0, 2.0, 5.0).looking_at(Vec3::new(9.0, 1.0, 2.0), Vec3::Y);
        let ahead = camera.translation + *camera.forward() * 4.0;
        assert!(in_the_picture(ahead, &camera, &lens).length() < 1e-4);
        let right = in_the_picture(ahead + *camera.right(), &camera, &lens);
        assert!(right.x > 0.1 && right.y.abs() < 1e-4);
        let behind = in_the_picture(camera.translation - *camera.forward(), &camera, &lens);
        assert!(behind.y > 1.0, "what is behind is shown at the lower edge");
    }
}
