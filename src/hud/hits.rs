//! Four strokes around the middle of the picture, for whoever aims with it: something has been hit, or killed.
//! From above one sees that on the creature itself.

use bevy::prelude::*;

use super::enamel::draw;
use crate::{
    effects::{Effects, Met},
    eyes::{Eyes, Gaze},
    iso::visible_if,
    own::Own,
};

const SIZE: UVec2 = UVec2::splat(27);
/// Seconds for which it shows.
const HIT_SHOWS: f32 = 0.16;
const KILL_SHOWS: f32 = 0.34;
const HIT: Color = Color::srgb(1.0, 0.95, 0.82);
const KILL: Color = Color::srgb(1.0, 0.3, 0.12);

#[derive(Component)]
pub struct Strokes;

/// The strokes lie between the arms of the cross, with a dark rim that shows on the snow.
fn strokes() -> Image {
    draw(SIZE, |at| {
        let from_middle = (at - 13).abs();
        let (short, long) = (from_middle.min_element(), from_middle.max_element());
        match (long - short, long) {
            (0 | 1, 6..=11) => (0xff_ff_ff, 255),
            (0 | 1, 5 | 12) | (2, 6..=12) => (0, 170),
            _ => (0, 0),
        }
    })
}

pub fn spawn_strokes(commands: &mut Commands, images: &mut Assets<Image>) {
    commands.spawn((
        Strokes,
        ImageNode::new(images.add(strokes())),
        Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            top: percent(50),
            width: px(SIZE.x),
            height: px(SIZE.y),
            margin: UiRect::all(px(SIZE.x as f32 / -2.0)),
            ..default()
        },
        Visibility::Hidden,
    ));
}

pub fn show_strokes(
    time: Res<Time>,
    effects: Res<Effects>,
    own: Res<Own>,
    (eyes, gaze): (Res<Eyes>, Res<Gaze>),
    mut met: MessageReader<Met>,
    strokes: Single<(&mut ImageNode, &mut UiTransform, &mut Visibility), With<Strokes>>,
    mut shown: Local<(f32, bool)>,
) {
    let (left, is_kill) = &mut *shown;
    // It holds still together with the blow.
    if effects.freeze == 0 {
        *left = (*left - time.delta_secs()).max(0.0);
    }
    if *left == 0.0 {
        *is_kill = false;
    }
    let mine = |met: &&Met| met.is_alive && met.by == Some(own.player.who);
    for met in met.read().filter(mine) {
        // A load of shot that kills with its first pellet has still killed.
        *is_kill |= met.is_over;
        *left = if *is_kill { KILL_SHOWS } else { HIT_SHOWS };
    }
    let (mut image, mut place, mut visibility) = strokes.into_inner();
    let is_seen = *left > 0.0 && *eyes == Eyes::Own && gaze.away < 1.0;
    visibility.set_if_neq(visible_if(is_seen));
    if !is_seen {
        return;
    }
    let (lasts, color, grows) = match *is_kill {
        true => (KILL_SHOWS, KILL, 0.6),
        false => (HIT_SHOWS, HIT, 0.25),
    };
    // It jumps out and comes back to the middle.
    let share = *left / lasts;
    let color = color.with_alpha((share * 2.5).min(1.0));
    if image.color != color {
        image.color = color;
    }
    place.set_if_neq(UiTransform::from_scale(Vec2::splat(1.0 + grows * share)));
}
