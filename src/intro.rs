//! The opening: the train from outside, then the man in it and a report he knows by heart. What is
//! on screen follows from the seconds alone, so skipping only has to go to the last of them.

use std::f32::consts::FRAC_PI_4;

use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    art::{Art, models::FLOOR},
    effects::{Say, spray},
    hud::{Message, pointer::Pointer},
    iso::{Layer, Pos},
    menu::Menu,
    player::{Player, SWING_SECONDS},
    run::Screen,
    sound::{Cue, CueAt},
    view::{Mood, Outlook, TITLE_VIEW},
};

const RADIO: &str = "RADIO";
const HIM: &str = "YOU";

struct Beat {
    at: f32,
    act: Act,
}

enum Act {
    Line {
        /// The name of its recording. Listed in `docs/opening.md`.
        #[expect(dead_code, reason = "there are no recordings yet")]
        id: &'static str,
        speaker: &'static str,
        line: &'static str,
    },
    /// Heard through the frozen door.
    Radio(Cue),
    Shovel,
}

const fn line(at: f32, id: &'static str, speaker: &'static str, line: &'static str) -> Beat {
    Beat {
        at,
        act: Act::Line { id, speaker, line },
    }
}

const fn radio(at: f32, cue: Cue) -> Beat {
    Beat {
        at,
        act: Act::Radio(cue),
    }
}

const fn shovel(at: f32) -> Beat {
    Beat {
        at,
        act: Act::Shovel,
    }
}

const BEATS: &[Beat] = &[
    radio(3.8, Cue::RadioOpens),
    radio(5.2, Cue::RadioSpeaks),
    line(
        5.2,
        "radio_01",
        RADIO,
        "Weather post. Automatic report, nine o'clock.",
    ),
    shovel(10.8),
    radio(11.6, Cue::RadioSpeaks),
    line(11.6, "radio_02", RADIO, "Temperature: below the scale."),
    shovel(12.9),
    line(14.8, "him_01", HIM, "The relief crew is expected shortly."),
    radio(16.6, Cue::RadioSpeaks),
    line(
        16.6,
        "radio_03",
        RADIO,
        "The relief crew is expected shortly.",
    ),
    shovel(18.0),
    line(19.8, "him_02", HIM, "Mast light: out."),
    radio(21.3, Cue::RadioSpeaks),
    line(21.3, "radio_04", RADIO, "Mast light: on."),
    line(26.1, "him_03", HIM, "Say that again."),
    radio(27.9, Cue::RadioCloses),
];
/// Spoken as the player takes over, watched or skipped, so it has to make sense on its own.
const LAST_LINE: &str = "Weather post, light on. I'd like to see that.";
const LAST_WORD_AT: f32 = 29.4;

const INSIDE_AT: f32 = 10.0;
const GOES_DARK: f32 = 0.5;

const SHOVEL_SECONDS: f32 = 0.45;
const STOVE_DOOR: Pos = Pos::new(1.0, 1.4, FLOOR);
const LOOKS_UP_AT: f32 = 21.8;
const TURNS_AT: f32 = 22.7;
const TURN_STEP: f32 = 0.1;
const WALKS_AT: f32 = 23.2;
/// Tiles per second.
const PACE: f32 = 2.4;
/// From the stove to the frozen door, around the crate and the chair.
const WAY: [Vec2; 3] = [
    Vec2::new(1.4, 1.9),
    Vec2::new(2.4, 3.2),
    Vec2::new(2.4, 7.47),
];
/// The radio stands in the car behind the door.
const RADIO_TILE: Vec2 = Vec2::new(2.0, 11.0);

/// The hint to skip appears by then, and a second click on the kit page does not count as one.
const SKIP_FROM: f32 = 0.8;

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

struct Pose {
    tile: Vec2,
    facing: Vec2,
    stride: f32,
}

fn pose(at: f32) -> Pose {
    let mut walked = (at - WALKS_AT).max(0.0) * PACE;
    let stride = walked * 2.6;
    for leg in WAY.windows(2) {
        let (from, to) = (leg[0], leg[1]);
        let length = from.distance(to);
        if walked > 0.0 && walked < length {
            return Pose {
                tile: from.lerp(to, walked / length),
                facing: (to - from).normalize(),
                stride,
            };
        }
        walked -= length;
    }
    let has_arrived = walked >= 0.0;
    let eighths = match at {
        _ if has_arrived => 2.0,
        ..LOOKS_UP_AT => -2.0,
        ..TURNS_AT => -1.0,
        _ => ((at - TURNS_AT) / TURN_STEP).floor().min(1.0),
    };
    Pose {
        tile: WAY[if has_arrived { WAY.len() - 1 } else { 0 }],
        facing: Vec2::from_angle(eighths * FRAC_PI_4),
        stride: 0.0,
    }
}

/// Along the train from the engine to the car he is in, so that only its roof goes when the picture
/// comes back.
fn view(at: f32) -> Option<Vec2> {
    let share = EaseFunction::SmoothStep.sample_clamped(at / INSIDE_AT);
    (at < INSIDE_AT).then(|| TITLE_VIEW.lerp(WAY[0], share))
}

pub fn rewind(mut opening: ResMut<Opening>) {
    opening.at = 0.0;
}

pub fn look_inside(mut outlook: ResMut<Outlook>) {
    outlook.set_if_neq(Outlook(None));
}

#[derive(SystemParam)]
pub struct Voices<'w> {
    message: ResMut<'w, Message>,
    say: MessageWriter<'w, Say>,
    cues: MessageWriter<'w, Cue>,
    cues_elsewhere: MessageWriter<'w, CueAt>,
}

pub fn play(
    mut commands: Commands,
    (art, time, menu): (Res<Art>, Res<Time>, Res<Menu>),
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut pointer: ResMut<Pointer>,
    mut opening: ResMut<Opening>,
    mut voices: Voices,
    mut mood: ResMut<Mood>,
    mut outlook: ResMut<Outlook>,
    mut screen: ResMut<NextState<Screen>>,
    player: Single<(&mut Player, &mut Pos)>,
) {
    if menu.is_open() {
        return;
    }
    if opening.seen {
        mood.fade = 1.0;
        voices.say.write(Say::new(
            "Home. One car of it, anyway. The rest is still frozen shut.",
        ));
        screen.set(Screen::Playing);
        return;
    }

    let before = opening.at;
    opening.at += time.delta_secs();
    let clicked = mouse.just_pressed(MouseButton::Left);
    let is_skipped = opening.can_be_skipped()
        && (clicked
            || keys.any_just_pressed([
                KeyCode::Escape,
                KeyCode::Space,
                KeyCode::KeyE,
                KeyCode::Enter,
            ]));
    if is_skipped {
        mood.fade = 1.0;
        voices.message.clear();
        opening.at = LAST_WORD_AT;
        if clicked {
            pointer.take();
        }
    }
    let at = opening.at;

    let (mut player, mut pos) = player.into_inner();
    player.swing = 0.0;
    if !is_skipped {
        for beat in BEATS.iter().filter(|beat| (before..at).contains(&beat.at)) {
            match beat.act {
                Act::Line { speaker, line, .. } => {
                    voices.say.write(Say::by(speaker, line));
                }
                Act::Radio(cue) => {
                    voices.cues_elsewhere.write(CueAt {
                        cue,
                        tile: RADIO_TILE,
                    });
                }
                Act::Shovel => {
                    voices.cues.write(Cue::Drop);
                    let hot = Color::srgb(1.0, 0.6, 0.2);
                    spray(&mut commands, &art, STOVE_DOOR, Layer::Train, hot, 6);
                }
            }
        }
    }
    let shovels = BEATS.iter().any(|beat| {
        matches!(beat.act, Act::Shovel) && (beat.at..beat.at + SHOVEL_SECONDS).contains(&at)
    });
    if shovels {
        player.swing = SWING_SECONDS;
    }
    let Pose {
        tile,
        facing,
        stride,
    } = pose(at);
    pos.tile = tile;
    player.facing = facing;
    player.stride = stride;

    outlook.set_if_neq(Outlook(view(at)));
    if at < INSIDE_AT {
        let darkness = 1.0 - (INSIDE_AT - at) / GOES_DARK;
        mood.fade = mood.fade.max(darkness);
    }
    if at >= LAST_WORD_AT {
        opening.seen = true;
        voices.say.write(Say::by(HIM, LAST_LINE));
        screen.set(Screen::Playing);
    }
}
