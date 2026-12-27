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

#[derive(Component, Default, PartialEq)]
pub struct Recovery {
    filled: i32,
    queued: bool,
}

impl Recovery {
    fn draw(&self) -> Image {
        draw(SIZE, |at| {
            let d = (at - SIZE.as_ivec2() / 2).abs();
            let arrow = d.x + d.y;
            match (d.x, d.y) {
                // The tips light up as soon as another tap will count.
                (9.., 0..=2) if (11..=13).contains(&arrow) => {
                    let bright = self.filled == HALF_BAR;
                    (if bright { LAMPLIGHT[3] } else { ICE[2] }, 255)
                }
                (9.., _) if arrow <= 14 => (IRON[0], 230),
                (x, 0) if x < self.filled => (if self.queued { LAMPLIGHT[2] } else { ICE[4] }, 255),
                (0..=8, 0..=1) => (IRON[0], 215),
                _ => (0, 0),
            }
        })
    }
}

pub fn spawn_recovery(hud: &mut ChildSpawnerCommands, images: &mut Assets<Image>) {
    let recovery = Recovery::default();
    hud.spawn((
        ImageNode::new(images.add(recovery.draw())),
        recovery,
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
    mut images: ResMut<Assets<Image>>,
    gauge: Single<(&mut Recovery, &ImageNode, &mut UiTransform, &mut Visibility)>,
) {
    let (mut recovery, picture, mut transform, mut visibility) = gauge.into_inner();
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
    let next = Recovery {
        filled,
        queued: player.queued_dash.is_some(),
    };
    if recovery.set_if_neq(next) {
        let _ = images.insert(picture.image.id(), recovery.draw());
    }
}
