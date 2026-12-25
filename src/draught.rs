//! A window that the wind throws open. Rides on which nothing hunts have work for the hands too.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{Art, Look, models::FLOOR},
    controls::{Button, Controls},
    dread::{Dread, Face},
    effects::{Effects, Particle, Say, Settles, speck},
    fire::steam,
    furnish::walkable_near,
    interact::{Action, REACH, Target},
    iso::{Layer, Nudge, Pos},
    journey::Motion,
    menu::Menu,
    player::Player,
    room::{Shown, When},
    run::{Journey, Run},
    sound::{By, Cue, CueAt, by},
    train::{WINDOWS, car_at, car_start},
    view::Glow,
};

/// Seconds of a ride that are left when the wind gets in, and the same on a ride with a tunnel, which
/// comes first.
const COMES_WITH_LEFT: f32 = 24.0;
const AFTER_A_TUNNEL: f32 = 12.0;
/// The first rides have enough that is new.
const CALM_RIDES: u32 = 2;
const SHUT_SECONDS: f32 = 0.8;
const FLAKES_AT_ONCE: u32 = 2;
/// Flakes from one puff of cold air to the next.
const PUFF_AFTER: u32 = 12;

/// A window that stands open.
#[derive(Component, Default)]
pub struct Draught {
    flakes: u32,
}

/// What hangs in the window as long as it is open, and beats.
#[derive(Component)]
pub struct Shutter {
    swing: u8,
}

/// Seconds in which it swings open and falls back once.
const BEATS_EVERY: f32 = 0.9;
/// How far it is open through one beat.
const BEAT: [u8; 9] = [0, 1, 2, 2, 1, 2, 2, 1, 1];

/// Where the wind can get in: windows somebody can walk up to.
fn windows(run: &Run) -> Vec<Vec2> {
    (0..run.cars_open)
        .flat_map(|car| WINDOWS.map(|y| Vec2::new(0.1, car_start(car) + y)))
        .filter(|at| {
            let beside = walkable_near(run, *at).as_vec2() + 0.5;
            beside.distance(*at) < REACH - 0.3
        })
        .collect()
}

pub fn throw_open(
    mut commands: Commands,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    mut left_before: Local<f32>,
    (motion, dread): (Res<Motion>, Res<Dread>),
    players: Query<&Player>,
    faces: Query<(), With<Face>>,
) {
    let Journey::Leg { left, .. } = run.journey else {
        *left_before = 0.0;
        return;
    };
    let before = std::mem::replace(&mut *left_before, left);
    // A new round begins in the middle of a ride, and the last one may have ended in another.
    let is_same_ride = before - left < 1.0;
    let at = match motion.tunnel {
        Some(_) => AFTER_A_TUNNEL,
        None => COMES_WITH_LEFT,
    };
    let is_wanted = std::mem::take(&mut run.tries.wants_window);
    let is_due = is_same_ride && before > at && left <= at && run.trips >= CALM_RIDES;
    // One thing at a time, and nobody is woken by the wind.
    let is_busy = run.is_draughty
        || run.is_resting
        || run.rival.is_hunting()
        || !dread.is_quiet()
        || !faces.is_empty()
        || players.iter().any(|player| player.is_threatened);
    if (!is_due || is_busy) && (!is_wanted || run.is_draughty) {
        return;
    }
    let windows = windows(&run);
    let Some(&tile) = run.rng.choice(&windows) else {
        return;
    };
    run.is_draughty = true;
    effects.jolt(3.0);
    cues.write(CueAt {
        cue: Cue::DoorGives,
        tile,
    });
    say.write(Say::new(
        "The wind throws a window open. The fire burns twice as fast.",
    ));
    commands.spawn((
        crate::InRun,
        Draught { flakes: 0 },
        Pos {
            tile,
            height: FLOOR + 14.0,
        },
        Glow {
            color: Vec3::new(0.6, 0.8, 1.0),
            radius: 54.0,
            power: 0.7,
            flicker: 0.25,
            lift: 4.0,
            in_train: true,
            halo: None,
        },
    ));
    commands.spawn((
        crate::InRun,
        Shutter { swing: 0 },
        // What beats there is what one clicks on.
        Action::Window,
        Pos {
            tile: Vec2::new(0.0, tile.y),
            height: FLOOR,
        },
        Layer::Train,
        Nudge(-15.0),
        Shown {
            car: car_at(tile.y),
            when: When::Inside,
        },
        art.sprite(Look::Shutter(0)),
    ));
}

/// Beats against the wall, and lets the snow in.
pub fn beat(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    run: Res<Run>,
    mut cues: MessageWriter<CueAt>,
    mut shutters: Query<(Entity, &mut Shutter, &Pos, &mut Sprite, &mut Anchor)>,
) {
    for (entity, mut shutter, at, mut sprite, mut anchor) in &mut shutters {
        if !run.is_draughty {
            commands.entity(entity).despawn();
            continue;
        }
        let share = (time.elapsed_secs() / BEATS_EVERY).fract();
        let swing = BEAT[(share * BEAT.len() as f32) as usize % BEAT.len()];
        if swing == shutter.swing {
            continue;
        }
        if swing == 0 {
            cues.write(CueAt {
                cue: Cue::Drop,
                tile: at.tile,
            });
        }
        shutter.swing = swing;
        art.repaint(Look::Shutter(swing), Color::WHITE, &mut sprite, &mut anchor);
    }
}

/// A curtain of snow in the whole width of the window, and a drift that grows under it.
pub fn blow(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut draughts: Query<(&mut Draught, &Pos)>,
) {
    if time.delta_secs() == 0.0 {
        return;
    }
    for (mut draught, at) in &mut draughts {
        for _ in 0..FLAKES_AT_ONCE {
            draught.flakes = draught.flakes.wrapping_add(1);
            if draught.flakes.is_multiple_of(PUFF_AFTER) {
                steam(
                    &mut commands,
                    &art,
                    *at,
                    Layer::Train,
                    Vec2::X * 3.0,
                    1,
                    0.8,
                    0.8,
                );
            }
            // Uneven, so that they do not come in one line after the other.
            let uneven = |by: f32| (draught.flakes as f32 * by).fract();
            let (across, up, speed) = (uneven(0.618), uneven(0.414), uneven(0.732));
            let stays = draught.flakes.is_multiple_of(4);
            let tone = [0.42, 0.6, 0.85][draught.flakes as usize / 3 % 3];
            let color = Color::srgb(tone, 1.1 * tone, 1.2 * tone);
            let (in_run, mut sprite, anchor) = speck(&art, color, 1.0);
            // Streaks along the way they fly on the screen.
            sprite.custom_size = Some(match draught.flakes % 3 {
                0 => Vec2::new(4.0, 1.0),
                1 => Vec2::new(2.0, 2.0),
                _ => Vec2::new(3.0, 1.0),
            });
            commands.spawn((
                in_run,
                Particle {
                    drift: Vec2::new(1.6 + 3.2 * speed * speed, (across - 0.5) * 0.8),
                    rise: 4.0,
                    gravity: 62.0,
                    left: if stays { 3.5 } else { 0.75 },
                },
                Settles(FLOOR),
                Pos {
                    tile: at.tile + Vec2::Y * (across - 0.5) * 1.5,
                    height: at.height - 2.0 + 17.0 * up,
                },
                Layer::Train,
                Nudge(1.0),
                sprite,
                anchor,
            ));
        }
    }
}

pub fn shut(
    mut commands: Commands,
    time: Res<Time>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut cues: MessageWriter<By>,
    player: Single<(&mut Player, &mut Target)>,
    draughts: Query<Entity, With<Draught>>,
) {
    let (mut player, mut target) = player.into_inner();
    if target.action != Some(Action::Window) || menu.is_open() {
        return;
    }
    if !controls.of(Button::Use).held {
        target.held = 0.0;
        return;
    }
    player.reach = 0.2;
    target.held_by = Some(Button::Use);
    target.held += time.delta_secs() / SHUT_SECONDS;
    if target.held < 1.0 {
        return;
    }
    target.held = 0.0;
    run.is_draughty = false;
    effects.jolt(2.5);
    cues.write(by(Cue::StepIn));
    // The shutter goes by itself once the window is shut.
    for draught in &draughts {
        commands.entity(draught).despawn();
    }
}
