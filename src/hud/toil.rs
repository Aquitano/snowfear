//! What the hands are at shows where one looks, once the eyes are one's own: a bar right under the crosshair. It
//! flares up when the work is done, so nobody has to look for that at the lower edge.

use bevy::prelude::*;

use super::{ACCENT, FIRE, SHADE, TEXT, placed};
use crate::{eyes::Eyes, iso::visible_if, menu::Menu, own::Own, steps::Clock};

#[derive(Component)]
pub enum Toil {
    Groove,
    Filling,
}

/// In pixels of the interface.
const WIDE: f32 = 44.0;
const HIGH: f32 = 6.0;
/// From the middle of the crosshair.
const BELOW: f32 = 11.0;
/// How long it flares up, and how much wider it gets.
const FLARES: f32 = 0.28;
const GROWS: f32 = 10.0;

pub fn spawn_toil(hud: &mut ChildSpawnerCommands) {
    hud.spawn((
        Toil::Groove,
        BackgroundColor(SHADE),
        Visibility::Hidden,
        placed(Node {
            left: percent(50),
            top: percent(50),
            height: px(HIGH),
            padding: UiRect::all(px(1)),
            margin: UiRect::top(px(BELOW)),
            ..default()
        }),
    ))
    .with_child((Toil::Filling, BackgroundColor(FIRE), Node::default()));
}

pub fn show_toil(
    (time, clock): (Res<Time<Real>>, Res<Clock>),
    eyes: Res<Eyes>,
    own: Res<Own>,
    menu: Res<Menu>,
    mut parts: Query<(&Toil, &mut Node, &mut BackgroundColor, &mut Visibility)>,
    (mut before, mut step, mut pace): (Local<f32>, Local<u64>, Local<f32>),
    mut flares: Local<f32>,
) {
    let held = own.target.held.clamp(0.0, 1.0);
    let was = std::mem::replace(&mut *before, held);
    let steps = (clock.taken - std::mem::replace(&mut *step, clock.taken)) as f32;
    // It is done if there was no more left than what the hands do in the steps since then. Otherwise somebody
    // has let go.
    let is_done = held == 0.0 && was > 0.0 && was + *pace * steps > 0.999;
    *pace = match held > was {
        true => pace.max((held - was) / steps.max(1.0)),
        false if held == 0.0 => 0.0,
        false => *pace,
    };
    *flares = match is_done {
        true => 1.0,
        false => (*flares - time.delta_secs() / FLARES).max(0.0),
    };
    let is_seen = *eyes == Eyes::Own && !menu.is_open() && (held > 0.0 || *flares > 0.0);
    // Something new has begun in the meantime.
    let flares = if held > 0.0 { 0.0 } else { *flares };
    let wide = match flares > 0.0 {
        true => WIDE + GROWS * (1.0 - flares),
        false => WIDE,
    };
    for (part, mut node, mut color, mut visibility) in &mut parts {
        if let Toil::Groove = part {
            visibility.set_if_neq(visible_if(is_seen));
        }
        if !is_seen {
            continue;
        }
        let (width, wanted) = match part {
            Toil::Groove => {
                let left = px(-wide / 2.0);
                if node.margin.left != left {
                    node.margin.left = left;
                }
                let share = if flares > 0.0 { flares } else { 1.0 };
                (px(wide), SHADE.with_alpha(0.85 * share))
            }
            Toil::Filling if flares > 0.0 => {
                let color = ACCENT
                    .mix(&TEXT, flares)
                    .with_alpha((flares * 2.0).min(1.0));
                (percent(100), color)
            }
            Toil::Filling => (percent(held * 100.0), FIRE),
        };
        if node.width != width {
            node.width = width;
        }
        color.set_if_neq(BackgroundColor(wanted));
    }
}
