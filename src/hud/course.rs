//! The strip under the name of the next stop: how far it is, where it is dark, where the tunnels are.

use bevy::prelude::*;

use super::enamel::draw;
use crate::{
    art::{
        palette::*,
        raster::{mix, tone},
    },
    journey::{TUNNEL_SECONDS, leg_seconds, tunnels},
    run::{Destination, Journey, Run},
    sky::daylight,
};

#[derive(Component)]
pub struct Strip;

const SIZE: UVec2 = UVec2::new(120, 9);
const NIGHT: u32 = 0x1a2c48;
const DAY: u32 = 0xc9d2c8;

pub fn blank_strip() -> Image {
    draw(SIZE, |_| (0, 0))
}

pub fn draw_course(
    run: Res<Run>,
    strip: Single<&ImageNode, With<Strip>>,
    mut images: ResMut<Assets<Image>>,
    mut drawn: Local<Option<(Destination, i32)>>,
) {
    let Journey::Leg { to, left } = run.journey else {
        *drawn = None;
        return;
    };
    let share_done = 1.0 - left / leg_seconds(to);
    let train = (share_done * (SIZE.x - 5) as f32) as i32 + 2;
    if *drawn == Some((to, train)) {
        return;
    }
    *drawn = Some((to, train));
    let image = draw(SIZE, |at| {
        let from_train = (at.x - train).abs();
        if at.y < 5 && from_train + at.y <= 4 {
            let is_rim = from_train + at.y == 4 || at.y == 0;
            return (if is_rim { IRON[0] } else { LAMPLIGHT[1] }, 255);
        }
        let share = at.x as f32 / (SIZE.x - 1) as f32;
        let seconds_left = leg_seconds(to) * (1.0 - share);
        let in_tunnel = tunnels(to)
            .iter()
            .any(|tunnel| (seconds_left - tunnel).abs() < TUNNEL_SECONDS / 2.0);
        match at.y {
            2 | 3 if in_tunnel => (tone(&STONE, 2.0), 255),
            4 | 8 => (IRON[0], 255),
            5..=7 if at.x == 0 || at.x == SIZE.x as i32 - 1 => (IRON[0], 255),
            5..=7 if in_tunnel => (0x020305, 255),
            5..=7 => {
                let hour = run.hour + (share - share_done) * Run::travel_hours(to);
                let light = (daylight(hour) * 6.0).round() / 6.0;
                let is_behind = at.x < train;
                let color = mix(NIGHT, DAY, light);
                (
                    if is_behind {
                        mix(color, IRON[1], 0.55)
                    } else {
                        color
                    },
                    255,
                )
            }
            _ => (0, 0),
        }
    });
    let _ = images.insert(strip.image.id(), image);
}
