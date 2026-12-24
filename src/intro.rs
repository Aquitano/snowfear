//! The opening: along the train from the engine to its end, and what is behind it. What is on screen
//! follows from the seconds alone, so skipping only has to go to the last of them.

use bevy::prelude::*;

use crate::{
    controls::{Button, Controls},
    effects::Say,
    hud::{Message, pointer::Pointer},
    iso::{Layer, Pos},
    lamps::Soft,
    rival::Radio,
    run::Screen,
    sound::{By, Cue, by},
    view::{Glow, Halo, Mood, Outlook, TITLE_VIEW},
};

const RADIO: &str = "RADIO";
/// Behind the last car, where nothing is but the track.
const BEHIND: Vec2 = Vec2::new(5.0, 74.0);
const COMES_FROM: f32 = 86.0;
const GLIDES_UNTIL: f32 = 6.6;
const HORN_AT: f32 = 6.0;
const ENDS_AT: f32 = 9.6;
/// A second click on the title page does not count as skipping.
const SKIP_FROM: f32 = 0.8;
const LINES: [(f32, &str); 3] = [
    (0.9, "Keep the fire up. Do not wait for anyone."),
    (4.4, "There is a train behind you."),
    (7.4, "It has not stopped in nine years."),
];

#[derive(Resource, Default)]
pub struct Opening {
    at: f32,
    seen: bool,
}

impl Opening {
    pub fn can_be_skipped(&self) -> bool {
        self.at > SKIP_FROM
    }
}

/// The lamp of the train behind, a long way off.
#[derive(Component)]
pub struct FarLamp;

pub fn rewind(mut commands: Commands, mut opening: ResMut<Opening>) {
    opening.at = 0.0;
    commands.spawn((
        crate::InRun,
        FarLamp,
        Pos::new(2.0, COMES_FROM, 30.0),
        Layer::NearSide,
        Visibility::default(),
        Soft,
        Glow {
            color: Vec3::new(1.0, 0.2, 0.12),
            radius: 260.0,
            power: 1.4,
            flicker: 0.1,
            lift: 0.0,
            in_train: false,
            halo: Some(Halo {
                radius: 60.0,
                power: 1.0,
                lift: 0.0,
            }),
        },
    ));
}

pub fn look_inside(
    mut commands: Commands,
    mut outlook: ResMut<Outlook>,
    mut mood: ResMut<Mood>,
    lamps: Query<Entity, With<FarLamp>>,
) {
    outlook.set_if_neq(Outlook(None));
    mood.fade = 1.0;
    for lamp in &lamps {
        commands.entity(lamp).despawn();
    }
}

pub fn play(
    time: Res<Time>,
    controls: Res<Controls>,
    mut pointer: ResMut<Pointer>,
    mut opening: ResMut<Opening>,
    mut message: ResMut<Message>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut radio: MessageWriter<Radio>,
    mut mood: ResMut<Mood>,
    mut outlook: ResMut<Outlook>,
    mut screen: ResMut<NextState<Screen>>,
    mut lamps: Query<&mut Pos, With<FarLamp>>,
) {
    let before = opening.at;
    opening.at += time.delta_secs();
    let clicked = controls.mouse.clicked;
    let is_skipped = opening.can_be_skipped()
        && (clicked || controls.pause || controls.confirm || controls.of(Button::Dash).just);
    if clicked {
        pointer.take();
    }
    if opening.seen || is_skipped || opening.at >= ENDS_AT {
        if opening.seen {
            radio.write(Radio::Begins);
        }
        opening.seen = true;
        message.clear();
        screen.set(Screen::Playing);
        return;
    }
    let at = opening.at;
    for (_, line) in LINES.iter().filter(|(when, _)| (before..at).contains(when)) {
        cues.write(by(Cue::RadioSpeaks));
        say.write(Say::by(RADIO, *line));
    }
    if (before..at).contains(&HORN_AT) {
        cues.write(by(Cue::HornFar));
    }
    if (before..at).contains(&(ENDS_AT - 1.0)) {
        cues.write(by(Cue::Horn));
    }
    let share = EaseFunction::SmoothStep.sample_clamped(at / GLIDES_UNTIL);
    outlook.set_if_neq(Outlook(Some(TITLE_VIEW.lerp(BEHIND, share))));
    // It comes closer while one looks.
    for mut lamp in &mut lamps {
        lamp.tile.y = COMES_FROM - 10.0 * (at / ENDS_AT).powi(3);
    }
    if at > ENDS_AT - 0.45 {
        mood.fade = mood.fade.max((at - ENDS_AT + 0.45) / 0.4);
    }
}
