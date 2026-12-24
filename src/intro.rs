//! The opening: a train that has gone cold, and a few words about it. What is on screen follows from
//! the seconds alone, so skipping only has to go to the last of them.

use bevy::prelude::*;

use crate::{
    controls::{Button, Controls},
    effects::Say,
    hud::{Message, pointer::Pointer},
    journey::Motion,
    rival::Radio,
    run::Screen,
    sound::{By, Cue, by},
    view::{Mood, Outlook},
};

const ENDS_AT: f32 = 5.4;
/// A second click on the title page does not count as skipping.
const SKIP_FROM: f32 = 0.8;
const LINES: [(f32, &str); 2] = [
    (0.8, "The fire went out in the night."),
    (3.0, "The train stands. There are six pieces of coal."),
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

pub fn rewind(mut opening: ResMut<Opening>) {
    opening.at = 0.0;
}

pub fn look_inside(mut outlook: ResMut<Outlook>, mut mood: ResMut<Mood>) {
    outlook.set_if_neq(Outlook(None));
    mood.fade = 1.0;
}

pub fn play(
    time: Res<Time>,
    controls: Res<Controls>,
    mut pointer: ResMut<Pointer>,
    mut opening: ResMut<Opening>,
    mut message: ResMut<Message>,
    mut motion: ResMut<Motion>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut radio: MessageWriter<Radio>,
    mut mood: ResMut<Mood>,
    mut screen: ResMut<NextState<Screen>>,
) {
    let before = opening.at;
    opening.at += time.delta_secs();
    motion.speed = 0.0;
    let clicked = controls.mouse.clicked;
    let is_skipped = opening.can_be_skipped()
        && (clicked || controls.pause || controls.confirm || controls.of(Button::Dash).just);
    if clicked {
        pointer.take();
    }
    mood.fade = mood.fade.max((opening.at / 0.5).min(1.0));
    if opening.seen || is_skipped || opening.at >= ENDS_AT {
        radio.write(Radio::Begins);
        opening.seen = true;
        message.clear();
        screen.set(Screen::Playing);
        return;
    }
    let at = opening.at;
    for (_, line) in LINES.iter().filter(|(when, _)| (before..at).contains(when)) {
        say.write(Say::new(*line));
    }
    if (before..at).contains(&0.3) {
        cues.write(by(Cue::FireOut));
    }
}
