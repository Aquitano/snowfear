//! A window that the wind throws open. Rides on which nothing hunts have work for the hands too.

use bevy::prelude::*;

use crate::{
    art::{Art, models::FLOOR},
    controls::{Button, Controls},
    effects::{Effects, Particle, Say, Settles, speck},
    fire::steam,
    furnish::walkable_near,
    interact::{Action, REACH, Target},
    iso::{Layer, Nudge, Pos},
    menu::Menu,
    player::Player,
    run::{Journey, Run},
    sound::{By, Cue, CueAt, by},
    train::{WINDOWS, car_start},
    view::Glow,
};

/// Seconds of a ride that are left when the wind gets in, before the tunnel and after it.
const COMES_WITH_LEFT: [f32; 2] = [45.0, 25.0];
const SHUT_SECONDS: f32 = 0.8;
const FLAKES_EVERY: f32 = 0.018;
/// Flakes from one puff of cold air to the next.
const PUFF_AFTER: u32 = 7;

/// A window that stands open.
#[derive(Component)]
pub struct Draught {
    next_flake: f32,
    flakes: u32,
}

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
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    mut left_before: Local<f32>,
    player: Single<&Player>,
) {
    let Journey::Leg { left, .. } = run.journey else {
        *left_before = 0.0;
        return;
    };
    let before = std::mem::replace(&mut *left_before, left);
    let is_due = COMES_WITH_LEFT.iter().any(|at| before > *at && left <= *at);
    if !is_due || run.is_draughty || run.rival.is_hunting() || player.is_threatened {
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
        Draught {
            next_flake: 0.0,
            flakes: 0,
        },
        Action::Window,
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
}

pub fn blow(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut draughts: Query<(&mut Draught, &Pos)>,
) {
    for (mut draught, at) in &mut draughts {
        draught.next_flake -= time.delta_secs();
        if draught.next_flake > 0.0 {
            continue;
        }
        draught.next_flake = FLAKES_EVERY;
        draught.flakes = draught.flakes.wrapping_add(1);
        if draught.flakes.is_multiple_of(PUFF_AFTER) {
            steam(
                &mut commands,
                &art,
                *at,
                Layer::Train,
                Vec2::X * 3.0,
                1,
                0.7,
                0.9,
            );
        }
        // Uneven, so that they do not come in one line after the other.
        let uneven = |by: f32| (draught.flakes as f32 * by).fract();
        let (across, up, speed) = (uneven(0.618), uneven(0.414), uneven(0.732));
        commands.spawn((
            speck(
                &art,
                Color::srgb(0.85, 0.93, 1.0),
                1.0 + (draught.flakes % 2) as f32,
            ),
            Particle {
                drift: Vec2::new(2.0 + 2.4 * speed, across - 0.5),
                rise: 6.0,
                gravity: 45.0,
                left: 0.9,
            },
            Settles(FLOOR),
            Pos {
                tile: at.tile + Vec2::Y * (across - 0.5) * 1.2,
                height: at.height + 12.0 * up,
            },
            Layer::Train,
            Nudge(1.0),
        ));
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
    if let Some(window) = target.entity {
        commands.entity(window).despawn();
    }
}
