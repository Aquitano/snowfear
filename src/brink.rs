//! How the picture tells that somebody lies there, and that they are back.

use bevy::prelude::*;

use crate::{
    own::Own,
    run::{Ending, Run, Screen},
    view::Mood,
};

/// Seconds in which the colours go, and in which they come back.
const GOES_IN: f32 = 0.9;
const COMES_IN: f32 = 0.6;
/// Seconds that the warmth takes to run through the picture.
const GLOWS_FOR: f32 = 1.3;

/// Whether the player at this computer was down, and had already used up the sickbed, a frame ago.
#[derive(Default)]
pub struct Before {
    is_down: bool,
    has_got_up: bool,
    is_over: bool,
}

pub fn drain_the_picture(
    time: Res<Time>,
    run: Res<Run>,
    own: Res<Own>,
    screen: Res<State<Screen>>,
    mut mood: ResMut<Mood>,
    mut before: Local<Before>,
) {
    let dt = time.delta_secs();
    let Some(person) = run.person(own.player.who) else {
        return;
    };
    let is_down = person.fallen.is_some() && run.ending.is_none()
        || matches!(run.ending, Some(Ending::Killed | Ending::Frozen));
    let now = Before {
        is_down,
        has_got_up: person.got_up,
        is_over: run.ending.is_some(),
    };
    let was = std::mem::replace(&mut *before, now);
    // Somebody new begins, and nobody has got up.
    if *screen.get() == Screen::Title || was.is_over && run.ending.is_none() {
        (mood.lifeless, mood.revival) = (0.0, 0.0);
        return;
    }
    // The sickbed catches them in the moment of the fall, so there is nothing to see before it.
    let is_on_the_bed = person.got_up && !was.has_got_up;
    if is_on_the_bed {
        mood.lifeless = 1.0;
    }
    if is_on_the_bed || was.is_down && !is_down && mood.lifeless > 0.3 {
        mood.revival = 1.0;
    }
    mood.revival = (mood.revival - dt / GLOWS_FOR).max(0.0);
    mood.lifeless = if is_down {
        (mood.lifeless + dt / GOES_IN).min(1.0)
    } else {
        (mood.lifeless - dt / COMES_IN).max(0.0)
    };
}
