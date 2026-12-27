//! Two little arrows under the feet, or below the sights, while the legs recover.

use bevy::prelude::*;

use super::{Sight, enamel::draw, placed};
use crate::{
    art::palette::{ICE, IRON, LAMPLIGHT},
    eyes::{Eyes, Gaze},
    iso::{Pos, visible_if},
    menu::Menu,
    own::Own,
    player::{DASH_BUFFER, DASH_RESTS},
    run::Run,
};

const SIZE: UVec2 = UVec2::new(29, 7);
const HALF_BAR: i32 = 9;

#[derive(Component)]
pub struct Recovery;

pub fn spawn_recovery(hud: &mut ChildSpawnerCommands, images: &mut Assets<Image>) {
    // One row per fill level, with the queued version in the second column.
    let sheet = SIZE * UVec2::new(2, HALF_BAR as u32 + 1);
    let image = draw(sheet, |at| {
        let size = SIZE.as_ivec2();
        let filled = at.y / size.y;
        let queued = at.x >= size.x;
        let d = (at % size - size / 2).abs();
        let arrow = d.x + d.y;
        match (d.x, d.y) {
            // The tips light up as soon as another tap will count.
            (9.., 0..=2) if (11..=13).contains(&arrow) => {
                let bright = filled == HALF_BAR;
                (if bright { LAMPLIGHT[3] } else { ICE[2] }, 255)
            }
            (9.., _) if arrow <= 14 => (IRON[0], 230),
            (x, 0) if x < filled => (if queued { LAMPLIGHT[2] } else { ICE[4] }, 255),
            (0..=8, 0..=1) => (IRON[0], 215),
            _ => (0, 0),
        }
    });
    hud.spawn((
        ImageNode::new(images.add(image)),
        Recovery,
        Visibility::Hidden,
        placed(Node {
            left: percent(50),
            top: percent(50),
            width: px(SIZE.x),
            height: px(SIZE.y),
            ..default()
        }),
    ));
}

pub fn show_recovery(
    own: Res<Own>,
    menu: Res<Menu>,
    run: Res<Run>,
    gaze: Res<Gaze>,
    sight: Sight,
    gauge: Single<(&mut ImageNode, &mut UiTransform, &mut Visibility), With<Recovery>>,
) {
    let (mut picture, mut transform, mut visibility) = gauge.into_inner();
    let player = &own.player;
    let visible = player.rests > 0.0
        && player.dazed == 0.0
        && !player.is_resting
        && !menu.is_open()
        && !run.is_down()
        && !run.carries_the_core()
        && (*sight.eyes == Eyes::Above || gaze.away < 1.0);
    visibility.set_if_neq(visible_if(visible));
    if !visible {
        return;
    }
    let center = match *sight.eyes {
        Eyes::Above => sight.on_screen(Pos::at(own.tile, own.height)) + Vec2::Y * 13.0,
        Eyes::Own => Vec2::Y * 23.0,
    };
    let at = (center - SIZE.as_vec2() / 2.0).round();
    transform.set_if_neq(UiTransform::from_translation(Val2::px(at.x, at.y)));
    let progress = (DASH_RESTS - player.rests) / (DASH_RESTS - DASH_BUFFER);
    let filled = if player.can_queue_dash(&run, own.tile) {
        HALF_BAR
    } else {
        ((progress * HALF_BAR as f32) as i32).min(HALF_BAR - 1)
    };
    let column = i32::from(player.queued_dash.is_some());
    let start = (IVec2::new(column, filled) * SIZE.as_ivec2()).as_vec2();
    let frame = Rect::from_corners(start, start + SIZE.as_vec2());
    if picture.rect != Some(frame) {
        picture.rect = Some(frame);
    }
}
