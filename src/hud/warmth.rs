//! The warmth gauge: a round instrument with a needle. It hides aboard while all is well.

use bevy::prelude::*;

use super::enamel::draw;
use crate::{
    art::{palette::*, raster::Ramp, raster::tone, trim::Trim},
    cold::Stage,
    own::Own,
    run::{Run, Screen},
};

#[derive(Component)]
pub struct Dial;

/// The same picture over the route table.
#[derive(Component)]
pub struct SameDial;

pub const DIAL_SIZE: u32 = 43;
const MARKS: [f32; 3] = [15.0, 35.0, 60.0];
/// A loss of this much at once is a bite, not the weather.
const BITE: f32 = 3.0;
const BITE_SHOWS: f32 = 0.5;
const TICK_SHOWS: f32 = 0.12;

#[derive(Default, Clone, Copy, PartialEq)]
struct Reading {
    trim: Option<Trim>,
    level: i32,
    limit: i32,
    /// What the core has burnt out of the scale, from its end.
    burnt: i32,
    /// Where the level was before the last bite.
    lost_from: i32,
    /// Chevrons, below zero for falling.
    trend: i32,
    alarm: bool,
}

#[derive(Default)]
pub struct Watch {
    warmth: f32,
    lost_from: f32,
    bitten: f32,
    ticks: u32,
    ticked: f32,
    drawn: Option<Reading>,
}

pub fn show_warmth(
    time: Res<Time>,
    run: Res<Run>,
    screen: Res<State<Screen>>,
    own: Res<Own>,
    mut images: ResMut<Assets<Image>>,
    mut dial: Single<(&ImageNode, &mut UiTransform), With<Dial>>,
    mut watch: Local<Watch>,
) {
    let dt = time.delta_secs();
    let limit = run.max_warmth();
    // The core takes the end of the scale away.
    let whole = limit / run.whole_warmth();
    if *screen.get() != Screen::Playing {
        *watch = Watch {
            warmth: run.felt_share(),
            ..default()
        };
        return;
    }
    let change = run.felt_share() - watch.warmth;
    if change < -BITE {
        watch.lost_from = watch.warmth;
        watch.bitten = BITE_SHOWS;
    }
    watch.bitten = (watch.bitten - dt).max(0.0);
    if watch.bitten == 0.0 {
        watch.lost_from = (watch.lost_from - 60.0 * dt).max(run.felt_share());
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
    let (picture, transform) = &mut *dial;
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
    let is_low = Stage::of(run.felt_share()) >= Stage::Freezing;
    let reading = Reading {
        trim: own.trim,
        // The needle falls from mark to mark and does not glide.
        level: match own.exposure.is_drained {
            true => (whole * run.felt_share() / 2.0).ceil() as i32 * 2,
            false => (whole * run.felt_share()).ceil() as i32,
        },
        burnt: (100.0 * (1.0 - whole)).round() as i32,
        limit: limit.round() as i32,
        lost_from: (whole * watch.lost_from).ceil() as i32,
        trend: if dt == 0.0 {
            watch.drawn.map_or(0, |drawn| drawn.trend)
        } else {
            trend
        },
        alarm: watch.ticked > 0.0 || is_low && (time.elapsed_secs() * 3.0) as i32 % 2 == 0,
    };
    watch.warmth = run.felt_share();
    if watch.drawn != Some(reading) {
        watch.drawn = Some(reading);
        let _ = images.insert(picture.image.id(), reading.draw());
    }
}

pub fn blank_dial() -> Image {
    Reading::default().draw()
}

impl Reading {
    /// The scale runs clockwise over three quarters of a turn, from the lower left to the lower right.
    fn draw(self) -> Image {
        let middle = (DIAL_SIZE / 2) as i32;
        let turn = |level: f32| (225.0 - 2.7 * level).to_radians();
        let needle = Vec2::from_angle(turn(self.level as f32));
        draw(UVec2::splat(DIAL_SIZE), |at| {
            let away = Vec2::new((at.x - middle) as f32, (middle - at.y) as f32);
            let radius = away.length();
            let level = (225.0 - away.to_angle().to_degrees()).rem_euclid(360.0) / 2.7;
            let light = away.normalize_or_zero().dot(Vec2::new(-0.7, 0.7));
            if radius > 21.4 {
                return (0, 0);
            }
            if radius > 20.4 {
                return (IRON[0], 255);
            }
            if radius > 18.3 {
                // Inlay the rim at twelve o'clock, outside the scale and the needle.
                if at.y < middle
                    && let Some(thread) = self.trim.and_then(|trim| trim.inlay(at.x - middle))
                {
                    return (thread, 255);
                }
                let rim = self.trim.map_or(BRASS, Trim::colours);
                return (tone(&rim, 1.9 + light * 1.5), 255);
            }
            if radius > 17.4 {
                return (IRON[0], 255);
            }
            let along = away.dot(needle);
            let beside = away.perp_dot(needle).abs();
            if radius < 2.3 {
                return (tone(&BRASS, 3.0 + light), 255);
            }
            if along > 0.0 && radius < 13.6 && beside < 1.35 - along * 0.06 {
                return (tone(&PALE, 3.6), 255);
            }
            if let Some(color) = self.chevron(at - middle) {
                return (color, 255);
            }
            let is_mark = |mark: &f32| (level - mark).abs().to_radians() * 2.7 * radius < 0.62;
            if (10.0..17.4).contains(&radius) && MARKS.iter().any(is_mark) {
                return (tone(&PALE, 3.0), 255);
            }
            if (13.2..17.4).contains(&radius) && level <= 100.0 {
                return (self.band(level, at), 255);
            }
            (tone(&COAL, 1.2 + light * 0.4), 250)
        })
    }

    fn band(self, level: f32, at: IVec2) -> u32 {
        let left = (100 - self.burnt) as f32;
        let ramp: &Ramp = match Stage::of(100.0 * self.level as f32 / left) {
            Stage::Warm => &EMBER,
            Stage::Chilled => &OCHRE,
            Stage::Freezing => &COLD_LIGHT,
            Stage::Numb => &FLARE,
        };
        match level {
            _ if level > left => match (at.x + at.y) % 3 {
                0 => 0xb8e04a,
                _ => 0x3c4a1c,
            },
            _ if level <= self.level as f32 => tone(ramp, if self.alarm { 3.8 } else { 2.6 }),
            _ if level <= self.lost_from as f32 => tone(&FLARE, 3.4),
            _ if level > self.limit as f32 => {
                tone(&SNOW, if (at.x + at.y) % 3 == 0 { 3.0 } else { 1.0 })
            }
            _ => tone(&COAL, 2.7),
        }
    }

    /// Up to three of them in the gap of the scale.
    fn chevron(self, from_middle: IVec2) -> Option<u32> {
        let across = from_middle.x.abs();
        if self.trend == 0 || across > 3 {
            return None;
        }
        let count = self.trend.abs();
        let down = if self.trend < 0 { -across } else { across };
        let line = from_middle.y - 10 - down + if self.trend < 0 { -3 } else { 0 };
        let steps = line + 1;
        let is_on = steps >= 0 && steps % 3 != 2 && steps / 3 < count;
        is_on.then(|| {
            if self.trend < 0 {
                tone(&COLD_LIGHT, 1.0)
            } else {
                tone(&EMBER, 2.6)
            }
        })
    }
}
