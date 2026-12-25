//! The warmth gauge: a tall thermometer with a heart for its bulb. Warmth is all the life there is, so
//! nothing else on the screen is as large.

use bevy::prelude::*;

use super::enamel::draw;
use crate::{
    art::{
        palette::*,
        raster::{Ramp, clouds, tone},
    },
    cold::Stage,
    own::Own,
    run::{Run, Screen},
};

#[derive(Component)]
pub struct Thermometer;

pub const SIZE: UVec2 = UVec2::new(38, 104);
/// The column in the glass, from its upper end down to where the heart begins.
const TOP: f32 = 8.0;
const FOOT: f32 = 75.0;
/// Half of its width.
const WIDE: f32 = 4.2;
/// The middle of the heart.
const HEART: Vec2 = Vec2::new(19.0, 85.0);
/// From here on it gets worse.
const MARKS: [f32; 3] = [15.0, 35.0, 60.0];
/// A loss of this much at once is a bite, not the weather.
const BITE: f32 = 3.0;
const BITE_SHOWS: f32 = 0.5;
const TICK_SHOWS: f32 = 0.12;

#[derive(Default, Clone, Copy, PartialEq)]
struct Reading {
    level: i32,
    /// Where the level was before the last bite.
    lost_from: i32,
    /// Chevrons, below zero for falling.
    trend: i32,
    alarm: bool,
    beats: bool,
}

#[derive(Default)]
pub struct Watch {
    warmth: f32,
    lost_from: f32,
    bitten: f32,
    ticks: u32,
    ticked: f32,
    /// How far the heart is on its way to the next beat, 0 to 1.
    beat: f32,
    drawn: Option<Reading>,
}

pub fn show_warmth(
    time: Res<Time>,
    run: Res<Run>,
    screen: Res<State<Screen>>,
    own: Res<Own>,
    mut images: ResMut<Assets<Image>>,
    mut glass: Single<(&ImageNode, &mut UiTransform), With<Thermometer>>,
    mut watch: Local<Watch>,
) {
    let dt = time.delta_secs();
    if *screen.get() != Screen::Playing {
        *watch = Watch {
            warmth: run.warmth_share(),
            ..default()
        };
        return;
    }
    let change = run.warmth_share() - watch.warmth;
    if change < -BITE {
        watch.lost_from = watch.warmth;
        watch.bitten = BITE_SHOWS;
    }
    watch.bitten = (watch.bitten - dt).max(0.0);
    if watch.bitten == 0.0 {
        watch.lost_from = (watch.lost_from - 60.0 * dt).max(run.warmth_share());
    }

    if own.exposure.ticks != watch.ticks {
        watch.ticks = own.exposure.ticks;
        watch.ticked = TICK_SHOWS;
    }
    watch.ticked = (watch.ticked - dt).max(0.0);

    let shake = if watch.ticked > 0.0 {
        Val2::px(0.0, 1.0)
    } else if watch.bitten > 0.0 {
        let swing = (watch.bitten * 70.0).sin() * watch.bitten * 6.0;
        Val2::px(swing.round(), 0.0)
    } else {
        Val2::ZERO
    };
    let (picture, transform) = &mut *glass;
    if transform.translation != shake {
        transform.translation = shake;
    }

    let speed = match own.exposure.per_second.abs() {
        ..1.0 => 1,
        ..4.0 => 2,
        _ => 3,
    };
    let trend = match change {
        _ if watch.bitten > 0.0 => -3,
        0.0 => 0,
        0.0.. => speed,
        _ => -speed,
    };
    let stage = Stage::of(run.warmth_share());
    let numb = stage == Stage::Numb;
    // Afraid at first, and in the end hardly at all.
    let beats_per_second = match stage {
        Stage::Warm => 0.9,
        Stage::Chilled => 1.3,
        Stage::Freezing => 1.9,
        Stage::Numb => 0.7,
    };
    watch.beat = (watch.beat + beats_per_second * dt).fract();
    let reading = Reading {
        // The column falls from mark to mark and does not glide.
        level: match own.exposure.is_drained {
            true => (run.warmth_share() / 2.0).ceil() as i32 * 2,
            false => run.warmth_share().ceil() as i32,
        },
        lost_from: watch.lost_from.ceil() as i32,
        trend: if dt == 0.0 {
            watch.drawn.map_or(0, |drawn| drawn.trend)
        } else {
            trend
        },
        beats: watch.beat < 0.18,
        alarm: watch.ticked > 0.0 || numb && (time.elapsed_secs() * 3.0) as i32 % 2 == 0,
    };
    watch.warmth = run.warmth_share();
    if watch.drawn != Some(reading) {
        watch.drawn = Some(reading);
        let _ = images.insert(picture.image.id(), reading.draw());
    }
}

pub fn blank_thermometer() -> Image {
    Reading::default().draw()
}

/// How far a place is inside the heart, in pixels. Below zero it is outside.
fn in_heart(at: Vec2) -> f32 {
    let from = Vec2::new((at.x - HEART.x).abs(), at.y - HEART.y);
    let middle = Vec2::new(7.0, -3.0);
    let lobe = 6.9 - from.distance(middle);
    // A straight side that touches the round part and runs down to the tip.
    let side = Vec2::new(0.7, 0.714);
    let is_below = from.y > middle.y && side.perp_dot(from - middle) > 0.0;
    let tip = 9.8 - side.dot(from);
    if is_below { lobe.max(tip) } else { lobe }
}

/// The same for the glass above it.
fn in_glass(at: Vec2) -> f32 {
    let aside = (at.x - HEART.x).abs();
    let above = (TOP + WIDE - at.y).max(0.0);
    if at.y < HEART.y {
        WIDE - Vec2::new(aside, above).length()
    } else {
        f32::MIN
    }
}

impl Reading {
    fn draw(self) -> Image {
        let stage = Stage::of(self.level as f32);
        let ramp: &Ramp = match stage {
            _ if self.level <= 0 => &STONE,
            Stage::Warm => &EMBER,
            Stage::Chilled => &LAMPLIGHT,
            Stage::Freezing => &COLD_LIGHT,
            Stage::Numb => &FLARE,
        };
        let height_of = |level: i32| FOOT - (FOOT - TOP) * level as f32 / 100.0;
        let (surface, lost) = (height_of(self.level), height_of(self.lost_from));
        let throb = if self.beats { 1.0 } else { 0.0 };
        draw(SIZE, |pixel| {
            let at = pixel.as_vec2() + 0.5;
            let from_end = SIZE.as_ivec2() - 1 - pixel;
            let edge = pixel.min_element().min(from_end.min_element());
            if pixel.min(from_end).element_sum() < 2 {
                return (0, 0);
            }
            let heart = in_heart(at) + throb;
            let glass = in_glass(at);
            if heart > 0.0 {
                let light = (HEART.x - at.x + HEART.y - at.y) * 0.075;
                let is_shine = at.distance(HEART + Vec2::new(-8.0, -5.5)) < 2.0;
                let level = if is_shine { 4.0 } else { 1.7 + light + throb };
                return (tone(ramp, if self.alarm { 3.8 } else { level }), 255);
            }
            if glass > 0.0 {
                let shade = (HEART.x - at.x) * 0.16;
                return match at.y {
                    y if y > surface => {
                        let is_surface = y < surface + 1.0;
                        let level = if is_surface { 3.4 } else { 2.0 + shade };
                        (tone(ramp, if self.alarm { 3.8 } else { level }), 255)
                    }
                    y if y > lost => (tone(&FLARE, 3.2), 255),
                    _ => (tone(&COAL, 1.8 + shade), 255),
                };
            }
            // The rim of both, all around.
            if heart > -1.5 || glass > -1.4 {
                return (tone(&PALE, if at.x < HEART.x { 3.4 } else { 2.4 }), 255);
            }
            if self.is_chevron(pixel, surface as i32) {
                let color = if self.trend < 0 {
                    tone(&COLD_LIGHT, 1.0)
                } else {
                    tone(&EMBER, 2.6)
                };
                return (color, 255);
            }
            let is_beside_one = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y]
                .into_iter()
                .any(|step| self.is_chevron(pixel + step, surface as i32));
            if is_beside_one {
                return (IRON[0], 255);
            }
            let is_mark = |mark: &f32| height_of(*mark as i32) as i32 == pixel.y;
            if (7..12).contains(&pixel.x) && MARKS.iter().any(is_mark) {
                return (tone(&PALE, 2.6), 255);
            }
            // Ice grows in from the frame.
            let grows = match stage {
                Stage::Warm => 0.0,
                Stage::Chilled => 0.42,
                Stage::Freezing => 0.62,
                Stage::Numb => 0.72,
            };
            let crystals = clouds(at.x * 0.33 + 3.0, at.y * 0.27);
            if edge > 0 && crystals + edge as f32 * 0.045 < grows {
                return (tone(&ICE, 1.6 + 4.0 * (grows - crystals)), 255);
            }
            let is_upper = pixel.min_element() <= from_end.min_element();
            match edge {
                0 => (IRON[0], 255),
                1 => (tone(&BRASS, if is_upper { 3.4 } else { 1.8 }), 255),
                2 => (IRON[0], 255),
                _ => (
                    tone(&GLASS, 0.6 + clouds(at.x * 0.11, at.y * 0.17) * 0.7),
                    245,
                ),
            }
        })
    }

    /// Up to three of them beside the column, where it ends.
    fn is_chevron(self, at: IVec2, surface: i32) -> bool {
        const ACROSS: i32 = 30;
        let across = (at.x - ACROSS).abs();
        if self.trend == 0 || across > 3 {
            return false;
        }
        let begins = surface.clamp(TOP as i32 + 8, FOOT as i32 - 16) - 5;
        let down = if self.trend < 0 { -across } else { across };
        let steps = at.y - begins - down;
        steps >= 0 && steps % 5 < 2 && steps / 5 < self.trend.abs()
    }
}
